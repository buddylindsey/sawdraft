//! #93: warm named report bases before counting repeated browsing requests.
//! These are actual egui inputs plus GUI-used Session preview/apply operations.
//! Native screenshots and observed scrolling at both sizes remain a separate gate.
#![cfg(feature = "gui")]
#[path = "support/finish_material_ui.rs"]
mod input;
use input::*;
use sawdraft::application::Session;
#[path = "support/finish_scale.rs"]
mod scale;
use scale::fixture;
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

fn finish(h: &mut Harness) -> String {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let text = h.settle();
        if !h.app.report_work_pending() && !text.contains("Preparing this report") {
            return text;
        }
        assert!(
            Instant::now() < deadline,
            "scale report failed to settle: {text}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn top(h: &mut Harness) {
    if let Some(view) = h.app.widget_rects.get("shopping.viewport").copied() {
        h.frame(vec![
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., 10000.),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    h.settle();
}
fn scope(h: &mut Harness, key: &str) -> String {
    top(h);
    h.click("scope.selector");
    let anchor = h.app.widget_rects["scope.selector"];
    // The long popup retains its scroll offset across opens. Scroll the real
    // popup back to its first rows before choosing these deliberately top keys.
    h.frame(vec![
        Event::PointerMoved(egui::pos2(anchor.center().x, anchor.bottom() + 30.)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0., 10000.),
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
    h.click(key);
    finish(h)
}
fn warm(h: &mut Harness) -> String {
    materials(h);
    finish(h);
    click(h, "setup.close");
    h.click("destination.Shopping");
    let text = finish(h);
    scope(h, "target.cabinet.scale-0-0");
    // Both keys now have a legitimate initial calculation. A return to the
    // whole-project scope must not submit another whole-project cutting job.
    scope(h, "target.project");
    text
}
fn part_ids(s: &Session) -> BTreeSet<String> {
    s.design().parts.iter().map(|p| p.id.clone()).collect()
}

#[test]
fn browsing_96_cabinets_reuses_warm_project_reports_without_mutating_state() {
    assert!(
        fixture() == fixture(),
        "scale fixture must be deterministic"
    );
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        let before = serde_json::to_vec(h.app.session.project()).unwrap();
        warm(&mut h);
        let parts = serde_json::to_value(&h.app.session.design().parts).unwrap();
        for _ in 0..2 {
            let browsing_jobs = h.app.report_job_submissions();
            materials(&mut h);
            click(&mut h, "setup.close");
            h.click("destination.Design");
            h.click("drawing.scale-0-0");
            click(&mut h, "details.finish.edit");
            click(&mut h, "details.finish.cancel");
            h.click("destination.Plans");
            finish(&mut h);
            assert_eq!(
                h.app.report_job_submissions(),
                browsing_jobs,
                "unchanged Materials, Details and Plans browsing must reuse warmed report jobs"
            );
            assert_eq!(serde_json::to_vec(h.app.session.project()).unwrap(), before);
            h.click("destination.Shopping");
            scope(&mut h, "target.cabinet.scale-0-0");
            let count = h.app.report_job_submissions();
            let current = scope(&mut h, "target.project");
            assert_eq!(
                h.app.report_job_submissions(),
                count,
                "repeat browsing recalculated a warm whole-project basis"
            );
            assert!(current.contains("Shopping"));
            assert_eq!(
                serde_json::to_value(&h.app.session.design().parts).unwrap(),
                parts
            );
            assert_eq!(serde_json::to_vec(h.app.session.project()).unwrap(), before);
        }
    }
}

#[test]
fn cancelled_scale_edit_keeps_the_warm_report_basis_and_started_work() {
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        h.click("destination.Shopping");
        finish(&mut h);
        let before = serde_json::to_vec(h.app.session.project()).unwrap();
        let held = h.app.session.report_source();
        let mut draft = h.app.session.project().clone();
        draft.cabinet_mut("scale-0-1").unwrap().offset = l("48");
        let preview = h.app.session.preview_project(draft);
        assert!(
            preview.blocking_errors().is_empty(),
            "{:?}",
            preview.blocking_errors()
        );
        assert!(
            preview
                .design()
                .parts
                .iter()
                .any(|p| p.id == "scale-0-0/finish-right")
        );
        drop(preview); // Session cancellation is dropping the unaccepted candidate.
        h.click("destination.Design");
        h.click("drawing.scale-0-0");
        click(&mut h, "details.finish.edit");
        click(&mut h, "details.finish.cabinet.left.uncovered");
        click(&mut h, "details.finish.cancel");
        h.click("destination.Shopping");
        finish(&mut h);
        scope(&mut h, "target.cabinet.scale-0-0");
        let count = h.app.report_job_submissions();
        scope(&mut h, "target.project");
        assert_eq!(serde_json::to_vec(h.app.session.project()).unwrap(), before);
        assert_eq!(held.project(), h.app.session.project());
        assert!(!h.app.session.can_undo());
        assert_eq!(
            h.app.report_job_submissions(),
            count,
            "cancelled scale edits must retain the warm whole-project report basis"
        );
    }
}

#[test]
fn one_accepted_auto_move_invalidates_once_and_keeps_old_sources_immutable() {
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        h.click("destination.Shopping");
        finish(&mut h);
        let old = h.app.session.report_source();
        let old_state = serde_json::to_vec(old.project()).unwrap();
        let old_ids = part_ids(&h.app.session);
        assert!(!old_ids.contains("scale-0-0/finish-right"));
        assert!(!old_ids.contains("scale-0-1/finish-left"));
        let revision = h.app.session.project().revision;
        let progress = h.app.session.project().progress.clone();
        let mut draft = h.app.session.project().clone();
        draft.cabinet_mut("scale-0-1").unwrap().offset = l("48");
        let preview = h.app.session.preview_project(draft);
        assert!(
            preview.blocking_errors().is_empty(),
            "{:?}",
            preview.blocking_errors()
        );
        h.app.session.apply(preview).unwrap();
        assert_eq!(h.app.session.project().revision, revision + 1);
        assert_eq!(h.app.session.project().progress, progress);
        let new_ids = part_ids(&h.app.session);
        let added: BTreeSet<_> = new_ids.difference(&old_ids).cloned().collect();
        let expected: BTreeSet<String> = [
            "scale-0-0/finish-right",
            "scale-0-1/finish-left",
            "scale-0-0/platform/scale-0-0/finish-right",
            "scale-0-1/platform/scale-0-1/finish-left",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        assert_eq!(
            added, expected,
            "the six-inch gap exposes two case faces and two independent base faces"
        );
        assert!(old_ids.is_subset(&new_ids));
        for p in h
            .app
            .session
            .design()
            .parts
            .iter()
            .filter(|p| expected.contains(&p.id))
        {
            assert_eq!(p.quantity, 1);
            assert_eq!(p.thickness, l("1/4"));
            assert_eq!(p.width - p.finished_width, l("1/4"));
            assert_eq!(p.length - p.finished_length, l("1/4"));
        }
        let count = h.app.report_job_submissions();
        finish(&mut h);
        assert_eq!(
            h.app.report_job_submissions(),
            count + 1,
            "one accepted move requires one current-basis calculation"
        );
        assert_eq!(serde_json::to_vec(old.project()).unwrap(), old_state);
        assert!(
            !old.design()
                .parts
                .iter()
                .any(|p| p.id == "scale-0-0/finish-right")
        );
        scope(&mut h, "target.cabinet.scale-0-0");
        let count = h.app.report_job_submissions();
        scope(&mut h, "target.project");
        assert_eq!(
            h.app.report_job_submissions(),
            count,
            "the accepted move's refreshed project basis was invalidated more than once"
        );
    }
}

#[test]
fn same_id_and_revision_replacement_owns_its_large_project_reports() {
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        h.click("destination.Shopping");
        finish(&mut h);
        let held = h.app.session.report_source();
        let held_key = held.key().clone();
        let held_parts = serde_json::to_value(&held.design().parts).unwrap();
        // Reopened/replacement files may have identical persisted IDs/revisions.
        // They must never inherit the preceding session's report result.
        let mut replacement = h.app.session.project().clone();
        replacement.cabinet_mut("scale-0-1").unwrap().offset = l("48");
        h.app.session = Session::new(replacement);
        assert_eq!(h.app.session.project().id, held_key.project_id);
        assert_eq!(h.app.session.project().revision, held_key.revision);
        assert_ne!(h.app.session.instance_id(), held_key.session_id);
        let count = h.app.report_job_submissions();
        finish(&mut h);
        assert_eq!(
            h.app.report_job_submissions(),
            count + 1,
            "a replacement session must calculate its own current report"
        );
        let current = h.app.session.report_source();
        assert!(
            current
                .design()
                .parts
                .iter()
                .any(|p| p.id == "scale-0-0/finish-right")
        );
        // Complete held old-source work after the new session has published.
        // The existing blocked-worker publication tests remain required as well:
        // ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation.
        held.calculations().unwrap();
        assert_eq!(
            serde_json::to_value(&held.design().parts).unwrap(),
            held_parts
        );
        assert!(
            !held
                .design()
                .parts
                .iter()
                .any(|p| p.id == "scale-0-0/finish-right")
        );
        assert!(
            h.app
                .session
                .design()
                .parts
                .iter()
                .any(|p| p.id == "scale-0-0/finish-right")
        );
        let state = serde_json::to_vec(h.app.session.project()).unwrap();
        scope(&mut h, "target.cabinet.scale-0-0");
        let count = h.app.report_job_submissions();
        scope(&mut h, "target.project");
        assert_eq!(serde_json::to_vec(h.app.session.project()).unwrap(), state);
        assert_eq!(
            h.app.report_job_submissions(),
            count,
            "returning to the replacement session's warm basis must not resubmit whole-project cutting"
        );
    }
}
