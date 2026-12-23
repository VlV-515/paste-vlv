use super::archive::{Archives, Reason};
use super::bundle::{Bundle, Imported, Incoming};
use super::compare::{Mode, apply, counts, current, revert, view};
use super::diff::Field;
use crate::models::{Content, SourceApp, now};
use crate::settings::Settings;
use crate::store::Store;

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

fn export(s: &Setup, settings: &Settings) -> std::io::Cursor<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    Bundle::new(&s.archives, current(&s.store).unwrap(), settings.clone(), true).write(&s.archives, &mut out).unwrap();
    out
}

#[test]
fn everything_moves_to_another_mac() {
    let mut old = Setup::new();
    let work = old.store.create_pinboard("Work", "#63D957").unwrap().unwrap();
    let grouped = old.copy("grouped");
    old.store.assign(std::slice::from_ref(&grouped), Some(&work)).unwrap();
    old.store.delete(&[grouped], None).unwrap();
    old.store.capture(&Content::Image(vec![7; 5000]), SourceApp::default()).unwrap();
    old.back_up();
    let after_backup = old.store.capture(&Content::Image(vec![8; 5000]), SourceApp::default()).unwrap();
    let settings = Settings { paused: true, excluded_apps: vec!["com.example.vault".into()], ..Settings::default() };
    let zip = export(&old, &settings);
    let expected = current(&old.store).unwrap();
    let backup = old.latest();
    drop(old);

    let mut new = Setup::new();
    let incoming = Incoming::read(&new.archives, zip).unwrap();
    assert!(incoming.bundle.open_at_login);
    let settings_read = incoming.bundle.settings.clone();
    assert_eq!(settings_read, settings);
    let done = incoming.install(&new.archives, &mut new.store, &settings_read).unwrap();

    assert_eq!(done, Imported { items: 3, groups: 1 });
    assert_eq!(new.store.settings().unwrap(), settings);
    let state = current(&new.store).unwrap();
    assert_eq!(state.hash(), expected.hash());
    assert!(state.items.iter().any(|item| item.hidden));
    let image = new.store.item(&after_backup).unwrap().unwrap();
    assert_eq!(std::fs::read(image.attachment_path.unwrap()).unwrap(), vec![8; 5000]);
    assert_eq!(new.archives.list().len(), 1, "an empty app needs no backup of itself");
    assert_eq!(new.latest(), backup);
    assert_eq!(new.store.unused_files().unwrap().count, 0);
    // The backup that came along works too.
    revert(&new.archives, &mut new.store, &backup).unwrap();
    for item in new.store.all_items().unwrap() {
        assert!(item.attachment_path.is_none_or(|path| std::path::Path::new(&path).exists()));
    }
}

#[test]
fn importing_everything_can_be_reverted() {
    let mut old = Setup::new();
    old.copy("from the other Mac");
    let zip = export(&old, &Settings::default());

    let mut new = Setup::new();
    new.copy("already here");
    let incoming = Incoming::read(&new.archives, zip).unwrap();
    incoming.install(&new.archives, &mut new.store, &Settings::default()).unwrap();
    assert_eq!(new.store.all_items().unwrap()[0].preview, "from the other Mac");
    let before = new.latest();
    revert(&new.archives, &mut new.store, &before).unwrap();
    assert_eq!(new.store.all_items().unwrap()[0].preview, "already here");
}

#[test]
fn refuses_other_files_and_strange_names() {
    use std::io::{Cursor, Write};
    let s = Setup::new();
    let code = |input: Cursor<Vec<u8>>| Incoming::read(&s.archives, input).err().map(|e| e.code);
    let zip = |entries: &[(&str, &str)]| {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap()
    };
    assert_eq!(code(Cursor::new(b"not a zip".to_vec())), Some("import_format"));
    assert_eq!(code(zip(&[("notes.txt", "hi")])), Some("import_format"));
    assert_eq!(code(zip(&[("paste-vlv.json", r#"{"version":2}"#)])), Some("import_version"));

    let json = serde_json::to_string(&Bundle::new(&s.archives, current(&s.store).unwrap(), Settings::default(), false)).unwrap();
    let strange = zip(&[("paste-vlv.json", &json), ("blobs/../../out.tiff", "x"), ("../out.tiff", "x"), ("blobs/a/b.tiff", "x")]);
    assert_eq!(code(strange), None);
    assert!(!s._dir.path().join("out.tiff").exists() && !s._dir.path().join("Attachments/out.tiff").exists());
    let backup = format!("snapshots/1-manual-{}.json", crate::models::new_id());
    assert_eq!(code(zip(&[("paste-vlv.json", &json), (&backup, "{}")])), Some("import_format"));
}
