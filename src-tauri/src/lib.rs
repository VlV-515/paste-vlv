#![deny(unsafe_code)]

mod cards;
mod error;
mod legacy;
mod macos;
mod models;
#[cfg(test)]
mod parity_tests;
mod settings;
mod snapshots;
mod store;
mod transfer;

use macos::{panel, paste};
use tauri::ActivationPolicy;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_nspanel::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        eprintln!("spike: shortcut");
                        if panel::is_visible(app) { panel::hide(app) } else { panel::show(app) }
                    }
                })
                .build(),
        )
        .setup(|app| {
            app.set_activation_policy(ActivationPolicy::Accessory);
            panel::build(app.handle())?;
            let keys = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT | Modifiers::SUPER;
            app.global_shortcut().register(Shortcut::new(Some(keys), Code::Semicolon))?;
            spike(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![report])
        .run(tauri::generate_context!())
        .expect("failed to start the app");
}

#[tauri::command]
fn report(text: String) {
    eprintln!("spike: page {text}");
}

fn spike(app: tauri::AppHandle) {
    use std::{thread::sleep, time::Duration};
    std::thread::spawn(move || {
        sleep(Duration::from_secs(4));
        let on_main = |step: fn(&tauri::AppHandle)| {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || step(&handle));
        };
        on_main(|app| {
            eprintln!("spike: trusted {} front {:?}", paste::is_trusted(), paste::front_app());
            panel::show(app);
        });
        sleep(Duration::from_millis(900));
        on_main(|app| {
            let target = paste::front_app();
            eprintln!("spike: visible {} front {target:?}", panel::is_visible(app));
            panel::hide(app);
            eprintln!("spike: hidden {}", !panel::is_visible(app));
            if let (Ok(want), Some(pid)) = (std::env::var("SPIKE_PID"), target)
                && want == pid.to_string()
            {
                paste::activate(pid);
                std::thread::spawn(move || {
                    sleep(Duration::from_millis(240));
                    paste::send_command_v(Some(pid));
                });
            }
        });
        sleep(Duration::from_millis(1500));
        app.exit(0);
    });
}
