//! First-document operations use the same ownership and copy rules as replacement.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{application::Session, persistence};
use support::{Scratch, seed};

#[test]
fn first_document_load_failure_releases_ownership_for_retry() {
    let dir = Scratch::new();
    let path = dir.file("invalid.json");
    std::fs::write(&path, "{}").unwrap();
    assert!(Session::open_owned(&path).is_err());
    seed(&path);
    let session = Session::open_owned(&path).unwrap();
    assert_eq!(
        session.project(),
        &persistence::load_project(&path).unwrap()
    );
    assert!(Session::open_owned(&path).is_err());
    drop(session);
    assert!(Session::open_owned(&path).is_ok());
}

#[test]
fn first_document_copy_preserves_source_and_checks_destination() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let existing = dir.file("existing.json");
    let destination = dir.file("copy.json");
    seed(&source);
    seed(&existing);
    let owner = Session::open_owned(&source).unwrap();
    let original = std::fs::read(&source).unwrap();
    let previous = std::fs::read(&existing).unwrap();
    assert!(Session::open_copy_owned(&source, &source, true).is_err());
    assert!(Session::open_copy_owned(&source, &existing, false).is_err());
    assert_eq!(std::fs::read(&existing).unwrap(), previous);
    let copy = Session::open_copy_owned(&source, &destination, false).unwrap();
    assert_eq!(copy.project(), owner.project());
    assert_eq!(
        persistence::load_project(&destination).unwrap(),
        *owner.project()
    );
    assert!(!copy.dirty);
    assert!(Session::open_owned(&destination).is_err());
    assert!(Session::open_owned(&source).is_err());
    assert_eq!(std::fs::read(&source).unwrap(), original);
    drop(copy);
    assert!(Session::open_owned(&destination).is_ok());
}
