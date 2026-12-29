//! #90: pointer input -> buffered review -> one accepted Session change.
//! New observation keys, attached to real widgets (not mutation hooks):
//! finish.review.open: Design's "Review exposed surfaces" entry;
//! finish.review.viewport: scrollable review body;
//! finish.review.row.<physical-id>.cabinet.<face>: current treatment/proposal row;
//! finish.review.replace.<physical-id>.<face>: explicit legacy replacement;
//! finish.review.size.<physical-id>: accepted/proposed finished dimensions;
//! finish.review.impacts / finish.review.errors: existing physical review content.
//! Reuse preview.apply / preview.cancel for the ONLY acceptance/cancel actions.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::{self, Event, Modifiers, Rect, Vec2};
use input::Harness;
use sawdraft::{application::Session, defaults, measure::Length, model::*, placement};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("300");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    let mut material = p.material("ply14").unwrap().clone();
    material.id = "walnut-ply14".into();
    material.name = "Quarter inch walnut finish sheet".into();
    material.nominal = "1/4".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    p.materials.push(material);
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    stock.id = "walnut-offer".into();
    stock.material_id = "walnut-ply14".into();
    stock.existing = false;
    stock.available = None;
    stock.price_cents = Some(5000);
    p.stocks.push(stock);
    let mut run = Run::new("Finish review wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("240");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    for (id, offset) in [("a", "12"), ("b", "72")] {
        let mut c = Cabinet::preset(
            CabinetKind::Upper,
            &format!(
                "{id} walnut library cabinet with a deliberately long physical owner name and supplier description"
            ),
        );
        c.id = id.into();
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.offset = n(offset);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.surfaces.back = Surface::FinishedCarcass;
        c.finish_panels = None;
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = None; // A pre-feature project, not an already enabled draft.
    p
}
fn control(h: &Harness, key: &str) -> Rect {
    *h.app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing finish coverage review control: {key}"))
}
fn open(h: &mut Harness) {
    h.settle();
    control(h, "finish.review.open");
    h.click("finish.review.open");
    control(h, "finish.review.viewport");
}
fn scroll(h: &mut Harness, delta: f32) {
    let view = control(h, "finish.review.viewport");
    h.frame(vec![
        Event::PointerMoved(view.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0., delta),
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
}
fn reveal(h: &mut Harness, key: &str) {
    for _ in 0..40 {
        h.settle();
        let target = control(h, key);
        let view = control(h, "finish.review.viewport");
        if view.contains(target.center()) {
            return;
        }
        scroll(
            h,
            if target.center().y < view.top() {
                160.
            } else {
                -160.
            },
        );
    }
    panic!("Review content unreachable by scrolling: {key}");
}
fn text_at(h: &mut Harness, key: &str) -> String {
    reveal(h, key);
    let rect = control(h, key);
    fn collect(shape: &egui::Shape, rect: Rect, text: &mut String) {
        match shape {
            egui::Shape::Text(t)
                if rect.intersects(Rect::from_min_size(t.pos, t.galley.size())) =>
            {
                text.push_str(t.galley.text());
                text.push(' ');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, rect, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for s in &h.shapes {
        collect(&s.shape, rect, &mut text);
    }
    text
}
fn replace(h: &mut Harness) {
    let key = "finish.review.replace.a.left";
    reveal(h, key);
    h.click(key);
}
fn assert_one_skin(s: &Session, owner: &str, face: &str) {
    let id = format!("{owner}/finish-{face}");
    let parts: Vec<_> = s.design().parts.iter().filter(|p| p.id == id).collect();
    assert_eq!(parts.len(), 1, "one physical covering for {id}");
    assert_eq!(parts[0].quantity, 1);
    assert_eq!(parts[0].thickness, n("1/4"));
    assert_eq!(parts[0].material_id, "walnut-ply14");
    let legacy = format!("{owner}/end-{face}");
    assert!(
        !s.design()
            .parts
            .iter()
            .any(|p| p.id == legacy || p.id.starts_with(&format!("{legacy}/")))
    );
}
fn assert_fixed_actions(h: &mut Harness) {
    let apply = control(h, "preview.apply");
    let cancel = control(h, "preview.cancel");
    let screen = Rect::from_min_size(egui::Pos2::ZERO, h.size);
    assert!(
        screen.contains_rect(apply) && screen.contains_rect(cancel),
        "review actions fit both native sizes"
    );
    assert!(apply.top() >= control(h, "finish.review.viewport").bottom() - 1.);
    scroll(h, -2000.);
    assert!(
        (control(h, "preview.apply").top() - apply.top()).abs() < 2.,
        "Apply stays fixed below scrolling rows"
    );
    assert!(
        (control(h, "preview.cancel").top() - cancel.top()).abs() < 2.,
        "Cancel stays fixed below scrolling rows"
    );
}

#[test]
fn legacy_review_cancel_and_explicit_replacement_are_one_atomic_acceptance() {
    for size in SIZES {
        for treatment in [Surface::PlainPanel, Surface::DecorativePanel] {
            let mut p = fixture();
            p.cabinet_mut("a").unwrap().surfaces.left = treatment;
            p.cabinet_mut("a").unwrap().surfaces.panel_material = Some("ply14".into());
            let mut h = Harness::new(size, p);
            let mut started_ids = vec!["a/end-left", "a/frame-left"];
            if treatment == Surface::DecorativePanel {
                started_ids.push("a/end-left/trim-top");
            }
            let started: Vec<_> = started_ids
                .iter()
                .map(|id| {
                    h.app
                        .session
                        .design()
                        .parts
                        .iter()
                        .find(|p| p.id == *id)
                        .unwrap()
                        .clone()
                })
                .collect();
            for id in &started_ids {
                h.app.session.record_part_quantities(id, 1, 0).unwrap();
            }
            h.app.session.save_as(&h.path).unwrap();
            let before = h.app.session.project().clone();
            let parts = h.app.session.design().parts.clone();
            let disk = std::fs::read(&h.path).unwrap();
            open(&mut h);
            let row = text_at(&mut h, "finish.review.row.a.cabinet.left").to_lowercase();
            assert!(
                row.contains(if treatment == Surface::PlainPanel {
                    "plain"
                } else {
                    "decorative"
                }),
                "review names the existing applied treatment: {row}"
            );
            let ordinary = text_at(&mut h, "finish.review.row.a.cabinet.right").to_lowercase();
            assert!(
                ordinary.contains("right")
                    && (ordinary.contains("cover") || ordinary.contains("panel")),
                "ordinary exposed end has a proposal: {ordinary}"
            );
            replace(&mut h);
            let impacts = text_at(&mut h, "finish.review.impacts");
            for part in &started {
                assert!(
                    impacts.contains(&part.name),
                    "replacement review exposes superseded substrate, trim and stile: {impacts}"
                );
            }
            assert!(impacts.contains("1 cut") && impacts.contains("0 assembled"));
            assert_eq!(
                h.app.session.project(),
                &before,
                "replacement and enablement remain buffered together"
            );
            assert_eq!(std::fs::read(&h.path).unwrap(), disk);
            h.click("preview.cancel");
            assert_eq!(h.app.session.project(), &before);
            assert_eq!(h.app.session.design().parts, parts);
            open(&mut h);
            assert!(
                text_at(&mut h, "finish.review.row.a.cabinet.left")
                    .to_lowercase()
                    .contains(if treatment == Surface::PlainPanel {
                        "plain"
                    } else {
                        "decorative"
                    })
            );
            replace(&mut h);
            h.click("preview.apply");
            let accepted = h.app.session.project();
            assert!(accepted.finish_panels.as_ref().unwrap().enabled);
            assert_eq!(
                accepted.revision,
                before.revision + 1,
                "no intermediate enable or replacement apply"
            );
            assert_eq!(
                accepted.cabinet("a").unwrap().2.surfaces.left,
                Surface::Unfinished
            );
            assert_eq!(
                accepted.cabinet("a").unwrap().2.surfaces.back,
                Surface::FinishedCarcass
            );
            assert_eq!(accepted.materials, before.materials);
            assert_eq!(accepted.stocks, before.stocks);
            assert_eq!(accepted.progress, before.progress);
            for part in &started {
                let history = accepted
                    .build_history
                    .iter()
                    .find(|change| change.part_id == part.id)
                    .expect("one accepted replacement preserves superseded physical work");
                assert_eq!(history.before, *part);
                assert_eq!(history.cut_quantity, Some(1));
                if part.id.starts_with("a/end-left") {
                    assert!(history.after.is_none());
                }
            }
            for id in ["a", "b"] {
                for face in ["left", "right"] {
                    assert_one_skin(&h.app.session, id, face);
                }
            }
            assert!(h.app.session.undo());
            assert_eq!(
                h.app.session.design().parts,
                parts,
                "one undo restores the complete old treatment and disabled coverage"
            );
            assert!(h.app.session.project().finish_panels.is_none());
        }
    }
}

#[test]
fn review_reports_exact_finished_width_before_enabling_without_redesigning_boxes() {
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        let before = h.app.session.project().clone();
        let openings = h.app.session.design().openings.clone();
        open(&mut h);
        let dimensions = text_at(&mut h, "finish.review.size.a");
        assert!(
            dimensions.contains("30 in") && dimensions.contains("30 1/2 in"),
            "review must show accepted 30 in -> finished 30 1/2 in (30 + 1/4 + 1/4), not raw trim growth: {dimensions}"
        );
        assert_eq!(
            h.app.session.project(),
            &before,
            "show the proposed width before enabling"
        );
        h.click("preview.apply");
        let s = &h.app.session;
        for id in ["a", "b"] {
            let (_, run, cabinet) = s.project().cabinet(id).unwrap();
            let old = before.cabinet(id).unwrap().2;
            assert_eq!(
                (cabinet.offset, cabinet.width, cabinet.depth, cabinet.height),
                (old.offset, n("30"), old.depth, old.height)
            );
            let envelope = placement::envelope(s.project(), run, cabinet);
            assert_eq!(envelope.width, n("30 1/2"));
            assert_eq!(envelope.x, old.offset - n("1/4"));
            for face in ["left", "right"] {
                assert_one_skin(s, id, face);
                let stile = s
                    .design()
                    .parts
                    .iter()
                    .find(|p| p.id == format!("{id}/frame-{face}"))
                    .unwrap();
                assert_eq!(stile.finished_width, n("1 3/4"));
            }
        }
        assert_eq!(s.design().openings, openings);
    }
}

#[test]
fn insufficient_wall_keeps_fit_and_started_work_visible_and_cannot_apply() {
    for size in SIZES {
        let mut p = fixture();
        // Existing bare frame ends at 102. Only 1/8 remains, less than the
        // right skin's 1/4. Cabinet a is a separate, unchanged neighbor.
        p.rooms[0].runs[0].length = n("102 1/8");
        let mut h = Harness::new(size, p);
        h.app
            .session
            .record_part_quantities("b/frame-right", 1, 0)
            .unwrap();
        let before = h.app.session.project().clone();
        let old = h
            .app
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.id == "b/frame-right")
            .unwrap()
            .clone();
        open(&mut h);
        let errors = text_at(&mut h, "finish.review.errors").to_lowercase();
        assert!(
            errors.contains("wall")
                && (errors.contains("fit")
                    || errors.contains("beyond")
                    || errors.contains("exceed")),
            "actionable wall-fit error: {errors}"
        );
        let impacts = text_at(&mut h, "finish.review.impacts");
        assert!(
            impacts.contains(&old.name)
                && impacts.contains("1 cut")
                && impacts.contains("0 assembled"),
            "blocking fit must not conceal the changed started stile: {impacts}"
        );
        assert!(
            impacts.contains("Before") && impacts.contains("After"),
            "show old/new physical work: {impacts}"
        );
        h.click("preview.apply"); // Disabled input must be inert.
        assert_eq!(
            h.app.session.project(),
            &before,
            "no shrinking, neighbor shifts, or invalid acceptance"
        );
        h.click("preview.cancel");
        assert_eq!(h.app.session.project(), &before);
    }
}

#[test]
fn long_owner_review_has_fixed_actions_autosaves_and_reopens_without_browsing_mutations() {
    for size in SIZES {
        let mut p = fixture();
        // Enough real owners to require vertical scrolling at either size.
        let template = p.cabinet("b").unwrap().2.clone();
        p.rooms[0].runs[0].length = n("1200");
        p.rooms[0].width = n("1200");
        for i in 2..14 {
            let mut c = template.clone();
            c.id = format!("owner-{i}");
            c.name = format!(
                "Physical cabinet {i} with a long supplier description for the walnut library installation"
            );
            c.offset = n("12") + n("60") * i;
            // Preset fronts have identities too; these fixtures use open bays.
            c.sections = Cabinet::preset(CabinetKind::Upper, "Open bay").sections;
            c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
            p.rooms[0].runs[0].cabinets.push(c);
        }
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        let disk = std::fs::read(&h.path).unwrap();
        for _ in 0..2 {
            open(&mut h);
            let key = "finish.review.row.owner-13.cabinet.left";
            let text = text_at(&mut h, key);
            assert!(
                text.contains(&before.cabinet("owner-13").unwrap().2.name),
                "full physical owner name remains accessible in the row: {text}"
            );
            let row = control(&h, key);
            let view = control(&h, "finish.review.viewport");
            assert!(
                row.left() >= view.left() - 1. && row.right() <= view.right() + 1.,
                "long-name rows wrap inside the viewport"
            );
            assert_fixed_actions(&mut h);
            h.click("preview.cancel");
            assert_eq!(h.app.session.project(), &before);
            assert_eq!(std::fs::read(&h.path).unwrap(), disk);
        }
        open(&mut h);
        h.click("preview.apply");
        assert_eq!(h.app.session.project().revision, before.revision + 1);
        let saved = h.saved();
        assert_eq!(&saved, h.app.session.project());
        assert!(saved.finish_panels.as_ref().unwrap().enabled);
        let accepted_parts = h.app.session.design().parts.clone();
        let mut reopened = Harness::new(size, saved.clone());
        assert_eq!(reopened.app.session.design().parts, accepted_parts);
        for _ in 0..2 {
            open(&mut reopened);
            assert_fixed_actions(&mut reopened);
            reopened.click("preview.cancel");
            assert_eq!(reopened.app.session.project(), &saved);
            assert_eq!(reopened.app.session.design().parts, accepted_parts);
        }
    }
}
