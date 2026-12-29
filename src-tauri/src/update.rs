//! Finds, downloads and installs new versions of the app from its GitHub releases.
//!
//! Every package must be signed with the key whose public half is in `tauri.conf.json`,
//! and for the version it claims to be. Without that key this module does nothing.
//! The state lives here, not in a page: preferences can close in the middle.

use crate::app::{App, lock};
use crate::error::{AppError, Result};
use crate::models::now;
use crate::tray;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const LOOK_EVERY: f64 = 6.0 * 3600.0;
/// How often it sees whether it is time to look, or whether the preference changed.
const TICK: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Nothing is known, or the last search failed.
    #[default]
    Idle,
    /// Looking because the user asked.
    Checking,
    /// The user asked, and this is the newest version.
    Latest,
    Found,
    Downloading,
    /// Downloaded and verified. It waits for the user.
    Ready,
    Installing,
}

/// What the interface shows.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Status {
    phase: Phase,
    version: Option<String>,
    /// Markdown.
    notes: String,
    percent: u8,
    error: Option<AppError>,
}

#[derive(Default)]
struct State {
    status: Status,
    /// The version found, and its package once it is downloaded.
    update: Option<(Update, Vec<u8>)>,
}

#[derive(Default)]
pub struct Updates(Mutex<State>);

/// Version waiting for the user, if any.
pub fn version(app: &AppHandle) -> Option<String> {
    lock(&app.state::<Updates>().0).status.version.clone()
}

/// Changes the state and tells the windows and the menu bar.
fn change<T>(app: &AppHandle, work: impl FnOnce(&mut State) -> T) -> T {
    let (result, new_version) = {
        let updates = app.state::<Updates>();
        let mut state = lock(&updates.0);
        let before = state.status.version.clone();
        let result = work(&mut state);
        (result, before != state.status.version)
    };
    let _ = app.emit("update-changed", ());
    if new_version {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let settings = handle.state::<App>().settings();
            let _ = tray::update(&handle, &settings);
        });
    }
    result
}

/// Only a packaged app with a key can replace itself.
fn available(app: &AppHandle) -> bool {
    let has_key = app.config().plugins.0.get("updater").and_then(|u| u["pubkey"].as_str()).is_some_and(|k| !k.is_empty());
    let packaged = std::env::current_exe().is_ok_and(|exe| exe.ancestors().any(|p| p.extension().is_some_and(|e| e == "app")));
    has_key && packaged
}

fn failed(error: Error) -> AppError {
    let code = match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "update_network",
        Error::Minisign(_) | Error::Base64(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => {
            "update_signature"
        }
        _ => "update",
    };
    AppError::new(code, error.to_string())
}

/// Newest release, or `None` when this is the newest or there is none for this processor.
async fn find(app: &AppHandle) -> Result<Option<Update>> {
    if !available(app) {
        return Err(AppError::new("update_off", ""));
    }
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build().map_err(failed)?;
    match updater.check().await {
        Ok(Some(mut update)) => {
            // The limit is for the question, not for a download over a slow connection.
            update.timeout = None;
            Ok(Some(update))
        }
        Ok(None) | Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => Ok(None),
        Err(error) => Err(failed(error)),
    }
}

/// Looks for a new version. Unless the user asked, it says nothing when there is none or it fails.
async fn look(app: &AppHandle, asked: bool) {
    let busy = change(app, |state| {
        // One already on its way is not looked for again.
        let busy = matches!(state.status.phase, Phase::Checking | Phase::Downloading | Phase::Ready | Phase::Installing);
        if asked && !busy {
            state.status.phase = Phase::Checking;
            state.status.error = None;
        }
        busy
    });
    if busy {
        return;
    }
    let found = find(app).await;
    change(app, |state| {
        // Started while it was looking.
        if matches!(state.status.phase, Phase::Downloading | Phase::Ready | Phase::Installing) {
            return;
        }
        // The user asked meanwhile, and that search is the one that answers.
        if !asked && state.status.phase == Phase::Checking {
            return;
        }
        match found {
            Ok(Some(update)) => {
                state.status = Status {
                    phase: Phase::Found,
                    version: Some(update.version.clone()),
                    notes: update.body.clone().unwrap_or_default(),
                    ..Status::default()
                };
                state.update = Some((update, Vec::new()));
            }
            Ok(None) => {
                *state = State {
                    status: Status { phase: if asked { Phase::Latest } else { Phase::Idle }, ..Status::default() },
                    update: None,
                }
            }
            Err(error) if asked => {
                // What was found before is still good.
                state.status.phase = if state.update.is_some() { Phase::Found } else { Phase::Idle };
                state.status.error = Some(error);
            }
            Err(_) => {}
        }
    });
}

/// Looks when the app opens and every six hours, unless the user turned it off.
pub fn keep_looking(app: AppHandle) {
    if !available(&app) {
        return;
    }
    std::thread::spawn(move || {
        let mut last: Option<f64> = None;
        loop {
            // A clock set back must not stop the searches.
            let due = last.is_none_or(|last| !(0.0..LOOK_EVERY).contains(&(now() - last)));
            if due && app.state::<App>().settings().auto_update {
                last = Some(now());
                tauri::async_runtime::block_on(look(&app, false));
            }
            std::thread::sleep(TICK);
        }
    });
}

/// Looks because the user asked, without waiting for the answer.
pub fn look_now(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { look(&app, true).await });
}

/// Downloads the version found and verifies its signature.
async fn download(app: &AppHandle, update: &Update) -> Result<Vec<u8>> {
    let (mut done, mut last) = (0u64, 0u8);
    update
        .download(
            |size, total| {
                done += size as u64;
                let percent = total.filter(|t| *t > 0).map_or(0, |t| (done * 100 / t).min(100) as u8);
                if percent != last {
                    last = percent;
                    change(app, |state| state.status.percent = percent);
                }
            },
            || {},
        )
        .await
        .map_err(failed)
}

/// Replaces the app and opens the new one, once no backup or ZIP is being written.
async fn install(app: &AppHandle, update: Update, package: Vec<u8>) -> Result<()> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<App>();
        let _no_backup = state.wait_for_backups();
        update.install(package).map_err(failed)?;
        handle.request_restart();
        Ok(())
    })
    .await
    .map_err(|e| AppError::new("update", e.to_string()))?
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Status {
    lock(&app.state::<Updates>().0).status.clone()
}

#[tauri::command]
pub fn check_update(app: AppHandle) {
    look_now(&app);
}

/// Downloads the version found if it is missing, and installs it.
#[tauri::command]
pub async fn install_update(app: AppHandle) {
    let start = change(&app, |state| {
        let ready = match state.status.phase {
            Phase::Found => false,
            Phase::Ready => true,
            _ => return None,
        };
        let update = state.update.clone()?;
        state.status.phase = if ready { Phase::Installing } else { Phase::Downloading };
        (state.status.percent, state.status.error) = (0, None);
        Some((update, ready))
    });
    let Some(((update, mut package), ready)) = start else { return };
    if !ready {
        package = match download(&app, &update).await {
            Ok(package) => package,
            Err(error) => return stop(&app, Phase::Found, error),
        };
        // Closed meanwhile: restarting now would be a surprise, so it waits.
        let watched = app.get_webview_window("preferences").is_some();
        change(&app, |state| {
            state.status.phase = if watched { Phase::Installing } else { Phase::Ready };
            state.update = Some((update.clone(), package.clone()));
        });
        if !watched {
            return;
        }
    }
    if let Err(error) = install(&app, update, package).await {
        stop(&app, Phase::Ready, error);
    }
}

fn stop(app: &AppHandle, phase: Phase, error: AppError) {
    change(app, |state| {
        state.status.phase = phase;
        state.status.error = Some(error);
    });
}
