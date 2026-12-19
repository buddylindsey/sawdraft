//! Expected new GUI-used application operation:
//! Session::open_copy(source: &Path, destination: &Path, overwrite: bool)
//!     -> Result<(), String>.
//! `false` requires a new destination; `true` records explicit overwrite approval.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{application::Session, defaults, persistence};
use support::*;

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}

#[test]
fn locked_copy_uses_last_saved_snapshot_and_owns_only_new_destination() {
    let dir = Scratch::new();
    let original = dir.file("original.json");
    let current = dir.file("current.json");
    let destination = dir.file("experiment.json");
    seed(&original);
    seed(&current);
    let saved = persistence::load_project(&original).unwrap();
    let bytes = std::fs::read(&original).unwrap();
    let mut owner = Peer::new(&dir.0);
    ok(owner.open(&original));
    ok(owner.call(&["rename", "Other process unflushed changes"]));
    let mut session = Session::new(defaults::empty_project());
    session.open(&current).unwrap();
    session.open_copy(&original, &destination, false).unwrap();
    assert_eq!(
        session.project(),
        &saved,
        "copy must use the last completely saved snapshot"
    );
    assert_eq!(persistence::load_project(&destination).unwrap(), saved);
    assert_eq!(
        session.path.as_ref().unwrap().canonicalize().unwrap(),
        destination
    );
    assert!(!session.dirty);
    let mut probe = Peer::new(&dir.0);
    blocked(
        probe.open(&original),
        "copy must never take over original ownership",
    );
    blocked(
        probe.open(&destination),
        "separate copy must have independent ownership",
    );
    ok(probe.open(&current)); // replaced current document is released only on success
    rename(&mut session, "My independent experiment");
    session.save().unwrap();
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    ok(owner.call(&["save"]));
    assert_eq!(
        persistence::load_project(&original).unwrap().name,
        "Other process unflushed changes"
    );
    assert_eq!(
        persistence::load_project(&destination).unwrap().name,
        "My independent experiment"
    );
    drop(session);
    ok(probe.open(&destination));
    owner.quit();
    probe.quit();
}

#[test]
fn copy_failure_and_overwrite_safeguards_preserve_current_and_original() {
    let dir = Scratch::new();
    let original = dir.file("original.json");
    let current = dir.file("current.json");
    let occupied = dir.file("occupied.json");
    let existing = dir.file("existing.json");
    for path in [&original, &current, &occupied, &existing] {
        seed(path);
    }
    let original_bytes = std::fs::read(&original).unwrap();
    let existing_bytes = std::fs::read(&existing).unwrap();
    let occupied_bytes = std::fs::read(&occupied).unwrap();
    let mut owner = Peer::new(&dir.0);
    let mut target_owner = Peer::new(&dir.0);
    ok(owner.open(&original));
    ok(target_owner.open(&occupied));
    let mut session = Session::new(defaults::empty_project());
    session.open(&current).unwrap();
    rename(&mut session, "Keep current unsaved work");
    let before = session.project().clone();
    let identity = session.instance_id();
    let checkpoint = session.save_recovery().unwrap().unwrap();
    let recovery_bytes = std::fs::read(&checkpoint).unwrap();
    for (destination, overwrite) in [
        (original.clone(), true),
        (occupied.clone(), true),
        (existing.clone(), false),
        (dir.file("missing/new.json"), false),
    ] {
        assert!(
            session
                .open_copy(&original, &destination, overwrite)
                .is_err()
        );
        assert_eq!(session.project(), &before);
        assert_eq!(session.instance_id(), identity);
        assert!(session.dirty);
        assert_eq!(
            session.path.as_ref().unwrap().canonicalize().unwrap(),
            current
        );
        assert_eq!(std::fs::read(&original).unwrap(), original_bytes);
        assert_eq!(std::fs::read(&existing).unwrap(), existing_bytes);
        assert_eq!(std::fs::read(&occupied).unwrap(), occupied_bytes);
        assert_eq!(std::fs::read(&checkpoint).unwrap(), recovery_bytes);
        blocked(
            owner.open(&current),
            "failed copy must retain current ownership",
        );
    }
    // Explicit approval permits replacement of an unowned existing destination.
    session.open_copy(&original, &existing, true).unwrap();
    assert_eq!(
        persistence::load_project(&existing).unwrap(),
        persistence::load_project(&original).unwrap()
    );
    blocked(
        owner.open(&existing),
        "approved replacement must acquire destination ownership",
    );
    ok(owner.open(&current));
    target_owner.quit();
    owner.quit();
}
