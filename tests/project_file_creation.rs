//! GUI-consumable first-document creation contract (no outgoing Session argument):
//! Session::create_owned(name: &str, destination: &Path) -> Result<Session, String>.
//! Existing files are rejected; explicit overwrite support is optional and is not
//! required by these tests. Save As retains its existing overwrite semantics.
//!
//! Controllable storage seam, sharing the SAME preparation/ownership/publication
//! path as create_owned (whose publisher is persistence::save_project):
//! Session::create_owned_with_publisher(name, destination, publisher)
//! where publisher: FnOnce(&Project, &Path) -> Result<(), String>.
//! Invoke the publisher only after validation/collision checks while holding the
//! destination ownership and write reservation. Propagate Err without activation.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{application::Session, measure::Length, model::Project, persistence};
use std::path::Path;
use support::*;

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}

fn rejected(result: Result<Session, String>) -> String {
    match result {
        Err(error) => {
            assert!(
                !error.trim().is_empty(),
                "creation failure must explain itself"
            );
            error
        }
        Ok(_) => panic!("creation unexpectedly activated a Session"),
    }
}

fn assert_kitchen(path: &Path) {
    // Independent portable-format and empty-design expectations, not a comparison
    // with defaults::empty_project() or merely with the returned Session.
    let bytes = std::fs::read(path).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["format"], "cabinet-designer");
    assert_eq!(json["format_version"], 19);
    assert_eq!(json["name"], "Kitchen");
    assert_eq!(json["currency"], "USD");
    assert_eq!(json["revision"], 1);
    assert!(json["id"].as_str().is_some_and(|id| !id.is_empty()));
    assert_eq!(json["rooms"].as_array().unwrap().len(), 1);
    assert_eq!(json["rooms"][0]["runs"], serde_json::json!([]));
    assert_eq!(json["progress"], serde_json::json!({}));
    assert_eq!(json["build_history"], serde_json::json!([]));
    for private in [
        "path",
        "ownership",
        "session",
        "preferences",
        "recent_projects",
    ] {
        assert!(
            json.get(private).is_none(),
            "app state leaked into project JSON"
        );
    }
    let project = persistence::load_project(path).unwrap();
    // 1/8 inch kerf and 23/32 inch case stock stay exact, as specified in
    // docs/FORMAT.md and docs/CONSTRUCTION.md; no rounded display values.
    assert_eq!(project.cutting.kerf, Length::inch(1, 8));
    assert_eq!(
        project.material("diy-ply34").unwrap().thickness,
        Length::inch(23, 32)
    );
    assert_eq!(project.rooms[0].ceiling, Length::whole(108));
    assert!(project.rooms[0].runs.is_empty());
    assert_eq!(project.profiles[0].revision, 3);
    assert_eq!(project.profiles[0].case_material, "diy-ply34");
    persistence::validate_references(&project).unwrap();
}

#[test]
fn creates_named_owned_file_without_replacing_existing_editor() {
    let dir = Scratch::new();
    let current_path = dir.file("Current.cabinet.json");
    seed(&current_path);
    let current_bytes = std::fs::read(&current_path).unwrap();
    let mut current = Session::open_owned(&current_path).unwrap();
    rename(&mut current, "Unpublished current work");
    let checkpoint = current.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    let before = current.project().clone();
    let identity = current.instance_id();
    let path = dir.file("Kitchen.cabinet.json");

    let mut created = Session::create_owned("Kitchen", &path).unwrap();
    assert_eq!(created.path.as_ref(), Some(&path));
    assert_eq!(created.project().name, "Kitchen");
    assert!(!created.dirty);
    assert!(!created.can_undo());
    assert_kitchen(&path);
    assert_eq!(
        persistence::load_project(&path).unwrap(),
        *created.project()
    );
    let mut peer = Peer::new(&dir.0);
    assert!(
        blocked(peer.open(&path), "created file must already be owned").contains("already open")
    );
    blocked(
        peer.open(&current_path),
        "creation must not release outgoing ownership",
    );
    assert_eq!(current.project(), &before);
    assert_eq!(current.instance_id(), identity);
    assert_eq!(current.path.as_ref(), Some(&current_path));
    assert!(current.dirty);
    assert_eq!(std::fs::read(&current_path).unwrap(), current_bytes);
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);

    // An ordinary Save must remain bound to the newly created file.
    rename(&mut created, "Kitchen revision");
    created.save().unwrap();
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Kitchen revision"
    );
    let saved = created.project().clone();
    drop(created); // never reopen while the successful constructor still owns it
    let reopened = Session::open_owned(&path).unwrap();
    assert_eq!(reopened.project(), &saved);
    assert_eq!(reopened.path.as_ref(), Some(&path));
    drop(reopened);
    ok(peer.open(&path));
    peer.quit();
}

#[test]
fn collisions_aliases_and_reserved_sidecars_preserve_bytes() {
    let dir = Scratch::new();
    let path = dir.file("Kitchen.cabinet.json");
    // Collision safety must not depend on successfully parsing the old bytes.
    let original = b"This is somebody else's file, not a SawDraft project.\n";
    std::fs::write(&path, original).unwrap();
    let mut collisions = vec![path.clone(), dir.file("./Kitchen.cabinet.json")];
    #[cfg(unix)]
    {
        let alias = dir.file("alias.cabinet.json");
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        collisions.push(alias);
        let folder_alias = dir.file("folder-alias");
        std::os::unix::fs::symlink(&dir.0, &folder_alias).unwrap();
        collisions.push(folder_alias.join("Kitchen.cabinet.json"));
    }
    for destination in &collisions {
        rejected(Session::create_owned("Kitchen", destination));
        rejected(Session::create_owned_with_publisher(
            "Kitchen",
            destination,
            |_, _| panic!("publisher must not run for an existing destination without consent"),
        ));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::read(destination).unwrap(), original);
    }
    #[cfg(unix)]
    assert!(
        std::fs::symlink_metadata(dir.file("alias.cabinet.json"))
            .unwrap()
            .file_type()
            .is_symlink()
    );

    // A rejected collision must not strand the tentative owner.
    std::fs::remove_file(&path).unwrap();
    let created = Session::create_owned("Kitchen", &path).unwrap();
    assert_kitchen(&path);
    let sidecar = dir.file("Kitchen.cabinet.json.sawdraft-lock");
    let lock_bytes = std::fs::read(&sidecar).unwrap();
    let project_bytes = std::fs::read(&path).unwrap();
    let mut reserved = vec![sidecar.clone(), dir.file("reserved.SAWDRAFT-LOCK")];
    #[cfg(unix)]
    {
        let alias = dir.file("innocent.cabinet.json");
        std::os::unix::fs::symlink(&sidecar, &alias).unwrap();
        reserved.push(alias);
        let dangling = dir.file("dangling.cabinet.json");
        std::os::unix::fs::symlink(dir.file("absent.cabinet.json"), &dangling).unwrap();
        rejected(Session::create_owned("Kitchen", &dangling));
        assert!(
            std::fs::symlink_metadata(&dangling)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!dir.file("absent.cabinet.json").exists());
    }
    for destination in reserved {
        assert!(rejected(Session::create_owned("Kitchen", &destination)).contains("reserved"));
        assert_eq!(std::fs::read(&sidecar).unwrap(), lock_bytes);
        assert_eq!(std::fs::read(&path).unwrap(), project_bytes);
    }
    assert!(!dir.file("reserved.SAWDRAFT-LOCK").exists());
    let mut peer = Peer::new(&dir.0);
    blocked(
        peer.open(&path),
        "sidecar rejection must retain live ownership",
    );
    drop(created);
    ok(peer.open(&path));
    peer.quit();
}

#[test]
fn live_owned_creation_target_is_rejected_before_publication() {
    let dir = Scratch::new();
    let path = dir.file("Kitchen.cabinet.json");
    seed(&path);
    let bytes = std::fs::read(&path).unwrap();
    // Check both same-process and independent-process owners. The storage seam
    // cannot act as implicit overwrite consent or bypass collision/lock checks.
    let owner = Session::open_owned(&path).unwrap();
    for _ in 0..2 {
        assert!(rejected(Session::create_owned("Kitchen", &path)).contains("already open"));
        rejected(Session::create_owned_with_publisher(
            "Kitchen",
            &path,
            |_, _| panic!("publisher must not run for a live-owned destination"),
        ));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    drop(owner);
    let mut peer = Peer::new(&dir.0);
    ok(peer.open(&path));
    assert!(rejected(Session::create_owned("Kitchen", &path)).contains("already open"));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    peer.quit();
    // Unowned is still a collision; this must not become Save As semantics.
    rejected(Session::create_owned("Kitchen", &path));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let mut ordinary = Session::open_owned(&path).unwrap();
    rename(&mut ordinary, "Deliberate Save As replacement");
    let destination = dir.file("existing.cabinet.json");
    seed(&destination);
    ordinary.save_as(&destination).unwrap();
    assert_eq!(
        persistence::load_project(&destination).unwrap().name,
        "Deliberate Save As replacement"
    );
}

#[test]
fn publication_failure_returns_no_session_preserves_bytes_and_allows_retry() {
    let dir = Scratch::new();
    let existing = dir.file("Existing.cabinet.json");
    seed(&existing);
    let existing_bytes = std::fs::read(&existing).unwrap();
    let mut current = Session::open_owned(&existing).unwrap();
    rename(&mut current, "Keep current draft");
    let before = current.project().clone();
    let identity = current.instance_id();
    let checkpoint = current.save_recovery().unwrap().unwrap();
    let checkpoint_bytes = std::fs::read(&checkpoint).unwrap();
    let target = dir.file("Kitchen.cabinet.json");
    let mut peer = Peer::new(&dir.0);
    let mut calls = 0;
    let result = Session::create_owned_with_publisher(
        "Kitchen",
        &target,
        |project: &Project, physical: &Path| {
            calls += 1;
            assert_eq!(physical, target);
            assert_eq!(project.name, "Kitchen");
            persistence::validate_references(project).unwrap();
            assert!(
                !target.exists(),
                "Session cannot activate/publish before storage succeeds"
            );
            blocked(
                peer.save_as(&target),
                "temporary owner must span publication",
            );
            Err("injected creation storage failure".to_owned())
        },
    );
    assert!(rejected(result).contains("injected creation storage failure"));
    assert_eq!(
        calls, 1,
        "failure must reach publication, not an earlier path error"
    );
    assert!(!target.exists(), "failed creation left a published project");
    assert_eq!(std::fs::read(&existing).unwrap(), existing_bytes);
    assert_eq!(std::fs::read(&checkpoint).unwrap(), checkpoint_bytes);
    assert_eq!(current.project(), &before);
    assert_eq!(current.instance_id(), identity);
    assert_eq!(current.path.as_ref(), Some(&existing));
    assert!(current.dirty);
    blocked(
        peer.open(&existing),
        "failed creation must retain current editor",
    );
    assert!(
        !std::fs::read_dir(&dir.0).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp"))
    );

    // Retrying the exact same destination proves temporary ownership was released.
    let retry = Session::create_owned("Kitchen", &target).unwrap();
    assert_kitchen(&target);
    assert_eq!(retry.path.as_ref(), Some(&target));
    blocked(peer.open(&target), "successful retry must own new file");
    drop(retry);
    let reopened = Session::open_owned(&target).unwrap();
    assert_eq!(reopened.project().name, "Kitchen");
    drop(reopened);
    peer.quit();
}
