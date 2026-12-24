//! Read-only UI contract for #52. New APIs expected:
//! EffectiveConstruction::material_source(MaterialRole) -> PlywoodSource;
//! ChangePreview::plywood_type_counts(PlywoodCabinetType) -> a value with
//! public usize `affected` and `exceptions` fields. Counts are logical owners
//! within the requested type: changed effective plywood = affected; a cabinet
//! choice shielding a changed type selection = exception. A partial exception
//! may be counted in both, but each linked assembly is counted only once.
#[path = "support/type_plywood.rs"]
mod support;
use sawdraft::{
    application::Session,
    construction::{EffectiveConstruction, MaterialRole, PlywoodSource},
    model::{PlywoodCabinetType, PlywoodChoice},
};
use serde_json::json;
use support::*;

#[test]
fn provenance_and_preview_counts_use_logical_owners_and_exclude_supporting_base() {
    let f = fixture();
    let mut p = f.project;
    // Set existing explicit contexts on both physical boxes. This tests #52's
    // preservation/counting, without requiring #53's root override editor.
    for id in modules(&p, &f.floor) {
        p.cabinet_mut(&id)
            .unwrap()
            .plywood_context
            .insert(MaterialRole::Back, PlywoodChoice::FamilyId("birch".into()));
    }
    let mut s = Session::new(p);
    let before = s.project().clone();
    let candidate = selected(s.project(), json!({"bookcase":{"general":"walnut"}}));
    let preview = s.preview_project(candidate);
    let counts = preview.plywood_type_counts(PlywoodCabinetType::Bookcase);
    // One two-box floor bookcase and one supported bookcase = two owners.
    assert_eq!((counts.affected, counts.exceptions), (2, 1));
    assert_eq!(
        preview
            .plywood_type_counts(PlywoodCabinetType::Base)
            .affected,
        0
    );
    assert_eq!(
        preview
            .plywood_type_counts(PlywoodCabinetType::Upper)
            .affected,
        0
    );
    assert_eq!(s.project(), &before);
    s.apply(preview).unwrap();
    for root in [&f.floor, &f.supported] {
        for id in modules(s.project(), root) {
            let view = s
                .project()
                .construction(s.project().cabinet(&id).unwrap().2)
                .unwrap();
            assert_eq!(view.owner().root().id, *root);
            assert_eq!(
                view.material_source(MaterialRole::Case),
                PlywoodSource::CabinetType(PlywoodCabinetType::Bookcase)
            );
            assert_eq!(
                view.material_source(MaterialRole::Frame),
                PlywoodSource::Construction
            );
            assert_role(&s, &id, MaterialRole::Case, "walnut-34");
            if root == &f.floor {
                assert_eq!(
                    view.material_source(MaterialRole::Back),
                    PlywoodSource::Cabinet
                );
                assert_role(&s, &id, MaterialRole::Back, "birch-14");
            }
        }
    }
    for id in ["support", "upper", "tall"] {
        let view = s
            .project()
            .construction(s.project().cabinet(id).unwrap().2)
            .unwrap();
        assert_eq!(
            view.material_source(MaterialRole::Case),
            PlywoodSource::Project
        );
        assert_role(&s, id, MaterialRole::Case, "birch-34");
    }
    // A fully explicit multi-box owner is one exception and is not affected.
    let mut next = s.project().clone();
    for id in modules(&next, &f.floor) {
        for role in EffectiveConstruction::PLYWOOD_ROLES {
            next.cabinet_mut(&id)
                .unwrap()
                .plywood_context
                .insert(role, PlywoodChoice::FamilyId("birch".into()));
        }
    }
    s.apply(s.preview_project(next)).unwrap();
    let preview = s.preview_project(selected(
        s.project(),
        json!({"bookcase":{"general":"maple"}}),
    ));
    let counts = preview.plywood_type_counts(PlywoodCabinetType::Bookcase);
    assert_eq!((counts.affected, counts.exceptions), (1, 1));
    s.apply(preview).unwrap();
    let noop = s.preview_project(s.project().clone());
    assert_eq!(
        noop.plywood_type_counts(PlywoodCabinetType::Bookcase)
            .affected,
        0
    );
    // Returning to project inheritance changes the supported bookcase only.
    let reset = s.preview_project(selected(s.project(), serde_json::Value::Null));
    assert_eq!(
        reset
            .plywood_type_counts(PlywoodCabinetType::Bookcase)
            .affected,
        1
    );
    s.apply(reset).unwrap();
    let view = s
        .project()
        .construction(s.project().cabinet(&f.supported).unwrap().2)
        .unwrap();
    assert_eq!(
        view.material_source(MaterialRole::Case),
        PlywoodSource::Project
    );
    assert_role(&s, &f.supported, MaterialRole::Case, "birch-34");
}
