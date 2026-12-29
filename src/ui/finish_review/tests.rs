use super::*;
use egui::{Event, Modifiers, PointerButton};

fn fixture(cabinets: usize) -> DesignerApp {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = "600".parse().unwrap();
    p.rooms[0].runs.clear();
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: "1/8".parse().unwrap(),
    });
    for i in 0..cabinets {
        if i % 8 == 0 {
            let mut run = Run::new("Independent wall", RunKind::Wall);
            run.length = "400".parse().unwrap();
            p.rooms[0].runs.push(run);
        }
        let mut c = Cabinet::preset(CabinetKind::Upper, "Review cabinet");
        c.id = format!("review-{i}");
        c.offset = (12 + (i % 8) * 42).to_string().parse().unwrap();
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        p.rooms[0].runs.last_mut().unwrap().cabinets.push(c);
    }
    DesignerApp::new(p, None)
}

fn frame(app: &mut DesignerApp, ctx: &egui::Context, size: Vec2, events: Vec<Event>) {
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.dialogs(ctx),
    );
}

fn click(app: &mut DesignerApp, ctx: &egui::Context, size: Vec2, key: &str) {
    let pos = app.widget_rects[key].center();
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            size,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn large_review_repaints_scroll_and_cancel_validate_candidate_once() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut app = fixture(96);
        let before = serde_json::to_vec(app.session.project()).unwrap();
        let submissions = app.report_jobs.submissions();
        let ctx = egui::Context::default();
        app.open_finish_review();
        let count = app.finish_review.as_ref().unwrap().validation_count.clone();
        for _ in 0..3 {
            ctx.request_repaint();
            frame(&mut app, &ctx, size, vec![]);
        }
        let pos = app.widget_rects["finish.review.viewport"].center();
        frame(
            &mut app,
            &ctx,
            size,
            vec![
                Event::PointerMoved(pos),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -900.),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        click(&mut app, &ctx, size, "preview.cancel");
        assert!(app.pending.is_none());
        assert!(app.finish_review.is_none());
        assert_eq!(count.get(), 1);
        assert_eq!(serde_json::to_vec(app.session.project()).unwrap(), before);
        assert_eq!(app.report_jobs.submissions(), submissions);
    }
}

#[test]
fn replacement_at_same_revision_revalidates_cached_failure_and_can_apply() {
    let mut app = fixture(1);
    let mut p = app.session.project().clone();
    p.rooms[0].runs[0].cabinets[0].surfaces.left = Surface::PlainPanel;
    app = DesignerApp::new(p, None);
    let before = serde_json::to_vec(app.session.project()).unwrap();
    let revision = app.session.project().revision;
    let size = Vec2::new(1600., 1000.);
    let ctx = egui::Context::default();
    app.open_finish_review();
    let count = app.finish_review.as_ref().unwrap().validation_count.clone();
    frame(&mut app, &ctx, size, vec![]);
    let error = app.finish_review.as_ref().unwrap().validation.clone();
    assert!(error.as_ref().unwrap().is_err());
    click(&mut app, &ctx, size, "preview.apply");
    assert_eq!(count.get(), 1);
    assert_eq!(app.finish_review.as_ref().unwrap().validation, error);
    assert_eq!(serde_json::to_vec(app.session.project()).unwrap(), before);
    click(&mut app, &ctx, size, "finish.review.replace.review-0.left");
    frame(&mut app, &ctx, size, vec![]);
    assert_eq!(count.get(), 2);
    assert_eq!(app.finish_review.as_ref().unwrap().validation, Some(Ok(())));
    assert_eq!(app.session.project().revision, revision);
    click(&mut app, &ctx, size, "preview.apply");
    assert!(app.pending.is_none());
    assert_eq!(app.session.project().revision, revision + 1);
    assert_eq!(count.get(), 2);
}

#[test]
fn warmed_validation_cannot_accept_stale_revision_or_replacement_session() {
    for replace_session in [false, true] {
        let mut app = fixture(1);
        let size = Vec2::new(1000., 700.);
        let ctx = egui::Context::default();
        app.open_finish_review();
        frame(&mut app, &ctx, size, vec![]);
        let count = app.finish_review.as_ref().unwrap().validation_count.clone();
        assert_eq!(app.finish_review.as_ref().unwrap().validation, Some(Ok(())));
        let mut project = app.session.project().clone();
        project.name = "New accepted project".into();
        if replace_session {
            app.session = Session::new(project);
        } else {
            let next = app.session.preview_project(project);
            app.session.apply(next).unwrap();
        }
        let before = serde_json::to_vec(app.session.project()).unwrap();
        click(&mut app, &ctx, size, "preview.apply");
        assert!(app.pending.is_some(), "stale Apply stays disabled");
        assert_eq!(count.get(), 1);
        // Direct acceptance also rejects the held candidate: display reuse
        // cannot bypass Session's authoritative validation/freshness boundary.
        assert!(app.session.apply(app.pending.take().unwrap()).is_err());
        assert_eq!(serde_json::to_vec(app.session.project()).unwrap(), before);
    }
}
