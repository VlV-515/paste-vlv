use super::archive::{Archives, Reason};
use super::compare::{Mode, apply, counts, current, revert, view};
use super::diff::Field;
use crate::models::{Content, SourceApp, now};
use crate::store::Store;
use crate::transfer;

struct Setup {
    _dir: tempfile::TempDir,
    store: Store,
    archives: Archives,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path(), |_| Ok(())).unwrap();
        Self { archives: Archives::new(dir.path()).unwrap(), store, _dir: dir }
    }
    fn copy(&mut self, text: &str) -> String {
        self.store.capture(&Content::from_text(text).unwrap(), SourceApp::default()).unwrap()
    }
    fn back_up(&self) -> bool {
        self.archives.write(current(&self.store).unwrap(), Reason::Automatic, false).unwrap()
    }
    fn latest(&self) -> String {
        self.archives.list()[0].id.clone()
    }
}

#[test]
fn unchanged_state_is_not_saved_again() {
    let mut s = Setup::new();
    let id = s.copy("one");
    assert!(s.back_up());
    s.store.record_use(&id).unwrap();
    assert!(!s.back_up(), "using an item is not a change");
    s.store.toggle_favorite(&id).unwrap();
    assert!(s.back_up());
}

#[test]
fn compares_and_restores_selected_rows() {
    let mut s = Setup::new();
    let work = s.store.create_pinboard("Work", "#63D957").unwrap().unwrap();
    let kept = s.copy("kept");
    let lost = s.copy("lost");
    s.store.assign(std::slice::from_ref(&lost), Some(&work)).unwrap();
    s.back_up();
    let first = s.latest();
    let all = view(&s.archives, current(&s.store).unwrap(), &first, Mode::Previous, "").unwrap();
    assert!(all.first && all.added.len() == 2 && all.pinboards.len() == 1);

    s.store.rename(&kept, "New title").unwrap();
    s.store.delete(std::slice::from_ref(&lost), Some(&work)).unwrap();
    s.store.delete_pinboard(&work).unwrap();
    let newer = s.copy("newer");
    let now = || current(&s.store).unwrap();
    let diff = view(&s.archives, now(), &first, Mode::Current, "").unwrap();
    assert_eq!(diff.added[0].card.id, lost);
    assert_eq!(diff.removed[0].card.id, newer);
    assert_eq!(diff.modified[0].changes[0].field, Field::Title);
    assert_eq!(diff.modified[0].changes[0].from.as_deref(), Some("New title"));
    let found = view(&s.archives, now(), &first, Mode::Current, "LOST").unwrap();
    assert_eq!((found.added.len(), found.removed.len(), found.empty), (1, 0, false));

    let rows = [format!("added-{lost}"), format!("removed-{newer}")];
    apply(&s.archives, &mut s.store, &first, Mode::Current, &rows).unwrap();
    assert!(s.store.item(&newer).unwrap().is_none());
    assert_eq!(s.store.item(&lost).unwrap().unwrap().pinboard_id, Some(work.clone()));
    assert_eq!(s.store.pinboards().unwrap()[0].id, work, "the group it needs comes back too");
    assert_eq!(s.store.item(&kept).unwrap().unwrap().custom_title.as_deref(), Some("New title"));
}

#[test]
fn reverting_can_be_reverted() {
    let mut s = Setup::new();
    let image = s.store.capture(&Content::Image(vec![7; 9]), SourceApp::default()).unwrap();
    s.back_up();
    let good = s.latest();
    s.store.delete(std::slice::from_ref(&image), None).unwrap();
    s.store.forget_undo().unwrap();
    let after = s.copy("after");

    revert(&s.archives, &mut s.store, &good).unwrap();
    let path = s.store.item(&image).unwrap().unwrap().attachment_path.unwrap();
    assert_eq!(std::fs::read(path).unwrap(), [7; 9], "the image comes back from the backup");
    assert!(s.store.item(&after).unwrap().is_none());

    let safety = s.archives.list().into_iter().find(|b| b.reason == Reason::PreRevert).unwrap();
    revert(&s.archives, &mut s.store, &safety.id).unwrap();
    assert!(s.store.item(&after).unwrap().is_some());
}

#[test]
fn deleting_backups_removes_their_images() {
    let mut s = Setup::new();
    let image = s.store.capture(&Content::Image(vec![7; 9]), SourceApp::default()).unwrap();
    let key = s.store.item(&image).unwrap().unwrap().content_hash;
    s.back_up();
    assert_eq!(counts(&s.archives)[&s.latest()].added, 1);
    assert!(s.archives.blob(&key).is_some());
    s.archives.prune(now() - 60.0);
    assert_eq!(s.archives.list().len(), 1);
    s.archives.prune(now() + 60.0);
    assert!(s.archives.list().is_empty() && s.archives.blob(&key).is_none());
}

#[test]
fn all_backups_can_be_deleted_without_touching_the_items() {
    let mut s = Setup::new();
    let image = s.store.capture(&Content::Image(vec![7; 9]), SourceApp::default()).unwrap();
    let key = s.store.item(&image).unwrap().unwrap().content_hash;
    s.back_up();
    s.copy("one");
    s.back_up();
    assert_eq!(s.archives.list().len(), 2);
    s.archives.delete_all().unwrap();
    assert!(s.archives.list().is_empty() && s.archives.blob(&key).is_none());
    let path = s.store.item(&image).unwrap().unwrap().attachment_path.unwrap();
    assert_eq!(std::fs::read(path).unwrap(), [7; 9]);
    assert!(s.back_up(), "the next backup starts over");
}

#[test]
fn groups_travel_as_json() {
    let mut from = Setup::new();
    let work = from.store.create_pinboard("Work", "#63D957").unwrap().unwrap();
    let ids = [from.copy("one"), from.copy("https://a.mx"), from.copy("loose")];
    from.store.assign(&ids[..2], Some(&work)).unwrap();
    let (json, summary) = transfer::export(&from.store).unwrap();
    assert_eq!((summary.groups, summary.items, summary.ungrouped_left_out, summary.not_text_left_out), (1, 1, 1, 1));

    let mut to = Setup::new();
    let result = transfer::import(&mut to.store, &json).unwrap();
    assert_eq!((result.new_groups, result.new_items), (1, 1));
    assert_eq!(to.store.items("", Some(&work)).unwrap()[0].text.as_deref(), Some("one"));
    let again = transfer::import(&mut to.store, &json).unwrap();
    assert_eq!((again.updated_groups, again.updated_items), (1, 1));

    let text = String::from_utf8(json).unwrap();
    let import = |json: String, store: &mut Store| transfer::import(store, json.as_bytes()).unwrap_err().code;
    assert_eq!(import(text.replace("\"schemaVersion\": 4", "\"schemaVersion\": 9"), &mut to.store), "import_version");
    assert_eq!(import(text.replace("\"kind\": \"text\"", "\"kind\": \"link\""), &mut to.store), "import_kind");
    assert_eq!(import("{}".into(), &mut to.store), "import_format");
}
