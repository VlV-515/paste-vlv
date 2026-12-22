//! Tables and how rows become items.

use crate::models::{Item, Kind, Pinboard};
use rusqlite::{Connection, Row, functions::FunctionFlags, params};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const TABLES: &str = "
CREATE TABLE items (
    id TEXT PRIMARY KEY, kind TEXT NOT NULL, custom_title TEXT, preview TEXT NOT NULL,
    searchable_text TEXT NOT NULL, text TEXT, url_string TEXT, file_path TEXT, attachment_path TEXT,
    source_app_name TEXT, source_app_bundle_id TEXT, created_at REAL NOT NULL, last_used_at REAL NOT NULL,
    content_hash TEXT NOT NULL, is_favorite INTEGER NOT NULL, is_pinned INTEGER NOT NULL,
    pinboard_id TEXT, sort_order INTEGER NOT NULL, hidden INTEGER NOT NULL
);
CREATE INDEX items_hash ON items (content_hash);
CREATE INDEX items_pinboard ON items (pinboard_id, sort_order);
CREATE INDEX items_used ON items (last_used_at);
CREATE TABLE pinboards (
    id TEXT PRIMARY KEY, name TEXT NOT NULL, color_hex TEXT NOT NULL,
    sort_order INTEGER NOT NULL, created_at REAL NOT NULL
);
-- Images of deleted items. They are removed once the deletion can no longer be undone.
CREATE TABLE pending_files (path TEXT PRIMARY KEY);
CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);
PRAGMA user_version = 1;
";

pub fn prepare(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.create_scalar_function(
        "has_text",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |args| {
            let needle = args.get::<String>(1)?;
            Ok(args.get::<Option<String>>(0)?.is_some_and(|text| fold(&text).contains(&needle)))
        },
    )
}

pub fn is_empty(conn: &Connection) -> rusqlite::Result<bool> {
    Ok(conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))? == 0)
}

pub fn create(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(TABLES)
}

/// Searches ignore case and accents.
pub fn fold(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).collect()
}

pub fn read_item(row: &Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: row.get("id")?,
        kind: Kind::from_name(&row.get::<_, String>("kind")?),
        custom_title: row.get("custom_title")?,
        preview: row.get("preview")?,
        searchable_text: row.get("searchable_text")?,
        text: row.get("text")?,
        url_string: row.get("url_string")?,
        file_path: row.get("file_path")?,
        attachment_path: row.get("attachment_path")?,
        attachment_key: None,
        source_app_name: row.get("source_app_name")?,
        source_app_bundle_id: row.get("source_app_bundle_id")?,
        created_at: row.get("created_at")?,
        last_used_at: row.get("last_used_at")?,
        content_hash: row.get("content_hash")?,
        is_favorite: row.get("is_favorite")?,
        is_pinned: row.get("is_pinned")?,
        pinboard_id: row.get("pinboard_id")?,
        sort_order: row.get("sort_order")?,
        hidden: row.get("hidden")?,
    })
}

pub fn read_pinboard(row: &Row) -> rusqlite::Result<Pinboard> {
    Ok(Pinboard {
        id: row.get("id")?,
        name: row.get("name")?,
        color_hex: row.get("color_hex")?,
        sort_order: row.get("sort_order")?,
        created_at: row.get("created_at")?,
    })
}

/// Inserts the item, or replaces the one with the same id.
pub fn put_item(conn: &Connection, item: &Item) -> rusqlite::Result<()> {
    conn.prepare_cached(
        "INSERT OR REPLACE INTO items (id, kind, custom_title, preview, searchable_text, text, url_string,
         file_path, attachment_path, source_app_name, source_app_bundle_id, created_at, last_used_at,
         content_hash, is_favorite, is_pinned, pinboard_id, sort_order, hidden)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
    )?
    .execute(params![
        item.id,
        item.kind.name(),
        item.custom_title,
        item.preview,
        item.searchable_text,
        item.text,
        item.url_string,
        item.file_path,
        item.attachment_path,
        item.source_app_name,
        item.source_app_bundle_id,
        item.created_at,
        item.last_used_at,
        item.content_hash,
        item.is_favorite,
        item.is_pinned,
        item.pinboard_id,
        item.sort_order,
        item.hidden,
    ])?;
    Ok(())
}

pub fn put_pinboard(conn: &Connection, board: &Pinboard) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO pinboards (id, name, color_hex, sort_order, created_at) VALUES (?1,?2,?3,?4,?5)",
        params![board.id, board.name, board.color_hex, board.sort_order, board.created_at],
    )?;
    Ok(())
}
