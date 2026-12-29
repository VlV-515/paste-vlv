use super::*;
use crate::models::Pinboard;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path(), |_| Ok(())).unwrap();
    (dir, store)
}

fn copy(store: &mut Store, text: &str) -> String {
    store.capture(&Content::from_text(text).unwrap(), SourceApp::default()).unwrap()
}

fn group(store: &Store, name: &str) -> String {
    store.create_pinboard(name, "#63D957").unwrap().unwrap()
}

fn texts(store: &Store, place: Place) -> Vec<String> {
    store.items("", place).unwrap().into_iter().map(|item| item.preview).collect()
}

fn files(store: &Store) -> usize {
    std::fs::read_dir(&store.attachments).unwrap().count()
}

#[test]
fn copying_again_moves_to_the_front() {
    let (_dir, mut store) = store();
    let first = copy(&mut store, "one");
    copy(&mut store, "two");
    assert_eq!(copy(&mut store, " one \n"), first);
    assert_eq!(texts(&store, None), ["one", "two"]);
}

#[test]
fn search_ignores_case_and_accents() {
    let (_dir, mut store) = store();
    let id = copy(&mut store, "Canción del NIÑO");
    copy(&mut store, "100%_done");
    for (search, found) in [("cancion", 1), ("niño", 1), ("NINO", 1), ("%_", 1), ("_x", 0), ("'\"", 0), ("  ", 2)] {
        assert_eq!(store.items(search, None).unwrap().len(), found, "{search}");
    }
    store.rename(&id, "Título").unwrap();
    assert_eq!(store.items("titulo", None).unwrap().len(), 1);
}

#[test]
fn links_are_not_sentences() {
    assert!(matches!(Content::from_text(" https://a.mx/x "), Some(Content::Link(_))));
    assert!(matches!(Content::from_text("https://a.mx and more"), Some(Content::Text(_))));
    assert!(matches!(Content::from_text("note: hi"), Some(Content::Text(_))));
    assert_eq!(Content::from_text(" \n"), None);
}

/// Version 1 only looked at the 200 items on screen: it deleted grouped ones for good
/// and could not bring the rest back.
#[test]
fn deleting_everything_keeps_groups_and_can_be_undone() {
    let (_dir, mut store) = store();
    let work = group(&store, "Work");
    let ids: Vec<String> = (0..350).map(|n| copy(&mut store, &format!("item {n}"))).collect();
    store.assign(&ids[..9], Some(&work)).unwrap();
    let before = store.items("", None).unwrap();

    store.delete(&ids, None).unwrap();
    assert_eq!(texts(&store, None).len(), 0);
    assert_eq!(texts(&store, Some(&work)).len(), 9);

    assert_eq!(store.undo_delete().unwrap().len(), 350);
    assert_eq!(store.items("", None).unwrap(), before);
    assert!(store.undo_delete().unwrap().is_empty());
}

#[test]
fn deleting_in_a_group_is_for_good_and_can_be_undone() {
    let (_dir, mut store) = store();
    let work = group(&store, "Work");
    let id = copy(&mut store, "one");
    store.assign(std::slice::from_ref(&id), Some(&work)).unwrap();
    store.delete(std::slice::from_ref(&id), Some(&work)).unwrap();
    assert!(store.item(&id).unwrap().is_none());
    store.undo_delete().unwrap();
    assert_eq!(texts(&store, Some(&work)), ["one"]);
}

#[test]
fn using_a_hidden_item_shows_it_again() {
    let (_dir, mut store) = store();
    let work = group(&store, "Work");
    let id = copy(&mut store, "one");
    store.assign(std::slice::from_ref(&id), Some(&work)).unwrap();
    store.clear_history().unwrap();
    assert!(texts(&store, None).is_empty());
    store.record_use(&id).unwrap();
    assert_eq!(texts(&store, None), ["one"]);
}

#[test]
fn images_do_not_leave_files_behind() {
    let (dir, mut store) = store();
    let image = Content::Image(vec![1, 2, 3]);
    let id = store.capture(&image, SourceApp::default()).unwrap();
    store.capture(&image, SourceApp::default()).unwrap();
    assert_eq!(files(&store), 1);

    store.delete(std::slice::from_ref(&id), None).unwrap();
    assert_eq!(files(&store), 1, "still can be undone");
    store.undo_delete().unwrap();
    store.forget_undo().unwrap();
    assert_eq!(files(&store), 1, "it was brought back");

    store.delete(&[id], None).unwrap();
    drop(store);
    let store = Store::open(dir.path(), |_| Ok(())).unwrap();
    assert_eq!(files(&store), 0, "the next start cleans up");
}

#[test]
fn old_unused_images_wait_for_the_user() {
    let (_dir, mut store) = store();
    std::fs::write(store.attachments.join("OLD.tiff"), [0; 10]).unwrap();
    store.capture(&Content::Image(vec![1]), SourceApp::default()).unwrap();
    store.forget_undo().unwrap();
    assert_eq!(store.unused_files().unwrap(), Unused { count: 1, bytes: 10 });
    store.delete_unused_files().unwrap();
    assert_eq!(files(&store), 1);
}

#[test]
fn old_items_expire_unless_kept() {
    let (_dir, mut store) = store();
    let work = group(&store, "Work");
    let [_, grouped, pinned, favorite] = ["old", "grouped", "pinned", "favorite"].map(|text| copy(&mut store, text));
    store.assign(&[grouped], Some(&work)).unwrap();
    store.toggle_pinned(&pinned).unwrap();
    store.toggle_favorite(&favorite).unwrap();
    assert_eq!(store.remove_older_than(now() - 60.0).unwrap(), 0);
    assert_eq!(store.remove_older_than(now() + 60.0).unwrap(), 1);
    assert_eq!(texts(&store, None).len(), 3);
}

#[test]
fn items_and_groups_can_be_ordered() {
    let (_dir, mut store) = store();
    let boards: Vec<String> = ["a", "b", "c"].iter().map(|name| group(&store, name)).collect();
    let ids: Vec<String> = ["1", "2", "3"].iter().map(|text| copy(&mut store, text)).collect();
    store.assign(&ids, Some(&boards[0])).unwrap();
    store.move_item(&ids[0], &boards[0], 3).unwrap();
    assert_eq!(texts(&store, Some(&boards[0])), ["2", "3", "1"]);
    store.move_item(&ids[0], &boards[0], 1).unwrap();
    assert_eq!(texts(&store, Some(&boards[0])), ["2", "1", "3"]);
    store.move_pinboard(&boards[2], 0).unwrap();
    let names: Vec<String> = store.pinboards().unwrap().into_iter().map(|board: Pinboard| board.name).collect();
    assert_eq!(names, ["c", "a", "b"]);
}

#[test]
fn deleting_a_group_returns_its_items() {
    let (_dir, mut store) = store();
    let work = group(&store, "Work");
    let id = copy(&mut store, "one");
    store.assign(std::slice::from_ref(&id), Some(&work)).unwrap();
    store.clear_history().unwrap();
    store.delete_pinboard(&work).unwrap();
    assert_eq!(texts(&store, None), ["one"]);
    store.update_pinboard(&work, " ", "#000000").unwrap();
    assert_eq!(store.create_pinboard("  ", "#000000").unwrap(), None);
}

#[test]
fn erasing_leaves_only_the_settings() {
    let (_dir, mut store) = store();
    let settings = Settings { paused: true, ..Settings::default() };
    store.save_settings(&settings).unwrap();
    let work = group(&store, "Work");
    let grouped = copy(&mut store, "grouped");
    store.assign(&[grouped], Some(&work)).unwrap();
    store.capture(&Content::Image(vec![1]), SourceApp::default()).unwrap();
    std::fs::write(store.attachments.join("OLD.tiff"), [0; 10]).unwrap();
    let deleted = copy(&mut store, "deleted");
    store.delete(&[deleted], None).unwrap();

    store.erase().unwrap();
    assert!(store.all_items().unwrap().is_empty() && store.pinboards().unwrap().is_empty());
    assert!(store.undo_delete().unwrap().is_empty(), "nothing can come back");
    assert_eq!(files(&store), 0);
    assert_eq!(store.settings().unwrap(), settings);
}

#[test]
fn settings_survive_a_restart() {
    let (dir, store) = store();
    let settings = Settings { paused: true, excluded_apps: vec!["com.example.vault".into()], ..Settings::default() };
    store.save_settings(&settings).unwrap();
    drop(store);
    assert_eq!(Store::open(dir.path(), |_| Ok(())).unwrap().settings().unwrap(), settings);
}

#[test]
fn settings_of_earlier_versions_look_for_updates() {
    let old: Settings = serde_json::from_str(r#"{"paused":true}"#).unwrap();
    assert!(old.paused && old.auto_update);
}
