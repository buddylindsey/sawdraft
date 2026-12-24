//! #60 actual-input contract. New observation keys on real Details controls:
//! details.plywood.{customize,reset,parts,apply,cancel};
//! details.plywood.{general,case,back,drawer,drawer_bottom,door_panel,drawer_panel}
//! are family combos using #59's .option.<id>/.option.inherit and .options.
//! Each role has .effective/.source labels; general labels are visible collapsed.
//! `reset` is whole Use default (a draft until Apply); role option.inherit resets
//! only that role. Whole general replacement clears exceptions. Parts is a
//! disclosure available while customizing. Repairs use #59's plywood.repair.*
//! keys directly in Details, and open the working catalog/stock editor.
//! These keys only observe widgets; all edits below use pointer/key events.
#![cfg(feature = "gui")]
#[path = "support/type_plywood.rs"]
mod fixture;
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::{self, Event, Modifiers, Rect, Vec2};
use fixture::{assert_role, modules};
use input::Harness;
use sawdraft::{
    bookcase,
    construction::{MaterialRole, PlywoodSource},
    model::*,
};
const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

fn click(h: &mut Harness, key: &str) {
    h.settle();
    // Details scrolls independently of Project settings. Popups use their own
    // viewport in the existing harness. Never move/resize controls to click.
    if (key.starts_with("details.plywood.") && !key.contains(".option."))
        || (key.starts_with("plywood.repair.")
            && !h.app.widget_rects.contains_key("setup.viewport"))
    {
        for _ in 0..40 {
            let target = *h
                .app
                .widget_rects
                .get(key)
                .unwrap_or_else(|| panic!("Missing cabinet material control: {key}"));
            let view = h
                .app
                .widget_rects
                .get("details.plywood.viewport")
                .or_else(|| h.app.widget_rects.get("details.viewport"))
                .copied()
                .unwrap();
            if view.contains(target.center()) {
                break;
            }
            h.frame(vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if target.center().y < view.top() {
                            150.
                        } else {
                            -150.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            h.settle();
        }
    }
    h.click(key);
}
fn select(h: &mut Harness, id: &str) {
    click(h, &format!("drawing.{id}"));
}
fn customize(h: &mut Harness) {
    click(h, "details.plywood.customize");
}
fn choose(h: &mut Harness, role: &str, family: &str) {
    let key = format!("details.plywood.{role}");
    click(h, &key);
    click(h, &format!("{key}.option.{family}"));
}
fn apply(h: &mut Harness) {
    click(h, "details.plywood.apply");
}
fn text_at(h: &mut Harness, key: &str) -> String {
    click(h, key); // reveal a clipped label with actual scroll input
    let rect = h.app.widget_rects[key];
    fn collect(s: &egui::Shape, rect: Rect, out: &mut String) {
        match s {
            egui::Shape::Text(t)
                if rect.intersects(Rect::from_min_size(t.pos, t.galley.size())) =>
            {
                out.push_str(t.galley.text());
                out.push(' ');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, rect, out);
                }
            }
            _ => {}
        }
    }
    let mut out = String::new();
    for s in &h.shapes {
        collect(&s.shape, rect, &mut out);
    }
    out.to_lowercase()
}
// Read editable content through actual Select All / Copy input rather than
// combining paint text from the drawing behind the settings window.
fn input_value(h: &mut Harness, key: &str) -> String {
    click(h, key);
    h.frame(vec![Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    let output = h.ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, h.size)),
            events: vec![Event::Copy],
            ..Default::default()
        },
        |ctx| h.app.show(ctx),
    );
    output
        .platform_output
        .commands
        .into_iter()
        .find_map(|command| {
            if let egui::OutputCommand::CopyText(text) = command {
                Some(text)
            } else {
                None
            }
        })
        .expect("focused material input must provide its actual copied value")
}
fn source(h: &mut Harness, role: &str, expected: &str) {
    let text = text_at(h, &format!("details.plywood.{role}.source"));
    assert!(
        text.contains(expected),
        "{role} must show {expected} provenance: {text}"
    );
}
fn base_project() -> fixture::Fixture {
    let mut f = fixture::fixture();
    // Make all prices known so repair cases below isolate one missing fact.
    for stock in &mut f.project.stocks {
        stock.price_cents = Some(6500);
    }
    f.project.plywood_type_defaults.insert(
        PlywoodCabinetType::Bookcase,
        PlywoodDefaults {
            general: Some("walnut".into()),
            ..Default::default()
        },
    );
    f
}
fn accept_project(h: &mut Harness, p: Project) {
    let preview = h.app.session.preview_project(p);
    h.app.session.apply(preview).unwrap();
}

#[test]
fn details_browsing_and_cancel_preserve_sparse_imports_at_both_sizes() {
    for size in SIZES {
        for imported in [false, true] {
            let f = base_project();
            let mut p = f.project;
            if imported {
                p.cabinet_mut(&f.floor).unwrap().plywood_context.insert(
                    MaterialRole::Back,
                    PlywoodChoice::MaterialId("oak-14".into()),
                );
            }
            let mut h = Harness::new(size, p);
            let before = h.app.session.project().clone();
            select(&mut h, &f.floor);
            assert!(text_at(&mut h, "details.plywood.general.effective").contains("walnut"));
            source(&mut h, "general", "bookcase");
            assert!(
                !h.app
                    .widget_rects
                    .contains_key("details.plywood.drawer_bottom"),
                "role matrix must be optional, not expanded on initial selection"
            );
            for _ in 0..2 {
                customize(&mut h);
                click(&mut h, "details.plywood.parts");
                source(&mut h, "case", "bookcase");
                source(&mut h, "back", if imported { "custom" } else { "bookcase" });
                choose(&mut h, "back", "maple");
                assert_eq!(
                    h.app.session.project(),
                    &before,
                    "selection is only a draft"
                );
                click(&mut h, "details.plywood.cancel");
                assert_eq!(
                    h.saved(),
                    before,
                    "browsing/cancel must not create pins, revisions or saves"
                );
            }
            assert!(
                !h.app.session.undo(),
                "cancel must not consume an undo step"
            );
        }
        // Old compatible files need no optional plywood setup to use Details.
        let f = base_project();
        let mut p = f.project;
        p.plywood_defaults = None;
        p.plywood_type_defaults.clear();
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        select(&mut h, "doors");
        assert!(
            !text_at(&mut h, "details.plywood.general.effective")
                .trim()
                .is_empty()
        );
        customize(&mut h);
        click(&mut h, "details.plywood.cancel");
        assert_eq!(h.saved(), before);
    }
}

#[test]
fn back_only_and_distinct_drawer_panel_choices_preserve_live_inheritance() {
    for size in SIZES {
        let f = base_project();
        let mut h = Harness::new(size, f.project);
        let before = h.app.session.project().clone();
        select(&mut h, &f.floor);
        customize(&mut h);
        click(&mut h, "details.plywood.parts");
        choose(&mut h, "back", "oak");
        apply(&mut h);
        let mut next = h.app.session.project().clone();
        next.plywood_type_defaults
            .get_mut(&PlywoodCabinetType::Bookcase)
            .unwrap()
            .general = Some("maple".into());
        accept_project(&mut h, next);
        for id in modules(h.app.session.project(), &f.floor) {
            assert_role(&h.app.session, &id, MaterialRole::Case, "maple-34");
            assert_role(&h.app.session, &id, MaterialRole::Back, "oak-14");
        }
        source(&mut h, "general", "bookcase");
        customize(&mut h);
        click(&mut h, "details.plywood.parts");
        source(&mut h, "case", "bookcase");
        source(&mut h, "back", "custom");
        choose(&mut h, "back", "inherit");
        apply(&mut h);
        assert_role(&h.app.session, &f.floor, MaterialRole::Back, "maple-14");
        assert!(
            h.app
                .session
                .project()
                .cabinet(&f.floor)
                .unwrap()
                .2
                .plywood_context
                .is_empty()
        );
        // Distinct engine roles must remain independently addressable even when
        // visually grouped. A general choice followed by roles refines general.
        select(&mut h, "drawers");
        customize(&mut h);
        choose(&mut h, "general", "walnut");
        click(&mut h, "details.plywood.parts");
        for (key, family) in [
            ("drawer", "oak"),
            ("drawer_bottom", "maple"),
            ("drawer_panel", "birch"),
            ("door_panel", "oak"),
        ] {
            choose(&mut h, key, family);
        }
        apply(&mut h);
        let p = h.app.session.project();
        let view = p.construction(p.cabinet("drawers").unwrap().2).unwrap();
        for (r, family) in [
            (MaterialRole::Case, "walnut"),
            (MaterialRole::Back, "walnut"),
            (MaterialRole::Drawer, "oak"),
            (MaterialRole::DrawerBottom, "maple"),
            (MaterialRole::DrawerPanel, "birch"),
            (MaterialRole::DoorPanel, "oak"),
        ] {
            assert_eq!(view.family_id(r), Some(family));
            assert_eq!(view.material_source(r), PlywoodSource::Cabinet);
        }
        assert_role(&h.app.session, "drawers", MaterialRole::Drawer, "oak-58");
        assert_role(
            &h.app.session,
            "drawers",
            MaterialRole::DrawerBottom,
            "maple-14",
        );
        let old = before
            .construction(before.cabinet("drawers").unwrap().2)
            .unwrap();
        assert_eq!(
            view.material_id(MaterialRole::Frame),
            old.material_id(MaterialRole::Frame)
        );
        assert_eq!(p.profiles, before.profiles);
        assert_eq!(h.saved(), *h.app.session.project());
    }
}

#[test]
fn whole_member_customization_reset_and_regeneration_keep_support_separate() {
    for size in SIZES {
        let f = base_project();
        let mut p = f.project;
        let member = modules(&p, &f.floor)
            .into_iter()
            .find(|id| id != &f.floor)
            .unwrap();
        p.cabinet_mut(&member).unwrap().plywood_context.insert(
            MaterialRole::Back,
            PlywoodChoice::MaterialId("oak-14".into()),
        );
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        // Fixture selection represents a member selected by other navigation;
        // Customize and every material edit still go through actual input.
        h.app.cabinet_id = Some(member.clone());
        h.app.selected = member;
        customize(&mut h);
        choose(&mut h, "general", "maple");
        apply(&mut h);
        let mut next = h.app.session.project().clone();
        next.rooms[0].ceiling = l("210");
        let next = bookcase::configure(
            &next,
            &f.floor,
            l("30"),
            l("12"),
            Some(l("200")),
            None,
            false,
        )
        .unwrap();
        let next = bookcase::split(&next, &f.floor).unwrap();
        accept_project(&mut h, next);
        let ids = modules(h.app.session.project(), &f.floor);
        assert!(ids.len() > 2, "fixture must generate additional modules");
        for id in &ids {
            assert_role(&h.app.session, id, MaterialRole::Case, "maple-34");
            assert_role(&h.app.session, id, MaterialRole::Back, "maple-14");
            assert!(
                h.app
                    .session
                    .project()
                    .cabinet(id)
                    .unwrap()
                    .2
                    .plywood_context
                    .is_empty(),
                "whole replacement clears imported role pins"
            );
            if id != &f.floor {
                assert!(
                    h.app
                        .session
                        .project()
                        .cabinet(id)
                        .unwrap()
                        .2
                        .plywood_general_id
                        .is_none()
                );
            }
        }
        select(&mut h, &f.floor);
        click(&mut h, "details.plywood.reset");
        apply(&mut h);
        for id in &ids {
            assert_role(&h.app.session, id, MaterialRole::Case, "walnut-34");
            assert_role(&h.app.session, id, MaterialRole::Back, "walnut-14");
        }
        source(&mut h, "general", "bookcase");
        select(&mut h, &f.supported);
        customize(&mut h);
        choose(&mut h, "general", "oak");
        apply(&mut h);
        for id in modules(h.app.session.project(), &f.supported) {
            assert_role(&h.app.session, &id, MaterialRole::Case, "oak-34");
        }
        assert_eq!(
            h.app.session.project().cabinet("support").unwrap().2,
            before.cabinet("support").unwrap().2
        );
        assert_role(&h.app.session, "support", MaterialRole::Case, "birch-34");
        assert_role(&h.app.session, "upper", MaterialRole::Case, "birch-34");
        assert_eq!(h.app.session.project().profiles, before.profiles);
        assert_eq!(h.saved(), *h.app.session.project());
    }
}

#[test]
fn stale_selection_draft_rebases_and_started_work_requires_cancellable_review() {
    let f = base_project();
    let mut h = Harness::new(SIZES[0], f.project);
    let part = h
        .app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "doors" && p.role == "case-side")
        .unwrap()
        .clone();
    h.app
        .session
        .record_part_quantities(&part.id, 1, 1)
        .unwrap();
    h.app.session.record_handoff().unwrap();
    select(&mut h, "doors");
    customize(&mut h);
    choose(&mut h, "general", "walnut");
    // Catalog repair accepted while a sparse selection draft remains open.
    let mut repaired = h.app.session.project().clone();
    repaired
        .stocks
        .iter_mut()
        .find(|s| s.id == "stock-walnut-34")
        .unwrap()
        .price_cents = Some(9876);
    repaired.cabinet_mut("upper").unwrap().name = "Unrelated accepted rename".into();
    accept_project(&mut h, repaired);
    let current = h.app.session.project().clone();
    apply(&mut h);
    assert!(
        h.app.widget_rects.contains_key("preview.cancel"),
        "material changes to started parts require physical-work review"
    );
    assert_eq!(h.app.session.project(), &current);
    let review = h.settle().to_lowercase();
    assert!(
        review.contains(&part.name.to_lowercase()),
        "review must identify the started part: {review}"
    );
    click(&mut h, "preview.cancel");
    assert_eq!(h.saved(), current);
    customize(&mut h);
    choose(&mut h, "general", "walnut");
    apply(&mut h);
    click(&mut h, "preview.apply");
    let after = h.saved();
    assert_role(&h.app.session, "doors", MaterialRole::Case, "walnut-34");
    assert_eq!(
        after.stocks, current.stocks,
        "stale draft must not discard a catalog repair"
    );
    assert_eq!(
        after.cabinet("upper").unwrap().2,
        current.cabinet("upper").unwrap().2
    );
    assert_eq!(after.progress, current.progress);
    assert_eq!(after.workshop_handoff, current.workshop_handoff);
    assert_eq!(after.material_records, current.material_records);
    let changed = h
        .app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.id == part.id)
        .unwrap();
    assert_eq!(
        (
            changed.quantity,
            changed.finished_width,
            changed.finished_length
        ),
        (part.quantity, part.finished_width, part.finished_length)
    );
    assert!(h.app.session.undo());
    assert_eq!(h.app.session.project().rooms, current.rooms);
    assert_eq!(h.app.session.project().stocks, current.stocks);
    assert!(h.app.session.redo());
    assert_eq!(h.app.session.project().rooms, after.rooms);
    assert_eq!(h.app.session.project().progress, current.progress);
    // A second stale draft actually accepted must also rebase, not merely cancel.
    select(&mut h, "upper");
    customize(&mut h);
    choose(&mut h, "general", "oak");
    let mut next = h.app.session.project().clone();
    next.stocks
        .iter_mut()
        .find(|s| s.id == "stock-oak-34")
        .unwrap()
        .price_cents = Some(12345);
    accept_project(&mut h, next);
    apply(&mut h);
    assert_role(&h.app.session, "upper", MaterialRole::Case, "oak-34");
    assert_eq!(
        h.app
            .session
            .project()
            .stocks
            .iter()
            .find(|s| s.id == "stock-oak-34")
            .unwrap()
            .price_cents,
        Some(12345)
    );
}

#[test]
fn details_repairs_open_exact_variant_offer_price_and_unknown_nominal_choices() {
    for problem in ["variant", "offer", "price", "unknown"] {
        let f = base_project();
        let mut p = f.project;
        p.cabinet_mut("upper").unwrap().plywood_general_id = Some("oak".into());
        if matches!(problem, "variant" | "unknown") {
            p.plywood_families
                .iter_mut()
                .find(|f| f.id == "oak")
                .unwrap()
                .variants
                .retain(|v| v.nominal_thickness != l("3/4"));
        }
        if problem == "unknown" {
            let mut material = p.material("ply34").unwrap().clone();
            material.id = "unknown-nominal".into();
            material.nominal = "supplier did not specify".into();
            let mut profile = p.profile(p.cabinet("upper").unwrap().2).unwrap().clone();
            profile.case_material = material.id.clone();
            p.materials.push(material);
            p.cabinet_mut("upper").unwrap().profile_override = Some(profile);
        }
        if problem == "offer" {
            p.stocks.retain(|s| s.material_id != "oak-34");
        }
        if problem == "price" {
            p.stocks
                .iter_mut()
                .find(|s| s.id == "stock-oak-34")
                .unwrap()
                .price_cents = None;
        }
        let mut h = Harness::new(SIZES[0], p);
        let before = h.app.session.project().clone();
        select(&mut h, "upper");
        // This guard fails promptly while Details has no material entry point.
        assert!(
            h.app.widget_rects.contains_key("details.plywood.customize"),
            "Missing cabinet material control: details.plywood.customize"
        );
        let key = match problem {
            "variant" => "plywood.repair.variant.oak.case",
            "offer" => "plywood.repair.offer.oak-34",
            "price" => "plywood.repair.price.stock-oak-34",
            _ => "plywood.repair.choose.case",
        };
        let start = std::time::Instant::now();
        while !h.app.widget_rects.contains_key(key) {
            h.settle();
            assert!(
                start.elapsed().as_secs() < 15,
                "Missing Details repair: {key}"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if problem == "unknown" {
            let text = h.settle().to_lowercase();
            assert!(
                text.contains("nominal")
                    && (text.contains("unknown")
                        || text.contains("unspecified")
                        || text.contains("not known"))
            );
            assert!(
                !h.app
                    .widget_rects
                    .contains_key("plywood.repair.variant.oak.case")
            );
        }
        click(&mut h, key);
        assert_eq!(
            h.saved(),
            before,
            "navigation must not create records or accept material choices"
        );
        match problem {
            "variant" => {
                assert!(text_at(&mut h, "catalog.family.name").contains("oak"));
                assert_eq!(
                    input_value(&mut h, "catalog.variant.3.nominal")
                        .trim()
                        .parse::<sawdraft::measure::Length>()
                        .unwrap(),
                    l("3/4")
                );
                h.click("catalog.variant.3.material");
                h.click("catalog.variant.3.material.oak-34");
                h.edit("catalog.variant.3.actual", "3/4");
                h.click("catalog.family.apply");
                assert!(
                    h.app
                        .session
                        .project()
                        .plywood_families
                        .iter()
                        .find(|f| f.id == "oak")
                        .unwrap()
                        .variants
                        .iter()
                        .any(|v| v.nominal_thickness == l("3/4") && v.material_id == "oak-34")
                );
            }
            "offer" => {
                h.click("stock.add");
                h.click("stock.apply");
                let new: Vec<_> = h
                    .app
                    .session
                    .project()
                    .stocks
                    .iter()
                    .filter(|s| !before.stocks.iter().any(|old| old.id == s.id))
                    .collect();
                assert_eq!(new.len(), 1);
                assert_eq!(new[0].material_id, "oak-34");
            }
            "price" => {
                assert!(
                    h.app
                        .widget_rects
                        .contains_key("catalog.stock.stock-oak-34.name")
                );
                assert!(h.app.widget_rects.contains_key("price.stock-oak-34.unit"));
            }
            _ => {
                choose(&mut h, "case", "maple");
                // An unknown nominal cannot be invented by switching families.
                // The alternate role picker is usable but remains a draft.
                assert_eq!(h.app.session.project(), &before);
                click(&mut h, "details.plywood.cancel");
                assert_eq!(h.saved(), before);
            }
        }
    }
}
