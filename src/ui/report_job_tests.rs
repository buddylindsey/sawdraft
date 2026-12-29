//! Deterministic controller/worker lifecycle checks. Production work remains asynchronous.
use super::report_jobs::ReportJobs;
use super::*;
use std::{
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

fn fixture() -> DesignerApp {
    DesignerApp::new(crate::defaults::demo_project(), None)
}
fn blocked_jobs() -> (ReportJobs, mpsc::Receiver<u64>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    let jobs = ReportJobs::with_test_hook(move |generation| {
        if first.swap(false, Ordering::SeqCst) {
            entered_tx.send(generation).unwrap();
            let _ = release_rx.lock().unwrap().recv();
        }
    });
    (jobs, entered_rx, release_tx)
}
fn entered(rx: &mpsc::Receiver<u64>) {
    assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), 1);
}
fn finish(app: &mut DesignerApp) {
    app.report_jobs.wait_until_idle();
    app.poll_report_jobs();
}
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<egui::Event>) {
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
}

#[test]
fn blocked_calculation_coalesces_and_frames_and_guide_navigation_continue() {
    let mut app = fixture();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    assert!(app.cached_reports(false).is_err());
    entered(&rx);
    let ctx = egui::Context::default();
    for _ in 0..3 {
        assert!(app.cached_reports(false).is_err());
        frame(&ctx, &mut app, vec![]);
    }
    assert_eq!(app.report_jobs.submissions(), 1);
    let pos = app.widget_rects["destination.Plans"].center();
    for pressed in [true, false] {
        frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert_eq!(app.destination, Destination::Plans);
    frame(&ctx, &mut app, vec![]);
    assert!(app.cached_guide().is_ok());
    assert_eq!(app.report_jobs.submissions(), 1);
    assert!(app.report_jobs.is_busy());
    release.send(()).unwrap();
    finish(&mut app);
    let report = app.cached_reports(false).unwrap();
    assert!(Rc::ptr_eq(&report, &app.cached_reports(false).unwrap()));
    let source = app.report_source_for_export().unwrap();
    assert!(
        source.calculations_ready(),
        "ordinary export reuses the warm captured scope"
    );
}

#[test]
fn completed_obsolete_scope_retires_request_and_can_be_requested_again() {
    let mut app = fixture();
    let original_target = app.output_target.clone();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    assert!(app.cached_reports(false).is_err());
    entered(&rx);
    app.output_scope = OutputScope::Room;
    app.output_target = app.session.project().rooms[0].id.clone();
    release.send(()).unwrap();
    finish(&mut app);
    assert!(app.scope_reports_cache.is_none());
    assert!(
        app.report_requested.is_none(),
        "terminal obsolete request must not strand its scope"
    );
    app.output_scope = OutputScope::Project;
    app.output_target = original_target;
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    assert!(app.cached_reports(false).is_ok());
}

#[test]
fn replacement_session_and_edit_cannot_install_old_calculation() {
    for replace in [true, false] {
        let mut app = fixture();
        let (jobs, rx, release) = blocked_jobs();
        app.report_jobs = jobs;
        assert!(app.cached_reports(false).is_err());
        entered(&rx);
        let old_key = app.report_source_cache.as_ref().unwrap().key().clone();
        let mut project = app.session.project().clone();
        project.name = "Changed accepted project".into();
        if replace {
            app.session = Session::new(project);
            assert_eq!(old_key.revision, app.session.project().revision);
        } else {
            let preview = app.session.preview_project(project);
            app.session.apply(preview).unwrap();
        }
        release.send(()).unwrap();
        finish(&mut app);
        assert!(app.scope_reports_cache.is_none());
        assert!(app.report_requested.is_none());
        assert!(app.cached_reports(false).is_err());
        finish(&mut app);
        let report = app.cached_reports(false).unwrap();
        assert_eq!(report.project.name, "Changed accepted project");
    }
}

#[test]
fn superseded_full_request_clears_its_controller_marker_and_allocation_can_retry() {
    let mut app = fixture();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    assert!(app.cached_reports(false).is_err());
    entered(&rx);
    assert!(app.cached_reports(true).is_err());
    app.output_scope = OutputScope::Room;
    app.output_target = app.session.project().rooms[0].id.clone();
    assert!(app.cached_reports(false).is_err());
    app.poll_report_jobs();
    assert!(app.project_report_requested.is_none());
    release.send(()).unwrap();
    finish(&mut app);
    assert!(app.cached_reports(true).is_err());
    finish(&mut app);
    assert!(app.cached_reports(true).is_ok());
}

#[test]
fn panicked_worker_returns_failure_and_controller_retry_succeeds() {
    let mut app = fixture();
    app.report_jobs = ReportJobs::with_test_hook(|generation| {
        if generation == 1 {
            panic!("injected calculation panic");
        }
    });
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    assert!(!app.report_work_pending());
    assert!(app.cached_reports(false).err().unwrap().contains("failed"));
    assert_eq!(
        app.report_jobs.submissions(),
        1,
        "failure requires deliberate retry"
    );
    app.retry_report();
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    assert!(app.cached_reports(false).is_ok());
}

#[test]
fn active_export_identity_cancellation_and_failure_retry_are_terminal() {
    let mut app = fixture();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    let destination = std::env::temp_dir().join(format!("worker-export-{}", uuid::Uuid::new_v4()));
    app.enqueue_export_current(&destination).unwrap();
    entered(&rx);
    app.enqueue_export_current(&destination).unwrap();
    assert_eq!(app.report_jobs.submissions(), 1);
    assert!(
        app.enqueue_export_current(&destination.with_extension("other"))
            .is_err()
    );
    app.detailed_output = true;
    assert!(app.enqueue_export_current(&destination).is_err());
    app.report_jobs.cancel_export();
    release.send(()).unwrap();
    finish(&mut app);
    assert!(
        !destination.exists(),
        "cancelled blocked export cannot publish"
    );
    assert!(app.status.contains("Export cancelled"));
    visible_terminal(&mut app, shopping::ExportOutcome::Cancelled);
    assert!(app.status.contains(&app.session.project().name));
    std::fs::write(&destination, "user file blocks destination").unwrap();
    app.enqueue_export_current(&destination).unwrap();
    finish(&mut app);
    assert!(app.status.contains("Export failed"));
    visible_terminal(&mut app, shopping::ExportOutcome::Failed);
    assert_eq!(
        std::fs::read_to_string(&destination).unwrap(),
        "user file blocks destination"
    );
    std::fs::remove_file(&destination).unwrap();
    app.enqueue_export_current(&destination).unwrap();
    let captured_name = app.session.project().name.clone();
    let mut changed = app.session.project().clone();
    changed.name = "New current selection".into();
    app.session
        .apply(app.session.preview_project(changed))
        .unwrap();
    finish(&mut app);
    assert!(app.status.contains("Export complete"));
    visible_terminal(&mut app, shopping::ExportOutcome::Completed);
    assert!(app.status.contains(&captured_name));
    assert!(!app.status.contains("New current selection"));
    assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 1);
    std::fs::remove_dir_all(destination).unwrap();
}

#[test]
fn opening_a_replacement_cancels_old_work_and_transfers_the_bounded_worker() {
    let mut app = fixture();
    let old_session = app.session.instance_id();
    let mut replacement = app.session.project().clone();
    replacement.name = "Replacement file with same ID and revision".into();
    let path = std::env::temp_dir().join(format!("report-open-{}.json", uuid::Uuid::new_v4()));
    crate::persistence::save_project(&replacement, &path).unwrap();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    assert!(app.cached_reports(false).is_err());
    entered(&rx);
    app.queue_open_project(path.clone());
    frame(&egui::Context::default(), &mut app, vec![]);
    assert_ne!(app.session.instance_id(), old_session);
    assert_eq!(app.session.project().name, replacement.name);
    assert_eq!(
        app.report_jobs.submissions(),
        1,
        "Open retains the existing worker"
    );
    assert!(app.cached_reports(false).is_err());
    assert_eq!(app.report_jobs.submissions(), 2);
    release.send(()).unwrap();
    finish(&mut app);
    assert_eq!(
        app.cached_reports(false).unwrap().project.name,
        replacement.name
    );
    assert!(
        app.report_failure.is_none(),
        "old-session cancellation cannot become the new file's error"
    );
    std::fs::remove_file(path).unwrap();
}

fn visible_terminal(app: &mut DesignerApp, outcome: shopping::ExportOutcome) {
    let expected = app.export_feedback.as_ref().unwrap().message.clone();
    for destination in [
        Destination::Design,
        Destination::Plans,
        Destination::Shopping,
    ] {
        app.destination = destination;
        let ctx = egui::Context::default();
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
                ..Default::default()
            },
            |ctx| app.show(ctx),
        );
        fn collect(shape: &egui::Shape, text: &mut String) {
            match shape {
                egui::Shape::Text(value) => text.push_str(value.galley.text()),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, text);
                    }
                }
                _ => {}
            }
        }
        let mut text = String::new();
        for shape in output.shapes {
            collect(&shape.shape, &mut text);
        }
        assert!(
            text.contains(&expected),
            "terminal export message missing on {destination:?}: {text}"
        );
        let rect = app.widget_rects["report.export_feedback"];
        assert!(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.)).contains_rect(rect));
        assert_eq!(app.export_feedback.as_ref().unwrap().outcome, outcome);
    }
}

#[test]
fn undrained_terminal_result_stays_pending_until_delivered_and_banner_is_durable_and_dismissible() {
    let mut app = fixture();
    let (jobs, rx, release) = blocked_jobs();
    app.report_jobs = jobs;
    let destination =
        std::env::temp_dir().join(format!("delivered-export-{}", uuid::Uuid::new_v4()));
    let (key, _) = app.enqueue_export_current(&destination).unwrap();
    entered(&rx);
    // Model a worker finishing immediately after the frame's empty result poll.
    app.poll_report_jobs();
    assert!(app.export_feedback.is_none());
    release.send(()).unwrap();
    app.report_jobs.wait_until_idle();
    assert!(
        app.report_work_pending(),
        "undrained completion must keep repaint requests alive"
    );
    frame(&egui::Context::default(), &mut app, vec![]);
    assert_eq!(app.report_export_feedback().unwrap().0, &key);
    assert!(!app.report_work_pending());
    app.status = "Unrelated operation feedback".into();
    visible_terminal(&mut app, shopping::ExportOutcome::Completed);
    // Dismiss the durable notification through its actual control.
    let ctx = egui::Context::default();
    frame(&ctx, &mut app, vec![]);
    let pos = app.widget_rects["report.dismiss_export"].center();
    for pressed in [true, false] {
        frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert!(app.report_export_feedback().is_none());
    std::fs::remove_dir_all(destination).unwrap();
}

#[test]
fn returning_to_warm_scope_reuses_display_and_export_until_explicit_retry() {
    let mut app = fixture();
    let project_id = app.output_target.clone();
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    let project_report = app.cached_reports(false).unwrap();
    let project_source = app.report_source_for_export().unwrap();
    assert!(project_source.calculations_ready());
    app.output_scope = OutputScope::Cabinet;
    app.output_target = app.session.project().rooms[0].runs[0].cabinets[0]
        .id
        .clone();
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    let cabinet_report = app.cached_reports(false).unwrap();
    assert!(!Rc::ptr_eq(&project_report, &cabinet_report));
    assert_ne!(
        project_source.key(),
        app.report_source_for_export().unwrap().key()
    );
    let submissions = app.report_jobs.submissions();
    app.output_scope = OutputScope::Project;
    app.output_target = project_id;
    assert!(Rc::ptr_eq(
        &project_report,
        &app.cached_reports(false).unwrap()
    ));
    let export_source = app.report_source_for_export().unwrap();
    assert_eq!(export_source.key(), project_source.key());
    assert!(export_source.calculations_ready());
    assert_eq!(app.report_jobs.submissions(), submissions);
    app.retry_report();
    assert!(app.cached_reports(false).is_err());
    assert_eq!(app.report_jobs.submissions(), submissions + 1);
    finish(&mut app);
    assert!(!Rc::ptr_eq(
        &project_report,
        &app.cached_reports(false).unwrap()
    ));
}

#[test]
fn many_scope_visits_bound_history_without_evicting_project_cutting() {
    let mut project = crate::defaults::demo_project();
    for i in 0..10 {
        let mut run = Run::new("Unfurnished wall", RunKind::Wall);
        run.id = format!("warm-wall-{i}");
        project.rooms[0].runs.push(run);
    }
    let mut app = DesignerApp::new(project, None);
    let project_id = app.output_target.clone();
    assert!(app.cached_reports(false).is_err());
    finish(&mut app);
    let independent = app.cached_reports(false).unwrap();
    assert!(app.cached_reports(true).is_err());
    finish(&mut app);
    let whole = app.cached_reports(true).unwrap();
    for i in 0..10 {
        app.output_scope = OutputScope::Run;
        app.output_target = format!("warm-wall-{i}");
        assert!(app.cached_reports(false).is_err());
        finish(&mut app);
        assert!(app.cached_reports(false).is_ok());
    }
    assert!(
        app.warm_report_bases.len() < 10,
        "scope history must be bounded"
    );
    let count = app.report_jobs.submissions();
    app.output_scope = OutputScope::Project;
    app.output_target = project_id;
    assert!(Rc::ptr_eq(
        &independent,
        &app.cached_reports(false).unwrap()
    ));
    assert!(Rc::ptr_eq(&whole, &app.cached_reports(true).unwrap()));
    assert_eq!(app.report_jobs.submissions(), count);
}
