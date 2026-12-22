//! Sends Cmd-V to the app the user came from.

use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use objc2_application_services::{AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use objc2_core_foundation::CFDictionary;
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation};
use objc2_foundation::{NSDictionary, NSNumber, NSString};

/// `kVK_ANSI_V`
const KEY_V: u16 = 9;

/// App in front, unless it is this one.
pub fn front_app() -> Option<i32> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let pid = app.processIdentifier();
    (pid != std::process::id() as i32).then_some(pid)
}

pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Shows the system prompt that leads to the Accessibility settings.
pub fn ask_for_trust() {
    let key = NSString::from_str(&unsafe { kAXTrustedCheckOptionPrompt }.to_string());
    let options = NSDictionary::from_slices(&[&*key], &[&*NSNumber::new_bool(true)]);
    // `NSDictionary` and `CFDictionary` are the same object.
    let options = unsafe { &*objc2::rc::Retained::as_ptr(&options).cast::<CFDictionary>() };
    unsafe { AXIsProcessTrustedWithOptions(Some(options)) };
}

pub fn activate(pid: i32) {
    if let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
        #[allow(deprecated)]
        app.activateWithOptions(
            NSApplicationActivationOptions::ActivateAllWindows
                | NSApplicationActivationOptions::ActivateIgnoringOtherApps,
        );
    }
}

pub fn send_command_v(pid: Option<i32>) {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState);
    for down in [true, false] {
        let Some(event) = CGEvent::new_keyboard_event(source.as_deref(), KEY_V, down) else { continue };
        CGEvent::set_flags(Some(&event), CGEventFlags::MaskCommand);
        match pid {
            Some(pid) => CGEvent::post_to_pid(pid, Some(&event)),
            None => CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event)),
        }
    }
}
