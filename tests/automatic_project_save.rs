//! Issue #3 application contract, shared by the native GUI and these tests.
//!
//! Expected new interface in application::autosave:
//!   Autosave::new() -> Autosave
//!   check(&mut self, session: &Session, now: Duration) -> Option<SaveJob>
//!   complete(&mut self, session: &mut Session, job: SaveJob, result: Result<(), String>)
//!   retry(&mut self, session: &Session) -> Option<SaveJob>
//!   status(&self, session: &Session) -> SaveStatus
//!   SaveJob::write(&self) -> Result<(), String>  (Send + 'static captured snapshot)
//!   SaveStatus::{Pending, Saving, Saved, Failed(String)} (Debug + PartialEq).
//!
//! `now` is monotonic elapsed time from scheduler creation. Check at 0 establishes
//! the epoch; subsequent one-second checks must not be reset by accepted edits.
//! Check/capture and completion run on the UI thread; write runs on a worker.
//! A driver survives Session replacement and permits at most one write per physical
//! destination until completion, including old jobs from a replaced Session.
//! Completion is consumed even when its Session is no longer current. Failed
//! state stays actionable until explicit retry or a successful Save As.
#[path = "support/performance_house.rs"]
mod performance_house;
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{
    application::{
        Session,
        autosave::{Autosave, SaveStatus},
    },
    defaults,
    measure::Length,
    model::*,
    persistence,
};
use std::{sync::mpsc, time::Duration};
use support::{Scratch, rename};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
fn setup() -> (Scratch, Session, Autosave) {
    let dir = Scratch::new();
    let mut session = Session::new(defaults::demo_project());
    session.save_as(&dir.file("project.json")).unwrap();
    let mut autosave = Autosave::new();
    assert!(autosave.check(&session, ms(0)).is_none());
    (dir, session, autosave)
}
fn flush(autosave: &mut Autosave, session: &mut Session, time: u64) {
    let expected = session.project().clone();
    let undo = session.can_undo();
    let redo = session.can_redo();
    let job = autosave
        .check(session, ms(time))
        .expect("accepted work must be scheduled");
    assert_eq!(autosave.status(session), SaveStatus::Saving);
    let result = job.write();
    assert!(result.is_ok(), "{result:?}");
    autosave.complete(session, job, result);
    assert_eq!(autosave.status(session), SaveStatus::Saved);
    assert!(!session.dirty);
    assert_eq!((session.can_undo(), session.can_redo()), (undo, redo));
    assert_eq!(
        persistence::load_project(session.path.as_ref().unwrap()).unwrap(),
        expected
    );
}

#[test]
fn periodic_check_batches_fifty_edits_and_never_writes_clean_or_unaccepted_state() {
    let (dir, mut s, mut a) = setup();
    let path = dir.file("project.json");
    let original = std::fs::read(&path).unwrap();
    for time in [1000, 2000, 3000] {
        assert!(
            a.check(&s, ms(time)).is_none(),
            "clean ticks must not submit a writer"
        );
    }
    // Merely preparing an editor/proposal or reading derived data is not acceptance.
    let mut draft = s.project().clone();
    draft.name = "Unaccepted proposal".into();
    let _proposal = s.preview_project(draft);
    let _ = s.design();
    assert!(a.check(&s, ms(4000)).is_none());
    for n in 1..=50 {
        rename(&mut s, &format!("Accepted edit {n}"));
        assert_ne!(
            a.status(&s),
            SaveStatus::Saved,
            "pending work cannot say Saved"
        );
        assert!(a.check(&s, ms(4000 + n * 19)).is_none());
    }
    assert_eq!(std::fs::read(&path).unwrap(), original);
    flush(&mut a, &mut s, 5000);
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Accepted edit 50"
    );
    assert_eq!(
        std::fs::read(dir.file("project.json.bak1")).unwrap(),
        original
    );
    assert!(!dir.file("project.json.bak2").exists());
    let same = s.preview_project(s.project().clone());
    s.apply(same).unwrap();
    for time in [6000, 7000, 8000] {
        assert!(a.check(&s, ms(time)).is_none());
    }
    assert_eq!(a.status(&s), SaveStatus::Saved);
    assert!(!dir.file("project.json.bak2").exists());
}

#[test]
fn continuous_changes_save_at_each_period_instead_of_trailing_debounce() {
    let (_dir, mut s, mut a) = setup();
    for second in 0..4 {
        for offset in [100, 400, 700, 999] {
            let time = second * 1000 + offset;
            rename(&mut s, &format!("Edit at {time}ms"));
            assert!(a.check(&s, ms(time)).is_none());
        }
        flush(&mut a, &mut s, (second + 1) * 1000);
        assert_eq!(
            s.project().name,
            format!("Edit at {}ms", second * 1000 + 999)
        );
    }
}

#[test]
fn delayed_snapshot_acknowledges_only_captured_work_including_equal_revision_work() {
    let (dir, mut s, mut a) = setup();
    // Saturation is a real accepted-state case in which later edits share revisions.
    let mut saturated = s.project().clone();
    saturated.revision = u64::MAX;
    // Load an exact valid document rather than bypassing Session's mutation seam.
    let path = dir.file("saturated.json");
    persistence::save_project(&saturated, &path).unwrap();
    s.open(&path).unwrap();
    rename(&mut s, "Captured A");
    let captured = s.project().clone();
    let job = a.check(&s, ms(1000)).unwrap();
    rename(&mut s, "Newer B");
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| p.ready && p.quantity > 0)
        .unwrap()
        .clone();
    s.record_part_quantities(&part.id, 1, 0).unwrap();
    assert_eq!(s.project().revision, captured.revision);
    let latest = s.project().clone();
    assert!(
        a.check(&s, ms(2000)).is_none(),
        "no overlapping writer for a destination"
    );
    let result = job.write();
    assert!(result.is_ok());
    a.complete(&mut s, job, result);
    assert_eq!(persistence::load_project(&path).unwrap(), captured);
    assert_eq!(s.project(), &latest);
    assert!(s.dirty);
    assert_eq!(a.status(&s), SaveStatus::Pending);
    flush(&mut a, &mut s, 3000);
    assert_eq!(persistence::load_project(&path).unwrap(), latest);
}

#[test]
fn replaced_sessions_with_matching_portable_identity_reject_old_completions() {
    for failed in [false, true] {
        let (dir, mut s, mut a) = setup();
        rename(&mut s, "Old document pending");
        let old_identity = s.instance_id();
        let old_snapshot = s.project().clone();
        let old_path = s.path.clone().unwrap();
        let job = a.check(&s, ms(1000)).unwrap();
        let next_path = dir.file("replacement.json");
        let mut replacement = old_snapshot.clone();
        replacement.name = "Replacement with matching ID and revision".into();
        persistence::save_project(&replacement, &next_path).unwrap();
        s.open(&next_path).unwrap();
        assert_ne!(s.instance_id(), old_identity);
        assert_eq!(s.project().id, old_snapshot.id);
        assert_eq!(s.project().revision, old_snapshot.revision);
        rename(&mut s, "Replacement accepted edit");
        let expected = s.project().clone();
        let result = if failed {
            Err("old destination failed".into())
        } else {
            job.write()
        };
        a.complete(&mut s, job, result);
        assert_eq!(s.path.as_ref(), Some(&next_path));
        assert_eq!(s.project(), &expected);
        assert!(s.dirty);
        assert_eq!(
            a.status(&s),
            SaveStatus::Pending,
            "old success/error cannot set new status"
        );
        flush(&mut a, &mut s, 2000);
        assert_eq!(persistence::load_project(&next_path).unwrap(), expected);
        if !failed {
            assert_eq!(persistence::load_project(&old_path).unwrap(), old_snapshot);
        }
    }
}

#[test]
fn reopened_same_destination_waits_for_old_write_and_then_saves_current_session() {
    let (_dir, mut s, mut a) = setup();
    let path = s.path.clone().unwrap();
    rename(&mut s, "Old in-flight snapshot");
    let job = a.check(&s, ms(1000)).unwrap();
    let previous_identity = s.instance_id();
    s.open(&path).unwrap();
    assert_ne!(s.instance_id(), previous_identity);
    rename(&mut s, "Latest reopened document");
    assert!(
        a.check(&s, ms(2000)).is_none(),
        "writes must serialize across Session identities"
    );
    let result = job.write();
    a.complete(&mut s, job, result);
    assert!(s.dirty);
    assert_eq!(a.status(&s), SaveStatus::Pending);
    flush(&mut a, &mut s, 3000);
    assert_eq!(
        persistence::load_project(&path).unwrap().name,
        "Latest reopened document"
    );
}

#[test]
fn accepted_settings_prices_supply_work_and_history_all_reach_primary_file() {
    let (_dir, mut s, mut a) = setup();
    let original_name = s.project().name.clone();
    let mut draft = s.project().clone();
    draft.name = "Workshop job".into();
    draft.currency = "CAD".into();
    // The second cabinet is the sample 36-inch drawer base; shrink it by 2 inches.
    draft.rooms[0].runs[0].cabinets[1].width = Length::whole(34);
    draft.cutting.kerf = Length::inch(3, 32);
    draft.stocks[0].price_cents = Some(12345);
    draft.materials[0].name = "Quoted material".into();
    s.apply(s.preview_project(draft)).unwrap();
    flush(&mut a, &mut s, 1000);
    let hardware = s
        .project()
        .hardware
        .iter()
        .find(|h| h.id == "pull")
        .unwrap();
    let record = MaterialRecord {
        id: "supplier-receipt".into(),
        scope_id: s.project().id.clone(),
        basis: SupplyBasis::Hardware {
            hardware_id: hardware.id.clone(),
            revision: hardware.revision,
            unit: PriceUnit::Each,
            package_quantity: 1,
        },
        available_quantity: 2.,
        ordered_quantity: 4.,
        received_quantity: 1.,
        source: "Supplier receipt 101".into(),
        recorded_revision: s.project().revision,
    };
    s.record_material(record).unwrap();
    flush(&mut a, &mut s, 2000);
    let part = s
        .design()
        .parts
        .iter()
        .find(|p| {
            p.ready && p.role.contains("bottom") && !p.role.contains("drawer") && p.quantity > 0
        })
        .unwrap()
        .clone();
    s.record_part_quantities(&part.id, 1, 0).unwrap();
    flush(&mut a, &mut s, 3000);
    s.record_part_quantities(&part.id, 1, 1).unwrap();
    flush(&mut a, &mut s, 4000);
    let physical = s.project().progress.clone();
    let supply = s.project().material_records.clone();
    assert!(s.undo(), "automatic completion must retain design Undo");
    assert_eq!(s.project().name, original_name);
    assert_eq!(s.project().progress, physical);
    assert_eq!(s.project().material_records, supply);
    flush(&mut a, &mut s, 5000);
    assert!(s.can_redo(), "automatic completion must retain Redo");
    assert!(s.redo());
    assert_eq!(s.project().name, "Workshop job");
    assert_eq!(s.project().currency, "CAD");
    assert_eq!(
        s.project().rooms[0].runs[0].cabinets[1].width,
        Length::whole(34)
    );
    assert_eq!(s.project().cutting.kerf, Length::inch(3, 32));
    assert_eq!(s.project().stocks[0].price_cents, Some(12345));
    assert_eq!(s.project().progress, physical);
    assert_eq!(s.project().material_records, supply);
    flush(&mut a, &mut s, 6000);
    // Reopen through the same application operation, independently of scheduler state.
    let expected = s.project().clone();
    let path = s.path.clone().unwrap();
    drop(s);
    let mut reopened = Session::new(defaults::empty_project());
    reopened.open(&path).unwrap();
    assert_eq!(reopened.project(), &expected);
    assert_eq!(
        reopened.project().progress[&part.id].quantities(part.quantity),
        (1, 1)
    );
    assert_eq!(reopened.project().material_records[0].received_quantity, 1.);
}

#[test]
fn failed_publication_stays_actionable_preserves_bytes_and_retries_latest_work() {
    let (dir, mut s, mut a) = setup();
    let path = s.path.clone().unwrap();
    let before = std::fs::read(&path).unwrap();
    // Deterministic actual filesystem failure, even when tests run as root.
    let blocker = dir.file("project.json.bak1");
    std::fs::create_dir(&blocker).unwrap();
    rename(&mut s, "Failed captured work");
    let job = a.check(&s, ms(1000)).unwrap();
    let error = job
        .write()
        .expect_err("backup failure must refuse publication");
    a.complete(&mut s, job, Err(error.clone()));
    assert_eq!(a.status(&s), SaveStatus::Failed(error));
    assert!(s.dirty);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    rename(&mut s, "Latest edits retained after failure");
    assert!(matches!(a.status(&s), SaveStatus::Failed(_)));
    for time in [2000, 3000, 4000] {
        assert!(
            a.check(&s, ms(time)).is_none(),
            "failure must wait for explicit retry, avoiding repeated prompts"
        );
    }
    std::fs::remove_dir(blocker).unwrap();
    let job = a
        .retry(&s)
        .expect("Try again keeps and retries unsaved work");
    let result = job.write();
    assert!(result.is_ok());
    a.complete(&mut s, job, result);
    assert_eq!(a.status(&s), SaveStatus::Saved);
    assert!(!s.dirty);
    assert_eq!(persistence::load_project(&path).unwrap(), *s.project());
    assert_eq!(s.project().name, "Latest edits retained after failure");
    assert_eq!(
        std::fs::read(dir.file("project.json.bak1")).unwrap(),
        before
    );
    assert!(
        !std::fs::read_dir(&dir.0).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|x| x == "tmp"))
    );
}

#[test]
fn missing_destination_can_be_rescued_by_save_as_without_late_completion_redirect() {
    let (dir, mut s, mut a) = setup();
    let folder = dir.file("disconnected-storage");
    std::fs::create_dir(&folder).unwrap();
    let source = folder.join("project.json");
    s.save_as(&source).unwrap();
    let original = std::fs::read(&source).unwrap();
    rename(&mut s, "Rescued work");
    let job = a.check(&s, ms(1000)).unwrap();
    // Simulate an actual disappeared destination directory without permissions
    // assumptions. Preserve the original complete file in its relocated folder.
    let parked = dir.file("parked-storage");
    std::fs::rename(&folder, &parked).unwrap();
    let result = job.write();
    assert!(
        result.is_err(),
        "a missing destination must not be reported saved"
    );
    a.complete(&mut s, job, result);
    assert!(s.dirty);
    assert!(matches!(a.status(&s), SaveStatus::Failed(_)));
    let expected = s.project().clone();
    assert!(s.save_as(&dir.file("absent/copy.json")).is_err());
    assert_eq!(s.project(), &expected);
    assert!(s.dirty);
    let destination = dir.file("rescued.json");
    s.save_as(&destination).unwrap();
    assert_eq!(a.status(&s), SaveStatus::Saved);
    assert_eq!(persistence::load_project(&destination).unwrap(), expected);
    assert_eq!(
        std::fs::read(parked.join("project.json")).unwrap(),
        original
    );
    // Save As while another snapshot is in flight cannot clear newer work or
    // redirect subsequent saves back to that job's original destination.
    rename(&mut s, "In-flight at rescued destination");
    let job = a.check(&s, ms(2000)).unwrap();
    rename(&mut s, "New destination latest");
    let third = dir.file("third.json");
    s.save_as(&third).unwrap();
    let result = job.write();
    a.complete(&mut s, job, result);
    assert_eq!(s.path.as_ref(), Some(&third));
    assert_eq!(a.status(&s), SaveStatus::Saved);
    assert_eq!(persistence::load_project(&third).unwrap(), *s.project());
    rename(&mut s, "Next edit stays at third file");
    flush(&mut a, &mut s, 3000);
    assert_eq!(
        persistence::load_project(&third).unwrap().name,
        "Next edit stays at third file"
    );
    assert_eq!(
        persistence::load_project(&destination).unwrap().name,
        "In-flight at rescued destination"
    );
}

#[test]
fn delayed_large_house_write_leaves_accepted_operations_responsive() {
    let dir = Scratch::new();
    let path = dir.file("large-house.json");
    let mut s = Session::new(performance_house::house());
    s.save_as(&path).unwrap();
    assert_eq!(
        s.project().rooms[0]
            .runs
            .iter()
            .map(|r| r.cabinets.len())
            .sum::<usize>(),
        30
    );
    let mut a = Autosave::new();
    assert!(a.check(&s, ms(0)).is_none());
    rename(&mut s, "Large house A");
    let captured = s.project().clone();
    let job = a.check(&s, ms(1000)).unwrap();
    let (release, wait) = mpsc::channel();
    let (done, completed) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        wait.recv_timeout(Duration::from_secs(10)).unwrap();
        let result = job.write();
        done.send((job, result)).unwrap();
    });
    // No storage release is possible until these foreground operations finish.
    // Thus the assertion is deterministic and independent of disk/CPU timing.
    rename(&mut s, "Large house B");
    assert!(s.undo());
    assert!(s.redo());
    assert_eq!(s.project().name, "Large house B");
    assert!(completed.try_recv().is_err());
    assert!(a.check(&s, ms(2000)).is_none());
    release.send(()).unwrap();
    let (job, result) = completed.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(result.is_ok());
    a.complete(&mut s, job, result);
    worker.join().unwrap();
    assert_eq!(persistence::load_project(&path).unwrap(), captured);
    assert!(s.dirty);
    flush(&mut a, &mut s, 3000);
}

#[cfg(unix)]
#[test]
fn automatic_publication_retains_symlink_target_and_passive_backup() {
    let (dir, mut s, mut a) = setup();
    let target = s.path.clone().unwrap();
    let original = std::fs::read(&target).unwrap();
    let alias = dir.file("current.json");
    std::os::unix::fs::symlink(&target, &alias).unwrap();
    s.open(&alias).unwrap();
    rename(&mut s, "Automatic through alias");
    flush(&mut a, &mut s, 1000);
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        persistence::load_project(&target).unwrap().name,
        "Automatic through alias"
    );
    assert_eq!(
        std::fs::read(dir.file("project.json.bak1")).unwrap(),
        original
    );
}

#[test]
#[ignore = "subprocess protocol invoked by terminated_autosave_writer_leaves_reopenable_complete_primary"]
fn autosave_interruption_worker() {
    use std::io::Write;
    let Some(path) = std::env::var_os("SAWDRAFT_AUTOSAVE_INTERRUPTION_PROJECT") else {
        return;
    };
    let mut s = Session::new(defaults::empty_project());
    s.open(std::path::Path::new(&path)).unwrap();
    let mut a = Autosave::new();
    a.check(&s, ms(0));
    rename(&mut s, "Complete replacement snapshot");
    let job = a.check(&s, ms(1000)).unwrap();
    // Handshake immediately before publication. Termination is allowed to fall
    // on either side of atomic replacement: the assertion accepts either complete
    // snapshot, never a truncated/hybrid file or a mandatory recovery decision.
    println!(
        "AUTOSAVE_WRITING {}",
        serde_json::to_string(s.project()).unwrap()
    );
    std::io::stdout().flush().unwrap();
    let result = job.write();
    a.complete(&mut s, job, result);
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
}

#[test]
fn terminated_autosave_writer_leaves_reopenable_complete_primary() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };
    let dir = Scratch::new();
    for attempt in 0..4 {
        let path = dir.file(&format!("interrupted-{attempt}.json"));
        let mut seed = Session::new(performance_house::house());
        seed.save_as(&path).unwrap();
        let before = seed.project().clone();
        drop(seed);
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "autosave_interruption_worker",
                "--ignored",
                "--nocapture",
            ])
            .env("SAWDRAFT_AUTOSAVE_INTERRUPTION_PROJECT", &path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let output = child.stdout.take().unwrap();
        let (send, receive) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else {
                    break;
                };
                if let Some(project) = line.strip_prefix("AUTOSAVE_WRITING ") {
                    let _: Result<_, _> =
                        send.send(serde_json::from_str::<Project>(project).unwrap());
                    break;
                }
            }
        });
        let snapshot = receive.recv_timeout(Duration::from_secs(10));
        let _ = child.kill();
        child.wait().unwrap();
        reader.join().unwrap();
        let snapshot = snapshot.expect("writer must reach the publication boundary");
        let primary = persistence::load_project(&path)
            .expect("primary must remain a complete valid document");
        assert!(
            primary == before || primary == snapshot,
            "interrupted publication produced hybrid/lost project state"
        );
        let mut reopened = Session::new(defaults::empty_project());
        reopened
            .open(&path)
            .expect("normal reopening needs only the primary");
        assert_eq!(reopened.project(), &primary);
    }
}
