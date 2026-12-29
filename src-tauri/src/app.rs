//! What the running app keeps, and the actions that involve more than one module.

use crate::error::Result;
use crate::macos::{apps, images, panel, paste, pasteboard};
use crate::models::{Content, SourceApp, now};
use crate::settings::Settings;
use crate::snapshots::archive::{Archives, Reason};
use crate::snapshots::bundle::{Bundle, Imported, Incoming};
use crate::snapshots::compare;
use crate::store::Store;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const CLIPBOARD_EVERY: Duration = Duration::from_millis(500);
const BACKUP_CHECK_EVERY: Duration = Duration::from_secs(300);
/// Time for the other app to take the keyboard back before it gets the paste.
const PASTE_DELAY: Duration = Duration::from_millis(200);

pub struct App {
    store: Mutex<Store>,
    pub archives: Archives,
    /// One backup at a time.
    backing_up: Mutex<()>,
    /// Last clipboard change already seen.
    seen: AtomicIsize,
    /// App that was in front when the panel opened.
    target: Mutex<Option<i32>>,
    asked_for_trust: AtomicBool,
}

/// A panic while holding the lock must not leave the app useless.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl App {
    pub fn new(store: Store, archives: Archives) -> Self {
        Self {
            store: Mutex::new(store),
            archives,
            backing_up: Mutex::new(()),
            seen: AtomicIsize::new(pasteboard::change_count()),
            target: Mutex::new(None),
            asked_for_trust: AtomicBool::new(false),
        }
    }

    pub fn store(&self) -> MutexGuard<'_, Store> {
        lock(&self.store)
    }

    pub fn settings(&self) -> Settings {
        self.store().settings().unwrap_or_default()
    }

    /// Waits for the backup or the ZIP being written, and none starts until the answer is dropped.
    pub fn wait_for_backups(&self) -> MutexGuard<'_, ()> {
        lock(&self.backing_up)
    }
}

/// Runs on the main thread and waits for the answer. Do not call it while holding the store.
pub fn on_main<T: Send + 'static>(app: &AppHandle, work: impl FnOnce(&AppHandle) -> T + Send + 'static) -> Option<T> {
    let (send, receive) = mpsc::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || drop(send.send(work(&handle)))).ok()?;
    receive.recv().ok()
}

/// Tells every window that items, groups or settings changed.
pub fn changed(app: &AppHandle) {
    let _ = app.emit("changed", ());
}

pub fn backups_changed(app: &AppHandle) {
    let _ = app.emit("backups-changed", ());
}

pub fn show_panel(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        *lock(&handle.state::<App>().target) = paste::front_app();
        panel::show(&handle);
    });
}

/// Must run on the main thread.
pub fn toggle_panel(app: &AppHandle) {
    if panel::is_visible(app) { panel::hide(app) } else { show_panel(app) }
}

/// Copies the item and, if direct paste is on, sends it to the app behind the panel.
/// It waits, so do not call it from the main thread.
pub fn paste_item(app: &AppHandle, id: &str, plain: bool) -> Result<()> {
    let state = app.state::<App>();
    let settings = state.settings();
    let Some(item) = state.store().item(id)? else { return Ok(()) };
    let plain = plain || settings.plain_text;
    on_main(app, move |app| {
        panel::hide(app);
        // Marked as seen, so the app does not capture its own copy.
        app.state::<App>().seen.store(pasteboard::write(&item, plain), Ordering::SeqCst);
        if settings.sounds {
            apps::play_sound();
        }
    });
    state.store().record_use(id)?;
    changed(app);
    if !settings.direct_paste {
        return Ok(());
    }
    if !paste::is_trusted() {
        if !state.asked_for_trust.swap(true, Ordering::SeqCst) {
            on_main(app, |_| paste::ask_for_trust());
        }
        return Ok(());
    }
    let target = *lock(&state.target);
    if let Some(pid) = target {
        on_main(app, move |_| paste::activate(pid));
    }
    std::thread::sleep(PASTE_DELAY);
    on_main(app, move |_| paste::send_command_v(target));
    Ok(())
}

pub fn watch_clipboard(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(CLIPBOARD_EVERY);
            let Some((content, source)) = on_main(&app, read_new).flatten() else { continue };
            let saved = app.state::<App>().store().capture(&content, source);
            if matches!(content, Content::Image(_)) {
                drop(content);
                images::free_unused_memory();
            }
            match saved {
                Ok(_) => changed(&app),
                // Never logged with its content.
                Err(error) => eprintln!("could not save a copy: {}", error.code),
            }
        }
    });
}

fn read_new(app: &AppHandle) -> Option<(Content, SourceApp)> {
    let state = app.state::<App>();
    let count = pasteboard::change_count();
    if state.seen.swap(count, Ordering::SeqCst) == count {
        return None;
    }
    // What is copied during a pause is skipped for good, not saved when it ends.
    let settings = state.settings();
    let source = apps::front();
    let excluded = source.bundle_id.as_ref().is_some_and(|id| settings.excluded_apps.contains(id));
    if settings.paused || excluded {
        return None;
    }
    Some((pasteboard::read()?, source))
}

pub fn keep_backups(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            // The backup goes first, so it includes what is about to expire.
            back_up_if_due(&app);
            remove_expired(&app);
            std::thread::sleep(BACKUP_CHECK_EVERY);
        }
    });
}

pub fn back_up_if_due(app: &AppHandle) {
    let state = app.state::<App>();
    if !state.settings().is_backup_due() {
        return;
    }
    if let Err(error) = back_up(app, Reason::Automatic) {
        eprintln!("could not back up: {}", error.code);
        return;
    }
    // Read again: the user may have changed something during the backup.
    let store = state.store();
    if let Ok(mut settings) = store.settings() {
        settings.last_backup_check = Some(now());
        let _ = store.save_settings(&settings);
    }
}

/// An automatic backup with nothing new is not written.
pub fn back_up(app: &AppHandle, reason: Reason) -> Result<()> {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    let current = compare::current(&state.store())?;
    state.archives.write(current, reason, reason == Reason::Manual)?;
    state.archives.prune(state.settings().backup_limit());
    backups_changed(app);
    Ok(())
}

pub fn delete_backup(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    state.archives.delete(id)?;
    backups_changed(app);
    Ok(())
}

pub fn delete_old_backups(app: &AppHandle) {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    state.archives.prune(state.settings().backup_limit());
    backups_changed(app);
}

/// Writes the whole app as a ZIP in `folder`. Backups wait, so none changes halfway.
pub fn export_everything(app: &AppHandle, folder: &Path, open_at_login: bool) -> Result<PathBuf> {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    let (current, settings) = {
        let store = state.store();
        (compare::current(&store)?, store.settings()?)
    };
    let bundle = Bundle::new(&state.archives, current, settings, open_at_login);
    // Temporary files can only be read by the user, and the ZIP stays that way.
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    bundle.write(&state.archives, &mut file)?;
    let path = folder.join(format!("paste-vlv-{}.zip", chrono::Local::now().format("%Y-%m-%d-%H-%M-%S")));
    file.persist_noclobber(&path).map_err(|e| e.error)?;
    Ok(path)
}

/// Returns what came, its preferences, and whether the app opened at login there. The
/// shortcut is left as it was: changing it is up to `apply_settings`.
pub fn import_everything(app: &AppHandle, path: &Path) -> Result<(Imported, Settings, bool)> {
    let state = app.state::<App>();
    let incoming = Incoming::read(&state.archives, std::fs::File::open(path)?)?;
    let (settings, open_at_login) = (incoming.bundle.settings.clone(), incoming.bundle.open_at_login);
    let _one = lock(&state.backing_up);
    let imported = {
        let mut store = state.store();
        let old = store.settings()?;
        // Saved together: the old retention must never see the new items.
        let new = Settings { shortcut: old.shortcut, last_backup_check: old.last_backup_check, ..settings.clone() };
        incoming.install(&state.archives, &mut store, &new)?
    };
    changed(app);
    backups_changed(app);
    Ok((imported, settings, open_at_login))
}

pub fn delete_all_backups(app: &AppHandle) -> Result<()> {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    let result = state.archives.delete_all();
    // Some may be gone even if it failed.
    backups_changed(app);
    result
}

/// Items, groups and backups. No backup can start halfway and keep what is being erased.
pub fn erase_everything(app: &AppHandle) -> Result<()> {
    let state = app.state::<App>();
    let _one = lock(&state.backing_up);
    let result = {
        let mut store = state.store();
        store.erase().and_then(|()| state.archives.delete_all())
    };
    changed(app);
    backups_changed(app);
    result
}

pub fn remove_expired(app: &AppHandle) {
    let state = app.state::<App>();
    let Some(limit) = state.settings().retention.limit() else { return };
    let removed = state.store().remove_older_than(limit);
    if removed.is_ok_and(|count| count > 0) {
        changed(app);
    }
}
