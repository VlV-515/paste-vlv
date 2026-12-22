//! The clipboard history: items, groups and their rules. Nothing here knows about
//! windows or the clipboard itself.

mod files;
pub use files::{Unused, write_atomic};
mod pinboards;
pub mod schema;
#[cfg(test)]
mod tests;

use crate::error::{AppError, Result};
use crate::models::{Content, Item, Kind, SourceApp, Time, new_id, now, one_line};
use crate::settings::Settings;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const UNDO_LIMIT: usize = 20;

pub struct Store {
    conn: Connection,
    attachments: PathBuf,
    /// Deletions that can still be undone, as the items were before.
    undo: Vec<Vec<Item>>,
}

/// Where the user is: the history, or one group.
pub type Place<'a> = Option<&'a str>;

impl Store {
    /// Opens the store of `dir`. `fill` runs once, inside the transaction that creates
    /// it, so a failed first start leaves nothing behind.
    pub fn open(dir: &Path, fill: impl FnOnce(&Connection) -> Result<()>) -> Result<Self> {
        let attachments = dir.join("Attachments");
        std::fs::create_dir_all(&attachments)?;
        let mut conn = Connection::open(dir.join("library.sqlite"))?;
        schema::prepare(&conn)?;
        if schema::is_empty(&conn)? {
            let tx = conn.transaction()?;
            schema::create(&tx)?;
            fill(&tx)?;
            tx.commit()?;
        }
        let store = Self { conn, attachments, undo: Vec::new() };
        // Deletions of the previous session can no longer be undone.
        store.purge_files()?;
        Ok(store)
    }

    // Settings

    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> =
            self.conn.query_row("SELECT json FROM settings", [], |row| row.get(0)).optional()?;
        Ok(json.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default())
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        save_settings(&self.conn, settings)
    }

    // Reading

    pub fn items(&self, search: &str, place: Place) -> Result<Vec<Item>> {
        let order = if place.is_some() { "sort_order, created_at DESC" } else { "last_used_at DESC, created_at DESC" };
        let sql = format!(
            "SELECT * FROM items WHERE (CASE WHEN ?1 IS NULL THEN hidden = 0 ELSE pinboard_id = ?1 END)
             AND (?2 = '' OR has_text(custom_title, ?2) OR has_text(searchable_text, ?2)
                  OR has_text(preview, ?2) OR has_text(source_app_name, ?2))
             ORDER BY {order}"
        );
        let search = schema::fold(search.trim());
        let mut query = self.conn.prepare_cached(&sql)?;
        Ok(query.query_map(params![place, search], schema::read_item)?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn item(&self, id: &str) -> Result<Option<Item>> {
        Ok(self.conn.query_row("SELECT * FROM items WHERE id = ?1", [id], schema::read_item).optional()?)
    }

    /// Every item, newest first, hidden ones too.
    pub fn all_items(&self) -> Result<Vec<Item>> {
        let mut query = self.conn.prepare_cached("SELECT * FROM items ORDER BY created_at DESC")?;
        Ok(query.query_map([], schema::read_item)?.collect::<rusqlite::Result<_>>()?)
    }

    // Capturing and using

    /// Saves what was copied. Copying the same again moves the item to the front.
    pub fn capture(&mut self, content: &Content, source: SourceApp) -> Result<String> {
        let hash = content.hash();
        let time = now();
        let existing: Option<String> = self
            .conn
            .query_row("SELECT id FROM items WHERE content_hash = ?1", [&hash], |row| row.get(0))
            .optional()?;
        if let Some(id) = existing {
            self.conn.execute(
                "UPDATE items SET created_at = ?2, last_used_at = ?2, source_app_name = ?3,
                 source_app_bundle_id = ?4, hidden = 0 WHERE id = ?1",
                params![id, time, source.name, source.bundle_id],
            )?;
            return Ok(id);
        }

        let mut item = Item {
            id: new_id(),
            kind: Kind::Text,
            custom_title: None,
            preview: String::new(),
            searchable_text: String::new(),
            text: None,
            url_string: None,
            file_path: None,
            attachment_path: None,
            attachment_key: None,
            source_app_name: source.name,
            source_app_bundle_id: source.bundle_id,
            created_at: time,
            last_used_at: time,
            content_hash: hash,
            is_favorite: false,
            is_pinned: false,
            pinboard_id: None,
            sort_order: 0,
            hidden: false,
        };
        match content {
            Content::Text(text) => {
                item.preview = one_line(text);
                item.searchable_text = text.clone();
                item.text = Some(text.clone());
            }
            Content::Link(url) => {
                item.kind = Kind::Link;
                item.preview = one_line(url);
                item.searchable_text = url.clone();
                item.text = Some(url.clone());
                item.url_string = Some(url.clone());
            }
            Content::Files(paths) => {
                let name = |path: &String| Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
                item.kind = Kind::File;
                item.preview = one_line(&paths.iter().map(name).collect::<Vec<_>>().join(", "));
                item.searchable_text = paths.join("\n");
                item.file_path = Some(paths.join("\n"));
            }
            Content::Image(data) => {
                item.kind = Kind::Image;
                item.preview = format!("Image copied at {}", chrono::Local::now().format("%H:%M"));
                item.searchable_text = format!("image {}", item.source_app_name.as_deref().unwrap_or_default());
                item.attachment_path = Some(self.write_attachment(data)?);
            }
        }
        schema::put_item(&self.conn, &item)?;
        Ok(item.id)
    }

    /// Pasting an item brings it to the front of the history.
    pub fn record_use(&self, id: &str) -> Result<()> {
        self.conn.execute("UPDATE items SET last_used_at = ?2, hidden = 0 WHERE id = ?1", params![id, now()])?;
        Ok(())
    }

    // Changing

    pub fn toggle_favorite(&self, id: &str) -> Result<()> {
        self.conn.execute("UPDATE items SET is_favorite = NOT is_favorite WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn toggle_pinned(&self, id: &str) -> Result<()> {
        self.conn.execute("UPDATE items SET is_pinned = NOT is_pinned WHERE id = ?1", [id])?;
        Ok(())
    }

    /// An empty title goes back to the default one.
    pub fn rename(&self, id: &str, title: &str) -> Result<()> {
        let title = Some(title.trim()).filter(|title| !title.is_empty());
        self.conn.execute("UPDATE items SET custom_title = ?2 WHERE id = ?1", params![id, title])?;
        Ok(())
    }

    // Deleting

    /// In the history, grouped items are only hidden; their group keeps them.
    /// In a group, items are deleted for good.
    pub fn delete(&mut self, ids: &[String], place: Place) -> Result<()> {
        let mut before = Vec::new();
        for id in ids {
            before.extend(self.item(id)?);
        }
        if before.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        for item in &before {
            if place.is_none() && item.pinboard_id.is_some() {
                tx.execute("UPDATE items SET hidden = 1 WHERE id = ?1", [&item.id])?;
            } else {
                remove_item(&tx, item)?;
            }
        }
        tx.commit()?;
        self.undo.push(before);
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
            self.purge_files()?;
        }
        Ok(())
    }

    /// Brings back the last deletion and returns its ids.
    pub fn undo_delete(&mut self) -> Result<Vec<String>> {
        let Some(items) = self.undo.pop() else { return Ok(Vec::new()) };
        self.restore_items(&items)?;
        Ok(items.into_iter().map(|item| item.id).collect())
    }

    /// Forgets the deletions that could be undone.
    pub fn forget_undo(&mut self) -> Result<()> {
        self.undo.clear();
        self.purge_files()
    }

    pub fn clear_history(&mut self) -> Result<()> {
        let ids: Vec<String> = self.items("", None)?.into_iter().map(|item| item.id).collect();
        self.delete(&ids, None)
    }

    /// Removes old items that are not grouped, pinned or favorite.
    pub fn remove_older_than(&mut self, limit: Time) -> Result<usize> {
        let old: Vec<Item> = {
            let mut query = self.conn.prepare_cached(
                "SELECT * FROM items WHERE created_at < ?1 AND pinboard_id IS NULL AND NOT is_pinned AND NOT is_favorite",
            )?;
            query.query_map([limit], schema::read_item)?.collect::<rusqlite::Result<_>>()?
        };
        if old.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction()?;
        for item in &old {
            remove_item(&tx, item)?;
        }
        tx.commit()?;
        self.purge_files()?;
        Ok(old.len())
    }

    // Backups

    /// Writes the items as given, replacing the ones with the same id. A group that no
    /// longer exists is dropped.
    pub fn restore_items(&mut self, items: &[Item]) -> Result<()> {
        let boards: HashSet<String> = self.pinboards()?.into_iter().map(|board| board.id).collect();
        let tx = self.conn.transaction()?;
        for item in items {
            let mut item = item.clone();
            if item.pinboard_id.as_ref().is_some_and(|id| !boards.contains(id)) {
                item.pinboard_id = None;
                item.hidden = false;
            }
            schema::put_item(&tx, &item)?;
            if let Some(path) = &item.attachment_path {
                tx.execute("DELETE FROM pending_files WHERE path = ?1", [path])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Deletes without undo, for restoring a backup.
    pub fn remove_items(&mut self, ids: &[String]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for id in ids {
            let item = tx.query_row("SELECT * FROM items WHERE id = ?1", [id], schema::read_item).optional()?;
            if let Some(item) = item {
                remove_item(&tx, &item)?;
            }
        }
        tx.commit()?;
        self.purge_files()
    }
}

fn remove_item(conn: &Connection, item: &Item) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM items WHERE id = ?1", [&item.id])?;
    if let Some(path) = &item.attachment_path {
        conn.execute("INSERT OR IGNORE INTO pending_files (path) VALUES (?1)", [path])?;
    }
    Ok(())
}

pub fn save_settings(conn: &Connection, settings: &Settings) -> Result<()> {
    let json = serde_json::to_string(settings).map_err(|e| AppError::new("io", e.to_string()))?;
    conn.execute("INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)", [json])?;
    Ok(())
}
