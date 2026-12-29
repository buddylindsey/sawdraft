#![allow(dead_code)]
#[path = "material_settings_ui.rs"]
mod material_input;
pub use eframe::egui::{self, Event, Modifiers, Rect, Vec2};
pub use material_input::Harness;
pub use sawdraft::{
    construction::{MaterialRole, PlywoodSource},
    defaults,
    measure::Length,
    model::*,
};
pub const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

pub fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = l("240");
    let mut run = Run::new("Finish material input", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("a", "12"), ("b", "60")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = l(offset);
        c.width = l("30");
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    for (family, nominal, suffix, actual) in [
        ("birch", "3/4", "34", l("23/32")),
        ("birch", "1/4", "14", l("1/4")),
        ("walnut", "1/4", "14", l("7/32")),
        ("maple", "1/4", "14", Length::mm(6, 1)),
    ] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = format!("{family}-{suffix}");
        m.name = format!(
            "{family} measured finish sheet with a deliberately long supplier product description for native settings"
        );
        m.nominal = nominal.into();
        m.thickness = actual;
        m.rough_thickness = actual;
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
        let variant = PlywoodVariant {
            nominal_thickness: l(nominal),
            material_id: m.id.clone(),
        };
        p.materials.push(m);
        if let Some(f) = p.plywood_families.iter_mut().find(|f| f.id == family) {
            f.variants.push(variant);
        } else {
            p.plywood_families.push(PlywoodFamily {
                id: family.into(),
                name: if family == "birch" { "Birch".into() } else { format!("{family} plywood with an unusually long manufacturer family name and full supplier specification") },
                variants: vec![variant],
                appearance: None,
            });
        }
    }
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("birch".into()),
        ..Default::default()
    });
    p
}
pub fn configured() -> Project {
    let mut p = fixture();
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::FamilyId("walnut".into()),
        trim_allowance: l("1/8"),
    });
    p
}
pub fn materials(h: &mut Harness) {
    h.click("file.menu");
    h.click("settings.project");
    h.click("setup.tab.0");
    h.click("settings.material.choices");
}
// Scroll the actual appropriate viewport; never relocate controls for testing.
pub fn click(h: &mut Harness, key: &str) {
    for _ in 0..50 {
        h.settle();
        let target = *h
            .app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("Missing finish material control: {key}"));
        let popup = key
            .split_once(".option.")
            .map(|(base, _)| format!("{base}.options"));
        let view = popup
            .as_ref()
            .and_then(|k| h.app.widget_rects.get(k))
            .or_else(|| {
                if matches!(
                    key,
                    "plywood.apply"
                        | "plywood.cancel"
                        | "stock.apply"
                        | "stock.cancel"
                        | "catalog.family.apply"
                        | "catalog.family.cancel"
                        | "setup.close"
                ) {
                    None
                } else {
                    h.app
                        .widget_rects
                        .get("setup.viewport")
                        .or_else(|| h.app.widget_rects.get("details.plywood.viewport"))
                        .or_else(|| h.app.widget_rects.get("details.viewport"))
                }
            })
            .copied();
        if let Some(view) = view
            && !view.contains(target.center())
        {
            h.frame(vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if target.center().y < view.top() {
                            140.
                        } else {
                            -140.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            continue;
        }
        h.click(key);
        return;
    }
    panic!("Finish material control unreachable by input: {key}");
}
pub fn choose(h: &mut Harness, key: &str, family: &str) {
    click(h, key);
    click(h, &format!("{key}.option.{family}"));
}
pub fn label(h: &mut Harness, key: &str) -> String {
    click(h, key);
    let rect = h.app.widget_rects[key];
    fn collect(shape: &egui::Shape, rect: Rect, text: &mut String) {
        match shape {
            egui::Shape::Text(t)
                if rect.intersects(Rect::from_min_size(t.pos, t.galley.size())) =>
            {
                text.push_str(t.galley.text());
                text.push(' ');
            }
            egui::Shape::Vec(v) => {
                for shape in v {
                    collect(shape, rect, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for shape in &h.shapes {
        collect(&shape.shape, rect, &mut text);
    }
    text.to_lowercase()
}
pub fn selection(p: &Project, id: &str, material: &str, source: PlywoodSource, actual: Length) {
    let view = p.construction(p.cabinet(id).unwrap().2).unwrap();
    assert_eq!(view.material_id(MaterialRole::Finish), material);
    assert_eq!(view.material_source(MaterialRole::Finish), source);
    assert_eq!(view.nominal_thickness(MaterialRole::Finish), Some(l("1/4")));
    assert_eq!(view.thickness(MaterialRole::Finish).actual, Some(actual));
    assert_eq!(view.material_id(MaterialRole::Case), "birch-34");
    assert_eq!(view.material_id(MaterialRole::Frame), "poplar");
    assert!(
        !p.finish_panels.as_ref().unwrap().enabled,
        "material choice must not enable coverage"
    );
    assert_eq!(p.finish_panels.as_ref().unwrap().trim_allowance, l("1/8"));
}
pub fn wait_control(h: &mut Harness, key: &str) {
    let start = std::time::Instant::now();
    loop {
        h.settle();
        if h.app.widget_rects.contains_key(key) {
            return;
        }
        assert!(
            start.elapsed().as_secs() < 10,
            "Missing finish repair control: {key}"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
pub fn unchanged_nonfinish(before: &Project, after: &Project) {
    assert_eq!(after.plywood_defaults, before.plywood_defaults);
    assert_eq!(after.plywood_type_defaults, before.plywood_type_defaults);
    assert_eq!(after.profiles, before.profiles);
    assert_eq!(after.materials, before.materials);
    assert_eq!(after.stocks, before.stocks);
    assert_eq!(after.hardwood_purchasing, before.hardwood_purchasing);
    for id in ["a", "b"] {
        let mut new = after.cabinet(id).unwrap().2.clone();
        new.finish_panels = before.cabinet(id).unwrap().2.finish_panels.clone();
        assert_eq!(&new, before.cabinet(id).unwrap().2);
    }
}
