//! Names and icons of other apps, and small system services.

use super::images;
use crate::models::SourceApp;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSSound, NSWorkspace};
use objc2_foundation::NSString;
use serde::Serialize;

/// The app in front, which is where a copy comes from.
pub fn front() -> SourceApp {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication();
    SourceApp {
        name: app.as_ref().and_then(|app| app.localizedName()).map(|name| name.to_string()),
        bundle_id: app.and_then(|app| app.bundleIdentifier()).map(|id| id.to_string()),
    }
}

/// Must run on the main thread.
pub fn app_icon(bundle_id: &str) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let path = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?.path()?;
    images::icon(&workspace.iconForFile(&path), 64.0)
}

/// Icon that Finder shows for a file. Must run on the main thread.
pub fn file_icon(path: &str) -> Option<Vec<u8>> {
    images::icon(&NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path)), 128.0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppName {
    pub name: String,
    pub id: String,
}

/// Open apps with windows, by name.
pub fn running() -> Vec<AppName> {
    let mut apps: Vec<AppName> = NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
        .filter_map(|app| {
            Some(AppName { name: app.localizedName()?.to_string(), id: app.bundleIdentifier()?.to_string() })
        })
        .collect();
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps.dedup();
    apps
}

/// Name of an installed app, or its id if it is gone.
pub fn name(bundle_id: &str) -> String {
    let url = NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id));
    let file = url.and_then(|url| url.lastPathComponent()).map(|name| name.to_string());
    file.map_or(bundle_id.to_string(), |file| file.trim_end_matches(".app").to_string())
}

pub fn play_sound() {
    if let Some(sound) = NSSound::soundNamed(&NSString::from_str("Pop")) {
        sound.play();
    }
}

/// Brings this app to the front, for its regular windows and dialogs.
pub fn activate_self() {
    if let Some(main) = MainThreadMarker::new() {
        #[allow(deprecated)]
        NSApplication::sharedApplication(main).activateIgnoringOtherApps(true);
    }
}
