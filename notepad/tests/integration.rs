use rnote::note::Note;
use rnote::store::NoteStore;

fn tmp_store() -> (tempfile::TempDir, NoteStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = NoteStore::open(dir.path()).unwrap();
    (dir, store)
}

#[test]
fn save_and_load_roundtrip() {
    let (_dir, store) = tmp_store();
    let mut note = Note::new("hello");
    note.body = "world".to_string();

    store.save(&note).unwrap();
    let loaded = store.load(&note.id).unwrap();

    assert_eq!(loaded.title, "hello");
    assert_eq!(loaded.body, "world");
}

#[test]
fn list_returns_all_notes() {
    let (_dir, store) = tmp_store();
    store.save(&Note::new("alpha")).unwrap();
    store.save(&Note::new("beta")).unwrap();
    store.save(&Note::new("gamma")).unwrap();

    let entries = store.list().unwrap();
    assert_eq!(entries.len(), 3);
}

#[test]
fn delete_removes_note_and_index_entry() {
    let (_dir, store) = tmp_store();
    let note = Note::new("to-delete");
    store.save(&note).unwrap();

    store.delete(&note.id).unwrap();

    assert!(store.load(&note.id).is_err());
    let entries = store.list().unwrap();
    assert!(entries.iter().all(|e| e.id != note.id));
}

#[test]
fn search_finds_title_match() {
    let (_dir, store) = tmp_store();
    let mut n = Note::new("Rust Notes");
    n.body = "nothing relevant".to_string();
    store.save(&n).unwrap();

    let results = store.search("rust").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Rust Notes");
}

#[test]
fn search_finds_body_match() {
    let (_dir, store) = tmp_store();
    let mut n = Note::new("Unrelated Title");
    n.body = "This body mentions ownership and borrowing.".to_string();
    store.save(&n).unwrap();

    let results = store.search("ownership").unwrap();
    assert_eq!(results.len(), 1);
}

#[test]
fn search_returns_empty_on_no_match() {
    let (_dir, store) = tmp_store();
    store.save(&Note::new("something")).unwrap();

    let results = store.search("zzznomatch").unwrap();
    assert!(results.is_empty());
}

#[test]
fn resolve_id_prefix() {
    let (_dir, store) = tmp_store();
    let note = Note::new("prefixed");
    store.save(&note).unwrap();

    let prefix = &note.id[..6];
    let resolved = store.resolve_id(prefix).unwrap();
    assert_eq!(resolved, note.id);
}

#[test]
fn add_tag_persists() {
    let (_dir, store) = tmp_store();
    let note = Note::new("tagged note");
    store.save(&note).unwrap();

    store.add_tag(&note.id, "rust").unwrap();

    let loaded = store.load(&note.id).unwrap();
    assert!(loaded.tags.contains(&"rust".to_string()));

    let index = store.list().unwrap();
    let entry = index.iter().find(|e| e.id == note.id).unwrap();
    assert!(entry.tags.contains(&"rust".to_string()));
}

#[test]
fn duplicate_tag_not_added_twice() {
    let (_dir, store) = tmp_store();
    let note = Note::new("dedup");
    store.save(&note).unwrap();

    store.add_tag(&note.id, "rust").unwrap();
    store.add_tag(&note.id, "rust").unwrap();

    let loaded = store.load(&note.id).unwrap();
    assert_eq!(loaded.tags.iter().filter(|t| t.as_str() == "rust").count(), 1);
}
