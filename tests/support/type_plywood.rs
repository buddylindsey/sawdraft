#![allow(dead_code)]
use sawdraft::{
    application::Session, bookcase, construction::MaterialRole, defaults, full_height, layout,
    measure::Length, model::*,
};
use serde_json::{Value, json};

pub struct Fixture {
    pub project: Project,
    pub floor: String,
    pub supported: String,
    pub stack: String,
}
pub fn fixture() -> Fixture {
    let mut p = defaults::legacy_project();
    p.rooms[0].ceiling = l("108");
    p.rooms[0].width = l("500");
    let mut run = Run::new("Types", RunKind::Wall);
    run.id = "types".into();
    run.length = l("400");
    run.fitting_allowance = Length::ZERO;
    for (id, kind, offset) in [
        ("support", CabinetKind::Base, "0"),
        ("drawers", CabinetKind::Base, "40"),
        ("doors", CabinetKind::Base, "80"),
        ("upper", CabinetKind::Upper, "120"),
        ("tall", CabinetKind::Tall, "160"),
    ] {
        let mut c = Cabinet::preset(kind, id);
        c.id = id.into();
        c.width = l("30");
        c.offset = l(offset);
        if id == "doors" {
            c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        }
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    // Identical nominal/actual stock across families isolates inheritance from
    // geometry; product IDs, not material labels, identify the expected family.
    for family in ["birch", "walnut", "maple", "oak"] {
        let mut variants = vec![];
        for (nominal, suffix) in [("3/4", "34"), ("5/8", "58"), ("1/2", "12"), ("1/4", "14")] {
            let mut material = p.material("ply34").unwrap().clone();
            material.id = format!("{family}-{suffix}");
            material.name = "Catalog sheet".into();
            material.thickness = l(nominal);
            variants.push(PlywoodVariant {
                nominal_thickness: l(nominal),
                material_id: material.id.clone(),
            });
            let mut stock = p
                .stocks
                .iter()
                .find(|s| s.material_id == "ply34")
                .unwrap()
                .clone();
            stock.id = format!("stock-{family}-{suffix}");
            stock.material_id = material.id.clone();
            p.stocks.push(stock);
            p.materials.push(material);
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
    let (p, supported) = bookcase::add(&p, "types", 0, l("0"), l("30"), Some("support")).unwrap();
    let (p, floor) = bookcase::add(&p, "types", 0, l("200"), l("30"), None).unwrap();
    let gap = layout::gaps(&p, "types", 0, Length::ZERO, l("35"))
        .into_iter()
        .find(|g| g.start >= l("230"))
        .unwrap();
    let (p, stack) = full_height::add(&p, &gap, &full_height::Options::default()).unwrap();
    let s = Session::new(p);
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error),
        "invalid fixture: {:?}",
        s.design().issues
    );
    assert_eq!(modules(s.project(), &floor).len(), 2);
    assert_eq!(modules(s.project(), &supported).len(), 1);
    Fixture {
        project: s.project().clone(),
        floor,
        supported,
        stack,
    }
}
pub fn modules(p: &Project, root: &str) -> Vec<String> {
    bookcase::group(p, root)
        .unwrap()
        .2
        .columns
        .iter()
        .flat_map(|c| c.modules.clone())
        .collect()
}
/// Proposed optional schema field: a sparse map keyed only by base, upper,
/// full_height, bookcase; each value uses the existing PlywoodDefaults shape.
pub fn selected(p: &Project, choices: Value) -> Project {
    let mut value = serde_json::to_value(p).unwrap();
    if choices.is_null() {
        value
            .as_object_mut()
            .unwrap()
            .remove("plywood_type_defaults");
    } else {
        value["plywood_type_defaults"] = choices;
    }
    serde_json::from_value(value)
        .expect("Session candidates must accept sparse plywood_type_defaults")
}
pub fn apply(s: &mut Session, choices: Value) {
    let preview = s.preview_project(selected(s.project(), choices));
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
pub fn choices(p: &Project) -> Value {
    serde_json::to_value(p).unwrap()["plywood_type_defaults"].clone()
}
pub fn assert_role(s: &Session, id: &str, role: MaterialRole, expected: &str) {
    let view = s
        .project()
        .construction(s.project().cabinet(id).unwrap().2)
        .unwrap();
    assert_eq!(view.material(role).unwrap().id, expected, "{id}: {role:?}");
    let part_role = match role {
        MaterialRole::Case => "case-side",
        MaterialRole::Back => "case-back",
        MaterialRole::Drawer => "drawer-side",
        MaterialRole::DrawerBottom => "drawer-bottom",
        _ => return,
    };
    let parts: Vec<_> = s
        .design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == id && p.role == part_role)
        .collect();
    assert!(!parts.is_empty(), "missing {id}/{part_role}");
    assert!(
        parts.iter().all(|p| p.material_id == expected),
        "calculated parts disagree with shared construction view"
    );
}
pub fn all_choices() -> Value {
    json!({"base":{"general":"maple"},"upper":{"general":"oak"},"full_height":{"general":"birch"},"bookcase":{"general":"walnut"}})
}
