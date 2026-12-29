//! #91 actual-input contract. New observation keys must belong to real widgets:
//! details.finish.edit opens the buffered face editor; .apply/.cancel act on it.
//! details.finish.<cabinet|base>.<face>.<auto|cover|uncovered> select a mode.
//! The corresponding .effective label shows the stored mode AND covered/uncovered
//! result (including Auto's explanation); details.finish.errors shows fit errors.
//! Controls use the existing details.viewport (or details.finish.viewport).
//! No new domain API is required: use the landed Session candidate/apply seam.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
#[path = "support/type_plywood.rs"]
mod logical;

use eframe::egui::{self, Event, Modifiers, Rect, Vec2};
use input::Harness;
use sawdraft::{application::Session, defaults, layout, measure::Length, model::*, placement};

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
    let material = p.materials.iter_mut().find(|m| m.id == "ply14").unwrap();
    material.nominal = "1/4".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    let mut run = Run::new("Coverage input wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("240");
    run.fitting_allowance = Length::ZERO;
    run.auto_upper_height = false;
    run.platform.enabled = false;
    for (id, x) in [("a", "12"), ("b", "42")] {
        let mut c = Cabinet::preset(
            CabinetKind::Upper,
            &format!(
                "{id} library cabinet with a deliberately long supplier description and physical owner label"
            ),
        );
        c.id = id.into();
        c.offset = n(x);
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.surfaces.back = Surface::Unfinished;
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: n("1/8"),
    });
    p
}
fn rect(h: &Harness, key: &str) -> Rect {
    *h.app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing Cabinet Details coverage control: {key}"))
}
fn reach(h: &mut Harness, key: &str) -> Rect {
    for _ in 0..50 {
        h.settle();
        let target = rect(h, key);
        let view = h
            .app
            .widget_rects
            .get("details.finish.viewport")
            .or_else(|| h.app.widget_rects.get("details.viewport"))
            .copied();
        let screen = Rect::from_min_size(egui::Pos2::ZERO, h.size);
        if screen.contains_rect(target) && view.is_none_or(|v| v.contains(target.center())) {
            return target;
        }
        let view = view.expect("Details must expose its real scroll viewport");
        h.frame(vec![
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if target.center().y < view.top() {
                        160.
                    } else {
                        -160.
                    },
                ),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    panic!("Coverage control unreachable by scrolling: {key}");
}
fn click(h: &mut Harness, key: &str) {
    reach(h, key);
    h.click(key);
}
fn select(h: &mut Harness, id: &str) {
    h.click(&format!("drawing.{id}"));
    assert_eq!(h.app.cabinet_id.as_deref(), Some(id));
}
fn edit(h: &mut Harness) {
    click(h, "details.finish.edit");
}
fn choose(h: &mut Harness, target: &str, face: &str, mode: &str) {
    click(h, &format!("details.finish.{target}.{face}.{mode}"));
}
fn apply(h: &mut Harness) {
    click(h, "details.finish.apply");
}
fn cancel(h: &mut Harness) {
    click(h, "details.finish.cancel");
}
fn text_at(h: &mut Harness, key: &str) -> String {
    let area = reach(h, key);
    fn collect(s: &egui::Shape, area: Rect, text: &mut String) {
        match s {
            egui::Shape::Text(t)
                if area.intersects(Rect::from_min_size(t.pos, t.galley.size())) =>
            {
                text.push_str(t.galley.text());
                text.push(' ');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, area, text);
                }
            }
            _ => (),
        }
    }
    let mut text = String::new();
    for s in &h.shapes {
        collect(&s.shape, area, &mut text);
    }
    text.to_lowercase()
}
fn effective(h: &mut Harness, target: &str, face: &str, mode: &str, covered: bool) {
    let text = text_at(h, &format!("details.finish.{target}.{face}.effective"));
    assert!(text.contains(mode), "stored choice must be visible: {text}");
    assert!(
        text.split(|c: char| !c.is_alphabetic())
            .any(|word| word == if covered { "covered" } else { "uncovered" }),
        "effective result must be visible: {text}"
    );
    if mode == "auto" {
        assert!(
            text.contains("expos")
                || text.contains("hidden")
                || text.contains("contact")
                || text.contains("front"),
            "Auto must explain its structural suggestion: {text}"
        );
    }
}
fn skin(h: &Harness, owner: &str, face: &str, base: bool, present: bool) {
    let id = if base {
        format!("{owner}/platform/{owner}/finish-{face}")
    } else {
        format!("{owner}/finish-{face}")
    };
    let parts: Vec<_> = h
        .app
        .session
        .design()
        .parts
        .iter()
        .filter(|p| p.id == id)
        .collect();
    assert_eq!(parts.len(), usize::from(present), "effective covering {id}");
    if let Some(p) = parts.first() {
        assert_eq!(p.quantity, 1);
        assert_eq!(p.thickness, n("1/4"));
        assert_eq!(p.material_id, "ply14");
        assert_eq!(p.width - p.finished_width, n("1/4"));
        assert_eq!(p.length - p.finished_length, n("1/4"));
    }
}
fn face_mode(h: &Harness, id: &str, face: &str) -> FinishFaceMode {
    let settings = h
        .app
        .session
        .project()
        .cabinet(id)
        .unwrap()
        .2
        .finish_panels
        .as_ref();
    settings.map_or(FinishFaceMode::Auto, |s| match face {
        "left" => s.faces.left,
        "right" => s.faces.right,
        "back" => s.faces.back,
        _ => unreachable!(),
    })
}
fn move_neighbor(h: &mut Harness, x: &str) {
    select(h, "b");
    if !h.app.widget_rects.contains_key("cabinet.offset") {
        click(h, "cabinet.more");
    }
    reach(h, "cabinet.offset");
    h.edit("cabinet.offset", x);
    assert_eq!(h.app.session.project().cabinet("b").unwrap().2.offset, n(x));
}

#[test]
fn overrides_follow_actual_neighbor_edits_and_return_to_auto() {
    for size in SIZES {
        let mut h = Harness::new(size, fixture());
        skin(&h, "a", "right", false, false);
        skin(&h, "a", "left", false, true);
        select(&mut h, "a");
        edit(&mut h);
        effective(&mut h, "cabinet", "right", "auto", false);
        let before = h.app.session.project().clone();
        choose(&mut h, "cabinet", "right", "cover");
        effective(&mut h, "cabinet", "right", "cover", true);
        // A hidden face really has contact here: Cover overrides the suggestion,
        // but must not bypass fit. Move the neighbor before accepting this skin.
        let errors = text_at(&mut h, "details.finish.errors");
        assert!(
            !errors.trim().is_empty(),
            "touching-neighbor fit must be surfaced"
        );
        apply(&mut h);
        assert_eq!(h.app.session.project(), &before);
        cancel(&mut h);
        edit(&mut h);
        choose(&mut h, "cabinet", "left", "uncovered");
        effective(&mut h, "cabinet", "left", "leave uncovered", false);
        assert_eq!(h.app.session.project(), &before, "choice stays buffered");
        apply(&mut h);
        move_neighbor(&mut h, "60");
        skin(&h, "a", "left", false, false);
        skin(&h, "a", "right", false, true);
        select(&mut h, "a");
        edit(&mut h);
        choose(&mut h, "cabinet", "right", "cover");
        apply(&mut h);
        move_neighbor(&mut h, "84");
        assert_eq!(face_mode(&h, "a", "right"), FinishFaceMode::Cover);
        assert_eq!(face_mode(&h, "a", "left"), FinishFaceMode::LeaveUncovered);
        select(&mut h, "a");
        edit(&mut h);
        choose(&mut h, "cabinet", "left", "auto");
        choose(&mut h, "cabinet", "right", "auto");
        effective(&mut h, "cabinet", "left", "auto", true);
        apply(&mut h);
        move_neighbor(&mut h, "42");
        skin(&h, "a", "right", false, false);
        skin(&h, "a", "left", false, true);
        assert_eq!(face_mode(&h, "a", "right"), FinishFaceMode::Auto);
        let p = h
            .app
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.id == "a/finish-left")
            .unwrap();
        // 24 3/4 depth minus 3/4 frame, full 30 high; 1/8 trim per edge.
        assert_eq!((p.finished_width, p.finished_length), (n("24"), n("30")));
        assert_eq!((p.width, p.length), (n("24 1/4"), n("30 1/4")));
    }
}

#[test]
fn backs_and_each_independent_base_face_use_the_physical_owner() {
    for size in SIZES {
        for applicability in ["base", "upper", "disabled", "missing"] {
            let mut p = fixture();
            p.cabinet_mut("b").unwrap().offset = n("90");
            p.cabinet_mut("a").unwrap().kind = if applicability == "upper" {
                CabinetKind::Upper
            } else {
                CabinetKind::Base
            };
            p.rooms[0].runs[0].platform.enabled = true;
            layout::materialize_platforms(&mut p);
            if applicability == "disabled" {
                p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0]
                    .platform
                    .enabled = false;
            } else if applicability == "missing" {
                p.rooms[0].runs[0].platform_spans = Some(vec![]);
            }
            let mut h = Harness::new(size, p);
            let b = h.app.session.project().cabinet("b").unwrap().2.clone();
            select(&mut h, "a");
            edit(&mut h);
            choose(&mut h, "cabinet", "back", "uncovered");
            let has_base = applicability == "base";
            for face in ["front", "left", "right", "back"] {
                if has_base {
                    choose(&mut h, "base", face, "uncovered");
                } else {
                    for mode in ["auto", "cover", "uncovered"] {
                        assert!(
                            !h.app
                                .widget_rects
                                .contains_key(&format!("details.finish.base.{face}.{mode}")),
                            "{applicability} must not invent a kick owner"
                        );
                    }
                }
            }
            apply(&mut h);
            skin(&h, "a", "back", false, false);
            if has_base {
                // Exercise every base face independently, including Auto and Cover.
                for face in ["front", "left", "right", "back"] {
                    edit(&mut h);
                    choose(&mut h, "base", face, "cover");
                    effective(&mut h, "base", face, "cover", true);
                    apply(&mut h);
                    for other in ["front", "left", "right", "back"] {
                        skin(&h, "a", other, true, other == face);
                    }
                    skin(&h, "a", "back", false, false);
                    edit(&mut h);
                    choose(&mut h, "base", face, "auto");
                    apply(&mut h);
                    skin(&h, "a", face, true, true);
                    edit(&mut h);
                    choose(&mut h, "base", face, "uncovered");
                    apply(&mut h);
                }
                edit(&mut h);
                choose(&mut h, "cabinet", "back", "cover");
                apply(&mut h);
                skin(&h, "a", "back", false, true);
                skin(&h, "a", "back", true, false);
            } else {
                assert!(
                    !h.app
                        .session
                        .design()
                        .parts
                        .iter()
                        .any(|p| p.cabinet_id == "a" && p.role == "kick-finish-panel")
                );
            }
            assert_eq!(h.app.session.project().cabinet("b").unwrap().2, &b);
            let saved = h.saved();
            let reopened = Harness::new(size, saved.clone());
            assert_eq!(reopened.app.session.project(), &saved);
            assert_eq!(
                reopened.app.session.design().parts,
                h.app.session.design().parts
            );
            if has_base {
                let modes = &saved
                    .cabinet("a")
                    .unwrap()
                    .2
                    .finish_panels
                    .as_ref()
                    .unwrap()
                    .base_faces;
                for mode in [modes.front, modes.left, modes.right, modes.back] {
                    assert_eq!(mode, FinishFaceMode::LeaveUncovered);
                }
            }
        }
        // Material has a logical owner, but face modes belong to selected boxes.
        let f = logical::fixture();
        let mut p = f.project;
        p.finish_panels = fixture().finish_panels;
        for c in p
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .flat_map(|r| &mut r.cabinets)
        {
            c.finish_panels = Some(CabinetFinishPanels {
                faces: FinishPanelFaces {
                    left: FinishFaceMode::LeaveUncovered,
                    right: FinishFaceMode::LeaveUncovered,
                    back: FinishFaceMode::LeaveUncovered,
                },
                base_faces: FinishBaseFaces {
                    front: FinishFaceMode::LeaveUncovered,
                    left: FinishFaceMode::LeaveUncovered,
                    right: FinishFaceMode::LeaveUncovered,
                    back: FinishFaceMode::LeaveUncovered,
                },
                ..Default::default()
            });
        }
        let member = logical::modules(&p, &f.floor)
            .into_iter()
            .find(|id| *id != f.floor)
            .unwrap();
        let mut h = Harness::new(size, p);
        // Same established selection seam as cabinet_material_details for a module.
        h.app.cabinet_id = Some(member.clone());
        h.app.selected = member.clone();
        let before = h.app.session.project().clone();
        edit(&mut h);
        choose(&mut h, "cabinet", "back", "cover");
        apply(&mut h);
        assert_eq!(face_mode(&h, &member, "back"), FinishFaceMode::Cover);
        for c in before
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .filter(|c| c.id != member)
        {
            assert_eq!(
                h.app.session.project().cabinet(&c.id).unwrap().2,
                c,
                "member face edit must not fan out to logical root or support"
            );
        }
        assert_eq!(
            h.app
                .session
                .project()
                .cabinet(&member)
                .unwrap()
                .2
                .finish_panels
                .as_ref()
                .unwrap()
                .material,
            before
                .cabinet(&member)
                .unwrap()
                .2
                .finish_panels
                .as_ref()
                .unwrap()
                .material
        );
    }
}

#[test]
fn invalid_fit_and_started_work_cancel_undo_preserve_accepted_modes() {
    for size in SIZES {
        let mut p = fixture();
        p.rooms[0].runs[0].cabinets.retain(|c| c.id == "a");
        p.rooms[0].runs[0].length = n("42 1/8");
        p.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                right: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            ..Default::default()
        });
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        let parts = h.app.session.design().parts.clone();
        let disk = std::fs::read(&h.path).unwrap();
        select(&mut h, "a");
        edit(&mut h);
        choose(&mut h, "cabinet", "right", "cover");
        let errors = text_at(&mut h, "details.finish.errors");
        assert!(
            errors.contains("wall")
                && (errors.contains("fit")
                    || errors.contains("beyond")
                    || errors.contains("exceed")),
            "actionable wall fit error: {errors}"
        );
        apply(&mut h);
        assert_eq!(
            h.app.session.project(),
            &before,
            "1/8 spare cannot fit a 1/4 skin"
        );
        cancel(&mut h);
        assert_eq!(h.app.session.design().parts, parts);
        assert_eq!(std::fs::read(&h.path).unwrap(), disk);
        assert!(
            !h.app.session.undo(),
            "rejection and cancel consume no undo step"
        );
        h.app
            .session
            .record_part_quantities("a/finish-left", 1, 0)
            .unwrap();
        h.app.session.save_as(&h.path).unwrap();
        let before = h.app.session.project().clone();
        edit(&mut h);
        choose(&mut h, "cabinet", "left", "uncovered");
        apply(&mut h);
        let review = h.settle().to_lowercase();
        assert!(
            h.app.widget_rects.contains_key("preview.cancel"),
            "started finish removal requires physical review: {review}"
        );
        assert_eq!(h.app.session.project(), &before);
        h.click("preview.cancel");
        assert_eq!(h.saved(), before);
        edit(&mut h);
        choose(&mut h, "cabinet", "left", "uncovered");
        apply(&mut h);
        h.click("preview.apply");
        skin(&h, "a", "left", false, false);
        assert_eq!(face_mode(&h, "a", "right"), FinishFaceMode::LeaveUncovered);
        assert_eq!(h.app.session.project().progress, before.progress);
        let after = h.saved();
        assert!(h.app.session.undo());
        assert_eq!(h.app.session.project().rooms, before.rooms);
        skin(&h, "a", "left", false, true);
        assert!(h.app.session.redo());
        assert_eq!(h.app.session.project().rooms, after.rooms);
        assert_eq!(h.app.session.project().progress, before.progress);
    }
}

#[test]
fn repeated_details_edits_reopen_and_browse_without_mutating_or_leaking_drafts() {
    for size in SIZES {
        let mut p = fixture();
        p.cabinet_mut("b").unwrap().offset = n("90");
        let mut h = Harness::new(size, p);
        for _ in 0..2 {
            let before = h.app.session.project().clone();
            let disk = std::fs::read(&h.path).unwrap();
            select(&mut h, "a");
            edit(&mut h);
            for face in ["left", "right", "back"] {
                effective(&mut h, "cabinet", face, "auto", true);
                for mode in ["auto", "cover", "uncovered"] {
                    let key = format!("details.finish.cabinet.{face}.{mode}");
                    let r = reach(&mut h, &key);
                    let view = rect(&h, "details.viewport");
                    assert!(
                        r.left() >= view.left() - 1. && r.right() <= view.right() + 1.,
                        "long labels must fit horizontally: {key}"
                    );
                }
            }
            choose(&mut h, "cabinet", "left", "uncovered");
            cancel(&mut h);
            assert_eq!(h.saved(), before);
            assert_eq!(std::fs::read(&h.path).unwrap(), disk);
        }
        select(&mut h, "a");
        edit(&mut h);
        choose(&mut h, "cabinet", "left", "uncovered");
        select(&mut h, "b");
        edit(&mut h);
        choose(&mut h, "cabinet", "back", "uncovered");
        apply(&mut h);
        assert_eq!(
            face_mode(&h, "a", "left"),
            FinishFaceMode::Auto,
            "switching owners must not accept or leak the old draft"
        );
        for (face, mode) in [
            ("left", "uncovered"),
            ("right", "cover"),
            ("back", "uncovered"),
        ] {
            select(&mut h, "a");
            edit(&mut h);
            choose(&mut h, "cabinet", face, mode);
            apply(&mut h);
        }
        let saved = h.saved();
        let parts = h.app.session.design().parts.clone();
        let reopened =
            Session::open_copy_owned(&h.path, &h.path.with_extension("reopened.json"), false)
                .unwrap();
        assert_eq!(reopened.project(), &saved);
        assert_eq!(reopened.design().parts, parts);
        let reopened_project = reopened.project().clone();
        let copy_path = reopened.path.clone().unwrap();
        drop(reopened);
        std::fs::remove_file(copy_path).unwrap();
        let mut reopened = Harness::new(size, reopened_project);
        let disk = std::fs::read(&reopened.path).unwrap();
        select(&mut reopened, "a");
        edit(&mut reopened);
        effective(&mut reopened, "cabinet", "left", "leave uncovered", false);
        effective(&mut reopened, "cabinet", "right", "cover", true);
        effective(&mut reopened, "cabinet", "back", "leave uncovered", false);
        cancel(&mut reopened);
        skin(&reopened, "a", "left", false, false);
        skin(&reopened, "a", "right", false, true);
        skin(&reopened, "a", "back", false, false);
        assert_eq!(reopened.saved(), saved);
        assert_eq!(std::fs::read(&reopened.path).unwrap(), disk);
        assert_eq!(reopened.app.session.design().parts, parts);
        let (_, run, c) = saved.cabinet("a").unwrap();
        assert_eq!(placement::envelope(&saved, run, c).width, n("30 1/4"));
    }
}
