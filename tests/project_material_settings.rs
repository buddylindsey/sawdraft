//! #59 actual-input acceptance. New widget_rects observation contract:
//! plywood.{project,base,upper,full_height,bookcase}.{general,case,back,...}
//! are family combos, with `.option.<family-id>` and `.option.inherit` options
//! and `.options` popup viewport. `.effective` and `.source` identify the
//! rendered value/provenance labels for each choice. `plywood.summary.bookcase`
//! is the inline impact label; `plywood.{apply,cancel}` are buffered actions.
//! Repair links: plywood.repair.variant.<family>.<role>, .offer.<material>,
//! .price.<stock>; unknown nominal uses plywood.repair.choose.<role> instead.
//! Color swatches append `.picker` to the existing optional hex observation key.
//! New variant fields: catalog.variant.N.create, .name, .grain (combo options
//! .option.any/.option.along_length), .allowance, plus existing nominal/actual.
//! setup.footer observes the settings footer copy.
//! These are observation-only keys on real controls, not new application APIs.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod support;
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use sawdraft::{
    application::{PlywoodBuyingProblem, Session},
    bookcase,
    construction::{MaterialRole, PlywoodSource},
    defaults,
    measure::Length,
    model::*,
    persistence,
};
use support::Harness;

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

fn catalog(p: &mut Project) {
    for family in ["birch", "walnut", "maple"] {
        let mut variants = vec![];
        for (nominal, suffix) in [("3/4", "34"), ("1/4", "14"), ("5/8", "58"), ("1/2", "12")] {
            let mut m = p.material("ply34").unwrap().clone();
            m.id = format!("{family}-{suffix}");
            m.name = format!("{family} measured {nominal}");
            m.nominal = nominal.into();
            m.thickness = l(nominal);
            m.rough_thickness = m.thickness;
            variants.push(PlywoodVariant {
                nominal_thickness: l(nominal),
                material_id: m.id.clone(),
            });
            let mut stock = p
                .stocks
                .iter()
                .find(|s| s.material_id == "ply34")
                .unwrap()
                .clone();
            stock.id = format!("offer-{}", m.id);
            stock.material_id = m.id.clone();
            stock.price_cents = Some(6500);
            p.stocks.push(stock);
            p.materials.push(m);
        }
        p.plywood_families.push(PlywoodFamily {
            id: family.into(),
            name: family.into(),
            variants,
            appearance: None,
        });
    }
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("birch".into()),
        ..Default::default()
    });
}

fn many(partial: bool) -> (Project, Vec<String>) {
    let mut p = defaults::legacy_project();
    catalog(&mut p);
    p.rooms[0].width = l("700");
    p.rooms[0].ceiling = l("108");
    let mut run = Run::new("Fourteen logical bookcases", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("600");
    run.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![run];
    let mut roots = vec![];
    for i in 0..14 {
        let (next, root) =
            bookcase::add(&p, "wall", 0, l(&(i * 40).to_string()), l("30"), None).unwrap();
        p = next;
        roots.push(root);
    }
    for (i, root) in roots.iter().enumerate().skip(12) {
        if partial && i == 12 {
            // Portable/imported direct pin must also be recognized as an exception.
            p.cabinet_mut(root).unwrap().plywood_context.insert(
                MaterialRole::Back,
                PlywoodChoice::MaterialId("birch-14".into()),
            );
        } else {
            p.cabinet_mut(root).unwrap().plywood_general_id = Some("birch".into());
        }
    }
    let s = Session::new(p);
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error),
        "invalid fixture: {:?}",
        s.design().issues
    );
    for root in &roots {
        assert_eq!(
            bookcase::group(s.project(), root)
                .unwrap()
                .2
                .columns
                .iter()
                .flat_map(|c| &c.modules)
                .count(),
            2
        );
    }
    (s.project().clone(), roots)
}

fn small() -> Project {
    let mut p = defaults::legacy_project();
    catalog(&mut p);
    let mut r = Run::new("Repair wall", RunKind::Wall);
    r.id = "wall".into();
    let mut c = Cabinet::preset(CabinetKind::Upper, "Open shelf");
    c.id = "upper".into();
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    r.cabinets = vec![c];
    p.rooms[0].runs = vec![r];
    p
}

fn materials(h: &mut Harness) {
    h.click("file.menu");
    h.click("settings.project");
    h.click("setup.tab.0");
    h.click("settings.material.choices");
}
fn choose(h: &mut Harness, scope: &str, role: &str, family: &str) {
    if role != "general" {
        h.click(&format!("plywood.{scope}.parts"));
    }
    let key = format!("plywood.{scope}.{role}");
    h.click(&key);
    h.click(&format!("{key}.option.{family}"));
}
fn text_at(h: &mut Harness, key: &str) -> String {
    h.settle();
    let rect = *h
        .app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing material settings observation: {key}"));
    fn collect(shape: &egui::Shape, rect: Rect, out: &mut String) {
        match shape {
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
    let mut text = String::new();
    for s in &h.shapes {
        collect(&s.shape, rect, &mut text);
    }
    if text.is_empty() {
        // Reveal clipped labels without imposing a position on inline/footer text.
        h.click(key);
        let rect = h.app.widget_rects[key];
        for shape in &h.shapes {
            collect(&shape.shape, rect, &mut text);
        }
    }
    text.to_lowercase()
}
fn role(p: &Project, id: &str, role: MaterialRole, material: &str, source: PlywoodSource) {
    let v = p.construction(p.cabinet(id).unwrap().2).unwrap();
    assert_eq!(v.material_id(role), material);
    assert_eq!(v.material_source(role), source);
}
fn summary(h: &mut Harness, affected: usize, exceptions: usize) {
    let t = text_at(h, "plywood.summary.bookcase");
    assert!(
        t.contains(&affected.to_string())
            && t.contains(&exceptions.to_string())
            && t.contains("bookcase")
            && (t.contains("custom") || t.contains("exception")),
        "inline logical-owner impact summary: {t}"
    );
}

#[test]
fn project_changes_count_twelve_inheriting_and_two_custom_logical_bookcases() {
    for partial in [false, true] {
        let (p, roots) = many(partial);
        let mut s = Session::new(p.clone());
        let mut candidate = p.clone();
        candidate.plywood_defaults.as_mut().unwrap().general = Some("walnut".into());
        let preview = s.preview_project(candidate);
        assert!(preview.blocking_errors().is_empty());
        let counts = preview.plywood_type_counts(PlywoodCabinetType::Bookcase);
        assert_eq!(
            (counts.affected, counts.exceptions),
            (if partial { 13 } else { 12 }, 2),
            "project-default changes must count custom logical owners, including partial imported pins"
        );
        assert_eq!(s.project(), &p);
        s.apply(preview).unwrap();
        let accepted = s;
        for id in &roots[..12] {
            role(
                accepted.project(),
                id,
                MaterialRole::Case,
                "walnut-34",
                PlywoodSource::Project,
            );
        }
        role(
            accepted.project(),
            &roots[12],
            MaterialRole::Back,
            "birch-14",
            PlywoodSource::Cabinet,
        );
        role(
            accepted.project(),
            &roots[13],
            MaterialRole::Case,
            "birch-34",
            PlywoodSource::Cabinet,
        );
        let noop = accepted
            .preview_project(accepted.project().clone())
            .plywood_type_counts(PlywoodCabinetType::Bookcase);
        assert_eq!((noop.affected, noop.exceptions), (0, 0));
        // A type choice shielding the project change must not inflate either count.
        let mut shielded = accepted.project().clone();
        shielded.plywood_type_defaults.insert(
            PlywoodCabinetType::Bookcase,
            PlywoodDefaults {
                general: Some("maple".into()),
                ..Default::default()
            },
        );
        let shielded = Session::new(shielded);
        let mut next = shielded.project().clone();
        next.plywood_defaults.as_mut().unwrap().general = Some("birch".into());
        let count = shielded
            .preview_project(next)
            .plywood_type_counts(PlywoodCabinetType::Bookcase);
        assert_eq!((count.affected, count.exceptions), (0, 0));
    }
}

#[test]
fn materials_defaults_show_sources_buffer_summary_and_apply_sparse_current_candidate() {
    for size in SIZES {
        let (p, roots) = many(true);
        let mut h = Harness::new(size, p.clone());
        materials(&mut h);
        for scope in ["project", "base", "upper", "full_height", "bookcase"] {
            assert!(
                h.app
                    .widget_rects
                    .contains_key(&format!("plywood.{scope}.general")),
                "Materials must colocate project and all broad-type plywood defaults"
            );
            let control = h.app.widget_rects[&format!("plywood.{scope}.general")];
            assert!(
                h.app.widget_rects["setup.viewport"].contains_rect(control),
                "All five general plywood choices must be visible together: {scope}"
            );
        }
        assert!(text_at(&mut h, "plywood.bookcase.general.effective").contains("birch"));
        assert!(text_at(&mut h, "plywood.bookcase.general.source").contains("project"));
        assert_eq!(h.saved(), p);
        // Background report preparation is allowed. Native audit checks that
        // repaint itself does not synchronously invoke the cut optimizer.
        choose(&mut h, "project", "general", "walnut");
        summary(&mut h, 13, 2);
        assert_eq!(h.app.session.project(), &p);
        assert!(
            !h.app.widget_rects.contains_key("preview.apply"),
            "routine draft choices use inline preview"
        );
        h.click("plywood.cancel");
        assert_eq!(h.saved(), p);
        choose(&mut h, "bookcase", "general", "walnut");
        choose(&mut h, "bookcase", "back", "maple");
        summary(&mut h, 13, 2);
        // Simulate an accepted independent edit while settings have a sparse draft.
        let mut current = h.app.session.project().clone();
        current.name = "Accepted while defaults were open".into();
        h.app
            .session
            .apply(h.app.session.preview_project(current))
            .unwrap();
        h.click("plywood.apply");
        assert!(
            !h.app.widget_rects.contains_key("preview.apply"),
            "routine defaults must not require a second confirmation"
        );
        let accepted = h.saved();
        assert_eq!(accepted.name, "Accepted while defaults were open");
        assert_eq!(accepted.plywood_defaults, p.plywood_defaults);
        assert_eq!(accepted.plywood_type_defaults.len(), 1);
        let d = &accepted.plywood_type_defaults[&PlywoodCabinetType::Bookcase];
        assert_eq!(d.general.as_deref(), Some("walnut"));
        assert_eq!(d.roles.len(), 1);
        assert_eq!(d.roles[&MaterialRole::Back], "maple");
        role(
            &accepted,
            &roots[0],
            MaterialRole::Case,
            "walnut-34",
            PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
        );
        role(
            &accepted,
            &roots[0],
            MaterialRole::Back,
            "maple-14",
            PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
        );
        role(
            &accepted,
            &roots[12],
            MaterialRole::Back,
            "birch-14",
            PlywoodSource::Cabinet,
        );
        assert_eq!(accepted.rooms, p.rooms);
        assert_eq!(accepted.materials, p.materials);
        assert_eq!(accepted.stocks, p.stocks);
        assert_eq!(accepted.profiles, p.profiles);
        choose(&mut h, "bookcase", "back", "inherit");
        h.click("plywood.apply");
        assert!(
            h.saved().plywood_type_defaults[&PlywoodCabinetType::Bookcase]
                .roles
                .is_empty()
        );
        role(
            h.app.session.project(),
            &roots[0],
            MaterialRole::Back,
            "walnut-14",
            PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
        );
        for (scope, kind, family) in [
            ("base", PlywoodCabinetType::Base, "maple"),
            ("upper", PlywoodCabinetType::Upper, "walnut"),
            ("full_height", PlywoodCabinetType::FullHeight, "maple"),
        ] {
            choose(&mut h, scope, "general", family);
            h.click("plywood.apply");
            assert_eq!(
                h.saved().plywood_type_defaults[&kind].general.as_deref(),
                Some(family)
            );
        }
        choose(&mut h, "project", "general", "maple");
        h.click("plywood.apply");
        assert_eq!(
            h.saved()
                .plywood_defaults
                .as_ref()
                .unwrap()
                .general
                .as_deref(),
            Some("maple")
        );
        // Explicit type and imported cabinet choices survive a project update.
        role(
            h.app.session.project(),
            &roots[0],
            MaterialRole::Case,
            "walnut-34",
            PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
        );
        role(
            h.app.session.project(),
            &roots[12],
            MaterialRole::Back,
            "birch-14",
            PlywoodSource::Cabinet,
        );
        h.click("setup.close");
        materials(&mut h);
        assert!(text_at(&mut h, "plywood.bookcase.general.effective").contains("walnut"));
    }
}

#[test]
fn defaults_apply_preserves_started_work_review_cancel_and_history() {
    let (mut p, roots) = many(false);
    p = bookcase::set_shelf_kind(&p, &roots[0], ShelfKind::Fixed).unwrap();
    p = bookcase::set_verification(&p, &roots[0], "Acceptance fixture".into(), true).unwrap();
    let mut h = Harness::new(SIZES[0], p);
    let part = h
        .app
        .session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == roots[0] && p.role == "case-side")
        .unwrap()
        .clone();
    h.app
        .session
        .record_part_quantities(&part.id, 1, 1)
        .unwrap();
    h.app.session.record_handoff().unwrap();
    let before = h.app.session.project().clone();
    materials(&mut h);
    choose(&mut h, "bookcase", "general", "walnut");
    summary(&mut h, 12, 2);
    h.click("plywood.apply");
    assert!(
        h.app.widget_rects.contains_key("preview.cancel"),
        "started physical work requires existing review"
    );
    assert_eq!(h.app.session.project(), &before);
    h.click("preview.cancel");
    assert_eq!(h.saved(), before);
    choose(&mut h, "bookcase", "general", "walnut");
    h.click("plywood.apply");
    h.click("preview.apply");
    let after = h.saved();
    role(
        &after,
        &roots[0],
        MaterialRole::Case,
        "walnut-34",
        PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase),
    );
    assert_eq!(after.progress, before.progress);
    assert_eq!(after.workshop_handoff, before.workshop_handoff);
    assert_eq!(after.material_records, before.material_records);
    assert!(h.app.session.design().parts.iter().any(|p| p.id == part.id));
    assert!(h.app.session.undo());
    assert_eq!(h.app.session.project().revision, after.revision + 1);
    assert_eq!(
        h.app.session.project().plywood_type_defaults,
        before.plywood_type_defaults
    );
    assert!(h.app.session.redo());
    let mut expected_after_history = after.clone();
    expected_after_history.revision += 2;
    assert_eq!(h.app.session.project(), &expected_after_history);
}

fn wait_control(h: &mut Harness, key: &str) {
    let start = std::time::Instant::now();
    loop {
        h.settle();
        if h.app.widget_rects.contains_key(key) {
            return;
        }
        assert!(
            start.elapsed().as_secs() < 10,
            "Missing working repair control: {key}"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn repair_links_open_exact_variant_offer_and_price_without_accepting_defaults() {
    for problem in ["variant", "offer", "price", "unknown"] {
        let mut p = small();
        p.plywood_defaults.as_mut().unwrap().general = Some("walnut".into());
        if problem == "variant" || problem == "unknown" {
            p.plywood_families
                .iter_mut()
                .find(|f| f.id == "walnut")
                .unwrap()
                .variants
                .retain(|v| v.nominal_thickness != l("3/4"));
        }
        if problem == "unknown" {
            let mut m = p.material("ply34").unwrap().clone();
            m.id = "unknown-nominal".into();
            m.nominal = "supplier did not specify".into();
            p.profiles[0].case_material = m.id.clone();
            p.materials.push(m);
        }
        if problem == "offer" {
            p.stocks.retain(|s| s.material_id != "walnut-34");
        }
        if problem == "price" {
            p.stocks
                .iter_mut()
                .find(|s| s.id == "offer-walnut-34")
                .unwrap()
                .price_cents = None;
        }
        let mut h = Harness::new(SIZES[0], p.clone());
        materials(&mut h);
        let key = match problem {
            "variant" => "plywood.repair.variant.walnut.case",
            "unknown" => "plywood.repair.choose.case",
            "offer" => "plywood.repair.offer.walnut-34",
            _ => "plywood.repair.price.offer-walnut-34",
        };
        wait_control(&mut h, key);
        if problem == "unknown" {
            let t = h.settle().to_lowercase();
            assert!(
                t.contains("nominal")
                    && (t.contains("unknown")
                        || t.contains("unspecified")
                        || t.contains("not known")),
                "unknown nominal needs explanation: {t}"
            );
            assert!(
                !h.app
                    .widget_rects
                    .contains_key("plywood.repair.variant.walnut.case")
            );
        }
        h.click(key);
        assert_eq!(
            h.app.session.project(),
            &p,
            "repair navigation must not add records or apply selections"
        );
        assert_eq!(h.saved(), p);
        match problem {
            "variant" => {
                assert!(text_at(&mut h, "catalog.family.name").contains("walnut"));
                let nominal = text_at(&mut h, "catalog.variant.3.nominal");
                assert_eq!(
                    nominal.trim().parse::<Length>().unwrap(),
                    l("3/4"),
                    "repair preselects exact missing nominal"
                );
                h.click("catalog.family.cancel");
            }
            "offer" => {
                assert!(h.settle().to_lowercase().contains("walnut"));
                h.click("stock.add");
                h.click("stock.apply");
                let after = h.app.session.project();
                let added: Vec<_> = after
                    .stocks
                    .iter()
                    .filter(|s| !p.stocks.iter().any(|old| old.id == s.id))
                    .collect();
                assert_eq!(added.len(), 1);
                assert_eq!(
                    added[0].material_id, "walnut-34",
                    "Add offer must use repaired physical material"
                );
            }
            "price" => {
                assert!(
                    h.app
                        .widget_rects
                        .contains_key("catalog.stock.offer-walnut-34.name")
                );
                assert!(
                    h.app
                        .widget_rects
                        .contains_key("price.offer-walnut-34.unit")
                );
            }
            _ => assert!(
                h.app.widget_rects.contains_key("plywood.project.case"),
                "unknown nominal must expose alternate role selection"
            ),
        }
    }
}

fn point(h: &mut Harness, pos: Pos2) {
    for pressed in [true, false] {
        h.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    h.settle();
}
fn picker(h: &mut Harness, key: &str) {
    h.click(&format!("{key}.picker"));
    // Find egui's actual standard SV gradient mesh; click it, not the hex field.
    fn square(s: &egui::Shape) -> Option<Rect> {
        match s {
            egui::Shape::Mesh(m) if m.vertices.len() > 100 => {
                let r = m.calc_bounds();
                (r.width() > 50. && (r.width() - r.height()).abs() < 2.).then_some(r)
            }
            egui::Shape::Vec(v) => v.iter().find_map(square),
            _ => None,
        }
    }
    let r = h
        .shapes
        .iter()
        .filter_map(|s| square(&s.shape))
        .next_back()
        .expect("swatch must open the standard visual color picker");
    assert!(
        Rect::from_min_size(Pos2::ZERO, h.size).contains_rect(r),
        "open color picker must fit at minimum window size"
    );
    point(
        h,
        Pos2::new(r.left() + r.width() * 0.72, r.top() + r.height() * 0.28),
    );
    h.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
}

#[test]
fn standard_color_picker_buffers_family_sheet_hardwood_and_omits_edging() {
    for size in SIZES {
        let p = small();
        let mut h = Harness::new(size, p.clone());
        h.open();
        h.select("birch");
        picker(&mut h, "catalog.family.appearance");
        assert_eq!(h.saved(), p);
        h.click("catalog.family.cancel");
        assert_eq!(h.saved(), p);
        h.select("birch");
        picker(&mut h, "catalog.family.appearance");
        h.click("catalog.family.apply");
        let accepted = h.saved();
        let color = &accepted.plywood_families[0]
            .appearance
            .as_ref()
            .expect("picker input must persist on Apply")
            .color;
        assert!(color.starts_with('#') && color.len() == 7);
        assert_eq!(accepted.materials, p.materials);
        h.click("catalog.family.cancel");
        for id in ["ply34", "poplar"] {
            h.click("material.select");
            h.click(&format!("material.select.{id}"));
            let key = format!("material.{id}.appearance");
            let before = h.saved();
            picker(&mut h, &key);
            assert_eq!(h.saved(), before);
            h.click(&format!("{key}.cancel"));
            assert_eq!(h.saved(), before);
            picker(&mut h, &key);
            h.click(&format!("{key}.apply"));
            assert!(h.saved().material(id).unwrap().appearance.is_some());
            h.edit(&key, "#123456");
            h.click(&format!("{key}.apply"));
            assert_eq!(
                h.saved()
                    .material(id)
                    .unwrap()
                    .appearance
                    .as_ref()
                    .unwrap()
                    .color,
                "#123456"
            );
        }
        let t = text_at(&mut h, "setup.footer");
        assert!(
            t.contains("family"),
            "footer must distinguish family drafts: {t}"
        );
        assert!(
            t.lines()
                .any(|line| line.contains("color") && line.contains("apply")),
            "footer must say colors require Apply: {t}"
        );
        assert!(t.contains("as you edit") || t.contains("immediately"));
        let mut p = h.app.session.project().clone();
        p.materials
            .iter_mut()
            .find(|m| m.id == "edging")
            .unwrap()
            .appearance = Some(PlywoodAppearance {
            color: "#ABCDEF".into(),
        });
        h.app
            .session
            .apply(h.app.session.preview_project(p.clone()))
            .unwrap();
        p.revision += 1;
        assert_eq!(h.app.session.project(), &p);
        h.click("material.select");
        h.click("material.select.edging");
        assert!(
            !h.app
                .widget_rects
                .contains_key("material.edging.appearance")
        );
        assert!(
            !h.app
                .widget_rects
                .contains_key("material.edging.appearance.picker")
        );
        assert_eq!(
            h.saved(),
            p,
            "hidden edging metadata remains round-trippable"
        );
    }
}

fn new_sheet(h: &mut Harness, index: usize, name: &str, nominal: &str, actual: &str) {
    let k = format!("catalog.variant.{index}");
    h.click("catalog.variant.add");
    h.click(&format!("{k}.create"));
    h.edit(&format!("{k}.name"), name);
    h.edit(&format!("{k}.nominal"), nominal);
    h.edit(&format!("{k}.actual"), actual);
    h.click(&format!("{k}.grain"));
    h.click(&format!("{k}.grain.option.any"));
    h.edit(&format!("{k}.allowance"), "17");
}

#[test]
fn unseeded_standard_project_creates_distinct_walnut_sheet_and_roundtrips_exact_facts() {
    for size in SIZES {
        let p = defaults::empty_project();
        assert!(
            p.plywood_families.is_empty(),
            "creation fixture must be unseeded"
        );
        let mut h = Harness::new(size, p.clone());
        h.open();
        h.click("catalog.family.add");
        h.edit("catalog.family.name", "Walnut plywood");
        new_sheet(&mut h, 0, "My measured walnut sheet", "3/4", "23/32");
        assert_eq!(h.saved(), p);
        h.click("catalog.family.apply");
        let accepted = h.saved();
        assert_eq!(accepted.materials.len(), p.materials.len() + 1);
        assert_eq!(accepted.plywood_families.len(), 1);
        assert_eq!(accepted.plywood_families[0].name, "Walnut plywood");
        assert_eq!(accepted.plywood_families[0].variants.len(), 1);
        let variant = &accepted.plywood_families[0].variants[0];
        assert_eq!(variant.nominal_thickness, l("19.05 mm"));
        assert!(
            p.material(&variant.material_id).is_none(),
            "creation allocates a fresh stable physical identity"
        );
        let m = accepted.material(&variant.material_id).unwrap();
        assert_eq!(m.name, "My measured walnut sheet");
        assert_eq!(m.kind, MaterialKind::Sheet);
        assert_eq!(m.thickness, l("18.25625 mm")); // 23/32 * 25.4, exact.
        assert_eq!(m.nominal.parse::<Length>().unwrap(), l("3/4"));
        assert_eq!(m.grain, Grain::Any);
        assert_eq!(m.purchase_allowance_percent, 17.);
        assert!(m.appearance.is_none());
        for old in &p.materials {
            assert_eq!(accepted.material(&old.id), Some(old));
        }
        assert_eq!(accepted.stocks, p.stocks);
        assert_eq!(accepted.profiles, p.profiles);
        assert_eq!(accepted.rooms, p.rooms);
        assert_eq!(accepted.plywood_defaults, p.plywood_defaults);
        assert_eq!(persistence::load_project(&h.path).unwrap(), accepted);
        h.click("setup.close");
        h.open();
        h.select(&accepted.plywood_families[0].id);
        assert_eq!(h.saved(), accepted);
        // Exercise real buying diagnostics with this exact newly-created catalog.
        let mut probe = small();
        probe.materials.push(m.clone());
        probe
            .plywood_families
            .push(accepted.plywood_families[0].clone());
        probe
            .plywood_defaults
            .as_mut()
            .unwrap()
            .roles
            .insert(MaterialRole::Case, accepted.plywood_families[0].id.clone());
        let diagnostics = Session::new(probe)
            .report_source()
            .plywood_buying_diagnostics()
            .unwrap();
        assert!(diagnostics.iter().any(|d| d.problem
            == PlywoodBuyingProblem::MissingSheetOffer {
                material_id: m.id.clone(),
                thickness: l("23/32")
            }));
        assert!(
            !accepted.stocks.iter().any(|s| s.material_id == m.id),
            "offers and prices are configured separately"
        );
    }
}

#[test]
fn cancel_remove_and_invalid_new_sheet_drafts_never_leak_materials() {
    let p = defaults::empty_project();
    let mut h = Harness::new(SIZES[0], p.clone());
    h.open();
    h.click("catalog.family.add");
    new_sheet(&mut h, 0, "Discard thinner walnut", "1/4", "7/32");
    h.click("catalog.family.cancel");
    assert_eq!(h.saved(), p);
    h.click("catalog.family.add");
    new_sheet(&mut h, 0, "Removed thinner walnut", "1/4", "7/32");
    h.click("catalog.variant.0.remove");
    h.click("catalog.family.apply");
    let accepted = h.saved();
    assert!(accepted.plywood_families[0].variants.is_empty());
    assert_eq!(accepted.materials, p.materials);
    assert_eq!(accepted.stocks, p.stocks);
    for (name, nominal, actual) in [
        ("", "3/4", "23/32"),
        ("Invalid", "0", "23/32"),
        ("Invalid", "3/4", "0"),
        ("Invalid", "1/0", "23/32"),
    ] {
        new_sheet(&mut h, 0, name, nominal, actual);
        h.click("catalog.family.apply");
        assert_eq!(
            h.saved(),
            accepted,
            "invalid new physical facts must not be accepted"
        );
        assert!(h.app.widget_rects.contains_key("catalog.family.error"));
        h.click("catalog.family.cancel");
        h.select(&accepted.plywood_families[0].id);
    }
    // Deliberate sharing remains available; creating a draft then switching to an
    // existing Sheet must not leak its abandoned physical material on Apply.
    new_sheet(&mut h, 0, "Abandoned draft", "3/4", "23/32");
    h.click("catalog.variant.0.material");
    h.click("catalog.variant.0.material.diy-ply34");
    h.click("catalog.family.apply");
    let shared = h.saved();
    assert_eq!(shared.materials, accepted.materials);
    assert_eq!(
        shared.plywood_families[0].variants[0].material_id,
        "diy-ply34"
    );
    assert_eq!(shared.stocks, accepted.stocks);
}
