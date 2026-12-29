//! Menu bar icon, the menu for text fields, and the regular windows.

use crate::app::{App, show_panel};
use crate::commands;
use crate::error::Result;
use crate::macos::{apps, panel};
use crate::settings::{Language, Settings};
use crate::update;
use tauri::menu::{Menu, MenuBuilder, MenuItem, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder, Wry};

const ID: &str = "main";

fn menu(app: &AppHandle, settings: &Settings) -> tauri::Result<Menu<Wry>> {
    let spanish = settings.language == Language::Spanish;
    let item = |id: &str, english: &str, translated: &str, keys: Option<&str>| {
        MenuItem::with_id(app, id, if spanish { translated } else { english }, true, keys)
    };
    let pause = if settings.paused {
        item("pause", "Resume Capture", "Reanudar captura", None)
    } else {
        item("pause", "Pause Capture", "Pausar captura", None)
    };
    let update = match update::version(app) {
        Some(version) => item("update", &format!("Update to {version}…"), &format!("Actualizar a {version}…"), None),
        None => item("check-update", "Check for Updates…", "Buscar actualizaciones…", None),
    };
    MenuBuilder::new(app)
        .item(&item("show", "Show Paste vlv", "Mostrar Paste vlv", None)?)
        .item(&pause?)
        .separator()
        .item(&item("backups", "Backup History…", "Historial de respaldos…", None)?)
        .separator()
        .item(&item("preferences", "Preferences…", "Preferencias…", Some("Cmd+,"))?)
        .item(&update?)
        .item(&item("quit", "Quit Paste vlv", "Salir de Paste vlv", Some("Cmd+Q"))?)
        .build()
}

pub fn build(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    let tray = TrayIconBuilder::with_id(ID)
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("Paste vlv")
        .menu(&menu(app, settings)?)
        .on_menu_event(|app, event| act(app, event.id().as_ref()))
        .build(app)?;
    tray.set_visible(settings.menu_bar_icon)
}

/// Follows the language, the pause, the version found and whether the icon is shown.
pub fn update(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    let Some(tray) = app.tray_by_id(ID) else { return Ok(()) };
    tray.set_menu(Some(menu(app, settings)?))?;
    tray.set_visible(settings.menu_bar_icon)
}

fn act(app: &AppHandle, id: &str) {
    match id {
        "show" => show_panel(app),
        "pause" => {
            let mut settings = app.state::<App>().settings();
            settings.paused = !settings.paused;
            let _ = commands::apply_settings(app, settings);
        }
        "preferences" | "backups" => drop(open_window(app, id)),
        "update" => drop(open_window(app, "updates")),
        "check-update" => {
            update::look_now(app);
            drop(open_window(app, "updates"));
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

/// Seldom visible, but text fields need it for copy, paste and the rest.
pub fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let main = SubmenuBuilder::new(app, "Paste vlv").close_window().build()?;
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    MenuBuilder::new(app).items(&[&main, &edit]).build()
}

/// Opens `preferences` or `backups`, or brings it to the front. Closing it frees its memory.
/// `updates` is that section of the preferences.
/// Must run on the main thread.
pub fn open_window(app: &AppHandle, label: &str) -> Result<()> {
    panel::hide(app);
    let (label, page) = if label == "updates" { ("preferences", "index.html?section=updates") } else { (label, "index.html") };
    if let Some(window) = app.get_webview_window(label) {
        if page != "index.html" {
            window.emit("show-updates", ())?;
        }
        window.unminimize()?;
        window.set_focus()?;
    } else {
        let spanish = app.state::<App>().settings().language == Language::Spanish;
        let (label, title, size, min) = match (label, spanish) {
            ("backups", true) => ("backups", "Historial de respaldos", (1080.0, 700.0), (820.0, 520.0)),
            ("backups", false) => ("backups", "Backup History", (1080.0, 700.0), (820.0, 520.0)),
            (_, true) => ("preferences", "Preferencias", (760.0, 640.0), (680.0, 480.0)),
            (_, false) => ("preferences", "Preferences", (760.0, 640.0), (680.0, 480.0)),
        };
        WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
            .title(title)
            .inner_size(size.0, size.1)
            .min_inner_size(min.0, min.1)
            .title_bar_style(TitleBarStyle::Overlay)
            .hidden_title(true)
            .center()
            .build()?;
    }
    apps::activate_self();
    Ok(())
}
