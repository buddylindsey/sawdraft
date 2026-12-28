//! Issue #77: dormant finish intent at the GUI-used persistence boundary.
//!
//! Proposed public JSON contract (no new Rust API required):
//! Project.finish_panels: optional {enabled, material: PlywoodChoice,
//! trim_allowance: Length}. Cabinet.finish_panels: optional {faces, base_faces,
//! material?, enabled?, trim_allowance?}. Faces use auto/cover/leave_uncovered;
//! material is a cabinet exception, and the optional enabled/trim fields capture
//! source context on portable clones. Export fills inherited settings into the
//! portable cabinet's finish_panels, without changing the source cabinet. Base
//! intent lives on its cabinet owner, never on a rebuilt PlatformSpan.
use sawdraft::{
    application::Session, cutting, defaults, estimate, layout, measure::Length, model::*,
    persistence, project_work,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("finish-intent-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = l("300");
    let mut run = Run::new("Finish storage", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("240");
    run.fitting_allowance = Length::ZERO;
    for (id, offset) in [("a", "12"), ("b", "60")] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.offset = l(offset);
        c.width = l("30");
        c.height = l("35");
        c.depth = l("24");
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    for (family, id, actual) in [
        ("walnut-finish", "finish-sheet", Length::mm(6, 1)),
        ("maple-finish", "exception-sheet", Length::inch(7, 32)),
    ] {
        let mut m = p.material("ply14").unwrap().clone();
        m.id = id.into();
        m.name = family.into();
        m.thickness = actual;
        p.materials.push(m);
        p.plywood_families.push(PlywoodFamily {
            id: family.into(),
            name: family.into(),
            variants: vec![PlywoodVariant {
                nominal_thickness: l("1/4"),
                material_id: id.into(),
            }],
            appearance: None,
        });
    }
    layout::materialize_platforms(&mut p);
    let s = Session::new(p);
    assert!(
        s.design()
            .issues
            .iter()
            .all(|i| i.severity != Severity::Error)
    );
    s.project().clone()
}
fn settings(enabled: bool) -> Value {
    json!({"enabled":enabled, "material":{"family_id":"walnut-finish"},
        "trim_allowance":l("1/8")})
}
fn faces() -> Value {
    json!({"faces":{"left":"auto","right":"cover","back":"leave_uncovered"},
        "base_faces":{"front":"cover","left":"leave_uncovered","right":"auto","back":"cover"}})
}
fn rich_value(p: &Project, enabled: bool) -> Value {
    let mut v = serde_json::to_value(p).unwrap();
    v["finish_panels"] = settings(enabled);
    v["rooms"][0]["runs"][0]["cabinets"][0]["finish_panels"] = faces();
    let mut exception = faces();
    exception["material"] = json!({"material_id":"exception-sheet"});
    v["rooms"][0]["runs"][0]["cabinets"][1]["finish_panels"] = exception;
    v
}
fn candidate(value: Value) -> Project {
    serde_json::from_value(value)
        .expect("optional finish_panels intent must deserialize as a Session candidate")
}
fn accept(s: &mut Session, value: Value) {
    let preview = s.preview_project(candidate(value));
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
}
fn intent(p: &Project, id: &str) -> Value {
    serde_json::to_value(p.cabinet(id).unwrap().2).unwrap()["finish_panels"].clone()
}
fn design(s: &Session) -> Value {
    serde_json::to_value(s.design()).unwrap()
}
fn facts(p: &Project) -> Value {
    json!([
        p.progress,
        p.build_history,
        p.material_records,
        p.workshop_handoff
    ])
}
fn record_work(s: &mut Session) {
    for role in ["case-side", "platform"] {
        let id = s
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == "a" && p.role == role && p.ready)
            .unwrap()
            .id
            .clone();
        s.record_part_quantities(&id, 1, 1).unwrap();
    }
    // Exercise existing started-work review to give persistence real, nonempty
    // history as well as cut/assembled quantities. Restore the worked dimensions.
    let width = s.project().cabinet("a").unwrap().2.width;
    for width in [width + l("1"), width] {
        let mut next = s.project().clone();
        next.cabinet_mut("a").unwrap().width = width;
        let preview = s.preview_project(next);
        assert!(!preview.impacts().is_empty());
        s.apply(preview).unwrap();
    }
    assert!(!s.project().build_history.is_empty());
    let cuts = cutting::optimize(s.project(), s.design());
    let cost = estimate::estimate(s.project(), s.design(), &cuts);
    let buying = project_work::procurement(s.project(), s.design(), &cuts, &cost, &s.project().id);
    s.record_material(MaterialRecord {
        id: "finish-storage-receipt".into(),
        scope_id: s.project().id.clone(),
        basis: buying.rows[0].basis.clone(),
        available_quantity: 0.,
        ordered_quantity: 1.,
        received_quantity: 1.,
        source: "Existing physical stock".into(),
        recorded_revision: 0,
    })
    .unwrap();
    s.record_handoff().unwrap();
}
fn reopen(s: Session, path: &Path) -> Session {
    let expected = s.project().clone();
    let expected_design = design(&s);
    drop(s);
    let reopened = Session::open_owned(path).unwrap();
    assert_eq!(reopened.project(), &expected);
    assert_eq!(design(&reopened), expected_design);
    reopened
}

#[test]
fn owned_roundtrip_retains_modes_exact_lengths_override_and_physical_facts() {
    let dir = Scratch::new();
    let path = dir.file("owned.json");
    let mut s = Session::new(fixture());
    s.save_as(&path).unwrap();
    record_work(&mut s);
    let before = s.project().clone();
    let old_design = design(&s);
    accept(&mut s, rich_value(&before, false));
    assert_eq!(
        design(&s),
        old_design,
        "disabled finish intent must not start fabrication"
    );
    accept(&mut s, rich_value(&before, true));
    let enabled_design = s.design();
    for (owner, material, thickness) in [
        ("a", "finish-sheet", Length::inch(30, 127)),
        ("b", "exception-sheet", Length::inch(7, 32)),
    ] {
        let right = enabled_design
            .parts
            .iter()
            .find(|part| part.id == format!("{owner}/finish-right"))
            .expect("enabled explicit right Cover must produce its fitted panel");
        assert_eq!(right.material_id, material);
        assert_eq!(right.thickness, thickness);
    }
    assert_eq!(facts(s.project()), facts(&before));
    assert_eq!(intent(s.project(), "a"), faces());
    let expected_exception =
        rich_value(&before, true)["rooms"][0]["runs"][0]["cabinets"][1]["finish_panels"].clone();
    assert_eq!(intent(s.project(), "b"), expected_exception);
    s.save().unwrap();
    let saved: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(saved["format_version"].as_u64().unwrap() > 23);
    assert_eq!(saved["finish_panels"], settings(true));
    let mut s = reopen(s, &path);
    assert_eq!(
        s.project().material("finish-sheet").unwrap().thickness,
        Length::inch(30, 127)
    );
    assert_eq!(
        s.project().material("exception-sheet").unwrap().thickness,
        Length::inch(7, 32)
    );
    // A project selection change must not erase a direct-material cabinet exception.
    let mut next = serde_json::to_value(s.project()).unwrap();
    next["finish_panels"]["enabled"] = json!(false);
    next["finish_panels"]["material"] = json!({"family_id":"maple-finish"});
    next["finish_panels"]["trim_allowance"] = json!(Length::mm(3, 1));
    accept(&mut s, next);
    assert_eq!(intent(s.project(), "b"), expected_exception);
    assert!(s.undo());
    assert_eq!(
        serde_json::to_value(s.project()).unwrap()["finish_panels"],
        settings(true)
    );
    assert!(s.redo());
    assert_eq!(facts(s.project()), facts(&before));
    s.save().unwrap();
    let s = reopen(s, &path);
    let saved = serde_json::to_value(s.project()).unwrap();
    assert_eq!(saved["finish_panels"]["enabled"], false);
    assert_eq!(
        serde_json::from_value::<Length>(saved["finish_panels"]["trim_allowance"].clone()).unwrap(),
        Length::inch(15, 127)
    );
    assert_eq!(s.project().materials, before.materials);
    assert_eq!(s.project().stocks, before.stocks);
}

#[test]
fn absent_v23_intent_and_explicit_disabled_intent_preserve_legacy_result() {
    let dir = Scratch::new();
    let mut p = fixture();
    let a = p.cabinet_mut("a").unwrap();
    a.surfaces = Surfaces {
        left: Surface::PlainPanel,
        right: Surface::DecorativePanel,
        back: Surface::FinishedCarcass,
        panel_material: Some("ply14".into()),
    };
    let mut profile = p.profiles[0].clone();
    profile.revision = 19;
    p.cabinet_mut("a").unwrap().profile_override = Some(profile);
    let mut original = Session::new(p);
    record_work(&mut original);
    let mut legacy = serde_json::to_value(original.project()).unwrap();
    legacy["format_version"] = json!(23);
    legacy.as_object_mut().unwrap().remove("finish_panels");
    for c in legacy["rooms"][0]["runs"][0]["cabinets"]
        .as_array_mut()
        .unwrap()
    {
        c.as_object_mut().unwrap().remove("finish_panels");
    }
    let path = dir.file("v23.json");
    std::fs::write(&path, legacy.to_string()).unwrap();
    let mut s = Session::open_owned(&path).unwrap();
    assert_eq!(design(&s), design(&original));
    assert_eq!(s.project().rooms, original.project().rooms);
    assert_eq!(s.project().materials, original.project().materials);
    assert_eq!(s.project().stocks, original.project().stocks);
    assert_eq!(facts(s.project()), facts(original.project()));
    // Worked legacy slab: 24-inch depth, 35-inch height less the 4-inch base.
    let slab = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "a" && p.role == "applied-panel")
        .unwrap();
    assert_eq!(
        (
            slab.finished_width,
            slab.finished_length,
            slab.thickness,
            slab.quantity
        ),
        (l("24"), l("31"), l("1/4"), 1)
    );
    assert_eq!(slab.material_id, "ply14");
    // Frozen portable v13 remains readable without any new finish intent.
    let mut portable =
        serde_json::to_value(persistence::cabinet_document(original.project(), "a").unwrap())
            .unwrap();
    portable["format_version"] = json!(13);
    portable["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    let old_document = persistence::parse_cabinet(&portable.to_string()).unwrap();
    assert_eq!(
        old_document.cabinet.surfaces,
        original.project().cabinet("a").unwrap().2.surfaces
    );
    assert_eq!(
        old_document.cabinet.profile_override,
        original.project().cabinet("a").unwrap().2.profile_override
    );
    let before = s.project().clone();
    let output = design(&s);
    let mut disabled = serde_json::to_value(&before).unwrap();
    disabled["finish_panels"] = settings(false);
    accept(&mut s, disabled);
    assert_eq!(design(&s), output);
    assert_eq!(s.project().rooms, before.rooms);
    assert_eq!(facts(s.project()), facts(&before));
    s.save().unwrap();
    let s = reopen(s, &path);
    assert_eq!(design(&s), output);
    assert_eq!(s.project().materials, before.materials);
    assert_eq!(s.project().profiles, before.profiles);
}

#[test]
fn portable_import_remaps_finish_catalog_and_captures_source_context_locally() {
    let dir = Scratch::new();
    for enabled in [true, false] {
        let mut source = Session::new(fixture());
        let value = rich_value(source.project(), enabled);
        accept(&mut source, value);
        let source_before = source.project().clone();
        for (id, expected_material, expected_thickness) in [
            ("a", "finish-sheet", Length::inch(30, 127)),
            ("b", "exception-sheet", Length::inch(7, 32)),
        ] {
            let portable_path = dir.file(&format!("{id}-{enabled}.cabinet.json"));
            persistence::export_cabinet(source.project(), id, &portable_path).unwrap();
            let text = std::fs::read_to_string(&portable_path).unwrap();
            let exported: Value = serde_json::from_str(&text).unwrap();
            assert!(exported["format_version"].as_u64().unwrap() > 13);
            let document = persistence::parse_cabinet(&text).unwrap();
            let captured =
                serde_json::to_value(&document.cabinet).unwrap()["finish_panels"].clone();
            assert_eq!(captured["enabled"], enabled);
            assert_eq!(captured["trim_allowance"], json!(l("1/8")));
            assert_eq!(captured["faces"], faces()["faces"]);
            assert_eq!(captured["base_faces"], faces()["base_faces"]);
            // Both family and material identities conflict with distinct destination products.
            let mut target = fixture();
            for m in &mut target.materials {
                if m.id == "finish-sheet" || m.id == "exception-sheet" {
                    m.name = "Destination-only sheet".into();
                    m.thickness = l("1/8");
                }
            }
            let room = target.rooms[0].id.clone();
            let mut s = Session::new(target);
            let mut target_value = serde_json::to_value(s.project()).unwrap();
            target_value["finish_panels"] = settings(!enabled);
            accept(&mut s, target_value);
            let path = dir.file(&format!("target-{id}-{enabled}.json"));
            s.save_as(&path).unwrap();
            let before = s.project().clone();
            let preview = s.preview_import(&text, &room, "wall").unwrap();
            assert_eq!(s.project(), &before, "import preview must be read-only");
            let imported = preview.project().rooms[0].runs[0]
                .cabinets
                .last()
                .unwrap()
                .id
                .clone();
            assert_ne!(imported, id);
            s.apply(preview).unwrap();
            assert_eq!(
                serde_json::to_value(s.project()).unwrap()["finish_panels"],
                settings(!enabled)
            );
            for old in ["a", "b"] {
                assert_eq!(
                    s.project().cabinet(old).unwrap().2,
                    before.cabinet(old).unwrap().2
                );
            }
            let local = intent(s.project(), &imported);
            assert_eq!(local["enabled"], enabled);
            assert_eq!(local["faces"], faces()["faces"]);
            assert_eq!(local["base_faces"], faces()["base_faces"]);
            assert_eq!(local["trim_allowance"], json!(l("1/8")));
            let material_id =
                match serde_json::from_value::<PlywoodChoice>(local["material"].clone()).unwrap() {
                    PlywoodChoice::MaterialId(id) => id,
                    PlywoodChoice::FamilyId(id) => {
                        assert_ne!(id, "walnut-finish", "conflicting family must be remapped");
                        s.project()
                            .plywood_families
                            .iter()
                            .find(|f| f.id == id)
                            .unwrap()
                            .variants
                            .iter()
                            .find(|v| v.nominal_thickness == l("1/4"))
                            .unwrap()
                            .material_id
                            .clone()
                    }
                };
            assert_ne!(
                material_id, expected_material,
                "conflicting material must be remapped"
            );
            let material = s.project().material(&material_id).unwrap();
            assert_eq!(material.thickness, expected_thickness);
            assert_eq!(
                material.name,
                source.project().material(expected_material).unwrap().name
            );
            assert_eq!(
                s.project().material(expected_material).unwrap().thickness,
                l("1/8")
            );
            let spans = s.project().rooms[0].runs[0]
                .platform_spans
                .as_ref()
                .unwrap();
            let owned = spans
                .iter()
                .find(|b| b.members == [imported.clone()])
                .unwrap();
            assert_eq!(owned.part_prefix, imported);
            assert!(
                spans
                    .iter()
                    .filter(|b| b.members.contains(&imported))
                    .count()
                    == 1
            );
            persistence::validate_references(s.project()).unwrap();
            s.save().unwrap();
            let s = reopen(s, &path);
            assert_eq!(intent(s.project(), &imported), local);
        }
        assert_eq!(
            source.project(),
            &source_before,
            "export must not pin source inheritance"
        );
    }
}

#[test]
fn duplicate_keeps_face_intent_on_new_base_without_copying_physical_work() {
    let dir = Scratch::new();
    let path = dir.file("duplicate.json");
    let mut s = Session::new(fixture());
    s.save_as(&path).unwrap();
    record_work(&mut s);
    let mut value = rich_value(s.project(), true);
    value["rooms"][0]["runs"][0]["cabinets"][0]["finish_panels"]["material"] =
        json!({"family_id":"maple-finish"});
    accept(&mut s, value);
    let before = s.project().clone();
    let original = intent(&before, "a");
    let (preview, ids) = s.preview_duplicate_cabinets(&["a".into()]).unwrap();
    assert_eq!(s.project(), &before);
    assert_eq!(ids.len(), 1);
    let id = &ids[0];
    assert_eq!(intent(preview.project(), id), original);
    s.apply(preview).unwrap();
    assert_eq!(facts(s.project()), facts(&before));
    assert_eq!(
        s.project().cabinet("a").unwrap().2,
        before.cabinet("a").unwrap().2
    );
    let spans = s.project().rooms[0].runs[0]
        .platform_spans
        .as_ref()
        .unwrap();
    let old = spans.iter().find(|b| b.members == ["a"]).unwrap();
    let new = spans.iter().find(|b| b.members == ids).unwrap();
    assert_ne!(old.id, new.id);
    assert_eq!(new.part_prefix, *id);
    assert_eq!(new.platform, old.platform);
    for part in s.design().parts.iter().filter(|p| &p.cabinet_id == id) {
        assert!(!s.project().progress.contains_key(&part.id));
    }
    assert!(s.undo());
    assert!(s.project().cabinet(id).is_none());
    assert_eq!(facts(s.project()), facts(&before));
    assert!(s.redo());
    assert_eq!(intent(s.project(), id), original);
    s.save().unwrap();
    let mut s = reopen(s, &path);
    // Changing only the clone's kick face cannot mutate the original owner's choice.
    let mut v = serde_json::to_value(s.project()).unwrap();
    let clone = v["rooms"][0]["runs"][0]["cabinets"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["id"] == *id)
        .unwrap();
    clone["finish_panels"]["base_faces"]["front"] = json!("leave_uncovered");
    accept(&mut s, v);
    assert_eq!(intent(s.project(), "a"), original);
    assert_eq!(
        intent(s.project(), id)["base_faces"]["front"],
        "leave_uncovered"
    );
    assert_eq!(facts(s.project()), facts(&before));
}

#[test]
fn validation_distinguishes_incomplete_catalog_from_malformed_intent_atomically() {
    let dir = Scratch::new();
    let path = dir.file("active.json");
    let mut s = Session::new(fixture());
    s.save_as(&path).unwrap();
    record_work(&mut s);
    // Existing family, absent quarter-inch variant: valid dormant buying setup.
    let mut incomplete = rich_value(s.project(), true);
    incomplete["plywood_families"][0]["variants"] = json!([]);
    accept(&mut s, incomplete);
    s.save().unwrap();
    s = reopen(s, &path);
    let before = s.project().clone();
    let output = design(&s);
    let disk = std::fs::read(&path).unwrap();
    let undo = s.can_undo();
    let redo = s.can_redo();
    let mut cancelled = serde_json::to_value(s.project()).unwrap();
    cancelled["finish_panels"]["enabled"] = json!(false);
    let preview = s.preview_project(candidate(cancelled));
    assert!(preview.blocking_errors().is_empty());
    drop(preview);
    // Missing offers/prices and a real zero price must load without catalog invention.
    for price in [Value::Null, json!(0)] {
        let mut p = fixture();
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply14")
            .unwrap()
            .clone();
        stock.id = "finish-offer".into();
        stock.material_id = "finish-sheet".into();
        stock.price_cents = serde_json::from_value(price).unwrap();
        p.stocks.push(stock);
        let p = candidate(rich_value(&p, true));
        let file = dir.file("incomplete-buying.json");
        persistence::save_project(&p, &file).unwrap();
        let loaded = persistence::load_project(&file).unwrap();
        assert_eq!(loaded.materials, p.materials);
        assert_eq!(loaded.stocks, p.stocks);
    }
    let valid = serde_json::to_value(s.project()).unwrap();
    let mut bad = vec![];
    for (pointer, replacement) in [
        (
            "/finish_panels/material",
            json!({"family_id":"missing-family"}),
        ),
        (
            "/finish_panels/material",
            json!({"material_id":"missing-sheet"}),
        ),
        ("/finish_panels/material", json!({"material_id":"poplar"})),
        ("/finish_panels/trim_allowance", json!("1/0")),
        ("/finish_panels/trim_allowance", json!("-1/8")),
        (
            "/rooms/0/runs/0/cabinets/0/finish_panels/faces/left",
            json!("sometimes"),
        ),
        (
            "/rooms/0/runs/0/cabinets/1/finish_panels/material",
            json!({"family_id":"missing-family"}),
        ),
        (
            "/rooms/0/runs/0/cabinets/1/finish_panels/material",
            json!({"material_id":"poplar"}),
        ),
    ] {
        let mut v = valid.clone();
        *v.pointer_mut(pointer).unwrap() = replacement;
        bad.push(v);
    }
    for (section, face) in [("faces", "front"), ("base_faces", "top")] {
        let mut v = valid.clone();
        v["rooms"][0]["runs"][0]["cabinets"][0]["finish_panels"][section][face] = json!("cover");
        bad.push(v);
    }
    for (i, invalid) in bad.iter().enumerate() {
        let file = dir.file(&format!("invalid-{i}.json"));
        std::fs::write(&file, invalid.to_string()).unwrap();
        assert!(s.open(&file).is_err(), "malformed finish case {i} loaded");
        assert!(Session::open_owned(&file).is_err());
        assert_eq!(s.project(), &before);
        assert_eq!(design(&s), output);
        assert_eq!(s.path.as_ref(), Some(&path));
        assert_eq!((s.can_undo(), s.can_redo()), (undo, redo));
        assert!(!s.dirty);
        assert_eq!(std::fs::read(&path).unwrap(), disk);
    }
    let document = persistence::cabinet_document(s.project(), "a").unwrap();
    let mut portable = serde_json::to_value(document).unwrap();
    for material in [
        json!({"family_id":"missing-family"}),
        json!({"material_id":"poplar"}),
    ] {
        portable["cabinet"]["finish_panels"]["material"] = material;
        assert!(persistence::parse_cabinet(&portable.to_string()).is_err());
        assert!(
            s.preview_import(&portable.to_string(), &before.rooms[0].id, "wall")
                .is_err()
        );
        assert_eq!(s.project(), &before);
    }
    let portable =
        serde_json::to_string(&persistence::cabinet_document(s.project(), "a").unwrap()).unwrap();
    drop(
        s.preview_import(&portable, &before.rooms[0].id, "wall")
            .unwrap(),
    );
    assert_eq!(s.project(), &before);
    assert_eq!(facts(s.project()), facts(&before));
    assert_eq!(design(&s), output);
    // Failed opens must leave the original file's exclusive ownership intact.
    assert!(Session::open_owned(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), disk);
}
