//! Image files. A file lives as long as its item, or its undo.

use super::Store;
use crate::error::Result;
use crate::models::new_id;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Images in the folder that no item uses. Version 1 left them behind.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Unused {
    pub count: usize,
    pub bytes: u64,
}

impl Store {
    pub fn attachments(&self) -> &Path {
        &self.attachments
    }

    pub(super) fn write_attachment(&self, data: &[u8]) -> Result<String> {
        let path = self.attachments.join(format!("{}.tiff", new_id()));
        write_atomic(&path, data)?;
        Ok(path.to_string_lossy().into_owned())
    }

    /// Deletes the images of items that are gone and cannot be undone.
    pub(super) fn purge_files(&self) -> Result<()> {
        let undoable: HashSet<&str> =
            self.undo.iter().flatten().filter_map(|item| item.attachment_path.as_deref()).collect();
        let used = self.used_files()?;
        let pending: Vec<String> = {
            let mut query = self.conn.prepare_cached("SELECT path FROM pending_files")?;
            query.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        for path in pending {
            if undoable.contains(path.as_str()) {
                continue;
            }
            // Never touch a file outside the folder, whatever the database says.
            if !used.contains(Path::new(&path)) && Path::new(&path).parent() == Some(&self.attachments) {
                let _ = std::fs::remove_file(&path);
            }
            self.conn.execute("DELETE FROM pending_files WHERE path = ?1", [&path])?;
        }
        Ok(())
    }

    fn used_files(&self) -> Result<HashSet<PathBuf>> {
        let mut query = self.conn.prepare_cached("SELECT attachment_path FROM items WHERE attachment_path IS NOT NULL")?;
        Ok(query
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|path| path.map(PathBuf::from))
            .collect::<rusqlite::Result<_>>()?)
    }

    fn unused_paths(&self) -> Result<Vec<(PathBuf, u64)>> {
        let mut keep = self.used_files()?;
        let mut query = self.conn.prepare_cached("SELECT path FROM pending_files")?;
        for path in query.query_map([], |row| row.get::<_, String>(0))? {
            keep.insert(PathBuf::from(path?));
        }
        let mut unused = Vec::new();
        for entry in std::fs::read_dir(&self.attachments)?.flatten() {
            let Ok(info) = entry.metadata() else { continue };
            let is_image = entry.path().extension().is_some_and(|ext| ext == "tiff");
            if info.is_file() && is_image && !keep.contains(&entry.path()) {
                unused.push((entry.path(), info.len()));
            }
        }
        Ok(unused)
    }

    pub fn unused_files(&self) -> Result<Unused> {
        let files = self.unused_paths()?;
        Ok(Unused { count: files.len(), bytes: files.iter().map(|(_, size)| size).sum() })
    }

    pub fn delete_unused_files(&self) -> Result<()> {
        for (path, _) in self.unused_paths()? {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}

/// Writes next to the target and renames, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    let file = tempfile::NamedTempFile::new_in(folder)?;
    std::fs::write(file.path(), data)?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}
