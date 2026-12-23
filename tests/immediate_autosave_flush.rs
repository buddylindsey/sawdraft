//! Issue #28: immediate settlement through the existing GUI-used autosave driver.
//!
//! New interface required: Autosave::flush(&mut self, &Session) -> Option<SaveJob>.
//! Call flush to request/pump immediate work, dispatch its job on the existing
//! bounded worker, and deliver it via complete. Use status, NEVER None or dirty
//! alone, to decide settlement. Repeated flush calls coalesce; a Failed status
//! persists until explicit retry. Saved means the current accepted state is safe,
//! including when an older Session still has a write reserved for the same file.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{
    application::{
        Session,
        autosave::{Autosave, SaveJob, SaveStatus},
    },
    defaults,
    measure::Length,
    model::Project,
    persistence,
};
use std::{sync::mpsc, thread, time::Duration};
use support::{Peer, Scratch, blocked, ok, rename};

const BEFORE_TICK: Duration = Duration::from_millis(999);
const DEADLINE: Duration = Duration::from_secs(10);

fn width(project: &Project) -> Length {
    project.rooms[0].runs[0].cabinets[0].width
}

fn set_width(session: &mut Session, inches: i64) {
    let mut candidate = session.project().clone();
    candidate.rooms[0].runs[0].cabinets[0].width = Length::whole(inches);
    session.apply(session.preview_project(candidate)).unwrap();
    assert_eq!(width(session.project()), Length::whole(inches));
}

fn setup() -> (Scratch, Session, Autosave) {
    let dir = Scratch::new();
    let mut project = defaults::demo_project();
    // Isolate the sample 36-inch base so widening it does not require moving a neighbor.
    let mut cabinet = project.rooms[0].runs[0].cabinets[1].clone();
    cabinet.offset = Length::ZERO;
    project.rooms.truncate(1);
    project.rooms[0].runs.truncate(1);
    project.rooms[0].runs[0].cabinets = vec![cabinet];
    // Equal portable revisions must never substitute for accepted-state identity.
    project.revision = u64::MAX;
    let mut session = Session::new(project);
    assert_eq!(width(session.project()), Length::whole(36));
    session.save_as(&dir.file("primary.json")).unwrap();
    let mut driver = Autosave::new();
    assert!(driver.check(&session, Duration::ZERO).is_none());
    (dir, session, driver)
}

fn publish(driver: &mut Autosave, session: &mut Session, job: SaveJob) {
    // The same owned job/complete seam used by the GUI, with real file I/O.
    let result = thread::spawn(move || {
        let result = job.write();
        (job, result)
    })
    .join()
    .unwrap();
    assert!(result.1.is_ok(), "{:?}", result.1);
    driver.complete(session, result.0, result.1);
}

fn settle(driver: &mut Autosave, session: &mut Session) {
    let job = driver
        .flush(session)
        .expect("flush must dispatch accepted work immediately");
    assert_eq!(driver.status(session), SaveStatus::Saving);
    publish(driver, session, job);
    assert_eq!(driver.status(session), SaveStatus::Saved);
    assert!(!session.dirty);
    assert_eq!(
        persistence::load_project(session.path.as_ref().unwrap()).unwrap(),
        *session.project()
    );
}

struct HeldWrite {
    release: mpsc::Sender<()>,
    completed: mpsc::Receiver<(SaveJob, Result<(), String>)>,
    worker: thread::JoinHandle<()>,
}
impl HeldWrite {
    fn new(job: SaveJob) -> Self {
        let (ready, started) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let (done, completed) = mpsc::channel();
        let worker = thread::spawn(move || {
            ready.send(()).unwrap();
            gate.recv_timeout(DEADLINE)
                .expect("foreground must release storage without blocking");
            let result = job.write();
            done.send((job, result)).unwrap();
        });
        started.recv_timeout(DEADLINE).unwrap();
        Self {
            release,
            completed,
            worker,
        }
    }

    fn finish(self, driver: &mut Autosave, session: &mut Session) {
        assert!(
            matches!(self.completed.try_recv(), Err(mpsc::TryRecvError::Empty)),
            "foreground flush must return while storage is still held"
        );
        self.release.send(()).unwrap();
        let (job, result) = self.completed.recv_timeout(DEADLINE).unwrap();
        assert!(result.is_ok(), "{result:?}");
        driver.complete(session, job, result);
        self.worker.join().unwrap();
    }
}

#[test]
#[ignore = "subprocess protocol invoked by Peer"]
fn ownership_worker() {
    support::worker();
}

#[test]
fn immediate_flush_persists_42_before_tick_and_preserves_undo_and_physical_work() {
    let (_dir, mut session, mut driver) = setup();
    let path = session.path.clone().unwrap();
    set_width(&mut session, 42);
    let part = session
        .design()
        .parts
        .iter()
        .find(|p| {
            p.ready && p.quantity > 0 && p.role.contains("bottom") && !p.role.contains("drawer")
        })
        .unwrap()
        .clone();
    session.record_part_quantities(&part.id, 1, 1).unwrap();
    let physical = session.project().progress.clone();
    let history = session.project().build_history.clone();
    assert!(driver.check(&session, BEFORE_TICK).is_none());
    assert_eq!(
        width(&persistence::load_project(&path).unwrap()),
        Length::whole(36)
    );
    settle(&mut driver, &mut session);
    assert_eq!(
        width(&persistence::load_project(&path).unwrap()),
        Length::whole(42)
    );
    assert!(session.undo(), "flush must retain design Undo");
    assert_eq!(width(session.project()), Length::whole(36));
    assert_eq!(session.project().progress, physical);
    assert_eq!(session.project().build_history, history);
    settle(&mut driver, &mut session);
    assert!(session.redo(), "flush must retain Redo");
    assert_eq!(width(session.project()), Length::whole(42));
    settle(&mut driver, &mut session);
    let expected = session.project().clone();
    drop(session);
    let reopened = Session::open_owned(&path).unwrap();
    assert_eq!(reopened.project(), &expected);
    assert_eq!(width(reopened.project()), Length::whole(42));
    assert_eq!(
        reopened.project().progress[&part.id].quantities(part.quantity),
        (1, 1)
    );
    assert_eq!(reopened.project().build_history, history);
}

#[test]
fn repeated_flush_waits_for_newer_snapshot_without_blocking_or_releasing_ownership() {
    let (dir, mut session, mut driver) = setup();
    let path = session.path.clone().unwrap();
    rename(&mut session, "Held 36-inch snapshot");
    let captured = session.project().clone();
    let original_bytes = std::fs::read(&path).unwrap();
    let job = driver.flush(&session).expect("immediate 36-inch job");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        original_bytes,
        "capture cannot perform storage inline"
    );
    let held = HeldWrite::new(job);
    set_width(&mut session, 42);
    let latest = session.project().clone();
    assert_eq!(captured.revision, latest.revision);
    let mut peer = Peer::new(&dir.0);
    for _ in 0..3 {
        assert!(driver.flush(&session).is_none(), "one bounded writer only");
        assert_eq!(driver.status(&session), SaveStatus::Saving);
        blocked(peer.open(&path), "flush must retain document ownership");
    }
    assert!(session.save().unwrap_err().contains("still saving"));
    assert_eq!(std::fs::read(&path).unwrap(), original_bytes);
    // Foreground accepted-state operations can run before the worker is released.
    assert!(session.undo());
    assert!(session.redo());
    assert_eq!(session.project(), &latest);
    held.finish(&mut driver, &mut session);
    assert_eq!(persistence::load_project(&path).unwrap(), captured);
    assert_eq!(driver.status(&session), SaveStatus::Pending);
    blocked(
        peer.open(&path),
        "ownership must survive between required writes",
    );
    let newer = driver
        .flush(&session)
        .expect("newer 42-inch state cannot wait for a tick");
    let held = HeldWrite::new(newer);
    assert!(driver.flush(&session).is_none());
    assert_eq!(driver.status(&session), SaveStatus::Saving);
    held.finish(&mut driver, &mut session);
    assert_eq!(driver.status(&session), SaveStatus::Saved);
    assert_eq!(persistence::load_project(&path).unwrap(), latest);
    assert_eq!(
        width(&persistence::load_project(&path).unwrap()),
        Length::whole(42)
    );
    blocked(peer.open(&path), "settlement does not close the document");
    drop(session);
    ok(peer.open(&path));
    peer.quit();
}

#[test]
fn failed_flush_stays_actionable_until_explicit_retry_publishes_latest_state() {
    let (dir, mut session, mut driver) = setup();
    let path = session.path.clone().unwrap();
    let before = std::fs::read(&path).unwrap();
    set_width(&mut session, 40);
    let job = driver.flush(&session).expect("immediate attempted save");
    // Inject storage failure through the existing worker completion boundary.
    let error = "Injected storage failure: destination disconnected; try again".to_owned();
    driver.complete(&mut session, job, Err(error.clone()));
    set_width(&mut session, 42);
    let expected = session.project().clone();
    let identity = session.instance_id();
    let mut peer = Peer::new(&dir.0);
    for _ in 0..3 {
        assert_eq!(driver.status(&session), SaveStatus::Failed(error.clone()));
        assert!(
            driver.flush(&session).is_none(),
            "flush is not an implicit retry loop"
        );
        assert!(driver.check(&session, BEFORE_TICK).is_none());
        assert!(session.dirty && session.can_undo());
        assert_eq!(session.instance_id(), identity);
        assert_eq!(session.path.as_ref(), Some(&path));
        assert_eq!(session.project(), &expected);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        blocked(peer.open(&path), "failed flush must keep ownership");
    }
    let job = driver
        .retry(&session)
        .expect("explicit retry must capture latest accepted state");
    assert_eq!(driver.status(&session), SaveStatus::Saving);
    assert!(driver.flush(&session).is_none());
    publish(&mut driver, &mut session, job);
    assert_eq!(driver.status(&session), SaveStatus::Saved);
    assert_eq!(persistence::load_project(&path).unwrap(), expected);
    assert_eq!(width(&expected), Length::whole(42));
    assert_eq!(
        std::fs::read(dir.file("primary.json.bak1")).unwrap(),
        before
    );
    peer.quit();
}

#[test]
fn late_completions_cannot_settle_or_redirect_reopened_sessions_or_new_bindings() {
    for scenario in ["same-file", "other-session", "save-as"] {
        for failed in [false, true] {
            let (dir, mut session, mut driver) = setup();
            let source = session.path.clone().unwrap();
            let initial = session.project().clone();
            set_width(&mut session, 40);
            let captured = session.project().clone();
            let identity = session.instance_id();
            let job = driver.flush(&session).expect("old binding job");
            let target = if scenario == "same-file" {
                source.clone()
            } else {
                dir.file("next.json")
            };
            match scenario {
                "same-file" => {
                    session.open(&target).unwrap();
                    assert!(!session.dirty);
                    assert_eq!(width(session.project()), Length::whole(36));
                    assert_ne!(session.instance_id(), identity);
                }
                "other-session" => {
                    persistence::save_project(&initial, &target).unwrap();
                    session.open(&target).unwrap();
                    assert_ne!(session.instance_id(), identity);
                    set_width(&mut session, 42);
                }
                "save-as" => {
                    session.save_as(&target).unwrap();
                    assert_eq!(session.instance_id(), identity);
                    set_width(&mut session, 42);
                }
                _ => unreachable!(),
            }
            let expected = session.project().clone();
            assert_eq!(expected.id, captured.id);
            assert_eq!(expected.revision, captured.revision);
            assert!(
                driver.flush(&session).is_none(),
                "old job still occupies bounded worker"
            );
            assert!(
                matches!(
                    driver.status(&session),
                    SaveStatus::Pending | SaveStatus::Saving
                ),
                "even a clean reopened Session is unsafe while an old job can overwrite its primary"
            );
            let result = if failed {
                Err("obsolete destination failure".into())
            } else {
                job.write()
            };
            driver.complete(&mut session, job, result);
            assert_eq!(session.path.as_ref(), Some(&target));
            assert_eq!(session.project(), &expected);
            assert!(
                !matches!(driver.status(&session), SaveStatus::Failed(_)),
                "old error cannot attach to new binding"
            );
            if scenario == "same-file" && failed {
                assert!(driver.flush(&session).is_none());
                assert_eq!(driver.status(&session), SaveStatus::Saved);
            } else {
                assert_eq!(driver.status(&session), SaveStatus::Pending);
                settle(&mut driver, &mut session);
            }
            assert_eq!(persistence::load_project(&target).unwrap(), expected);
            if source != target {
                assert_eq!(
                    persistence::load_project(&source).unwrap(),
                    if failed { initial } else { captured }
                );
            }
        }
    }
}

#[test]
fn unchanged_flushes_report_saved_without_rewriting_primary_or_rotating_backups() {
    let (dir, mut session, mut driver) = setup();
    let path = session.path.clone().unwrap();
    let original = std::fs::read(&path).unwrap();
    assert!(driver.flush(&session).is_none());
    assert_eq!(driver.status(&session), SaveStatus::Saved);
    assert!(!dir.file("primary.json.bak1").exists());
    set_width(&mut session, 42);
    settle(&mut driver, &mut session);
    let bytes = std::fs::read(&path).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let undo = (session.can_undo(), session.can_redo());
    for _ in 0..4 {
        session
            .apply(session.preview_project(session.project().clone()))
            .unwrap();
        assert!(driver.flush(&session).is_none());
        assert_eq!(driver.status(&session), SaveStatus::Saved);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(
            std::fs::metadata(&path).unwrap().modified().unwrap(),
            modified
        );
        assert_eq!(
            std::fs::read(dir.file("primary.json.bak1")).unwrap(),
            original
        );
        assert!(!dir.file("primary.json.bak2").exists());
        assert_eq!((session.can_undo(), session.can_redo()), undo);
    }
}
