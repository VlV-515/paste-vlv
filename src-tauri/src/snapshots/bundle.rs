//! The whole app in one ZIP, to move to another Mac:
//! - `paste-vlv.json`: items, groups and preferences.
//! - `snapshots/` and `blobs/`: the backups and every image, as they are on disk.

use super::State;
use super::archive::{Archives, Reason, check, files, is_backup};
use super::compare::current;
use crate::error::{AppError, Result};
use crate::models::{Item, Pinboard, new_id};
use crate::settings::Settings;
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const VERSION: u32 = 1;
const STATE: &str = "paste-vlv.json";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    version: u32,
    /// macOS keeps this one, so it is not in the preferences.
    pub open_at_login: bool,
    pub settings: Settings,
    pinboards: Vec<Pinboard>,
    items: Vec<Item>,
    #[serde(rename = "hiddenHistoryItemIDs")]
    hidden: Vec<String>,
}

#[derive(Deserialize)]
struct Version {
    version: u32,
}

/// What an import brought.
#[derive(Debug, PartialEq, Serialize)]
pub struct Imported {
    pub items: usize,
    pub groups: usize,
}

fn broken(error: impl ToString) -> AppError {
    AppError::new("import_format", error.to_string())
}

fn zip_error(error: ZipError) -> AppError {
    match error {
        ZipError::Io(error) => error.into(),
        error => broken(error),
    }
}

impl Bundle {
    /// Images are linked into the backups, so each one travels once.
    pub fn new(archives: &Archives, mut state: State, settings: Settings, open_at_login: bool) -> Self {
        for item in &mut state.items {
            item.attachment_key = archives.store_blob(item);
        }
        Self {
            version: VERSION,
            open_at_login,
            settings,
            hidden: state.items.iter().filter(|item| item.hidden).map(|item| item.id.clone()).collect(),
            pinboards: state.pinboards,
            items: state.items,
        }
    }

    pub fn write(&self, archives: &Archives, out: impl Write + Seek) -> Result<()> {
        let options = SimpleFileOptions::default().large_file(true);
        let mut zip = ZipWriter::new(out);
        zip.start_file(STATE, options).map_err(zip_error)?;
        zip.write_all(&serde_json::to_vec(self).map_err(|e| AppError::new("io", e.to_string()))?)?;
        for (name, folder) in [("snapshots", &archives.snapshots), ("blobs", &archives.blobs)] {
            for path in files(folder) {
                let file = path.file_name().unwrap_or_default().to_string_lossy();
                zip.start_file(format!("{name}/{file}"), options).map_err(zip_error)?;
                std::io::copy(&mut File::open(&path)?, &mut zip)?;
            }
        }
        zip.finish().map_err(zip_error)?;
        Ok(())
    }
}

/// A file already read and checked, waiting next to the data. Dropping it changes nothing.
pub struct Incoming {
    pub bundle: Bundle,
    folder: tempfile::TempDir,
}

impl Incoming {
    pub fn read(archives: &Archives, input: impl Read + Seek) -> Result<Self> {
        let mut zip = ZipArchive::new(input).map_err(zip_error)?;
        let mut json = Vec::new();
        zip.by_name(STATE).map_err(zip_error)?.read_to_end(&mut json).map_err(broken)?;
        // The version goes first: a newer file may not have the rest as expected.
        let Version { version } = serde_json::from_slice(&json).map_err(broken)?;
        if version != VERSION {
            return Err(AppError::new("import_version", version.to_string()));
        }
        let bundle = serde_json::from_slice(&json).map_err(broken)?;

        let folder = tempfile::tempdir_in(&archives.attachments)?;
        for name in ["snapshots", "blobs"] {
            std::fs::create_dir(folder.path().join(name))?;
        }
        for at in 0..zip.len() {
            let mut entry = zip.by_index(at).map_err(zip_error)?;
            let name = entry.name().map_err(zip_error)?.into_owned();
            // Only names the app writes, so nothing can land outside the folder.
            let is_known = match name.split_once('/') {
                Some(("snapshots", file)) => is_backup(file),
                Some(("blobs", file)) => is_blob(file),
                _ => false,
            };
            if is_known {
                let path = folder.path().join(&name);
                std::io::copy(&mut entry, &mut File::create(&path)?)?;
                if name.starts_with("snapshots/") {
                    check(&path).map_err(|e| broken(e.detail))?;
                }
            }
        }
        Ok(Self { bundle, folder })
    }

    /// Replaces items and groups, after backing up the present. Backups are added to the ones here.
    pub fn install(self, archives: &Archives, store: &mut Store, settings: &Settings) -> Result<Imported> {
        let now = current(store)?;
        if !now.items.is_empty() || !now.pinboards.is_empty() {
            archives.write(now, Reason::PreRevert, false)?;
        }
        // Images first: a backup must never be there without them.
        for (name, target) in [("blobs", &archives.blobs), ("snapshots", &archives.snapshots)] {
            for path in files(&self.folder.path().join(name)) {
                let target = target.join(path.file_name().unwrap_or_default());
                if !target.exists() {
                    std::fs::rename(&path, target)?;
                }
            }
        }
        let mut state = State::new(self.bundle.items, self.bundle.pinboards, &self.bundle.hidden.into_iter().collect());
        for item in &mut state.items {
            // The path belongs to the other Mac, where even the user may have another name.
            if let Some(path) = &item.attachment_path {
                let name =
                    Path::new(path).file_name().map_or_else(|| format!("{}.tiff", new_id()).into(), |name| name.to_owned());
                item.attachment_path = Some(archives.attachments.join(name).to_string_lossy().into_owned());
            }
            archives.restore_attachment(item);
        }
        store.replace_all(&state.items, &state.pinboards)?;
        store.save_settings(settings)?;
        Ok(Imported { items: state.items.len(), groups: state.pinboards.len() })
    }
}

/// `<content hash>.<extension>`
fn is_blob(name: &str) -> bool {
    let is_plain = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric());
    name.split_once('.').is_some_and(|(key, ext)| is_plain(key) && is_plain(ext))
}
