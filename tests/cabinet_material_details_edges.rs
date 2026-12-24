#![cfg(feature = "gui")]
#[path = "support/type_plywood.rs"]
mod fixture;
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::{self, Event, Modifiers, Vec2};
use input::Harness;
use sawdraft::{
    construction::{MaterialRole, PlywoodSource},
    model::PlywoodChoice,
};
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

#[test]
fn explicit_role_inherit_clears_imported_direct_pin() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut f = fixture::fixture();
        f.project
            .cabinet_mut(&f.floor)
            .unwrap()
            .plywood_context
            .insert(
                MaterialRole::Back,
                PlywoodChoice::MaterialId("oak-14".into()),
            );
        let mut h = Harness::new(size, f.project);
        click(&mut h, &format!("drawing.{}", f.floor));
        let before = h.app.session.project().clone();
        click(&mut h, "details.plywood.customize");
        click(&mut h, "details.plywood.parts");
        assert!(picker_text(&mut h, "details.plywood.back").contains("Custom: Catalog sheet"));
        assert_eq!(h.app.session.project(), &before);
        for key in [
            "details.plywood.back",
            "details.plywood.back.option.inherit",
            "details.plywood.apply",
        ] {
            click(&mut h, key);
        }
        let p = h.app.session.project();
        assert!(
            !p.cabinet(&f.floor)
                .unwrap()
                .2
                .plywood_context
                .contains_key(&MaterialRole::Back)
        );
        let view = p.construction(p.cabinet(&f.floor).unwrap().2).unwrap();
        assert_eq!(view.family_id(MaterialRole::Back), Some("birch"));
        assert_eq!(
            view.material_source(MaterialRole::Back),
            PlywoodSource::Project
        );
    }
}
#[test]
fn details_repairs_exclude_other_logical_owners() {
    let mut f = fixture::fixture();
    for stock in &mut f.project.stocks {
        stock.price_cents = Some(6500);
    }
    f.project.cabinet_mut("upper").unwrap().plywood_general_id = Some("oak".into());
    f.project.stocks.retain(|s| s.material_id != "oak-34");
    let mut h = Harness::new(Vec2::new(1000., 700.), f.project);
    click(&mut h, "drawing.upper");
    let start = std::time::Instant::now();
    while !h
        .app
        .widget_rects
        .contains_key("plywood.repair.offer.oak-34")
    {
        h.settle();
        assert!(start.elapsed().as_secs() < 15);
        std::thread::yield_now();
    }
    click(&mut h, &format!("drawing.{}", f.floor));
    h.settle();
    assert!(
        !h.app
            .widget_rects
            .contains_key("plywood.repair.offer.oak-34")
    );
}

// Observe only clipped paint inside the selector, without opening its popup.
fn picker_text(h: &mut Harness, key: &str) -> String {
    h.settle();
    for _ in 0..40 {
        let rect = h.app.widget_rects[key];
        let viewport = h
            .app
            .widget_rects
            .get("details.plywood.viewport")
            .or_else(|| h.app.widget_rects.get("details.viewport"))
            .copied()
            .unwrap();
        if viewport.contains_rect(rect) {
            break;
        }
        h.frame(vec![
            Event::PointerMoved(viewport.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if rect.top() < viewport.top() {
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
    let rect = h.app.widget_rects[key];
    fn collect(shape: &egui::Shape, rect: egui::Rect, text: &mut String) {
        match shape {
            egui::Shape::Text(t) if rect.contains(t.pos) => text.push_str(t.galley.text()),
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
        collect(&s.shape, rect.intersect(s.clip_rect), &mut text);
    }
    text
}

#[test]
fn selected_member_pins_display_resolved_custom_choice_without_saving() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        for choice in [
            PlywoodChoice::MaterialId("oak-14".into()),
            PlywoodChoice::FamilyId("oak".into()),
        ] {
            let mut f = fixture::fixture();
            let member = fixture::modules(&f.project, &f.floor)
                .into_iter()
                .find(|id| id != &f.floor)
                .unwrap();
            f.project
                .cabinet_mut(&member)
                .unwrap()
                .plywood_context
                .insert(MaterialRole::Back, choice.clone());
            let before = f.project.clone();
            let mut h = Harness::new(size, f.project);
            h.app.cabinet_id = Some(member.clone());
            h.app.selected = member.clone();
            click(&mut h, "details.plywood.customize");
            click(&mut h, "details.plywood.parts");
            let expected = match choice {
                PlywoodChoice::MaterialId(_) => "Custom: Catalog sheet",
                _ => "oak",
            };
            assert!(picker_text(&mut h, "details.plywood.back").contains(expected));
            assert_eq!(h.app.session.project(), &before);
            for key in [
                "details.plywood.back",
                "details.plywood.back.option.inherit",
            ] {
                click(&mut h, key);
            }
            assert!(picker_text(&mut h, "details.plywood.back").contains("Inherit"));
            assert_eq!(h.app.session.project(), &before);
            click(&mut h, "details.plywood.cancel");
            assert_eq!(h.app.session.project(), &before);
            click(&mut h, "details.plywood.customize");
            click(&mut h, "details.plywood.parts");
            assert!(picker_text(&mut h, "details.plywood.back").contains(expected));
            click(&mut h, "details.plywood.back");
            click(&mut h, "details.plywood.back.option.inherit");
            click(&mut h, "details.plywood.apply");
            let p = h.app.session.project();
            assert_eq!(
                p.construction(p.cabinet(&member).unwrap().2)
                    .unwrap()
                    .material_source(MaterialRole::Back),
                PlywoodSource::Project
            );
            assert_eq!(
                p.cabinet("support").unwrap().2,
                before.cabinet("support").unwrap().2
            );
        }
    }
}

#[test]
fn general_and_role_choices_remain_distinct_through_draft_reset_and_cancel() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let mut f = fixture::fixture();
        let root = f.project.cabinet_mut(&f.floor).unwrap();
        root.plywood_general_id = Some("walnut".into());
        root.plywood_context
            .insert(MaterialRole::Case, PlywoodChoice::FamilyId("oak".into()));
        let before = f.project.clone();
        let mut h = Harness::new(size, f.project);
        click(&mut h, &format!("drawing.{}", f.floor));
        click(&mut h, "details.plywood.customize");
        click(&mut h, "details.plywood.parts");
        assert_eq!(picker_text(&mut h, "details.plywood.general"), "walnut");
        assert_eq!(picker_text(&mut h, "details.plywood.case"), "oak");
        assert_eq!(picker_text(&mut h, "details.plywood.back"), "Inherit");
        assert_eq!(
            picker_text(&mut h, "details.plywood.back.effective"),
            "walnut"
        );
        click(&mut h, "details.plywood.reset");
        assert_eq!(picker_text(&mut h, "details.plywood.general"), "Inherit");
        assert_eq!(picker_text(&mut h, "details.plywood.case"), "Inherit");
        assert_eq!(h.app.session.project(), &before);
        click(&mut h, "details.plywood.cancel");
        click(&mut h, "details.plywood.customize");
        click(&mut h, "details.plywood.parts");
        assert_eq!(picker_text(&mut h, "details.plywood.general"), "walnut");
        assert_eq!(picker_text(&mut h, "details.plywood.case"), "oak");
        assert_eq!(picker_text(&mut h, "details.plywood.back"), "Inherit");
        assert_eq!(h.app.session.project(), &before);
    }
}

#[test]
fn root_general_masks_member_role_pins_in_picker_and_effective_result() {
    for choice in [
        PlywoodChoice::FamilyId("oak".into()),
        PlywoodChoice::MaterialId("oak-14".into()),
    ] {
        let mut f = fixture::fixture();
        let member = fixture::modules(&f.project, &f.floor)
            .into_iter()
            .find(|id| id != &f.floor)
            .unwrap();
        f.project.cabinet_mut(&f.floor).unwrap().plywood_general_id = Some("walnut".into());
        f.project
            .cabinet_mut(&member)
            .unwrap()
            .plywood_context
            .insert(MaterialRole::Back, choice);
        let before = f.project.clone();
        let mut h = Harness::new(Vec2::new(1000., 700.), f.project);
        h.app.cabinet_id = Some(member.clone());
        h.app.selected = member;
        click(&mut h, "details.plywood.customize");
        click(&mut h, "details.plywood.parts");
        assert_eq!(picker_text(&mut h, "details.plywood.general"), "walnut");
        assert_eq!(picker_text(&mut h, "details.plywood.back"), "Inherit");
        assert_eq!(
            picker_text(&mut h, "details.plywood.back.effective"),
            "walnut"
        );
        click(&mut h, "details.plywood.cancel");
        assert_eq!(h.app.session.project(), &before);
    }
}
