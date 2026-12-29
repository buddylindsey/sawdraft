//! Issue #57 acceptance. Colors below are diagnostic swatches, not species guesses.
//! Proposed UI observation keys: catalog.family.appearance (optional hex text),
//! material.<id>.appearance, material.<id>.appearance.{apply,cancel}.
//! Empty text means absent metadata. No new domain API is required.
#![cfg(feature = "gui")]
#[path = "support/plywood_catalog_ui.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{self, Color32, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    application::Session, construction::MaterialRole, defaults, drawing, model::*, persistence,
    project_work, ui::DesignerApp,
};
use serde_json::{Value, json};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
const RED: &str = "#C04030";
const BLUE: &str = "#3050C0";
const WALNUT: &str = "#76543B";

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    // Clear optional built-in appearance so this is also an old/custom catalog fixture.
    let mut data = serde_json::to_value(&p).unwrap();
    for m in data["materials"].as_array_mut().unwrap() {
        m.as_object_mut().unwrap().remove("appearance");
    }
    p = serde_json::from_value(data).unwrap();
    let mut run = Run::new("Mixed woods", RunKind::Wall);
    run.id = "wall".into();
    let mut closed = Cabinet::preset(CabinetKind::Base, "Shaker custom stock");
    closed.id = "closed".into();
    closed.sections[0].fronts = vec![Front::new(FrontKind::Drawer), Front::new(FrontKind::Door)];
    closed.sections[0].fronts[0].height = Some(l("8"));
    let mut open = Cabinet::preset(CabinetKind::Upper, "Long custom open shelving description");
    open.id = "open".into();
    open.offset = l("40");
    open.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    open.sections[0].shelves = vec![Shelf {
        id: "visible-shelf".into(),
        kind: ShelfKind::Fixed,
        elevation: l("18"),
        depth: l("10"),
    }];
    run.cabinets = vec![closed, open];
    p.rooms[0].runs = vec![run];
    p.plywood_families = ["a", "b"]
        .into_iter()
        .map(|id| PlywoodFamily {
            id: id.into(),
            name: format!("Custom {id}"),
            variants: vec![
                PlywoodVariant {
                    nominal_thickness: l("3/4"),
                    material_id: "ply34".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("1/4"),
                    material_id: "ply14".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("1/2"),
                    material_id: "mdf12".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("5/8"),
                    material_id: "drawer58".into(),
                },
            ],
            appearance: Some(PlywoodAppearance {
                color: if id == "a" { RED } else { BLUE }.into(),
            }),
        })
        .collect();
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("a".into()),
        ..Default::default()
    });
    p
}

fn material_color(p: &Project, id: &str, color: &str) -> Project {
    let mut data = serde_json::to_value(p).unwrap();
    let m = data["materials"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|m| m["id"] == id)
        .unwrap();
    m["appearance"] = json!({"color": color});
    serde_json::from_value(data)
        .expect("Material must accept optional illustrative appearance metadata")
}

// Sample actual native painter fills/texture tints, ignoring outlines and text.
// This deliberately allows the renderer's existing shading and grain treatment.
fn fill_at(shape: &egui::Shape, point: Pos2, result: &mut Option<Color32>) {
    match shape {
        egui::Shape::Vec(shapes) => {
            for s in shapes {
                fill_at(s, point, result);
            }
        }
        egui::Shape::Rect(r) if r.rect.contains(point) && r.fill.a() > 0 => *result = Some(r.fill),
        egui::Shape::Mesh(m) if m.calc_bounds().contains(point) => {
            if let Some(v) = m.vertices.first() {
                *result = Some(v.color);
            }
        }
        _ => {}
    }
}

// [drawer center, door center, door stile, open back, shelf].
fn render(p: &Project, size: Vec2) -> [Color32; 5] {
    let mut app = DesignerApp::new(p.clone(), None);
    app.session.path = None;
    let before = app.session.project().clone();
    let design = serde_json::to_value(app.session.design()).unwrap();
    let ctx = egui::Context::default();
    let mut output = None;
    for _ in 0..8 {
        output = Some(ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            },
            |ctx| app.show(ctx),
        ));
    }
    let output = output.unwrap();
    assert!(
        output.textures_delta.set.is_empty(),
        "repaints must reuse loaded visual resources"
    );
    let mut points = Vec::new();
    let c = app.session.project().cabinet("closed").unwrap().2;
    let rect = app.widget_rects["drawing.closed"];
    let scale = rect.width() / 36.; // fixture width is independently specified as 36 inches
    let (_, run, _) = app.session.project().cabinet("closed").unwrap();
    let base = sawdraft::placement::base_height(run, c).inches() as f32;
    let profile = app.session.project().profile(c).unwrap();
    for front in &c.sections[0].fronts {
        let o = app
            .session
            .design()
            .openings
            .iter()
            .find(|o| o.front_id == front.id)
            .unwrap();
        let x = rect.left() + (o.x - profile.overlay).inches() as f32 * scale;
        let y = rect.bottom() - (base + (o.z + o.height + profile.overlay).inches() as f32) * scale;
        let center = Pos2::new(
            x + o.front_width.inches() as f32 * scale / 2.,
            y + o.front_height.inches() as f32 * scale / 2.,
        );
        points.push(center);
        if front.kind == FrontKind::Door {
            points.push(Pos2::new(
                x + profile.front_frame_width.inches() as f32 * scale / 2.,
                y + o.front_height.inches() as f32 * scale / 4.,
            ));
        }
    }
    let rect = app.widget_rects["drawing.open"];
    let scale = rect.width() / 36.;
    points.push(Pos2::new(
        rect.center().x,
        rect.top() + rect.height() * 0.25,
    ));
    let shelf = app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "open" && p.role == "shelf")
        .expect("fixture must generate a visible shelf");
    points.push(Pos2::new(
        rect.center().x,
        rect.bottom()
            - (shelf.origin[2].inches() as f32 + shelf.thickness.inches() as f32 / 2.) * scale,
    ));
    let colors: Vec<_> = points
        .into_iter()
        .map(|point| {
            assert!(
                Rect::from_min_size(Pos2::ZERO, size).contains(point),
                "probe must be on screen: {point:?}"
            );
            let mut result = None;
            for s in &output.shapes {
                if s.clip_rect.contains(point) {
                    fill_at(&s.shape, point, &mut result);
                }
            }
            result.expect("visible wood must have a fill")
        })
        .collect();
    assert_eq!(app.session.project(), &before, "rendering is read-only");
    assert_eq!(serde_json::to_value(app.session.design()).unwrap(), design);
    colors.try_into().unwrap()
}

fn dominant(c: Color32, channel: usize) -> bool {
    let rgb = [c.r(), c.g(), c.b()];
    (0..3)
        .filter(|i| *i != channel)
        .all(|i| rgb[channel] > rgb[i])
}

#[test]
fn selected_family_precedence_safe_defaults_and_unresolved_appearance() {
    let p = fixture();
    let a = render(&p, SIZES[0]);
    let mut b = p.clone();
    b.plywood_defaults.as_mut().unwrap().general = Some("b".into());
    let blue = render(&b, SIZES[0]);
    assert_ne!(
        a[1], blue[1],
        "selected family appearance must change the rendered door panel"
    );
    assert!(dominant(a[1], 0) && dominant(blue[1], 2));
    assert_eq!(
        a[2], blue[2],
        "plywood must never automatically recolor hardwood"
    );
    b.plywood_families.reverse();
    assert_eq!(
        render(&b, SIZES[0]),
        blue,
        "ambiguous membership must use the selected family, not catalog order"
    );
    // Physical material overrides the selected family, even when shared by families.
    let physical = material_color(&b, "ply14", RED);
    assert_eq!(render(&physical, SIZES[0])[1], a[1]);
    // Direct references must never reverse-search family membership.
    b.cabinet_mut("closed").unwrap().plywood_context.insert(
        MaterialRole::DoorPanel,
        PlywoodChoice::MaterialId("ply14".into()),
    );
    let direct = render(&b, SIZES[0])[1];
    b.plywood_families.clear();
    b.plywood_defaults = None;
    assert_eq!(render(&b, SIZES[0])[1], direct);
    for name in ["Walnut", "Birch maple oak", "Unidentified custom stock"] {
        for m in &mut b.materials {
            m.name = name.into();
        }
        assert_eq!(render(&b, SIZES[0])[1], direct, "no species-name inference");
    }
    let mut invalid = fixture();
    invalid.plywood_families[0]
        .appearance
        .as_mut()
        .unwrap()
        .color = "old arbitrary color string".into();
    let encoded = serde_json::to_string(&invalid).unwrap();
    persistence::parse_project(&encoded).expect("old arbitrary family colors remain loadable");
    invalid.plywood_families[0].appearance = None;
    let fallback = render(&invalid, SIZES[0]);
    invalid.plywood_families[0].appearance = Some(PlywoodAppearance {
        color: "not-a-color".into(),
    });
    assert_eq!(render(&invalid, SIZES[0]), fallback);
    let invalid_material = material_color(&invalid, "ply14", "#XYZ");
    assert_eq!(render(&invalid_material, SIZES[0])[1], fallback[1]);
    let mut unresolved = fixture();
    unresolved.plywood_families[0].variants.clear();
    let s = Session::new(unresolved.clone());
    assert!(!s.design().unresolved_plywood.is_empty());
    assert!(s.design().parts.iter().any(|p| !p.ready));
    assert!(
        dominant(render(&unresolved, SIZES[0])[1], 0),
        "missing variants retain illustrative family appearance without becoming ready"
    );
}

#[test]
fn actual_elevation_keeps_shelves_shaker_panels_and_hardwood_independent() {
    for size in SIZES {
        let p = fixture();
        let baseline = render(&p, size);
        let mut mixed = p.clone();
        mixed
            .cabinet_mut("closed")
            .unwrap()
            .plywood_context
            .insert(MaterialRole::DoorPanel, PlywoodChoice::FamilyId("b".into()));
        let changed = render(&mixed, size);
        assert_ne!(
            changed[1], baseline[1],
            "door center must consume its effective plywood appearance"
        );
        assert_eq!(changed[0], baseline[0], "drawer panel has its own role");
        assert_eq!(
            changed[2], baseline[2],
            "Shaker hardwood stile stays independent"
        );
        assert_eq!(&changed[3..], &baseline[3..]);
        let mut drawer_choice = mixed.clone();
        drawer_choice
            .cabinet_mut("closed")
            .unwrap()
            .plywood_context
            .insert(
                MaterialRole::DrawerPanel,
                PlywoodChoice::FamilyId("b".into()),
            );
        let drawer = render(&drawer_choice, size);
        assert_ne!(
            drawer[0], changed[0],
            "drawer center consumes its own effective plywood appearance"
        );
        assert_eq!(&drawer[1..], &changed[1..]);
        mixed
            .cabinet_mut("open")
            .unwrap()
            .plywood_context
            .insert(MaterialRole::Case, PlywoodChoice::FamilyId("b".into()));
        let shelf = render(&mixed, size);
        assert_ne!(
            shelf[4], changed[4],
            "visible shelves use effective case plywood"
        );
        assert_eq!(shelf[3], changed[3], "back remains independently selected");
        mixed
            .cabinet_mut("open")
            .unwrap()
            .plywood_context
            .insert(MaterialRole::Back, PlywoodChoice::FamilyId("b".into()));
        let back = render(&mixed, size);
        assert_ne!(back[3], shelf[3]);
        assert_eq!(back[4], shelf[4]);
        let frame_id = p
            .construction(p.cabinet("closed").unwrap().2)
            .unwrap()
            .material_id(MaterialRole::Frame)
            .to_owned();
        let hardwood = render(&material_color(&mixed, &frame_id, "#30C050"), size);
        assert!(
            dominant(hardwood[2], 1),
            "independent physical hardwood appearance reaches the stile"
        );
        assert_eq!(hardwood[0], back[0]);
        assert_eq!(hardwood[1], back[1]);
        let coordinated = material_color(&material_color(&p, "ply14", WALNUT), &frame_id, WALNUT);
        let wood = render(&coordinated, size);
        // Shading can differ; the coordinated walnut hue must remain warm on both roles.
        for c in &wood[..3] {
            assert!(c.r() > c.g() && c.g() > c.b());
        }
    }
}

fn facts(s: &Session) -> Value {
    json!([
        s.project().progress,
        s.project().build_history,
        s.project().material_records,
        s.project().workshop_handoff,
        s.project().stocks
    ])
}

#[test]
fn appearance_apply_cancel_history_and_portable_documents_preserve_physical_facts() {
    let mut s = Session::new(fixture());
    let ready = s
        .design()
        .parts
        .iter()
        .find(|p| p.ready)
        .unwrap()
        .id
        .clone();
    s.record_part_quantities(&ready, 1, 1).unwrap();
    // A supplier sheet is independently specified as 48 x 96 x 3/4 inches.
    let basis = SupplyBasis::Sheet {
        material_id: "ply34".into(),
        thickness: l("3/4"),
        width: l("48"),
        length: l("96"),
    };
    s.record_material(MaterialRecord {
        id: "receipt".into(),
        scope_id: s.project().id.clone(),
        basis,
        available_quantity: 0.,
        ordered_quantity: 2.,
        received_quantity: 1.,
        source: "Supplier receipt".into(),
        recorded_revision: 0,
    })
    .unwrap();
    s.record_handoff().unwrap();
    // A 36-inch case with two 3/4-inch sides has a 34 1/2-inch fixed shelf.
    // The requested shelf depth is 10 inches; no adjustable-shelf clearance applies.
    let shelf = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "open" && p.role == "shelf")
        .unwrap();
    assert_eq!(
        (
            shelf.finished_width,
            shelf.finished_length,
            shelf.thickness,
            shelf.quantity
        ),
        (l("34 1/2"), l("10"), l("3/4"), 1)
    );
    let before = s.project().clone();
    let design = serde_json::to_value(s.design()).unwrap();
    let physical = facts(&s);
    let basis = project_work::source_basis(s.project());
    let print = drawing::scene_svg(&drawing::elevation_scene(
        s.project(),
        s.design(),
        "wall",
        0,
        None,
        true,
    ));
    let candidate = material_color(s.project(), "ply14", WALNUT);
    let preview = s.preview_project(candidate.clone());
    assert_eq!(s.project(), &before);
    drop(preview); // Cancel
    assert_eq!(s.project(), &before);
    s.apply(s.preview_project(candidate)).unwrap();
    for step in 0..3 {
        assert_eq!(
            serde_json::to_value(s.design()).unwrap(),
            design,
            "geometry, machining, hardware quantities and readiness are appearance-independent"
        );
        assert_eq!(facts(&s), physical);
        assert_eq!(
            project_work::source_basis(s.project()),
            basis,
            "appearance must not stale fabrication/handoff/approval evidence"
        );
        assert_eq!(
            drawing::scene_svg(&drawing::elevation_scene(
                s.project(),
                s.design(),
                "wall",
                0,
                None,
                true
            )),
            print,
            "fabrication elevations stay monochrome"
        );
        if step == 0 {
            assert!(s.undo());
            assert_eq!(s.project().materials, before.materials);
        }
        if step == 1 {
            assert!(s.redo());
            assert_eq!(
                serde_json::to_value(s.project().material("ply14").unwrap()).unwrap()["appearance"],
                json!({"color": WALNUT})
            );
        }
    }
    let path = std::env::temp_dir().join(format!("appearance-{}.json", uuid::Uuid::new_v4()));
    s.save_as(&path).unwrap();
    assert_eq!(persistence::load_project(&path).unwrap(), *s.project());
    std::fs::remove_file(path).unwrap();
    let doc = persistence::cabinet_document(s.project(), "closed").unwrap();
    let doc = persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap();
    let encoded = serde_json::to_value(&doc).unwrap();
    let mut frozen = encoded.clone();
    frozen["format_version"] = json!(12);
    frozen["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    assert!(
        persistence::parse_cabinet(&frozen.to_string()).is_err(),
        "frozen cabinet v12 must reject Material.appearance"
    );
    for m in frozen["materials"].as_array_mut().unwrap() {
        m.as_object_mut().unwrap().remove("appearance");
    }
    persistence::parse_cabinet(&frozen.to_string())
        .expect("previous cabinet schema remains supported without new metadata");
    let material = encoded["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "ply14")
        .unwrap();
    assert_eq!(material["appearance"], json!({"color": WALNUT}));
    assert!(
        s.project().format_version > 22 && doc.format_version > 12,
        "new optional fields need versioned schemas"
    );
    let mut destination = Session::new(fixture());
    let room = destination.project().rooms[0].id.clone();
    let preview = destination
        .preview_import(&serde_json::to_string(&doc).unwrap(), &room, "wall")
        .unwrap();
    destination.apply(preview).unwrap();
    let imported = destination.project().rooms[0].runs[0]
        .cabinets
        .last()
        .unwrap();
    let id = destination
        .project()
        .construction(imported)
        .unwrap()
        .material_id(MaterialRole::DoorPanel);
    assert_eq!(
        serde_json::to_value(destination.project().material(id).unwrap()).unwrap()["appearance"],
        json!({"color": WALNUT})
    );
    // Optional absence stays sparse, and old schemas must not acquire the new field.
    let mut old = serde_json::to_value(&before).unwrap();
    old["format_version"] = json!(22);
    persistence::parse_project(&old.to_string()).unwrap();
    old["materials"][0]["appearance"] = json!({"color": WALNUT});
    assert!(persistence::parse_project(&old.to_string()).is_err());
    let plain = serde_json::to_value(&before).unwrap();
    assert!(
        plain["materials"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m.get("appearance").is_none())
    );
}

fn reveal_material(h: &mut support::Harness, key: &str) {
    for _ in 0..40 {
        h.settle();
        let target = *h
            .app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("Missing illustrative material control: {key}"));
        let view = h.app.widget_rects["setup.viewport"];
        if view.contains(target.center()) {
            return;
        }
        h.frame(vec![
            egui::Event::PointerMoved(view.center()),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if target.center().y < view.top() {
                        160.
                    } else {
                        -160.
                    },
                ),
                modifiers: egui::Modifiers::NONE,
            },
        ]);
    }
    panic!("Illustrative material control is unreachable: {key}");
}

#[test]
fn actual_catalog_color_controls_buffer_apply_cancel_and_clear_at_both_sizes() {
    for size in SIZES {
        let mut h = support::Harness::new(size, 1);
        let before = h.app.session.project().clone();
        h.open();
        h.select("family-00");
        assert_eq!(
            h.app.session.project(),
            &before,
            "browsing is mutation-free"
        );
        h.edit("catalog.family.appearance", WALNUT);
        assert_eq!(
            h.app.session.project(),
            &before,
            "color editing remains a draft"
        );
        assert_eq!(h.saved(), before);
        h.click("catalog.family.cancel");
        assert_eq!(h.app.session.project(), &before);
        h.select("family-00");
        h.edit("catalog.family.appearance", WALNUT);
        assert!(
            h.settle().to_lowercase().contains("illustrative"),
            "explain that color is illustrative"
        );
        h.click("catalog.family.apply");
        assert_eq!(
            h.saved().plywood_families[0]
                .appearance
                .as_ref()
                .unwrap()
                .color,
            WALNUT
        );
        assert!(h.app.session.undo());
        assert_eq!(
            h.app.session.project().plywood_families,
            before.plywood_families
        );
        assert!(h.app.session.redo());
        h.click("catalog.family.cancel");
        h.select("family-00");
        h.edit("catalog.family.appearance", "");
        h.click("catalog.family.apply");
        assert!(h.saved().plywood_families[0].appearance.is_none());
        h.click("catalog.family.cancel");
        // The initial Material details selection follows the construction's case material.
        let id = h.app.session.project().profiles[0].case_material.clone();
        let key = format!("material.{id}.appearance");
        // Family is collapsed, so the material controls must remain reachable at 1000x700.
        reveal_material(&mut h, &key);
        h.edit(&key, BLUE);
        let accepted = h.app.session.project().clone();
        assert_eq!(
            serde_json::to_value(accepted.material(&id).unwrap())
                .unwrap()
                .get("appearance"),
            serde_json::to_value(before.material(&id).unwrap())
                .unwrap()
                .get("appearance")
        );
        reveal_material(&mut h, &format!("{key}.cancel"));
        h.click(&format!("{key}.cancel"));
        assert_eq!(h.app.session.project(), &accepted);
        reveal_material(&mut h, &key);
        h.edit(&key, BLUE);
        reveal_material(&mut h, &format!("{key}.apply"));
        h.click(&format!("{key}.apply"));
        assert_eq!(
            serde_json::to_value(h.saved().material(&id).unwrap()).unwrap()["appearance"],
            json!({"color": BLUE})
        );
        assert!(h.app.session.undo());
        assert_eq!(h.app.session.project().materials, accepted.materials);
        assert!(h.app.session.redo());
        reveal_material(&mut h, &key);
        h.edit(&key, "");
        reveal_material(&mut h, &format!("{key}.apply"));
        h.click(&format!("{key}.apply"));
        assert!(
            serde_json::to_value(h.saved().material(&id).unwrap())
                .unwrap()
                .get("appearance")
                .is_none()
        );
        assert_eq!(h.app.session.project().rooms, before.rooms);
        assert_eq!(h.app.session.project().profiles, before.profiles);
        assert_eq!(h.app.session.project().stocks, before.stocks);
    }
}
