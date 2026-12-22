//! The floating strip. It takes the keyboard without activating the app, so the
//! app where the user was typing stays in front and receives the paste.

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSEventMask, NSScreen};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::ptr::NonNull;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

pub const LABEL: &str = "panel";
const HEIGHT: f64 = 384.0;

/// Apart, because the macro brings its own imports.
mod class {
    tauri_nspanel::tauri_panel! {
        panel!(StripPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}
use class::StripPanel;

/// Builds the panel hidden, so the first opening is as fast as the rest.
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    PanelBuilder::<_, StripPanel>::new(app, LABEL)
        .url(WebviewUrl::App("index.html".into()))
        .title("Paste vlv")
        .level(PanelLevel::Floating)
        .style_mask(StyleMask::empty().borderless().nonactivating_panel())
        .collection_behavior(CollectionBehavior::new().can_join_all_spaces().full_screen_auxiliary())
        .hides_on_deactivate(false)
        .released_when_closed(false)
        .has_shadow(true)
        .no_activate(true)
        .with_window(|window| window.decorations(false).visible(false).resizable(false).accept_first_mouse(true))
        .build()?;
    hide_on_outside_click(app.clone());
    Ok(())
}

pub fn is_visible(app: &AppHandle) -> bool {
    app.get_webview_panel(LABEL).is_ok_and(|panel| panel.is_visible())
}

/// Must run on the main thread.
pub fn show(app: &AppHandle) {
    let Ok(panel) = app.get_webview_panel(LABEL) else { return };
    if let Some(frame) = strip_frame() {
        panel.as_panel().setFrame_display(frame, true);
    }
    panel.show_and_make_key();
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.emit("panel-shown", ());
    }
}

/// Must run on the main thread.
pub fn hide(app: &AppHandle) {
    if let Ok(panel) = app.get_webview_panel(LABEL) {
        panel.hide();
    }
}

/// Full width, at the bottom of the screen the user is working on.
fn strip_frame() -> Option<NSRect> {
    let screen = NSScreen::mainScreen(MainThreadMarker::new()?)?.frame();
    let height = HEIGHT.min(screen.size.height - 90.0);
    Some(NSRect::new(NSPoint::new(screen.origin.x, screen.origin.y), NSSize::new(screen.size.width, height)))
}

/// A global monitor only sees clicks that go to other apps.
fn hide_on_outside_click(app: AppHandle) {
    let mask = NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown | NSEventMask::OtherMouseDown;
    let block = RcBlock::new(move |_: NonNull<NSEvent>| {
        if is_visible(&app) {
            hide(&app);
        }
    });
    // The monitor lives as long as the app, so its token is never released.
    std::mem::forget(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block));
}
