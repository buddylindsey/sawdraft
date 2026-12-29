//! #89: accepted fitted geometry, native appearance and the compact Plans guide.
//! No new production API: use Session -> ReportSource -> BuildPacket/shared scenes
//! and real egui row clicks. Native/PDF visual evidence is still required; see
//! finish_assembly_presentation_native_walkthrough.md.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;

use eframe::egui::{self, Color32, Event, Modifiers, Pos2, Vec2};
use input::Harness;
use sawdraft::{
    application::{ReportSource, Session},
    build_packet::{self, BuildPacket},
    defaults,
    drawing::{self, Scene, Shape, View},
    measure::Length,
    model::*,
    ui::Destination,
};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn fixture(inset: &str) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = n(inset);
    p.profiles[0].case_inset_right = n(inset);
    // Diagnostic colors distinguish accepted hardwood from case and finish stock.
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .appearance = Some(PlywoodAppearance {
        color: "#C04030".into(),
    });
    let mut material = p.material("ply14").unwrap().clone();
    material.id = "finish-stock".into();
    material.name =
        "Walnut finish plywood with a deliberately long supplier and product description".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    material.nominal = "1/4".into();
    material.appearance = Some(PlywoodAppearance {
        color: "#3050C0".into(),
    });
    p.materials.push(material);
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    stock.id = "finish-offer".into();
    stock.material_id = "finish-stock".into();
    stock.available = None;
    stock.existing = false;
    p.stocks.push(stock);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("finish-stock".into()),
        trim_allowance: n("1/8"),
    });
    let mut run = Run::new("Mixed materials and independent bases", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = true;
    run.platform.height = n("4");
    run.platform.setback = n("4");
    for (id, kind, offset) in [
        ("a", CabinetKind::Upper, "12"),
        ("b", CabinetKind::Base, "60"),
        ("c", CabinetKind::Base, "102"),
    ] {
        let mut c = Cabinet::preset(kind, &format!("{id} long named fitted walnut cabinet"));
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = if kind == CabinetKind::Upper {
            n("30")
        } else {
            n("34")
        };
        c.depth = n("24 3/4"); // 24 inch side + actual 3/4 face frame
        c.mount_height = if kind == CabinetKind::Upper {
            n("54")
        } else {
            Length::ZERO
        };
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p
}

fn accepted(inset: &str) -> ReportSource {
    let mut session = Session::new(fixture(inset));
    let before = session.project().clone();
    let mut next = before.clone();
    next.finish_panels.as_mut().unwrap().enabled = true;
    for id in ["a", "b", "c"] {
        let kick = if id == "a" {
            FinishFaceMode::LeaveUncovered
        } else {
            FinishFaceMode::Cover
        };
        next.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::Cover,
                back: FinishFaceMode::Cover,
            },
            base_faces: FinishBaseFaces {
                front: kick,
                left: kick,
                right: kick,
                back: kick,
            },
            ..Default::default()
        });
    }
    let preview = session.preview_project(next);
    assert_eq!(session.project(), &before);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    session.apply(preview).unwrap();
    session.report_source()
}

fn part<'a>(r: &'a ReportSource, id: &str) -> &'a Part {
    r.design().parts.iter().find(|p| p.id == id).unwrap()
}
fn unchanged(h: &Harness, r: &ReportSource) {
    assert_eq!(
        h.app.session.project(),
        r.project(),
        "browsing must preserve accepted state/revision/progress"
    );
    assert_eq!(
        serde_json::to_value(h.app.session.design()).unwrap(),
        serde_json::to_value(r.design()).unwrap()
    );
}
fn plans(r: &ReportSource, size: Vec2, owner: &str) -> Harness {
    let mut h = Harness::new(size, r.project().clone());
    h.app.destination = Destination::Plans;
    h.app.cabinet_id = Some(owner.into());
    h.settle();
    h
}
fn reveal(h: &mut Harness, key: &str) {
    for _ in 0..45 {
        h.settle();
        let target = *h
            .app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("Missing Plans control: {key}"));
        let view = h.app.widget_rects["workshop.viewport"];
        if view.shrink(3.).contains(target.center()) {
            return;
        }
        h.frame(vec![
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if target.center().y > view.center().y {
                        -120.
                    } else {
                        120.
                    },
                ),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    panic!("Plans control unreachable by scrolling: {key}");
}
fn select_panel(h: &mut Harness, id: &str) {
    let key = format!("plans.part-select.{id}");
    reveal(h, &key);
    h.click(&key);
}
fn all_guide_text(h: &mut Harness) -> String {
    // Collect visible text through actual scrolling, including the stacked narrow layout.
    let view = h.app.widget_rects["workshop.viewport"];
    h.frame(vec![
        Event::PointerMoved(view.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0., 10000.),
            modifiers: Modifiers::NONE,
        },
    ]);
    let mut text = h.settle();
    for _ in 0..12 {
        let view = h.app.widget_rects["workshop.viewport"];
        text.push_str(&h.frame(vec![
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., -180.),
                modifiers: Modifiers::NONE,
            },
        ]));
    }
    text
}

#[test]
fn plans_worked_finish_panel_explicitly_labels_cut_blank_and_fixed_grain() {
    let r = accepted("0");
    let panel = part(&r, "a/finish-left");
    // Independently: 24 x 30 fitted + 1/8 on EACH edge = 24 1/4 x 30 1/4 raw.
    assert_eq!((panel.width, panel.length), (n("24 1/4"), n("30 1/4")));
    assert_eq!(
        (panel.finished_width, panel.finished_length),
        (n("24"), n("30"))
    );
    for size in SIZES {
        let mut h = plans(&r, size, "a");
        select_panel(&mut h, "a/finish-left");
        let text = all_guide_text(&mut h);
        assert!(
            text.contains("Cut blank 24 1/4 in × 30 1/4 in"),
            "finish guide must explicitly label Cut blank 24 1/4 in × 30 1/4 in"
        );
        assert!(text.contains("Grain along length; no rotation"), "{text}");
        for id in ["a/finish-left", "a/finish-right"] {
            assert!(
                text.contains(r.aliases().part(id, 1).unwrap()),
                "grouped face alias lost: {id}"
            );
        }
        assert!(h.app.widget_rects["plans.print"].right() <= size.x);
        unchanged(&h, &r);
    }
}

#[test]
fn plans_unmachined_finish_panel_still_labels_trim_to_finished_size() {
    let r = accepted("0");
    assert!(part(&r, "a/finish-left").machining.is_empty());
    for size in SIZES {
        let mut h = plans(&r, size, "a");
        select_panel(&mut h, "a/finish-left");
        let text = all_guide_text(&mut h);
        assert!(
            text.contains("Trim to 24 in × 30 in"),
            "unmachined finish panel must still say Trim to 24 in × 30 in"
        );
        assert!(!text.contains("Trim to 24 1/4 in × 30 1/4 in"));
        unchanged(&h, &r);
    }
}

fn rect(scene: &Scene, id: &str) -> [f64; 4] {
    scene
        .shapes
        .iter()
        .find_map(|s| match s {
            Shape::Rect {
                id: Some(key),
                x,
                y,
                w,
                h,
                ..
            } if key == id => Some([*x, *y, *w, *h]),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing fitted member {id}"))
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-7, "expected {b}, got {a}");
}

#[test]
fn selected_finish_guide_exposes_top_cap_return_geometry_and_keeps_base_owners_separate() {
    let r = accepted("0");
    let packet = BuildPacket::new(r.project(), r.design(), r.aliases());
    for owner in ["a", "b", "c"] {
        let sheet = packet
            .cabinet_sheets
            .iter()
            .find(|s| s.cabinet.id == owner)
            .unwrap();
        let chunk = sheet.chunks.iter().find(|c| c.title == "Carcass").unwrap();
        let left = format!("{owner}/finish-left");
        let right = format!("{owner}/finish-right");
        let back = format!("{owner}/finish-back");
        let top = build_packet::assembly_preview_scene(chunk, View::Top, &[&left, &right, &back]);
        let [lx, ly, lw, lh] = rect(&top, &left);
        let [rx, ry, rw, rh] = rect(&top, &right);
        let [bx, by, bw, bh] = rect(&top, &back);
        // Source coordinates: sides [-.25,0] / [30,30.25], Y=[0,24];
        // rear cap X=[-.25,30.25], Y=[-.25,0]. Top screen Y reverses Y.
        let scale = lw / 0.25;
        close(lh, 24. * scale);
        close(rw, lw);
        close(rh, lh);
        close(ry, ly);
        close(rx - lx, 30.25 * scale);
        close(bx, lx);
        close(bw, 30.5 * scale);
        close(bh, 0.25 * scale);
        close(by, ly + lh); // actual meeting edge, no decorative gap/explosion
        assert!(
            chunk
                .parts
                .iter()
                .all(|p| p.part.role != "kick-finish-panel")
        );
        if owner != "a" {
            let kick = sheet
                .chunks
                .iter()
                .find(|c| c.title == "Kick plate")
                .unwrap();
            let panels: Vec<_> = kick
                .parts
                .iter()
                .filter(|p| p.part.role == "kick-finish-panel")
                .collect();
            assert_eq!(panels.len(), 4);
            assert!(
                panels
                    .iter()
                    .all(|p| p.part.cabinet_id == owner && p.part.shared_with.is_empty())
            );
            let side = panels
                .iter()
                .find(|p| p.part.id.ends_with("finish-left"))
                .unwrap();
            let front = panels
                .iter()
                .find(|p| p.part.id.ends_with("finish-front"))
                .unwrap();
            let back = panels
                .iter()
                .find(|p| p.part.id.ends_with("finish-back"))
                .unwrap();
            // Front datum 24.75 - finished recess 4 = 20.75. Front cover
            // occupies [20.5,20.75], back [0,.25], side [.25,20.5].
            assert_eq!(
                (side.part.finished_width, side.part.finished_length),
                (n("4"), n("20 1/4"))
            );
            assert_eq!(
                (front.part.finished_width, front.part.finished_length),
                (n("4"), n("30 1/2"))
            );
            let scene = build_packet::assembly_preview_scene(kick, View::Top, &[]);
            let s = rect(&scene, &side.part.id);
            let f = rect(&scene, &front.part.id);
            let b = rect(&scene, &back.part.id);
            close(s[1], f[1] + f[3]);
            close(b[1], s[1] + s[3]);
            close(f[0], s[0]);
            close(b[0], s[0]);
            close(b[2], f[2]);
            close(s[3] / s[2], 20.25 / 0.25);
            assert_eq!(side.part.grain, Grain::AlongLength);
            assert!(!side.part.allow_rotation);
        }
    }
    for size in SIZES {
        let mut h = plans(&r, size, "a");
        select_panel(&mut h, "a/finish-left");
        assert!(
            h.app
                .widget_rects
                .contains_key("plans.assembly.Carcass.Top"),
            "selected cabinet finish needs a Top placement view to expose the rear cap/return joint"
        );
        reveal(&mut h, "plans.assembly.Carcass.Top");
        let text = all_guide_text(&mut h);
        for id in ["a/finish-left", "a/finish-right"] {
            assert!(text.contains(r.aliases().part(id, 1).unwrap()));
        }
        for owner in ["b", "c"] {
            h.click("plans.cabinet.chooser");
            h.click(&format!("plans.cabinet.{owner}"));
            h.click("plans.section.0");
            assert!(
                h.app
                    .widget_rects
                    .contains_key("plans.assembly.Kick plate.Top")
            );
            let text = all_guide_text(&mut h);
            for face in ["front", "left", "right", "back"] {
                let id = format!("{owner}/platform/{owner}/finish-{face}");
                assert!(
                    text.contains(r.aliases().part(&id, 1).unwrap()),
                    "missing independent base face {id}"
                );
            }
        }
        unchanged(&h, &r);
    }
}

fn colored_surface_at(shape: &egui::Shape, point: Pos2, wanted: Color32) -> bool {
    match shape {
        egui::Shape::Vec(v) => v.iter().any(|s| colored_surface_at(s, point, wanted)),
        egui::Shape::Rect(r) => r.fill == wanted && r.rect.contains(point),
        egui::Shape::Mesh(m) => {
            m.calc_bounds().contains(point) && m.vertices.iter().all(|v| v.color == wanted)
        }
        _ => false,
    }
}

#[test]
fn native_fitted_stile_edges_are_painted_without_rescaling_nominal_openings() {
    for (inset, outward) in [("0", 0.25_f32), ("1/4", 0.)] {
        let r = accepted(inset);
        for size in SIZES {
            let mut h = Harness::new(size, r.project().clone());
            h.settle();
            let bounds = h.app.widget_rects["drawing.a"];
            // Native pixel/inch scale is measured from independently unchanged 30-inch height.
            let scale = bounds.height() / 30.;
            let nominal_left = h.app.widget_rects["drawing.b"].center().x - (75. - 12.) * scale;
            // B is symmetric about world X=75; A's nominal left is world X=12.
            // Ignore the selection contour: inspect actual solid wood/texture surfaces.
            let red = Color32::from_rgb(192, 64, 48);
            // Sample inside the outermost 1/4 inch of fitted wood, avoiding
            // floating-point comparisons exactly on a rectangle boundary.
            let edge_sample = if outward > 0. { -outward / 2. } else { 0.125 };
            for x in [
                nominal_left + edge_sample * scale,
                nominal_left + (30. - edge_sample) * scale,
            ] {
                let point = Pos2::new(x, bounds.center().y);
                assert!(
                    h.shapes
                        .iter()
                        .any(|s| s.clip_rect.contains(point)
                            && colored_surface_at(&s.shape, point, red)),
                    "native fitted outer stile must cover its calculated edge, including outward extension at zero inset: inset={inset}, size={size:?}, point={point:?}"
                );
            }
            // Inner stile edges remain X=1.5 and X=28.5: no frame/opening rescale.
            for x in [1.25, 28.75] {
                let point = Pos2::new(nominal_left + x * scale, bounds.center().y);
                assert!(
                    h.shapes
                        .iter()
                        .any(|s| colored_surface_at(&s.shape, point, red))
                );
            }
            for x in [1.75, 28.25] {
                let point = Pos2::new(nominal_left + x * scale, bounds.center().y);
                assert!(
                    !h.shapes
                        .iter()
                        .any(|s| colored_surface_at(&s.shape, point, red)),
                    "outward widening must not paint hardwood into the unchanged opening"
                );
            }
            let blue = Color32::from_rgb(48, 80, 192);
            for owner in ["b", "c"] {
                let base = h.app.widget_rects[&format!("drawing.{owner}")];
                let point = Pos2::new(base.center().x, base.bottom() - 2. * scale);
                assert!(
                    h.shapes.iter().any(|s| s.clip_rect.contains(point)
                        && colored_surface_at(&s.shape, point, blue)),
                    "each independent kick front must use its accepted finish material: {owner}"
                );
                let box_point = Pos2::new(base.center().x, base.bottom() - 6. * scale);
                assert!(
                    !h.shapes
                        .iter()
                        .any(|s| colored_surface_at(&s.shape, box_point, blue)),
                    "kick finish must not fill the cabinet box or invent a visible rear cap"
                );
            }
            unchanged(&h, &r);
        }
    }
}

#[test]
fn elevation_dimensions_use_final_envelope_without_raw_trim_or_nominal_width_substitution() {
    for (inset, fitted) in [("0", "30 1/2"), ("1/4", "30")] {
        let r = accepted(inset);
        let scene = drawing::elevation_scene(r.project(), r.design(), "wall", 0, Some("a"), true);
        assert_eq!(r.project().cabinet("a").unwrap().2.width, n("30"));
        let widths: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Text {
                    measurement: Some(m),
                    ..
                } if m.values == [n(fitted)] => Some(m),
                _ => None,
            })
            .collect();
        assert!(
            !widths.is_empty(),
            "elevation must dimension fitted 30 1/2 in width at zero inset; nominal and raw blank are different envelopes"
        );
        assert!(!scene.shapes.iter().any(
            |s| matches!(s, Shape::Text { measurement: Some(m), .. } if m.values == [n("30 3/4")])
        ));
    }
}
