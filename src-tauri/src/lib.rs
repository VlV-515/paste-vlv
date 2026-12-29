#![deny(unsafe_code)]

mod app;
mod cards;
mod commands;
mod error;
mod legacy;
mod macos;
mod media;
mod models;
#[cfg(test)]
mod parity_tests;
mod settings;
mod snapshots;
mod store;
mod tray;
mod update;

use app::App;
use plist::Dictionary;
use snapshots::archive::Archives;
use std::path::PathBuf;
use store::Store;
use tauri::{ActivationPolicy, Manager, RunEvent};
use tauri_plugin_global_shortcut::ShortcutState;

/// Where version 1 already kept its data and its preferences.
const FOLDER: &str = "PasteVLv";
const DOMAIN: &str = "dev.vlv.pastevlv";

/// Folder of the data, and whether it is the user's. Development and tests never touch it.
fn data_dir(app: &tauri::App) -> tauri::Result<(PathBuf, bool)> {
    if let Some(dir) = std::env::var_os("PASTE_DATA_DIR") {
        return Ok((dir.into(), false));
    }
    let base = app.path().data_dir()?;
    Ok(if cfg!(debug_assertions) { (base.join(format!("{FOLDER}-dev")), false) } else { (base.join(FOLDER), true) })
}

fn setup(app: &mut tauri::App) -> std::result::Result<(), Box<dyn std::error::Error>> {
    app.set_activation_policy(ActivationPolicy::Accessory);
    let (dir, is_real) = data_dir(app)?;
    std::fs::create_dir_all(&dir)?;
    let store = Store::open(&dir, |conn| {
        let defaults = if is_real { legacy::defaults(DOMAIN) } else { Dictionary::new() };
        legacy::fill(conn, &dir, &defaults)
    })?;
    let settings = store.settings()?;
    app.manage(App::new(store, Archives::new(&dir)?));
    app.manage(media::Icons::default());
    app.manage(update::Updates::default());

    let handle = app.handle();
    app.set_menu(tray::app_menu(handle)?)?;
    tray::build(handle, &settings)?;
    macos::panel::build(handle)?;
    if commands::set_shortcut(handle, None, &settings.shortcut).is_err() {
        // Another app may own it. Preferences are the place to choose another one.
        tray::open_window(handle, "preferences")?;
    }
    app::watch_clipboard(handle.clone());
    app::keep_backups(handle.clone());
    update::keep_looking(handle.clone());
    Ok(())
}

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| app::show_panel(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_nspanel::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        app::toggle_panel(app);
                    }
                })
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol("media", media::serve)
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            commands::load_history,
            commands::paste_card,
            commands::hide_panel,
            commands::quit,
            commands::toggle_favorite,
            commands::toggle_pinned,
            commands::rename_card,
            commands::delete_cards,
            commands::undo_delete,
            commands::assign_cards,
            commands::move_card,
            commands::clear_history,
            commands::erase_everything,
            commands::create_pinboard,
            commands::update_pinboard,
            commands::delete_pinboard,
            commands::move_pinboard,
            commands::load_settings,
            commands::save_settings,
            commands::login_status,
            commands::set_login,
            commands::can_paste,
            commands::running_apps,
            commands::app_names,
            commands::unused_images,
            commands::delete_unused_images,
            commands::open_window,
            commands::open_page,
            commands::list_backups,
            commands::backup_counts,
            commands::view_backup,
            commands::back_up_now,
            commands::restore_rows,
            commands::revert_to_backup,
            commands::delete_backup,
            commands::delete_all_backups,
            commands::export_everything,
            commands::import_everything,
            update::update_status,
            update::check_update,
            update::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("failed to start the app");
    app.run(|_, event| {
        // Closing the last window leaves the app in the menu bar.
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}
