//! The `media` protocol: images and icons for the interface.
//!
//! Pages ask by id, never by path, so they cannot read any other file:
//! `item/ID`, `blob/KEY`, `file/ID/INDEX` and `app/BUNDLE-ID`.

use crate::app::{App, on_main};
use crate::macos::{apps, images};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder, Wry};

/// Enough for the widest card on a Retina screen.
const IMAGE_SIZE: i32 = 640;

/// App icons, which repeat a lot.
#[derive(Default)]
pub struct Icons(Mutex<HashMap<String, Option<Vec<u8>>>>);

pub fn serve(context: UriSchemeContext<'_, Wry>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let app = context.app_handle().clone();
    let path = request.uri().path().trim_start_matches('/').to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let found = find(&app, &path);
        let status = if found.is_some() { StatusCode::OK } else { StatusCode::NOT_FOUND };
        let response = Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, "image/png")
            .header(header::CACHE_CONTROL, "max-age=3600")
            .body(found.unwrap_or_default());
        if let Ok(response) = response {
            responder.respond(response);
        }
    });
}

fn find(app: &AppHandle, path: &str) -> Option<Vec<u8>> {
    let state = app.state::<App>();
    let (kind, id) = path.split_once('/')?;
    match kind {
        "item" => {
            let file = state.store().item(id).ok()??.attachment_path?;
            images::thumbnail(&std::fs::read(file).ok()?, IMAGE_SIZE)
        }
        "blob" => images::thumbnail(&std::fs::read(state.archives.blob(id)?).ok()?, IMAGE_SIZE),
        "file" => {
            let (id, index) = id.split_once('/')?;
            let paths = state.store().item(id).ok()??.file_path?;
            let file = paths.lines().nth(index.parse().ok()?)?.to_string();
            on_main(app, move |_| apps::file_icon(&file))?
        }
        "app" => {
            let icons = app.state::<Icons>();
            if let Some(icon) = icons.0.lock().ok()?.get(id) {
                return icon.clone();
            }
            let bundle_id = id.to_string();
            let icon = on_main(app, move |_| apps::app_icon(&bundle_id))?;
            icons.0.lock().ok()?.insert(id.to_string(), icon.clone());
            icon
        }
        _ => None,
    }
}
