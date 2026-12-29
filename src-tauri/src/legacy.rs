//! Brings the data of version 1, which used Core Data and `UserDefaults`.
//!
//! The old database is only read, through a copy, so version 1 can still open it.

use crate::error::{AppError, Result};
use crate::models::{Item, Kind, Pinboard, Time, new_id, now};
use crate::settings::{Language, Retention, Settings, Shortcut};
use crate::store::{save_settings, schema};
use plist::{Dictionary, Value};
use rusqlite::{Connection, Row};
use std::collections::HashSet;
use std::path::Path;

/// Core Data counts seconds from 2001.
const EPOCH_2001: f64 = 978_307_200.0;

/// Fills a new store with the data of version 1, or with the first groups.
pub fn fill(conn: &Connection, dir: &Path, defaults: &Dictionary) -> Result<()> {
    let (settings, hidden) = read_defaults(defaults);
    let database = dir.join("PasteVLv.sqlite");
    if database.exists() {
        import(conn, &database, &hidden)?;
    } else {
        first_groups(conn, settings.language)?;
    }
    save_settings(conn, &settings)
}

fn first_groups(conn: &Connection, language: Language) -> Result<()> {
    let names = match language {
        Language::English => ["General", "Links", "Images"],
        Language::Spanish => ["General", "Enlaces", "Imágenes"],
    };
    for (index, (name, color)) in names.iter().zip(["#38BDF8", "#63D957", "#F59E0B"]).enumerate() {
        let board = Pinboard {
            id: new_id(),
            name: name.to_string(),
            color_hex: color.into(),
            sort_order: index as i32,
            created_at: now(),
        };
        schema::put_pinboard(conn, &board)?;
    }
    Ok(())
}

fn import(conn: &Connection, database: &Path, hidden: &HashSet<String>) -> Result<()> {
    let copy = tempfile::tempdir()?;
    let target = copy.path().join("old.sqlite");
    std::fs::copy(database, &target)?;
    // Recent changes can still be in the write-ahead log.
    let log = database.with_extension("sqlite-wal");
    if log.exists() {
        std::fs::copy(log, copy.path().join("old.sqlite-wal"))?;
    }
    let old = Connection::open(&target)?;
    let health: String = old.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if health != "ok" {
        return Err(AppError::new("legacy", health));
    }

    let mut boards = 0;
    let mut query = old.prepare("SELECT * FROM ZPINBOARDENTITY")?;
    for board in query.query_map([], read_pinboard)? {
        schema::put_pinboard(conn, &board?)?;
        boards += 1;
    }
    let mut items = 0;
    let mut query = old.prepare("SELECT * FROM ZCLIPBOARDITEMENTITY")?;
    for item in query.query_map([], read_item)? {
        let mut item = item?;
        item.hidden = item.pinboard_id.is_some() && hidden.contains(&item.id);
        schema::put_item(conn, &item)?;
        items += 1;
    }

    let count = |table: &str| conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get::<_, i64>(0));
    if count("items")? != items || count("pinboards")? != boards {
        return Err(AppError::new("legacy", "some items share an id"));
    }
    // Groups from before items could be ordered: newest first.
    conn.execute_batch(
        "UPDATE items SET sort_order = place FROM (
             SELECT id AS moved, ROW_NUMBER() OVER (PARTITION BY pinboard_id ORDER BY created_at DESC) - 1 AS place
             FROM items WHERE pinboard_id IN
                 (SELECT pinboard_id FROM items WHERE pinboard_id IS NOT NULL GROUP BY pinboard_id HAVING MAX(sort_order) = 0 AND MIN(sort_order) = 0)
         ) WHERE id = moved",
    )?;
    Ok(())
}

fn date(row: &Row, column: &str) -> rusqlite::Result<Option<Time>> {
    Ok(row.get::<_, Option<f64>>(column)?.map(|time| time + EPOCH_2001))
}

fn id(row: &Row, column: &str) -> rusqlite::Result<Option<String>> {
    let bytes: Option<Vec<u8>> = row.get(column)?;
    Ok(bytes.and_then(|bytes| uuid::Uuid::from_slice(&bytes).ok()).map(|id| id.to_string().to_uppercase()))
}

fn read_pinboard(row: &Row) -> rusqlite::Result<Pinboard> {
    Ok(Pinboard {
        id: id(row, "ZID")?.unwrap_or_else(new_id),
        name: row.get("ZNAME")?,
        color_hex: row.get("ZCOLORHEX")?,
        sort_order: row.get("ZSORTORDER")?,
        created_at: date(row, "ZCREATEDAT")?.unwrap_or_default(),
    })
}

fn read_item(row: &Row) -> rusqlite::Result<Item> {
    let created_at = date(row, "ZCREATEDAT")?.unwrap_or_default();
    Ok(Item {
        id: id(row, "ZID")?.unwrap_or_else(new_id),
        kind: Kind::from_name(&row.get::<_, String>("ZKIND")?),
        custom_title: row.get("ZCUSTOMTITLE")?,
        preview: row.get("ZPREVIEW")?,
        searchable_text: row.get("ZSEARCHABLETEXT")?,
        text: row.get("ZTEXT")?,
        url_string: row.get("ZURLSTRING")?,
        file_path: row.get("ZFILEPATH")?,
        attachment_path: row.get("ZATTACHMENTPATH")?,
        attachment_key: None,
        source_app_name: row.get("ZSOURCEAPPNAME")?,
        source_app_bundle_id: row.get("ZSOURCEAPPBUNDLEID")?,
        created_at,
        last_used_at: date(row, "ZLASTUSEDAT")?.unwrap_or(created_at),
        content_hash: row.get("ZCONTENTHASH")?,
        is_favorite: row.get("ZISFAVORITE")?,
        is_pinned: row.get("ZISPINNED")?,
        pinboard_id: id(row, "ZPINBOARDID")?,
        sort_order: row.get("ZSORTORDER")?,
        hidden: false,
    })
}

/// Settings, and the grouped items that were removed from the history.
fn read_defaults(old: &Dictionary) -> (Settings, HashSet<String>) {
    let new = Settings::default();
    let flag = |key: &str, other: bool| old.get(key).and_then(Value::as_boolean).unwrap_or(other);
    let text = |key: &str| old.get(key).and_then(Value::as_string);
    let number = |key: &str, allowed: &[u32], other: u32| {
        let value = old.get(key).and_then(Value::as_unsigned_integer).map(|n| n as u32);
        value.filter(|n| allowed.contains(n)).unwrap_or(other)
    };
    let list = |key: &str| -> Vec<String> {
        let values = old.get(key).and_then(Value::as_array).into_iter().flatten();
        values.filter_map(Value::as_string).map(String::from).collect()
    };
    let settings = Settings {
        language: if text("appLanguage") == Some("spanish") { Language::Spanish } else { Language::English },
        theme: new.theme,
        shortcut: old.get("openShortcut").and_then(Value::as_data).and_then(read_shortcut).unwrap_or_default(),
        direct_paste: flag("directPasteEnabled", new.direct_paste),
        plain_text: flag("pastePlainTextByDefault", new.plain_text),
        sounds: flag("soundEffectsEnabled", new.sounds),
        menu_bar_icon: flag("showMenuBarIcon", new.menu_bar_icon),
        paused: flag("isCapturePaused", new.paused),
        retention: match text("retentionPolicy") {
            Some("oneDay") => Retention::OneDay,
            Some("oneWeek") => Retention::OneWeek,
            Some("oneYear") => Retention::OneYear,
            Some("forever") => Retention::Forever,
            _ => Retention::OneMonth,
        },
        excluded_apps: list("excludedBundleIDs"),
        backups: flag("backupsEnabled", new.backups),
        backup_hours: number("backupInterval", &[1, 3, 6, 12, 24], new.backup_hours),
        backup_days: number("backupRetention", &[7, 15, 30], new.backup_days),
        last_backup_check: None,
        auto_update: new.auto_update,
    };
    (settings, list("hiddenHistoryItemIDs").into_iter().map(|id| id.to_uppercase()).collect())
}

/// Version 1 saved the key codes of the Mac keyboard.
fn read_shortcut(data: &[u8]) -> Option<Shortcut> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Old {
        key_code: u32,
        modifiers: u32,
        display_name: String,
    }
    let old: Old = serde_json::from_slice(data).ok()?;
    let mut keys: Vec<&str> = [(0x1000, "control"), (0x0800, "alt"), (0x0200, "shift"), (0x0100, "super")]
        .into_iter()
        .filter_map(|(bit, name)| (old.modifiers & bit != 0).then_some(name))
        .collect();
    keys.push(key_name(old.key_code)?);
    Some(Shortcut { keys: keys.join("+"), label: old.display_name })
}

fn key_name(code: u32) -> Option<&'static str> {
    const NAMES: &[(u32, &str)] = &[
        (0, "KeyA"),
        (11, "KeyB"),
        (8, "KeyC"),
        (2, "KeyD"),
        (14, "KeyE"),
        (3, "KeyF"),
        (5, "KeyG"),
        (4, "KeyH"),
        (34, "KeyI"),
        (38, "KeyJ"),
        (40, "KeyK"),
        (37, "KeyL"),
        (46, "KeyM"),
        (45, "KeyN"),
        (31, "KeyO"),
        (35, "KeyP"),
        (12, "KeyQ"),
        (15, "KeyR"),
        (1, "KeyS"),
        (17, "KeyT"),
        (32, "KeyU"),
        (9, "KeyV"),
        (13, "KeyW"),
        (7, "KeyX"),
        (16, "KeyY"),
        (6, "KeyZ"),
        (29, "Digit0"),
        (18, "Digit1"),
        (19, "Digit2"),
        (20, "Digit3"),
        (21, "Digit4"),
        (23, "Digit5"),
        (22, "Digit6"),
        (26, "Digit7"),
        (28, "Digit8"),
        (25, "Digit9"),
        (41, "Semicolon"),
        (39, "Quote"),
        (43, "Comma"),
        (47, "Period"),
        (44, "Slash"),
        (42, "Backslash"),
        (33, "BracketLeft"),
        (30, "BracketRight"),
        (27, "Minus"),
        (24, "Equal"),
        (50, "Backquote"),
        (49, "Space"),
        (36, "Enter"),
        (48, "Tab"),
        (123, "ArrowLeft"),
        (124, "ArrowRight"),
        (125, "ArrowDown"),
        (126, "ArrowUp"),
        (122, "F1"),
        (120, "F2"),
        (99, "F3"),
        (118, "F4"),
        (96, "F5"),
        (97, "F6"),
        (98, "F7"),
        (100, "F8"),
        (101, "F9"),
        (109, "F10"),
        (103, "F11"),
        (111, "F12"),
    ];
    NAMES.iter().find(|(number, _)| *number == code).map(|(_, name)| *name)
}

/// Preferences of version 1, through the system so that recent changes are included.
pub fn defaults(domain: &str) -> Dictionary {
    let output = std::process::Command::new("/usr/bin/defaults").args(["export", domain, "-"]).output();
    output
        .ok()
        .and_then(|output| Value::from_reader_xml(output.stdout.as_slice()).ok())
        .and_then(Value::into_dictionary)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_old_settings() {
        let mut old = Dictionary::new();
        old.insert("appLanguage".into(), "spanish".into());
        old.insert("directPasteEnabled".into(), false.into());
        old.insert("backupInterval".into(), 6.into());
        old.insert("backupRetention".into(), 99.into());
        old.insert("retentionPolicy".into(), "oneYear".into());
        old.insert("hiddenHistoryItemIDs".into(), Value::Array(vec!["ab".into()]));
        let shortcut = br#"{"keyCode":9,"modifiers":4352,"displayName":"x"}"#;
        old.insert("openShortcut".into(), Value::Data(shortcut.to_vec()));
        let (settings, hidden) = read_defaults(&old);
        assert_eq!(settings.language, Language::Spanish);
        assert!(!settings.direct_paste);
        assert_eq!((settings.backup_hours, settings.backup_days), (6, 15));
        assert_eq!(settings.retention, Retention::OneYear);
        assert_eq!(settings.shortcut.keys, "control+super+KeyV");
        assert!(hidden.contains("AB"));
    }

    #[test]
    fn a_failed_import_leaves_no_store() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("PasteVLv.sqlite"), "not a database, but long enough to be read as one").unwrap();
        let open = || crate::store::Store::open(dir.path(), |conn| fill(conn, dir.path(), &Dictionary::new()));
        assert!(open().is_err());
        std::fs::remove_file(dir.path().join("PasteVLv.sqlite")).unwrap();
        assert_eq!(open().unwrap().pinboards().unwrap().len(), 3);
    }
}
