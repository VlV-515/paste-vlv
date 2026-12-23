//! What the interface can ask for. Thin: each command calls a module and returns.

use crate::app::{self, App, backups_changed, changed, on_main};
use crate::cards::Card;
use crate::error::{AppError, Result};
use crate::macos::{apps, login_item, panel, paste};
use crate::models::Pinboard;
use crate::settings::{Settings, Shortcut as Keys};
use crate::snapshots::archive::{Reason, Summary};
use crate::snapshots::compare::{self, Counts, Mode, View};
use crate::store::{Store, Unused};
use crate::tray;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use tauri_plugin_opener::OpenerExt;

// History

#[derive(Serialize)]
pub struct History {
    cards: Vec<Card>,
    pinboards: Vec<Pinboard>,
}

#[tauri::command(async)]
pub fn load_history(app: State<App>, search: String, place: Option<String>) -> Result<History> {
    let store = app.store();
    let items = store.items(&search, place.as_deref())?;
    Ok(History { cards: items.iter().map(Card::new).collect(), pinboards: store.pinboards()? })
}

#[tauri::command(async)]
pub fn paste_card(app: AppHandle, id: String, plain: bool) -> Result<()> {
    app::paste_item(&app, &id, plain)
}

#[tauri::command]
pub fn hide_panel(app: AppHandle) {
    panel::hide(&app);
}

/// The menu bar icon may be hidden, so the panel can quit too.
#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

/// Changes the store and tells every window.
fn change<T>(app: &AppHandle, work: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
    let result = work(&mut app.state::<App>().store())?;
    changed(app);
    Ok(result)
}

#[tauri::command(async)]
pub fn toggle_favorite(app: AppHandle, id: String) -> Result<()> {
    change(&app, |store| store.toggle_favorite(&id))
}

#[tauri::command(async)]
pub fn toggle_pinned(app: AppHandle, id: String) -> Result<()> {
    change(&app, |store| store.toggle_pinned(&id))
}

#[tauri::command(async)]
pub fn rename_card(app: AppHandle, id: String, title: String) -> Result<()> {
    change(&app, |store| store.rename(&id, &title))
}

#[tauri::command(async)]
pub fn delete_cards(app: AppHandle, ids: Vec<String>, place: Option<String>) -> Result<()> {
    change(&app, |store| store.delete(&ids, place.as_deref()))
}

#[tauri::command(async)]
pub fn undo_delete(app: AppHandle) -> Result<Vec<String>> {
    change(&app, Store::undo_delete)
}

#[tauri::command(async)]
pub fn assign_cards(app: AppHandle, ids: Vec<String>, pinboard: Option<String>) -> Result<()> {
    change(&app, |store| store.assign(&ids, pinboard.as_deref()))
}

#[tauri::command(async)]
pub fn move_card(app: AppHandle, id: String, pinboard: String, to: usize) -> Result<()> {
    change(&app, |store| store.move_item(&id, &pinboard, to))
}

#[tauri::command(async)]
pub fn clear_history(app: AppHandle) -> Result<()> {
    change(&app, Store::clear_history)
}

#[tauri::command(async)]
pub fn erase_everything(app: AppHandle) -> Result<()> {
    app::erase_everything(&app)
}

// Groups

#[tauri::command(async)]
pub fn create_pinboard(app: AppHandle, name: String, color: String) -> Result<Option<String>> {
    change(&app, |store| store.create_pinboard(&name, &color))
}

#[tauri::command(async)]
pub fn update_pinboard(app: AppHandle, id: String, name: String, color: String) -> Result<()> {
    change(&app, |store| store.update_pinboard(&id, &name, &color))
}

#[tauri::command(async)]
pub fn delete_pinboard(app: AppHandle, id: String) -> Result<()> {
    change(&app, |store| store.delete_pinboard(&id))
}

#[tauri::command(async)]
pub fn move_pinboard(app: AppHandle, id: String, to: usize) -> Result<()> {
    change(&app, |store| store.move_pinboard(&id, to))
}

// Settings

#[tauri::command(async)]
pub fn load_settings(app: State<App>) -> Settings {
    app.settings()
}

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<()> {
    apply_settings(&app, settings)
}

pub fn apply_settings(app: &AppHandle, mut new: Settings) -> Result<()> {
    let state = app.state::<App>();
    let old = state.settings();
    new.last_backup_check = old.last_backup_check;
    if new.shortcut != old.shortcut {
        set_shortcut(app, Some(&old.shortcut), &new.shortcut)?;
    }
    state.store().save_settings(&new)?;
    let (handle, settings) = (app.clone(), new.clone());
    app.run_on_main_thread(move || drop(tray::update(&handle, &settings)))?;
    changed(app);

    let app = app.clone();
    std::thread::spawn(move || {
        if new.backups != old.backups || new.backup_hours != old.backup_hours {
            app::back_up_if_due(&app);
        }
        if new.backup_days != old.backup_days {
            app::delete_old_backups(&app);
        }
        if new.retention != old.retention {
            app::remove_expired(&app);
        }
    });
    Ok(())
}

/// Registers the new shortcut before letting go of the old one, so a failure changes nothing.
pub fn set_shortcut(app: &AppHandle, old: Option<&Keys>, new: &Keys) -> Result<()> {
    let failed = |detail: String| AppError::new("shortcut", detail);
    let next = Shortcut::from_str(&new.keys).map_err(|e| failed(e.to_string()))?;
    if next.mods.is_empty() {
        return Err(failed("it needs a modifier key".into()));
    }
    let previous = old.and_then(|old| Shortcut::from_str(&old.keys).ok());
    if previous == Some(next) {
        return Ok(());
    }
    let shortcuts = app.global_shortcut();
    shortcuts.register(next).map_err(|e| failed(e.to_string()))?;
    if let Some(previous) = previous {
        // It fails if the old one never got registered, which is fine.
        let _ = shortcuts.unregister(previous);
    }
    Ok(())
}

#[tauri::command]
pub fn login_status() -> login_item::LoginItem {
    login_item::status()
}

#[tauri::command]
pub fn set_login(on: bool) -> Result<login_item::LoginItem> {
    login_item::set(on)
}

/// Whether macOS lets the app paste into others.
#[tauri::command]
pub fn can_paste(ask: bool) -> bool {
    let trusted = paste::is_trusted();
    if ask && !trusted {
        paste::ask_for_trust();
    }
    trusted
}

#[tauri::command]
pub fn running_apps() -> Vec<apps::AppName> {
    apps::running()
}

#[tauri::command]
pub fn app_names(ids: Vec<String>) -> Vec<String> {
    ids.iter().map(|id| apps::name(id)).collect()
}

#[tauri::command(async)]
pub fn unused_images(app: State<App>) -> Result<Unused> {
    app.store().unused_files()
}

#[tauri::command(async)]
pub fn delete_unused_images(app: State<App>) -> Result<()> {
    app.store().delete_unused_files()
}

#[tauri::command]
pub fn open_window(app: AppHandle, name: String) -> Result<()> {
    tray::open_window(&app, &name)
}

/// The interface cannot open any other address.
#[tauri::command]
pub fn open_page(app: AppHandle, page: String) -> Result<()> {
    let url = match page.as_str() {
        "author" => "https://github.com/VlV-515",
        "project" => "https://github.com/VlV-515/paste-vlv",
        "license" => "https://github.com/VlV-515/paste-vlv/blob/main/LICENSE",
        _ => return Ok(()),
    };
    app.opener().open_url(url, None::<&str>).map_err(|e| AppError::new("io", e.to_string()))
}

// Backups

#[tauri::command(async)]
pub fn list_backups(app: State<App>) -> Vec<Summary> {
    app.archives.list()
}

#[tauri::command(async)]
pub fn backup_counts(app: State<App>) -> HashMap<String, Counts> {
    compare::counts(&app.archives)
}

#[tauri::command(async)]
pub fn view_backup(app: State<App>, id: String, mode: Mode, search: String) -> Result<View> {
    let now = compare::current(&app.store())?;
    compare::view(&app.archives, now, &id, mode, &search)
}

#[tauri::command(async)]
pub fn back_up_now(app: AppHandle) -> Result<()> {
    app::back_up(&app, Reason::Manual)
}

#[tauri::command(async)]
pub fn restore_rows(app: AppHandle, id: String, mode: Mode, rows: Vec<String>) -> Result<()> {
    let state = app.state::<App>();
    change(&app, |store| compare::apply(&state.archives, store, &id, mode, &rows))
}

#[tauri::command(async)]
pub fn revert_to_backup(app: AppHandle, id: String) -> Result<()> {
    let state = app.state::<App>();
    change(&app, |store| compare::revert(&state.archives, store, &id))?;
    backups_changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn delete_backup(app: AppHandle, id: String) -> Result<()> {
    app::delete_backup(&app, &id)
}

#[tauri::command(async)]
pub fn delete_all_backups(app: AppHandle) -> Result<()> {
    app::delete_all_backups(&app)
}

// The whole app as a ZIP

/// Saves it in Downloads and shows it in Finder.
#[tauri::command(async)]
pub fn export_everything(app: AppHandle) -> Result<()> {
    let folder = app.path().download_dir()?;
    let open_at_login = on_main(&app, |_| login_item::status() != login_item::LoginItem::Off).unwrap_or(false);
    let path = app::export_everything(&app, &folder, open_at_login)?;
    // It is already saved, so failing to show it is not an error.
    let _ = app.opener().reveal_item_in_dir(path);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportDone {
    items: usize,
    groups: usize,
    /// Another app has the shortcut, so the one from before stays.
    shortcut_failed: bool,
    login_failed: bool,
}

/// Returns nothing if the user chose no file.
#[tauri::command(async)]
pub fn import_everything(app: AppHandle) -> Result<Option<ImportDone>> {
    let Some(path) = app.dialog().file().add_filter("ZIP", &["zip"]).blocking_pick_file() else { return Ok(None) };
    let (imported, mut settings, open_at_login) = app::import_everything(&app, &to_path(path)?)?;
    let shortcut_failed = match apply_settings(&app, settings.clone()) {
        Err(error) if error.code == "shortcut" => {
            settings.shortcut = app.state::<App>().settings().shortcut;
            apply_settings(&app, settings)?;
            true
        }
        result => result.map(|()| false)?,
    };
    let login_failed = open_at_login && !on_main(&app, |_| login_item::set(true).is_ok()).unwrap_or(false);
    Ok(Some(ImportDone { items: imported.items, groups: imported.groups, shortcut_failed, login_failed }))
}

fn to_path(path: FilePath) -> Result<PathBuf> {
    path.into_path().map_err(|e| AppError::new("io", e.to_string()))
}
