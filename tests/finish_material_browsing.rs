//! #82 deterministic browsing observation contract: add the read-only
//! DesignerApp::report_job_submissions(&self) -> u64 accessor returning the
//! existing ReportJobs::submissions(). Do not add a second counter or optimizer.
//! Native inspection/profiling remains required (see the walkthrough).
#![cfg(feature = "gui")]
#[path = "support/finish_material_ui.rs"]
mod support;
use support::*;

#[test]
fn repeated_finish_browsing_cancel_and_done_leave_no_accepted_changes() {
    for size in SIZES {
        let mut h = Harness::new(size, configured());
        let before = h.app.session.project().clone();
        let held = h.app.session.report_source();
        // Warm existing setup checks before measuring repeated browsing. The
        // accessor exposes ReportJobs::submissions(), not a test mutation hook.
        materials(&mut h);
        let start = std::time::Instant::now();
        while h.app.report_work_pending() {
            h.settle();
            assert!(
                start.elapsed().as_secs() < 10,
                "initial material checks did not settle"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        click(&mut h, "setup.close");
        let submissions = h.app.report_job_submissions();
        for _ in 0..2 {
            materials(&mut h);
            choose(&mut h, "plywood.project.finish", "maple");
            assert_eq!(h.app.session.project(), &before);
            click(&mut h, "plywood.cancel");
            choose(&mut h, "plywood.project.finish", "birch");
            click(&mut h, "setup.close"); // Done cannot secretly Apply a draft.
            assert_eq!(h.saved(), before);
            h.click("drawing.b");
            click(&mut h, "details.plywood.customize");
            choose(&mut h, "details.plywood.finish", "maple");
            click(&mut h, "details.plywood.cancel");
            assert_eq!(h.saved(), before);
            assert!(label(&mut h, "details.plywood.finish.source").contains("project"));
            assert!(label(&mut h, "details.plywood.finish.effective").contains("walnut"));
        }
        assert!(!h.app.session.can_undo(), "browsing cannot consume history");
        assert!(
            !held.calculations_ready(),
            "finish selection queries must not force held report optimization"
        );
        assert_eq!(held.project(), &before);
        assert_eq!(
            h.app.report_job_submissions(),
            submissions,
            "opening, selecting and cancelling finish drafts must reuse reports, not schedule the optimizer"
        );
    }
}
