//! Issue #49's proposed public JSON contract. Families are catalog data only;
//! nominal_thickness is an exact Length, never inferred from Material::nominal.
use sawdraft::{application::Session, defaults, model::*, persistence};
use serde_json::{Value, json};

fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Catalog test", RunKind::Wall);
    run.id = "catalog-run".into();
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Catalog cabinet");
    cabinet.id = "catalog-cabinet".into();
    run.cabinets.push(cabinet);
    p.rooms[0].runs = vec![run];
    let material = p.materials.iter_mut().find(|m| m.id == "ply34").unwrap();
    material.thickness = l("23/32");
    material.nominal = "Custom shop label; nominal size unknown".into();
    p
}

fn families() -> Value {
    json!([{
        "id": "walnut-family", "name": "Shop walnut",
        "variants": [
            {"nominal_thickness": "3/4", "material_id": "ply34"},
            {"nominal_thickness": "1/4", "material_id": "ply14"}
        ],
        "appearance": {"color": "#76543B"}
    }])
}

fn with_families(p: &Project, catalog: Value) -> Value {
    let mut value = serde_json::to_value(p).unwrap();
    value["format_version"] = json!(19);
    value["plywood_families"] = catalog;
    value
}

fn load(value: &Value) -> Project {
    persistence::parse_project(&value.to_string())
        .expect("optional plywood family project must load")
}

fn catalog(p: &Project) -> Value {
    serde_json::to_value(p).unwrap()["plywood_families"].clone()
}

fn assert_variants(family: &Value, p: &Project) {
    let variants = family["variants"].as_array().unwrap();
    assert_eq!(
        variants.len(),
        2,
        "do not invent missing thickness variants"
    );
    for (nominal, actual) in [("3/4", "23/32"), ("1/4", "1/4")] {
        let variant = variants
            .iter()
            .find(|v| {
                serde_json::from_value::<sawdraft::measure::Length>(v["nominal_thickness"].clone())
                    .unwrap()
                    == l(nominal)
            })
            .expect("retain the explicit nominal requirement key");
        let material = p
            .material(variant["material_id"].as_str().unwrap())
            .unwrap();
        assert_eq!(material.thickness, l(actual));
    }
}

#[test]
fn project_round_trip_keeps_exact_nominal_keys_and_optional_appearance() {
    let original = fixture();
    for appearance in [true, false] {
        let mut data = families();
        if !appearance {
            data[0].as_object_mut().unwrap().remove("appearance");
        }
        let p = load(&with_families(&original, data));
        let saved = catalog(&p);
        assert_variants(&saved[0], &p);
        assert_eq!(saved[0]["id"], "walnut-family");
        assert_eq!(saved[0]["name"], "Shop walnut");
        for (nominal, id) in [("3/4", "ply34"), ("1/4", "ply14")] {
            let variant = saved[0]["variants"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["material_id"] == id)
                .expect("retain exact material reference");
            assert_eq!(
                serde_json::from_value::<sawdraft::measure::Length>(
                    variant["nominal_thickness"].clone()
                )
                .unwrap(),
                l(nominal)
            );
        }
        assert_eq!(p.materials, original.materials);
        assert_eq!(p.stocks, original.stocks);
        assert_eq!(
            catalog(&p)[0]["appearance"],
            if appearance {
                json!({"color":"#76543B"})
            } else {
                Value::Null
            }
        );
        let path = std::env::temp_dir().join(format!("family-{}.json", uuid::Uuid::new_v4()));
        persistence::save_project(&p, &path).unwrap();
        let reopened = persistence::load_project(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(p, reopened);
        assert!(p.format_version > 18);
    }
}

#[test]
fn invalid_and_ambiguous_families_are_rejected_in_both_document_kinds() {
    let valid = with_families(&fixture(), families());
    let p = load(&valid); // Positive control: rejection must not mean unsupported feature.
    let doc = persistence::cabinet_document(&p, "catalog-cabinet").unwrap();
    let portable = serde_json::to_value(doc).unwrap();
    persistence::parse_cabinet(&portable.to_string()).unwrap();
    let mut cases = Vec::new();
    let mut duplicate = families();
    let repeated = duplicate[0].clone();
    duplicate.as_array_mut().unwrap().push(repeated);
    cases.push(("duplicate family identity", duplicate));
    for key in ["3/4", "0.75 in", "19.05 mm"] {
        let mut ambiguous = families();
        ambiguous[0]["variants"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "nominal_thickness":key, "material_id":"ply14"
            }));
        cases.push(("equivalent nominal keys are ambiguous", ambiguous));
    }
    for (field, value) in [
        ("material_id", "missing-material"),
        ("material_id", "poplar"),
        ("nominal_thickness", "0"),
        ("nominal_thickness", "-1/4"),
        ("nominal_thickness", "1/0"),
        ("nominal_thickness", "unknown"),
    ] {
        let mut bad = families();
        bad[0]["variants"][0][field] = json!(value);
        cases.push((field, bad));
    }
    for (reason, bad) in cases {
        let mut project = valid.clone();
        project["plywood_families"] = bad.clone();
        assert!(
            persistence::parse_project(&project.to_string()).is_err(),
            "{reason}"
        );
        let mut cabinet = portable.clone();
        cabinet["plywood_families"] = bad;
        assert!(
            persistence::parse_cabinet(&cabinet.to_string()).is_err(),
            "{reason}"
        );
    }
}

#[test]
fn session_catalog_edit_is_cancellable_undoable_and_rejects_dangling_references() {
    let mut s = Session::new(fixture());
    let before = s.project().clone();
    let design = serde_json::to_value(s.design()).unwrap();
    let candidate = load(&with_families(s.project(), families()));
    let preview = s.preview_project(candidate.clone());
    assert_eq!(s.project(), &before);
    drop(preview);
    s.apply(s.preview_project(candidate)).unwrap();
    assert_variants(&catalog(s.project())[0], s.project());
    assert_eq!(serde_json::to_value(s.design()).unwrap(), design);
    assert_eq!(s.project().stocks, before.stocks);
    assert!(s.undo());
    assert!(catalog(s.project()).is_null() || catalog(s.project()) == json!([]));
    assert!(s.redo());
    let accepted = s.project().clone();
    // Bypass file validation to exercise the actual GUI acceptance boundary.
    let mut invalid = serde_json::to_value(s.project()).unwrap();
    invalid["plywood_families"][0]["variants"][0]["material_id"] = json!("missing");
    let invalid: Project = serde_json::from_value(invalid).unwrap();
    assert!(s.apply(s.preview_project(invalid)).is_err());
    assert_eq!(s.project(), &accepted);
}

#[test]
fn absent_catalog_preserves_legacy_fallback_without_guessing_custom_nominal_data() {
    let original = fixture();
    let mut legacy = serde_json::to_value(&original).unwrap();
    legacy["format_version"] = json!(18);
    legacy.as_object_mut().unwrap().remove("plywood_families");
    let old = persistence::parse_project(&legacy.to_string()).unwrap();
    assert!(catalog(&old).is_null() || catalog(&old) == json!([]));
    let old_session = Session::new(old);
    let with_catalog = Session::new(load(&with_families(&original, families())));
    assert_eq!(
        serde_json::to_value(old_session.design()).unwrap(),
        serde_json::to_value(with_catalog.design()).unwrap()
    );
    assert_eq!(
        old_session.project().materials,
        with_catalog.project().materials
    );
    assert_eq!(
        with_catalog.project().material("ply34").unwrap().nominal,
        "Custom shop label; nominal size unknown"
    );
    let mut newest_absent = legacy.clone();
    newest_absent["format_version"] = json!(19);
    let reopened = load(&newest_absent);
    assert!(catalog(&reopened).is_null() || catalog(&reopened) == json!([]));
    let mut illegal_old = legacy;
    illegal_old["plywood_families"] = families();
    assert!(
        persistence::parse_project(&illegal_old.to_string()).is_err(),
        "frozen project v18 must not acquire new fields"
    );
    let mut old_doc = serde_json::to_value(
        persistence::cabinet_document(old_session.project(), "catalog-cabinet").unwrap(),
    )
    .unwrap();
    old_doc["format_version"] = json!(9);
    old_doc["cabinet"]
        .as_object_mut()
        .unwrap()
        .remove("finish_panels");
    old_doc.as_object_mut().unwrap().remove("plywood_families");
    persistence::parse_cabinet(&old_doc.to_string()).unwrap();
    old_doc["plywood_families"] = families();
    assert!(
        persistence::parse_cabinet(&old_doc.to_string()).is_err(),
        "frozen cabinet v9 must not acquire new fields"
    );
}

#[test]
fn portable_families_round_trip_and_remap_conflicting_catalog_ids() {
    let source = load(&with_families(&fixture(), families()));
    let doc = persistence::cabinet_document(&source, "catalog-cabinet").unwrap();
    assert!(doc.format_version > 9);
    let encoded = serde_json::to_value(&doc).unwrap();
    assert_eq!(encoded["plywood_families"], catalog(&source));
    assert_eq!(
        persistence::parse_cabinet(&encoded.to_string()).unwrap(),
        doc
    );
    let mut identical = Session::new(source.clone());
    let room = identical.project().rooms[0].id.clone();
    let preview = identical
        .preview_import(&encoded.to_string(), &room, "catalog-run")
        .unwrap();
    identical.apply(preview).unwrap();
    assert_eq!(
        catalog(identical.project()),
        catalog(&source),
        "identical family definitions must be reused"
    );
    let mut destination = fixture();
    destination
        .materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .thickness = l("3/4");
    let mut destination_family = families();
    destination_family[0]["name"] = json!("Existing birch");
    let mut s = Session::new(load(&with_families(&destination, destination_family)));
    let before = s.project().clone();
    let room = s.project().rooms[0].id.clone();
    let preview = s
        .preview_import(&encoded.to_string(), &room, "catalog-run")
        .unwrap();
    assert_eq!(s.project(), &before);
    s.apply(preview).unwrap();
    assert_eq!(s.project().material("ply34").unwrap().thickness, l("3/4"));
    let result = catalog(s.project());
    assert_eq!(result.as_array().unwrap().len(), 2);
    let existing = result
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "walnut-family")
        .unwrap();
    assert_eq!(existing["name"], "Existing birch");
    let imported = result
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "Shop walnut")
        .unwrap();
    assert_ne!(imported["id"], "walnut-family");
    assert_variants(imported, s.project());
    assert_eq!(imported["appearance"], json!({"color":"#76543B"}));
    persistence::validate_references(s.project()).unwrap();
    let imported_id = s.project().rooms[0].runs[0]
        .cabinets
        .last()
        .unwrap()
        .id
        .clone();
    let again = persistence::cabinet_document(s.project(), &imported_id).unwrap();
    let again = persistence::parse_cabinet(&serde_json::to_string(&again).unwrap()).unwrap();
    let catalog_again = serde_json::to_value(again).unwrap()["plywood_families"].clone();
    assert!(catalog_again.as_array().unwrap().contains(imported));
    assert!(s.undo());
    assert_eq!(catalog(s.project()), catalog(&before));
    assert!(s.redo());
    assert_eq!(catalog(s.project()), result);
}
