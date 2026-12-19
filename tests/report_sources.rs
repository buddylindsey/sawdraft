use sawdraft::{
    application::{PurchaseBasis, Session},
    defaults, export,
    measure::Length,
    model::*,
};
#[path = "support/cut_accounting.rs"]
mod cut_accounting;

fn n(value: &str) -> Length {
    value.parse().unwrap()
}

fn project() -> Project {
    let mut project = defaults::legacy_project();
    project.id = "report-source-test".into();
    project.rooms[0].runs.clear();
    let mut run = Run::new("Kitchen", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    for id in ["cab-a", "cab-b"] {
        let mut cabinet = Cabinet::preset(CabinetKind::Base, id);
        cabinet.id = id.into();
        cabinet.width = n("30");
        cabinet.offset = if id == "cab-a" { n("0") } else { n("36") };
        run.cabinets.push(cabinet);
    }
    project.rooms[0].runs.push(run);
    for stock in &mut project.stocks {
        stock.price_cents = Some(1000);
    }
    project
}

#[test]
fn guide_inputs_are_lightweight_and_scoped_sources_always_start_from_the_whole_snapshot() {
    let session = Session::new(project());
    let whole = session.report_source();
    assert_eq!(whole.project(), session.project());
    assert_eq!(
        serde_json::to_value(whole.design()).unwrap(),
        serde_json::to_value(session.design()).unwrap()
    );
    assert!(!whole.calculations_ready());
    let _guide_parts = &whole.design().parts;
    assert!(!whole.calculations_ready());

    let cabinet_a = whole
        .with_scope(
            "cabinet",
            "cab-a",
            "Cabinet A",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    let cabinet_b = cabinet_a
        .with_scope(
            "cabinet",
            "cab-b",
            "Cabinet B",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    assert!(
        cabinet_b
            .design()
            .parts
            .iter()
            .any(|part| part.cabinet_id == "cab-b")
    );
    assert!(
        !cabinet_b
            .design()
            .parts
            .iter()
            .any(|part| part.cabinet_id == "cab-a")
    );

    let allocation = cabinet_a
        .with_scope(
            "cabinet",
            "cab-b",
            "Cabinet B",
            PurchaseBasis::CombinedAllocation,
        )
        .unwrap();
    assert_eq!(allocation.project(), session.project());
    assert_eq!(
        serde_json::to_value(allocation.design()).unwrap(),
        serde_json::to_value(session.design()).unwrap()
    );
    assert_eq!(allocation.key().scope_id, "cab-b");
    assert!(!whole.calculations_ready());
    assert!(std::ptr::eq(
        allocation.calculations().unwrap(),
        whole.calculations().unwrap()
    ));
    assert!(whole.calculations_ready());
    assert!(std::ptr::eq(
        whole.calculations().unwrap(),
        whole.clone().calculations().unwrap()
    ));
}

#[test]
fn reopened_same_id_and_revision_gets_a_distinct_report_owner() {
    let original = Session::new(project());
    let mut replacement = original.project().clone();
    replacement
        .materials
        .iter_mut()
        .find(|material| material.id == "ply34")
        .unwrap()
        .thickness = n("11/16");
    let path = std::env::temp_dir().join(format!("report-reopen-{}.json", uuid::Uuid::new_v4()));
    let mut replacement_session = Session::new(replacement);
    replacement_session.save_as(&path).unwrap();
    drop(replacement_session); // Reopening follows closing the original owner.
    let mut reopened = Session::new(original.project().clone());
    reopened.open(&path).unwrap();
    assert_eq!(original.project().id, reopened.project().id);
    assert_eq!(original.project().revision, reopened.project().revision);
    let original_stock = original
        .project()
        .materials
        .iter()
        .find(|material| material.id == "ply34")
        .unwrap();
    let reopened_stock = reopened
        .project()
        .materials
        .iter()
        .find(|material| material.id == "ply34")
        .unwrap();
    assert_ne!(original_stock.thickness, reopened_stock.thickness);
    assert_ne!(
        original.report_source().key().session_id,
        reopened.report_source().key().session_id
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn captured_report_inputs_and_cuts_stay_bound_to_the_accepted_geometry_and_materials() {
    let original = Session::new(project());
    let captured = original.report_source();
    let old_project = captured.project().clone();
    let old_design = serde_json::to_value(captured.design()).unwrap();

    let mut changed_project = original.project().clone();
    changed_project.cabinet_mut("cab-a").unwrap().width = n("36");
    changed_project
        .materials
        .iter_mut()
        .find(|material| material.id == "ply34")
        .unwrap()
        .thickness = n("11/16");
    let replacement = Session::new(changed_project);
    assert_eq!(captured.key().project_id, replacement.project().id);
    assert_eq!(captured.key().revision, replacement.project().revision);
    assert_eq!(captured.project(), &old_project);
    assert_eq!(serde_json::to_value(captured.design()).unwrap(), old_design);

    let new_source = replacement.report_source();
    assert_eq!(
        new_source.project().cabinet("cab-a").unwrap().2.width,
        n("36")
    );
    assert_ne!(
        serde_json::to_value(new_source.design()).unwrap(),
        old_design
    );
    let old_calculations = captured.calculations().unwrap();
    let new_calculations = new_source.calculations().unwrap();
    cut_accounting::reconcile(
        captured.project(),
        captured.design(),
        &old_calculations.cuts,
    )
    .unwrap();
    cut_accounting::reconcile(
        new_source.project(),
        new_source.design(),
        &new_calculations.cuts,
    )
    .unwrap();
    assert_ne!(
        serde_json::to_value(&old_calculations.cuts).unwrap(),
        serde_json::to_value(&new_calculations.cuts).unwrap()
    );

    let scoped = captured
        .with_scope(
            "cabinet",
            "cab-a",
            "Cabinet A",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    let scoped_calculations = scoped.calculations().unwrap();
    cut_accounting::reconcile(scoped.project(), scoped.design(), &scoped_calculations.cuts)
        .unwrap();
    assert!(
        scoped
            .design()
            .parts
            .iter()
            .all(|part| part.cabinet_id == "cab-a")
    );
}

#[test]
fn full_export_publishes_one_new_packet_directory_and_preserves_destination_files() {
    let session = Session::new(project());
    let source = session.report_source();
    let directory = std::env::temp_dir().join(format!("report-source-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("shop-notes.txt"), "keep these notes").unwrap();
    let paths = export::export_all(&source, &directory).unwrap();
    assert!(!paths.is_empty());
    let packet = paths[0].parent().unwrap();
    assert!(packet.starts_with(&directory));
    assert!(
        paths
            .iter()
            .all(|path| path.is_file() && path.parent() == Some(packet))
    );
    assert_eq!(
        std::fs::read_to_string(directory.join("shop-notes.txt")).unwrap(),
        "keep these notes"
    );
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn independent_and_allocation_exports_keep_source_aliases_and_scope_provenance() {
    let session = Session::new(project());
    let whole = session.report_source();
    let original_alias = whole.aliases().cabinet("cab-b").unwrap().to_string();
    let independent = whole
        .with_scope(
            "cabinet",
            "cab-b",
            "Cabinet B",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    let allocation = whole
        .with_scope(
            "cabinet",
            "cab-b",
            "Cabinet B",
            PurchaseBasis::CombinedAllocation,
        )
        .unwrap();
    assert_eq!(
        independent.aliases().cabinet("cab-b"),
        Some(original_alias.as_str())
    );

    let directory = std::env::temp_dir().join(format!("report-scopes-{}", uuid::Uuid::new_v4()));
    let standalone_files = export::export_scoped_plan(&independent, &directory, false).unwrap();
    let standalone_csv = standalone_files
        .iter()
        .find(|path| path.file_name().is_some_and(|name| name == "parts-all.csv"))
        .unwrap();
    let standalone = std::fs::read_to_string(standalone_csv).unwrap();
    assert!(standalone.contains("report_scope,report_scope_id,report_scope_name,purchase_basis"));
    assert!(standalone.contains("cabinet,cab-b,Cabinet B,standalone_scope_plan"));
    let alias_csv = standalone_files
        .iter()
        .find(|path| path.file_name().is_some_and(|name| name == "aliases.csv"))
        .unwrap();
    assert!(alias_csv.is_file());

    let allocation_files = export::export_allocation(&allocation, &directory).unwrap();
    assert!(allocation_files.iter().all(|path| path.is_file()));
    let allocation_csv = allocation_files
        .iter()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "allocation.csv")
        })
        .unwrap();
    let data = std::fs::read_to_string(allocation_csv).unwrap();
    assert!(data.contains("cabinet,cab-b,Cabinet B"));
    assert!(data.contains("combined_project_allocation"));
    assert!(!allocation_files.iter().any(|path| {
        path.file_name()
            .is_some_and(|name| name == "cut-layouts.csv")
    }));
    std::fs::remove_dir_all(directory).unwrap();
}
