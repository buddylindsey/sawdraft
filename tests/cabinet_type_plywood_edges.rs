#[path = "support/type_plywood.rs"]
mod support;

use sawdraft::{
    application::Session,
    construction::{MaterialRole, PlywoodSource},
    model::PlywoodCabinetType,
    persistence,
};
use serde_json::json;
use support::*;

#[test]
fn type_only_selections_export_effective_context_without_pinning_project() {
    let f = fixture();
    let mut p = selected(&f.project, json!({"base":{"general":"walnut"}}));
    p.plywood_defaults = None;
    let session = Session::new(p);
    let doc = persistence::cabinet_document(session.project(), "doors").unwrap();
    let encoded = serde_json::to_value(&doc).unwrap();
    assert_eq!(
        encoded["cabinet"]["plywood_context"]["case"],
        json!({"family_id":"walnut"})
    );
    assert!(doc.plywood_families.iter().any(|f| f.id == "walnut"));
    assert!(
        session
            .project()
            .cabinet("doors")
            .unwrap()
            .2
            .plywood_context
            .is_empty()
    );
    persistence::parse_cabinet(&serde_json::to_string(&doc).unwrap()).unwrap();
}

#[test]
fn sparse_type_validation_and_noop_counts_preserve_sources() {
    let f = fixture();
    let p = selected(&f.project, json!({"base":{"roles":{"back":"walnut"}}}));
    let session = Session::new(p);
    let view = session
        .project()
        .construction(session.project().cabinet("doors").unwrap().2)
        .unwrap();
    assert_eq!(
        view.material_source(MaterialRole::Back),
        PlywoodSource::CabinetType(PlywoodCabinetType::Base)
    );
    assert_eq!(
        view.material_source(MaterialRole::Case),
        PlywoodSource::Project
    );
    let counts = session
        .preview_project(session.project().clone())
        .plywood_type_counts(PlywoodCabinetType::Base);
    assert_eq!((counts.affected, counts.exceptions), (0, 0));
    for invalid in [
        json!({"base":{"general":"missing"}}),
        json!({"base":{"roles":{"frame":"walnut"}}}),
        json!({"drawer":{"general":"walnut"}}),
    ] {
        let mut value = serde_json::to_value(session.project()).unwrap();
        value["plywood_type_defaults"] = invalid;
        assert!(persistence::parse_project(&value.to_string()).is_err());
    }
    let mut value = serde_json::to_value(session.project()).unwrap();
    value
        .as_object_mut()
        .unwrap()
        .remove("plywood_type_defaults");
    value["format_version"] = json!(20);
    let migrated = persistence::parse_project(&value.to_string()).unwrap();
    assert_eq!(migrated.format_version, 23);
    assert!(migrated.plywood_type_defaults.is_empty());
    assert!(
        serde_json::to_value(migrated)
            .unwrap()
            .get("plywood_type_defaults")
            .is_none()
    );
}
