#[path = "support/file_ownership.rs"]
mod support;
use sawdraft::{application::Session, defaults, persistence};
use support::*;

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}

#[test]
fn separate_processes_exclude_same_file_but_allow_copies_and_release_after_exit() {
    let dir = Scratch::new();
    let original = dir.file("original.json");
    let copied = dir.file("copied.json");
    seed(&original);
    std::fs::copy(&original, &copied).unwrap(); // deliberately identical portable ID
    let bytes = std::fs::read(&original).unwrap();
    let mut owner = Peer::new(&dir.0);
    let mut other = Peer::new(&dir.0);
    ok(owner.open(&original));
    ok(other.open(&copied));
    blocked(
        other.open(&original),
        "second process opened the active file",
    );
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    ok(other.call(&["rename", "Independent copy"]));
    ok(other.call(&["save"]));
    assert_eq!(
        persistence::load_project(&copied).unwrap().name,
        "Independent copy"
    );
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    owner.quit();
    ok(other.open(&original));
    let mut third = Peer::new(&dir.0);
    blocked(
        third.open(&original),
        "reopened file needs a new live owner",
    );
    other.kill(); // no destructor/cleanup runs
    ok(third.open(&original));
    ok(third.call(&["rename", "After crash"]));
    ok(third.call(&["save"]));
    third.quit();
    assert_eq!(
        persistence::load_project(&original).unwrap().name,
        "After crash"
    );
}

#[test]
fn equivalent_paths_and_atomic_replacements_keep_one_owner() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    seed(&path);
    let mut owner = Session::new(defaults::empty_project());
    owner.open(&path).unwrap();
    let mut challenger = Peer::new(&dir.0);
    for i in 0..6 {
        rename(&mut owner, &format!("Saved revision {i}"));
        owner.save().unwrap();
        let bytes = std::fs::read(&path).unwrap();
        blocked(
            challenger.open(std::path::Path::new("./project.json")),
            "relative alias after atomic replacement",
        );
        blocked(
            challenger.open(&path),
            "absolute path after atomic replacement",
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(persistence::load_project(&path).unwrap(), *owner.project());
    }
    // Reopening our own physical target must not self-conflict.
    owner.open(&dir.file("./project.json")).unwrap();
    blocked(challenger.open(&path), "self reopen retained protection");
    drop(owner);
    ok(challenger.open(&path));
    challenger.quit();
}

#[cfg(unix)]
#[test]
fn symlink_aliases_share_ownership_and_saving_preserves_the_link() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let alias = dir.file("alias.json");
    seed(&path);
    std::os::unix::fs::symlink(&path, &alias).unwrap();
    let mut owner = Session::new(defaults::empty_project());
    owner.open(&alias).unwrap();
    let mut challenger = Peer::new(&dir.0);
    blocked(
        challenger.open(&path),
        "symlink and target are the same physical document",
    );
    for i in 0..3 {
        rename(&mut owner, &format!("Alias revision {i}"));
        owner.save_as(&alias).unwrap();
        assert!(
            std::fs::symlink_metadata(&alias)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(persistence::load_project(&path).unwrap(), *owner.project());
        blocked(challenger.open(&alias), "alias after atomic save");
        blocked(challenger.open(&path), "target after atomic save");
    }
    drop(owner);
    ok(challenger.open(&path));
    blocked(
        support::result(Session::new(defaults::empty_project()).open(&alias)),
        "reverse alias contention",
    );
    challenger.quit();
}

#[test]
fn failed_open_preserves_active_work_checkpoint_and_ownership() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let target = dir.file("target.json");
    let broken = dir.file("broken.json");
    seed(&source);
    seed(&target);
    std::fs::write(&broken, b"{truncated").unwrap();
    let mut session = Session::new(defaults::empty_project());
    session.open(&source).unwrap();
    rename(&mut session, "Unsaved source work");
    let checkpoint = session.save_recovery().unwrap().unwrap();
    let recovery = std::fs::read(&checkpoint).unwrap();
    let original = std::fs::read(&source).unwrap();
    let before = session.project().clone();
    let identity = session.instance_id();
    let mut peer = Peer::new(&dir.0);
    ok(peer.open(&target));
    for rejected in [&broken, &dir.file("missing.json"), &target] {
        assert!(
            session.open(rejected).is_err(),
            "failed Open must reject unavailable target"
        );
        assert_eq!(session.project(), &before);
        assert_eq!(session.instance_id(), identity);
        assert_eq!(
            session.path.as_ref().unwrap().canonicalize().unwrap(),
            source
        );
        assert!(session.dirty);
        assert_eq!(std::fs::read(&source).unwrap(), original);
        assert_eq!(std::fs::read(&checkpoint).unwrap(), recovery);
        blocked(peer.open(&source), "failed Open released active document");
    }
    session.save().unwrap();
    assert_eq!(
        persistence::load_project(&source).unwrap().name,
        "Unsaved source work"
    );
    // A parse failure must release any tentative target ownership.
    std::fs::copy(&source, &broken).unwrap();
    ok(peer.open(&broken));
    drop(session);
    ok(peer.open(&source));
    peer.quit();
}

#[test]
fn save_as_is_transactional_for_contention_io_failure_and_success() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let target = dir.file("occupied.json");
    let next = dir.file("next.json");
    seed(&source);
    seed(&target);
    let mut session = Session::new(defaults::empty_project());
    session.open(&source).unwrap();
    rename(&mut session, "Source draft");
    let checkpoint = session.save_recovery().unwrap().unwrap();
    let recovery = std::fs::read(&checkpoint).unwrap();
    let source_bytes = std::fs::read(&source).unwrap();
    let target_bytes = std::fs::read(&target).unwrap();
    let mut peer = Peer::new(&dir.0);
    ok(peer.open(&target));
    assert!(
        session.save_as(&target).is_err(),
        "Save As must reject a destination owned by another process"
    );
    assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
    assert!(session.save_as(&dir.file("missing/failure.json")).is_err());
    // Force a failure after destination ownership could have been acquired.
    let failing = dir.file("backup-fails.json");
    seed(&failing);
    std::fs::create_dir(dir.file("backup-fails.json.bak1")).unwrap();
    let failed_bytes = std::fs::read(&failing).unwrap();
    assert!(session.save_as(&failing).is_err());
    assert_eq!(std::fs::read(&failing).unwrap(), failed_bytes);
    assert_eq!(
        session.path.as_ref().unwrap().canonicalize().unwrap(),
        source
    );
    assert_eq!(session.project().name, "Source draft");
    assert!(session.dirty);
    assert_eq!(std::fs::read(&checkpoint).unwrap(), recovery);
    blocked(peer.open(&source), "failed Save As released the source");
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    ok(peer.open(&failing)); // failed acquisition/write must not strand the destination
    session.save_as(&next).unwrap();
    assert!(!session.dirty);
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    assert_eq!(
        persistence::load_project(&next).unwrap(),
        *session.project()
    );
    ok(peer.open(&source));
    blocked(
        peer.open(&next),
        "successful Save As must protect its destination",
    );
    drop(session);
    ok(peer.open(&next));
    peer.quit();
}

#[test]
fn new_documents_must_acquire_destination_before_first_write() {
    let dir = Scratch::new();
    let path = dir.file("new.json");
    let mut owner = Session::new(defaults::empty_project());
    owner.save_as(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut peer = Peer::new(&dir.0);
    ok(peer.call(&["rename", "Would overwrite new file"]));
    blocked(
        peer.save_as(&path),
        "first Save As overwrote an active newly created document",
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // The rejected new document is still usable with another destination.
    let separate = dir.file("separate.json");
    ok(peer.save_as(&separate));
    assert_eq!(
        persistence::load_project(&separate).unwrap().name,
        "Would overwrite new file"
    );
    blocked(
        support::result(owner.open(&separate)),
        "new destination has independent ownership",
    );
    drop(owner);
    ok(peer.open(&path));
    peer.quit();
}

#[cfg(feature = "gui")]
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod ui_harness;

#[cfg(feature = "gui")]
#[test]
fn gui_open_conflict_explains_copy_snapshot_and_cancel_keeps_current_document() {
    use eframe::egui::{self, Vec2};
    use sawdraft::ui::DesignerApp;
    let dir = Scratch::new();
    let original = dir.file("original.json");
    let current = dir.file("current.json");
    seed(&original);
    seed(&current);
    let bytes = std::fs::read(&original).unwrap();
    let mut peer = Peer::new(&dir.0);
    ok(peer.open(&original));
    let mut app = DesignerApp::new(
        persistence::load_project(&current).unwrap(),
        Some(current.clone()),
    );
    let before = app.session.project().clone();
    let identity = app.session.instance_id();
    let ctx = egui::Context::default();
    app.queue_open_project(original.clone());
    let mut text = String::new();
    for _ in 0..3 {
        text = ui_harness::frame(&ctx, &mut app, vec![], Vec2::new(1600., 1000.));
    }
    assert_eq!(
        app.session.project(),
        &before,
        "GUI Open bypassed exclusive document ownership"
    );
    assert_eq!(app.session.instance_id(), identity);
    let lower = text.to_lowercase();
    assert!(
        lower.contains("already open"),
        "conflict must explain already open: {text}"
    );
    assert!(
        lower.contains("copy")
            && (lower.contains("last saved")
                || lower.contains("last completely saved")
                || lower.contains("most recently saved")),
        "copy must explain last saved snapshot: {text}"
    );
    assert!(
        lower.contains("cancel"),
        "conflict must offer Cancel: {text}"
    );
    // The conflict presents an actual clickable cancellation, not just a status string.
    let cancel = app
        .widget_rects
        .keys()
        .find(|key| key.contains("cancel"))
        .expect("conflict Cancel control")
        .clone();
    ui_harness::click(&ctx, &mut app, &cancel);
    assert_eq!(app.session.project(), &before);
    assert_eq!(
        app.session.path.as_ref().unwrap().canonicalize().unwrap(),
        current
    );
    blocked(
        peer.open(&current),
        "Cancel must keep current file protected",
    );
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    peer.quit();
}

#[cfg(feature = "gui")]
#[test]
fn direct_file_window_startup_acquires_ownership_before_editing_or_saving() {
    use sawdraft::ui::DesignerApp;
    let dir = Scratch::new();
    let path = dir.file("launched.json");
    seed(&path);
    let project = persistence::load_project(&path).unwrap();
    let mut first = DesignerApp::new(project.clone(), Some(path.clone()));
    let mut peer = Peer::new(&dir.0);
    blocked(
        peer.open(&path),
        "direct-file launch did not acquire ownership",
    );
    let bytes = std::fs::read(&path).unwrap();
    let mut second = DesignerApp::new(project, Some(path.clone()));
    rename(&mut second.session, "Must never overwrite original");
    assert!(
        second.session.save().is_err(),
        "conflicting startup cannot expose a writable original"
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    rename(&mut first.session, "Live first window");
    first.session.save().unwrap();
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Live first window"
    );
    // Portable JSON contains only the unchanged project schema, never lock/process fields.
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap(),
        serde_json::to_value(first.session.project()).unwrap()
    );
    drop(first);
    ok(peer.open(&path));
    peer.quit();
}

// Unix FIFO backpressure deliberately stalls an existing persistence operation,
// without exposing or assuming any particular locking primitive. Windows runs all
// process lifecycle tests above; this filesystem backpressure case is Unix-only.
#[cfg(unix)]
#[test]
fn close_waits_for_delayed_atomic_write_before_releasing_document() {
    use std::{
        ffi::CString,
        io::Read,
        time::{Duration, Instant},
    };
    unsafe extern "C" {
        fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> i32;
    }
    let dir = Scratch::new();
    let path = dir.file("delayed.json");
    seed(&path);
    let mut writer = Peer::new(&dir.0);
    let mut challenger = Peer::new(&dir.0);
    ok(writer.open(&path));
    blocked(
        challenger.open(&path),
        "writer must own document before delayed save",
    );
    ok(writer.call(&["rename", "Completed delayed save"]));
    std::fs::write(dir.file("delayed.json.bak4"), b"Older saved snapshot").unwrap();
    let fifo = dir.file("delayed.json.bak5");
    let c_path = CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: NUL-terminated live path and the POSIX mkfifo argument types.
    assert_eq!(unsafe { mkfifo(c_path.as_ptr(), 0o600) }, 0);
    writer.send(&["save"]);
    writer.send(&["quit"]); // close requested while the write is outstanding
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let writing = std::fs::read_dir(&dir.0).unwrap().any(|entry| {
            let entry = entry.unwrap();
            entry.file_name().to_string_lossy().ends_with(".tmp")
                && entry.metadata().unwrap().len() > 0
        });
        if writing {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "save must reach deliberately blocked atomic write"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    for _ in 0..3 {
        blocked(
            challenger.open(&path),
            "pending close released ownership before write completed",
        );
    }
    // Connecting the FIFO reader permits the backup/write/close sequence to finish.
    let drain = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        std::fs::File::open(fifo)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    });
    ok(writer.receive());
    ok(writer.receive());
    assert_eq!(drain.join().unwrap(), b"Older saved snapshot");
    ok(challenger.open(&path));
    challenger.quit();
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Completed delayed save"
    );
}

#[test]
fn simultaneous_first_saves_choose_exactly_one_writer() {
    let dir = Scratch::new();
    let path = dir.file("race.json");
    let mut first = Peer::new(&dir.0);
    let mut second = Peer::new(&dir.0);
    ok(first.call(&["rename", "First contender"]));
    ok(second.call(&["rename", "Second contender"]));
    first.send(&["save_as", path.to_str().unwrap()]);
    second.send(&["save_as", path.to_str().unwrap()]);
    let a = first.receive();
    let b = second.receive();
    assert_eq!(
        usize::from(a["ok"] == true) + usize::from(b["ok"] == true),
        1,
        "simultaneous first saves must elect exactly one owner: {a}, {b}"
    );
    let (winner, loser, name) = if a["ok"] == true {
        (&mut first, &mut second, "First contender")
    } else {
        (&mut second, &mut first, "Second contender")
    };
    assert_eq!(persistence::load_project(&path).unwrap().name, name);
    let bytes = std::fs::read(&path).unwrap();
    blocked(
        loser.save_as(&path),
        "race loser cannot overwrite winner later",
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    winner.quit();
    ok(loser.open(&path));
    loser.quit();
}

#[cfg(unix)]
#[test]
fn save_as_keeps_source_and_destination_owned_until_delayed_replacement_finishes() {
    use std::{
        ffi::CString,
        io::Read,
        time::{Duration, Instant},
    };
    unsafe extern "C" {
        fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> i32;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let target = dir.file("target.json");
    seed(&source);
    seed(&target);
    let source_bytes = std::fs::read(&source).unwrap();
    let target_bytes = std::fs::read(&target).unwrap();
    let mut writer = Peer::new(&dir.0);
    let mut probe = Peer::new(&dir.0);
    ok(writer.open(&source));
    ok(writer.call(&["rename", "Destination draft"]));
    std::fs::write(dir.file("target.json.bak4"), b"Earlier target snapshot").unwrap();
    let fifo = dir.file("target.json.bak5");
    let c_path = CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: NUL-terminated live path and the POSIX mkfifo argument types.
    assert_eq!(unsafe { mkfifo(c_path.as_ptr(), 0o600) }, 0);
    writer.send(&["save_as", target.to_str().unwrap()]);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if std::fs::read_dir(&dir.0).unwrap().any(|entry| {
            let entry = entry.unwrap();
            entry.file_name().to_string_lossy().ends_with(".tmp")
                && entry.metadata().unwrap().len() > 0
        }) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Save As must reach deliberately delayed replacement"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    blocked(
        probe.open(&source),
        "Save As released source before replacement completed",
    );
    blocked(
        probe.open(&target),
        "Save As destination must be owned before replacement",
    );
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    assert_eq!(std::fs::read(&target).unwrap(), target_bytes);
    let drain = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        std::fs::File::open(fifo)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    });
    ok(writer.receive());
    assert_eq!(drain.join().unwrap(), b"Earlier target snapshot");
    ok(probe.open(&source));
    blocked(
        probe.open(&target),
        "completed Save As still owns destination",
    );
    assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
    assert_eq!(
        persistence::load_project(&target).unwrap().name,
        "Destination draft"
    );
    writer.quit();
    ok(probe.open(&target));
    probe.quit();
}
