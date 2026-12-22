//! `fixtures/v1` was written by the Swift code of version 1.9.0, with made-up data.
//! These tests check that this version reads it and reaches the same results.

use crate::legacy;
use crate::models::now;
use crate::snapshots::{archive::Archives, archive::Reason, compare, diff::diff};
use crate::store::Store;
use crate::transfer;
use plist::{Dictionary, Value};
use serde_json::Value as Json;
use std::path::Path;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn list(value: &Json) -> Vec<String> {
    value.as_array().unwrap().iter().map(|text| text.as_str().unwrap().to_string()).collect()
}

fn open() -> (tempfile::TempDir, Store, Json) {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/v1"), dir.path());
    let expected: Json = serde_json::from_slice(&std::fs::read(dir.path().join("expected.json")).unwrap()).unwrap();
    let mut defaults = Dictionary::new();
    let hidden = list(&expected["hidden"]).into_iter().map(Value::String).collect();
    defaults.insert("hiddenHistoryItemIDs".into(), Value::Array(hidden));
    let store = Store::open(dir.path(), |conn| legacy::fill(conn, dir.path(), &defaults)).unwrap();
    (dir, store, expected)
}

fn ids(items: &[crate::models::Item]) -> Vec<String> {
    items.iter().map(|item| item.id.clone()).collect()
}

#[test]
fn imports_the_same_history_and_groups() {
    let (dir, store, expected) = open();
    let before = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/v1/PasteVLv.sqlite")).unwrap();
    assert_eq!(std::fs::read(dir.path().join("PasteVLv.sqlite")).unwrap(), before, "the old database is not touched");

    assert_eq!(ids(&store.items("", None).unwrap()), list(&expected["history"]));
    let names: Vec<String> = store.pinboards().unwrap().into_iter().map(|board| board.name).collect();
    assert_eq!(names, list(&expected["pinboards"]));
    for (group, items) in expected["groups"].as_object().unwrap() {
        assert_eq!(ids(&store.items("", Some(group)).unwrap()), list(items));
    }
    for (search, items) in expected["search"].as_object().unwrap() {
        assert_eq!(ids(&store.items(search, None).unwrap()), list(items), "search {search}");
    }
}

#[test]
fn reads_backups_with_the_same_hash_and_changes() {
    let (dir, store, expected) = open();
    let archives = Archives::new(dir.path()).unwrap();
    let backups = archives.list();
    let [new, old] = [0, 1].map(|n| archives.load(&backups[n]).unwrap());
    assert_eq!(new.hash(), expected["stateHash"]);
    assert_eq!(old.hash(), expected["oldStateHash"]);

    let changes = diff(&old, &new);
    assert_eq!(ids(&changes.added), list(&expected["added"]));
    assert_eq!(ids(&changes.removed), list(&expected["removed"]));
    let mut modified: Vec<String> = changes
        .modified
        .iter()
        .map(|change| {
            let fields: Vec<String> = change.fields.iter().map(|field| format!("{field:?}").to_lowercase()).collect();
            format!("{}:{}", change.new.id, fields.join(","))
        })
        .collect();
    modified.sort();
    assert_eq!(modified, list(&expected["modified"]));
    let boards: Vec<String> = changes.pinboards.iter().map(|change| change.id().to_string()).collect();
    assert_eq!(boards, list(&expected["pinboardChanges"]));

    // The imported state is the one last backed up, so no new backup is needed.
    assert!(!archives.write(compare::current(&store).unwrap(), Reason::Automatic, false).unwrap());
}

#[test]
fn exports_the_same_groups() {
    let (dir, mut store, _) = open();
    let theirs: Json = serde_json::from_slice(&std::fs::read(dir.path().join("export.json")).unwrap()).unwrap();
    let (ours, _) = transfer::export(&store).unwrap();
    let ours: Json = serde_json::from_slice(&ours).unwrap();
    for part in ["schemaVersion", "exportedBy", "pinboards", "items"] {
        assert_eq!(ours[part], theirs[part], "{part}");
    }
    let bytes = serde_json::to_vec(&theirs).unwrap();
    assert_eq!(transfer::import(&mut store, &bytes).unwrap().new_items, 0);
}

/// Checks a copy of real data. Prints numbers only.
/// `PASTE_REAL_COPY=folder cargo test real_copy -- --ignored --nocapture`
#[test]
#[ignore = "needs a copy of real data"]
fn real_copy() {
    let dir = std::path::PathBuf::from(std::env::var("PASTE_REAL_COPY").unwrap());
    let start = now();
    let store = Store::open(&dir, |conn| legacy::fill(conn, &dir, &legacy::defaults("dev.vlv.pastevlv"))).unwrap();
    println!("import {:.0} ms", (now() - start) * 1000.0);
    let all = store.all_items().unwrap();
    let hidden = all.iter().filter(|item| item.hidden).count();
    println!("items {} hidden {hidden} groups {}", all.len(), store.pinboards().unwrap().len());
    let start = now();
    let found = store.items("a", None).unwrap().len();
    println!("search {:.1} ms, {found} found", (now() - start) * 1000.0);

    let archives = Archives::new(&dir).unwrap();
    let backups = archives.list();
    let same = backups.iter().filter(|b| archives.has_valid_hash(b)).count();
    println!("backups {} with the same hash {same}", backups.len());
    assert_eq!(same, backups.len());
    let settings = store.settings().unwrap();
    println!("shortcut {} language {:?} retention {:?}", settings.shortcut.keys, settings.language, settings.retention);
}
