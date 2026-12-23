//! Backups on disk:
//! - `snapshots/<epoch>-<reason>-<id>.json`: one full state each.
//! - `blobs/<content hash>.<ext>`: images, shared between backups.

use super::State;
use crate::error::{AppError, Result};
use crate::models::{Item, Kind, Pinboard, Time, millis, new_id, now, parse_id};
use crate::store::write_atomic;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Automatic,
    Manual,
    PreRevert,
}

impl Reason {
    fn name(self) -> &'static str {
        match self {
            Reason::Automatic => "automatic",
            Reason::Manual => "manual",
            Reason::PreRevert => "preRevert",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Archive {
    version: u32,
    #[serde(deserialize_with = "parse_id")]
    id: String,
    #[serde(with = "millis")]
    created_at: Time,
    reason: Reason,
    state_hash: String,
    pinboards: Vec<Pinboard>,
    items: Vec<Item>,
    #[serde(rename = "hiddenHistoryItemIDs")]
    hidden: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: String,
    pub created_at: Time,
    pub reason: Reason,
    #[serde(skip)]
    path: PathBuf,
}

#[derive(Clone)]
pub struct Archives {
    pub(super) snapshots: PathBuf,
    pub(super) blobs: PathBuf,
    pub(super) attachments: PathBuf,
}

impl Archives {
    pub fn new(dir: &Path) -> Result<Self> {
        let root = dir.join("Snapshots");
        let archives =
            Self { snapshots: root.join("snapshots"), blobs: root.join("blobs"), attachments: dir.join("Attachments") };
        for folder in [&archives.snapshots, &archives.blobs, &archives.attachments] {
            std::fs::create_dir_all(folder)?;
        }
        Ok(archives)
    }

    /// Newest first.
    pub fn list(&self) -> Vec<Summary> {
        let mut found: Vec<(Summary, SystemTime)> = files(&self.snapshots)
            .into_iter()
            .filter_map(|path| {
                let written = path.metadata().and_then(|info| info.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
                Some((summary(path)?, written))
            })
            .collect();
        // Names only have seconds; the file date settles the ties.
        found.sort_by(|(a, x), (b, y)| b.created_at.total_cmp(&a.created_at).then(y.cmp(x)));
        found.into_iter().map(|(summary, _)| summary).collect()
    }

    pub fn find(&self, id: &str) -> Result<Summary> {
        self.list().into_iter().find(|summary| summary.id == id).ok_or(AppError::new("no_backup", ""))
    }

    pub fn load(&self, summary: &Summary) -> Result<State> {
        let archive = read(&summary.path)?;
        Ok(State::new(archive.items, archive.pinboards, &archive.hidden.into_iter().map(|id| id.to_uppercase()).collect()))
    }

    #[cfg(test)]
    pub fn has_valid_hash(&self, summary: &Summary) -> bool {
        read(&summary.path).is_ok_and(|file| self.load(summary).is_ok_and(|state| state.hash() == file.state_hash))
    }

    /// Writes a backup. Unless `always`, it is skipped when nothing changed since the last one.
    pub fn write(&self, mut state: State, reason: Reason, always: bool) -> Result<bool> {
        let hash = state.hash();
        if !always && self.list().first().is_some_and(|last| read(&last.path).is_ok_and(|last| last.state_hash == hash)) {
            return Ok(false);
        }
        for item in &mut state.items {
            item.attachment_key = self.store_blob(item);
        }
        let archive = Archive {
            version: VERSION,
            id: new_id(),
            created_at: now(),
            reason,
            state_hash: hash,
            hidden: state.items.iter().filter(|item| item.hidden).map(|item| item.id.clone()).collect(),
            pinboards: state.pinboards,
            items: state.items,
        };
        let name = format!("{}-{}-{}.json", archive.created_at as i64, reason.name(), archive.id);
        let json = serde_json::to_vec(&archive).map_err(|e| AppError::new("io", e.to_string()))?;
        write_atomic(&self.snapshots.join(name), &json)?;
        Ok(true)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        std::fs::remove_file(self.find(id)?.path)?;
        self.remove_unused_blobs();
        Ok(())
    }

    pub fn delete_all(&self) -> Result<()> {
        for summary in self.list() {
            std::fs::remove_file(&summary.path)?;
        }
        self.remove_unused_blobs();
        Ok(())
    }

    pub fn prune(&self, older_than: Time) {
        let old: Vec<_> = self.list().into_iter().filter(|summary| summary.created_at < older_than).collect();
        for summary in &old {
            let _ = std::fs::remove_file(&summary.path);
        }
        if !old.is_empty() {
            self.remove_unused_blobs();
        }
    }

    // Images

    /// Keys come from the interface too, so one that could leave the folder is refused.
    pub fn blob(&self, key: &str) -> Option<PathBuf> {
        if !key.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
        let tiff = self.blobs.join(format!("{key}.tiff"));
        if tiff.exists() {
            return Some(tiff);
        }
        files(&self.blobs).into_iter().find(|path| path.file_stem().is_some_and(|stem| stem == key))
    }

    /// Makes sure the image of a restored item exists, copying it back if it is gone.
    pub fn restore_attachment(&self, item: &mut Item) {
        let key = item.attachment_key.take();
        let Some(path) = &item.attachment_path else { return };
        if Path::new(path).exists() {
            return;
        }
        let Some(blob) = key.and_then(|key| self.blob(&key)) else { return };
        let target = self.attachments.join(format!("{}.tiff", new_id()));
        // As in `store_blob`, a link takes no extra space.
        if std::fs::hard_link(&blob, &target).is_ok() || std::fs::copy(&blob, &target).is_ok() {
            item.attachment_path = Some(target.to_string_lossy().into_owned());
        }
    }

    pub(super) fn store_blob(&self, item: &Item) -> Option<String> {
        let source = Path::new(item.attachment_path.as_deref().filter(|_| item.kind == Kind::Image)?);
        let key = &item.content_hash;
        if self.blob(key).is_none() {
            let ext = source.extension().map_or("tiff".into(), |ext| ext.to_string_lossy());
            let target = self.blobs.join(format!("{key}.{ext}"));
            // A hard link takes no extra space.
            std::fs::hard_link(source, &target).or_else(|_| std::fs::copy(source, &target).map(drop)).ok()?;
        }
        Some(key.clone())
    }

    fn remove_unused_blobs(&self) {
        let mut used = HashSet::new();
        for summary in self.list() {
            // Without knowing what a backup needs, nothing can be removed.
            let Ok(archive) = read(&summary.path) else { return };
            used.extend(archive.items.into_iter().filter_map(|item| item.attachment_key));
        }
        for path in files(&self.blobs) {
            if path.file_stem().is_some_and(|stem| !used.contains(&*stem.to_string_lossy())) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

pub(super) fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        .filter(|path| !path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
        .collect()
}

/// Whether the file can be read as a backup.
pub(super) fn check(path: &Path) -> Result<()> {
    read(path).map(drop)
}

fn read(path: &Path) -> Result<Archive> {
    serde_json::from_slice(&std::fs::read(path)?).map_err(|e| AppError::new("bad_backup", e.to_string()))
}

pub(super) fn is_backup(name: &str) -> bool {
    !name.contains('/') && summary(name.into()).is_some()
}

fn summary(path: PathBuf) -> Option<Summary> {
    let name = path.file_name()?.to_str()?.strip_suffix(".json")?.to_string();
    let mut parts = name.splitn(3, '-');
    let created_at = parts.next()?.parse::<i64>().ok()? as Time;
    let reason = match parts.next()? {
        "automatic" => Reason::Automatic,
        "manual" => Reason::Manual,
        "preRevert" => Reason::PreRevert,
        _ => return None,
    };
    let id = uuid::Uuid::parse_str(parts.next()?).ok()?.to_string().to_uppercase();
    Some(Summary { id, created_at, reason, path })
}
