//! Opens the app when the user logs in. macOS keeps the setting, so it is never saved here.

use crate::error::{AppError, Result};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LoginItem {
    Off,
    On,
    /// The user has to allow it in System Settings.
    Approval,
}

pub fn status() -> LoginItem {
    match unsafe { SMAppService::mainAppService().status() } {
        SMAppServiceStatus::Enabled => LoginItem::On,
        SMAppServiceStatus::RequiresApproval => LoginItem::Approval,
        _ => LoginItem::Off,
    }
}

pub fn set(on: bool) -> Result<LoginItem> {
    // A loose binary, as in development, cannot be a login item.
    if !std::env::current_exe()?.to_string_lossy().contains(".app/Contents/MacOS/") {
        return Err(AppError::new("not_packaged", ""));
    }
    let now = status();
    if on == (now != LoginItem::Off) {
        return Ok(now);
    }
    let service = unsafe { SMAppService::mainAppService() };
    let done = unsafe { if on { service.registerAndReturnError() } else { service.unregisterAndReturnError() } };
    match (done, status()) {
        // macOS reports an error while it waits for approval.
        (Err(error), LoginItem::Off) => Err(AppError::new("login_item", error.localizedDescription().to_string())),
        (_, now) => Ok(now),
    }
}
