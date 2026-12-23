//! Issue #30 supersedes routine recovery publication/cleanup, not explicit legacy helpers.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use sawdraft::{
    application::{
        Session,
        autosave::{Autosave, SaveStatus},
    },
    defaults, persistence,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use support::{Scratch, rename};

// Isolate the shared untitled slot without changing process-global environment
// while other tests are running.
fn isolated(name: &str) -> bool {
    if std::env::var("SAWDRAFT_RETIREMENT_CASE").as_deref() == Ok(name) {
        return false;
    }
    let dir = Scratch::new();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("SAWDRAFT_RETIREMENT_CASE", name)
        .env("XDG_STATE_HOME", &dir.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    true
}

fn preserved(file: &Path, bytes: &[u8]) {
    assert!(
        std::fs::read(file).ok().as_deref() == Some(bytes),
        "routine operation must preserve legacy recovery bytes: {}",
        file.display()
    );
}

fn seed(session: &mut Session, kind: &str, observed: bool) -> (PathBuf, Vec<u8>) {
    let base = session.recovery_base();
    if let Some(parent) = base.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    // Establish an observed exact checkpoint before simulating an external change.
    persistence::save_recovery(session.project(), &base).unwrap();
    if observed {
        session.discover_recovery().unwrap();
    }
    let mut project = session.project().clone();
    let mut bytes = match kind {
        "matching" => serde_json::to_vec_pretty(&project).unwrap(),
        "differing" => {
            project.name = "Legacy alternative, never promote".into();
            serde_json::to_vec_pretty(&project).unwrap()
        }
        "unrelated" => serde_json::to_vec_pretty(&defaults::empty_project()).unwrap(),
        "corrupt" => b"{\"format\": truncated legacy bytes\x00".to_vec(),
        _ => unreachable!(),
    };
    // Noncanonical whitespace detects even a semantically identical rewrite.
    bytes.extend_from_slice(b"\n \t\n");
    let file = persistence::recovery_path(&base);
    std::fs::write(&file, &bytes).unwrap();
    // Also exercise observed *differing* snapshots, not just replaced checkpoints.
    if observed && kind == "differing" {
        session.discover_recovery().unwrap();
    }
    (file, bytes)
}

fn flush(driver: &mut Autosave, session: &mut Session, seconds: u64) {
    let job = driver
        .check(session, Duration::from_secs(seconds))
        .expect("named dirty state must autosave");
    let result = job.write();
    assert!(result.is_ok(), "primary publication failed: {result:?}");
    driver.complete(session, job, result);
    assert_eq!(driver.status(session), SaveStatus::Saved);
    assert!(!session.dirty);
}

#[test]
fn timers_save_named_work_but_never_publish_untitled_recovery() {
    if isolated("timers_save_named_work_but_never_publish_untitled_recovery") {
        return;
    }
    let dir = Scratch::new();
    let primary = dir.file("named.json");
    let mut named = Session::new(defaults::empty_project());
    named.save_as(&primary).unwrap();
    let original = std::fs::read(&primary).unwrap();
    let mut driver = Autosave::new();
    for (seconds, name) in [
        (1, "Named first"),
        (31, "Named second"),
        (62, "Named latest"),
    ] {
        rename(&mut named, name);
        flush(&mut driver, &mut named, seconds);
        assert_eq!(persistence::load_project(&primary).unwrap().name, name);
        assert_eq!(
            persistence::load_project(&primary).unwrap(),
            *named.project()
        );
        assert!(!persistence::recovery_path(&primary).exists());
    }
    let backups: Vec<_> = (1..=3)
        .map(|i| std::fs::read(dir.file(&format!("named.json.bak{i}"))).unwrap())
        .collect();
    assert_eq!(backups[2], original);
    for _ in 0..10 {
        named.save().unwrap();
    }
    for (i, bytes) in backups.iter().enumerate() {
        assert_eq!(
            std::fs::read(dir.file(&format!("named.json.bak{}", i + 1))).unwrap(),
            *bytes
        );
    }
    assert!(!dir.file("named.json.bak4").exists());

    let mut untitled = Session::new(defaults::empty_project());
    let mut driver = Autosave::new();
    let base = untitled.recovery_base();
    for (seconds, name) in [
        (1, "Untitled first"),
        (29, "Untitled next"),
        (31, "Untitled third"),
        (62, "Untitled latest"),
    ] {
        rename(&mut untitled, name);
        if let Some(job) = driver.check(&untitled, Duration::from_secs(seconds)) {
            let result = job.write();
            driver.complete(&mut untitled, job, result);
        }
        assert!(
            !persistence::recovery_path(&base).exists(),
            "untitled timer must not publish recovery files"
        );
        assert!(
            !base.exists(),
            "untitled timer must not invent a primary file"
        );
        assert!(untitled.path.is_none() && untitled.dirty);
        assert_eq!(driver.status(&untitled), SaveStatus::Pending);
        assert_eq!(untitled.project().name, name);
    }
    if let Some(job) = driver.retry(&untitled) {
        let result = job.write();
        driver.complete(&mut untitled, job, result);
    }
    assert!(!persistence::recovery_path(&base).exists());
    assert!(
        untitled.save().is_err(),
        "untitled work still requires an explicit destination"
    );
    assert!(untitled.path.is_none() && untitled.dirty && untitled.can_undo());
    assert!(!base.exists());
}

#[test]
fn save_and_save_as_preserve_all_legacy_sidecars() {
    for save_as in [false, true] {
        for observed in [false, true] {
            for kind in ["matching", "differing", "corrupt", "unrelated"] {
                let dir = Scratch::new();
                let original = dir.file("original.json");
                let destination = dir.file("copy.json");
                let mut session = Session::new(defaults::empty_project());
                session.save_as(&original).unwrap();
                let original_bytes = std::fs::read(&original).unwrap();
                rename(&mut session, "Accepted current work");
                let expected = session.project().clone();
                let (file, bytes) = seed(&mut session, kind, observed);
                let target_sidecar = persistence::recovery_path(&destination);
                // Destination sidecars are unobserved, including the matching case.
                std::fs::write(&target_sidecar, &bytes).unwrap();
                let target_bytes = std::fs::read(&target_sidecar).unwrap();
                if save_as {
                    session.save_as(&destination).unwrap();
                } else {
                    session.save().unwrap();
                }
                preserved(&file, &bytes);
                preserved(&target_sidecar, &target_bytes);
                assert_eq!(*session.project(), expected);
                assert!(!session.dirty && session.can_undo());
                let active = if save_as { &destination } else { &original };
                assert_eq!(session.path.as_ref(), Some(active));
                assert_eq!(persistence::load_project(active).unwrap(), expected);
                if save_as {
                    assert_eq!(std::fs::read(&original).unwrap(), original_bytes);
                } else {
                    assert!(!destination.exists());
                }
            }
        }
    }
}

#[test]
fn autosave_preserves_observed_and_unobserved_legacy_sidecars() {
    for observed in [false, true] {
        for kind in ["matching", "differing", "corrupt", "unrelated"] {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            let mut session = Session::new(defaults::empty_project());
            session.save_as(&path).unwrap();
            let original = std::fs::read(&path).unwrap();
            rename(&mut session, "Accepted before capture");
            let (file, bytes) = seed(&mut session, kind, observed);
            let mut driver = Autosave::new();
            let job = driver.check(&session, Duration::from_secs(31)).unwrap();
            rename(&mut session, "Accepted while saving");
            let result = job.write();
            assert!(result.is_ok());
            driver.complete(&mut session, job, result);
            preserved(&file, &bytes);
            assert!(session.dirty);
            assert_eq!(
                persistence::load_project(&path).unwrap().name,
                "Accepted before capture"
            );
            flush(&mut driver, &mut session, 62);
            preserved(&file, &bytes);
            assert_eq!(
                persistence::load_project(&path).unwrap().name,
                "Accepted while saving"
            );
            assert_eq!(
                std::fs::read(dir.file("primary.json.bak2")).unwrap(),
                original
            );
        }
    }
}

#[test]
fn discard_and_document_replacement_preserve_legacy_recovery_bytes() {
    if isolated("discard_and_document_replacement_preserve_legacy_recovery_bytes") {
        return;
    }
    for named in [true, false] {
        for observed in [false, true] {
            for kind in ["matching", "differing", "corrupt", "unrelated"] {
                let dir = Scratch::new();
                let mut session = Session::new(defaults::empty_project());
                let primary = dir.file("outgoing.json");
                if named {
                    session.save_as(&primary).unwrap();
                }
                rename(&mut session, "Outgoing edits");
                let (file, bytes) = seed(&mut session, kind, observed);
                let incoming = dir.file("incoming.json");
                let mut next = defaults::empty_project();
                next.name = "Incoming primary, not recovery".into();
                persistence::save_project(&next, &incoming).unwrap();
                session.discard_changes().unwrap();
                preserved(&file, &bytes);
                session.open(&incoming).unwrap();
                assert_eq!(*session.project(), next);
                assert_eq!(session.path.as_ref(), Some(&incoming));
                assert!(!session.dirty);
                preserved(&file, &bytes);
                drop(session);
                preserved(&file, &bytes);
                // Explicit test-fixture cleanup, never application migration cleanup.
                std::fs::remove_file(file).unwrap();
            }
        }
    }
}
