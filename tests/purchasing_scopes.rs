use sawdraft::{
    application, cutting, defaults, estimate, export, measure::Length, model::*, purchasing,
};
fn fixture() -> (Project, Design) {
    let mut p = defaults::legacy_project();
    p.id = "scope-project".into();
    p.revision = 17;
    p.rooms[0].id = "room".into();
    let mut run = Run::new("Kitchen", RunKind::Wall);
    run.id = "run".into();
    for id in ["a", "b"] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.cutting.trim = Length::ZERO;
    for s in &mut p.stocks {
        s.price_cents = Some(10000);
    }
    p.hardware[0].package_quantity = 4;
    p.hardware[0].price_cents = Some(1200);
    let part = |id: &str, cab: &str| Part {
        id: id.into(),
        cabinet_id: cab.into(),
        run_id: "run".into(),
        room_id: "room".into(),
        name: "Panel, \"oak\"\nkeep grain".into(),
        role: "platform".into(),
        material_id: "ply34".into(),
        width: Length::whole(10),
        length: Length::whole(20),
        thickness: "3/4".parse().unwrap(),
        finished_width: Length::whole(10),
        finished_length: Length::whole(20),
        finished_thickness: None,
        quantity: 1,
        grain: Grain::AlongLength,
        allow_rotation: false,
        origin: [Length::ZERO; 3],
        axes: [Axis::X, Axis::Z],
        machining: vec![],
        ready: true,
        notes: vec![],
        assembly_step: 1,
        shared_with: vec![],
    };
    let mut shared = part("legacy-shared", "a");
    shared.shared_with = vec!["b".into(), "a".into()];
    let d = Design {
        parts: vec![part("a-panel", "a"), part("b-panel", "b"), shared],
        hardware: ["a", "b"]
            .iter()
            .map(|id| HardwareUse {
                hardware_id: p.hardware[0].id.clone(),
                cabinet_id: (*id).into(),
                quantity: 2,
                purpose: "test assignment".into(),
                ready: true,
            })
            .collect(),
        ..Default::default()
    };
    (p, d)
}
fn records(data: &str) -> Vec<Vec<String>> {
    let mut rows = vec![];
    let mut fields = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = data.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => fields.push(std::mem::take(&mut field)),
            '\n' if !quoted => {
                fields.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut fields));
            }
            '\r' if !quoted => {}
            c => field.push(c),
        }
    }
    assert!(!quoted);
    rows
}
#[test]
fn combined_cost_and_provenance_reconcile_without_duplicate_shared_parts() {
    let (p, d) = fixture();
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    assert!(cuts.exclusions.is_empty());
    assert_eq!(cuts.sheets.len(), 1);
    assert_eq!(e.purchase_total_cents, Some(11200));
    let a = purchasing::allocated_cost(&p, &e, "cabinet", "a")
        .unwrap()
        .unwrap();
    let b = purchasing::allocated_cost(&p, &e, "cabinet", "b")
        .unwrap()
        .unwrap();
    assert_eq!(a, 5600);
    assert_eq!(a + b, 11200);
    for (kind, id) in [
        ("run", "run"),
        ("room", "room"),
        ("project", "scope-project"),
    ] {
        assert_eq!(
            purchasing::allocated_cost(&p, &e, kind, id).unwrap(),
            Some(11200)
        );
    }
    let stock = e.lines.iter().find(|l| l.kind == "stock").unwrap();
    let contributors = purchasing::contributors(&p, &d, &cuts, stock);
    assert_eq!(
        contributors
            .iter()
            .filter(|c| c.part_id.as_deref() == Some("legacy-shared"))
            .count(),
        2
    );
    assert!(
        contributors
            .iter()
            .all(|c| c.stock_plan_id.as_deref() == Some(cuts.sheets[0].id.as_str()))
    );
    let h = e.lines.iter().find(|l| l.kind == "hardware").unwrap();
    assert_eq!(h.purchase_quantity, 1);
    assert_eq!(purchasing::contributors(&p, &d, &cuts, h).len(), 2);
    assert!(purchasing::allocated_cost(&p, &e, "cabinet", "deleted").is_err());
    let mut stale = e.clone();
    stale.revision += 1;
    assert!(purchasing::allocated_cost(&p, &stale, "project", &p.id).is_err());
}
#[test]
fn standalone_export_preserves_source_parts_and_quotes_multiline_context() {
    let (p, d) = fixture();
    let (scoped, sd) = application::scoped_export(&p, &d, "cabinet", "b").unwrap();
    assert_eq!(sd.parts.len(), 2);
    for part in &sd.parts {
        assert_eq!(
            serde_json::to_value(part).unwrap(),
            serde_json::to_value(d.parts.iter().find(|source| source.id == part.id).unwrap())
                .unwrap()
        );
    }
    let cuts = cutting::optimize(&scoped, &sd);
    let e = estimate::estimate(&scoped, &sd, &cuts);
    assert_eq!(e.purchase_total_cents, Some(11200));
    let dir = std::env::temp_dir().join(format!("scope-plan-{}", uuid::Uuid::new_v4()));
    let name = "Cabinet, \"B\"\nwall";
    let scope = export::ReportScope {
        kind: "cabinet",
        id: "b",
        name,
    };
    let out = export::export_scoped_plan(&scoped, &sd, &cuts, &e, &scope, &dir, false).unwrap();
    for path in &out {
        if path.extension().is_some_and(|e| e == "csv") {
            let rows = records(&std::fs::read_to_string(path).unwrap());
            for row in rows.iter().skip(1) {
                assert_eq!(row.len(), rows[0].len(), "{}", path.display());
                assert_eq!(&row[..4], &["cabinet", "b", name, "standalone_scope_plan"]);
            }
        }
    }
    let rows = records(&std::fs::read_to_string(dir.join("parts-all.csv")).unwrap());
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .any(|r| r.iter().any(|c| c == "Panel, \"oak\"\nkeep grain"))
    );
    let pdf = String::from_utf8_lossy(
        &std::fs::read(
            out.iter()
                .find(|p| p.extension().is_some_and(|e| e == "pdf"))
                .unwrap(),
        )
        .unwrap(),
    )
    .into_owned();
    assert!(pdf.contains("Standalone shopping plan"));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn allocation_export_has_cost_context_and_no_scoped_buy_counts_or_maps() {
    let (p, d) = fixture();
    let cuts = cutting::optimize(&p, &d);
    let mut e = estimate::estimate(&p, &d, &cuts);
    e.missing_prices.push("Unpriced option".into());
    let dir = std::env::temp_dir().join(format!("scope-allocation-{}", uuid::Uuid::new_v4()));
    let scope = export::ReportScope {
        kind: "cabinet",
        id: "a",
        name: "Cabinet A",
    };
    let out = export::export_allocation(&p, &d, &cuts, &e, &scope, &dir).unwrap();
    assert_eq!(out.len(), 4);
    assert!(!dir.join("purchases.csv").exists());
    assert!(!dir.join("cut-layouts.csv").exists());
    let csv = std::fs::read_to_string(dir.join("allocation.csv")).unwrap();
    assert!(csv.contains("5600"));
    assert!(csv.contains("combined_project_allocation"));
    assert!(!csv.contains("purchase_units"));
    let rows = records(&std::fs::read_to_string(dir.join("contributors.csv")).unwrap());
    let cabinet_col = rows[0].iter().position(|h| h == "cabinet_id").unwrap();
    assert!(rows.iter().skip(1).all(|r| r[cabinet_col] == "a"));
    assert!(
        std::fs::read_to_string(dir.join("allocation-issues.csv"))
            .unwrap()
            .contains("Unpriced option")
    );
    let pdf = String::from_utf8_lossy(&std::fs::read(out.last().unwrap()).unwrap()).into_owned();
    assert!(pdf.contains("Share of combined project purchases"));
    assert!(!pdf.contains("Cut layout"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_allocation_includes_unowned_run_component_provenance() {
    let (p, mut d) = fixture();
    let mut panel = d.parts.remove(0);
    panel.id = "run-panel".into();
    panel.cabinet_id.clear();
    panel.shared_with.clear();
    d.parts = vec![panel];
    d.hardware.clear();
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    assert_eq!(
        purchasing::allocated_cost(&p, &e, "run", "run").unwrap(),
        Some(10000)
    );
    let dir = std::env::temp_dir().join(format!("run-allocation-{}", uuid::Uuid::new_v4()));
    let scope = export::ReportScope {
        kind: "run",
        id: "run",
        name: "Kitchen",
    };
    let out = export::export_allocation(&p, &d, &cuts, &e, &scope, &dir).unwrap();
    let csv = std::fs::read_to_string(dir.join("contributors.csv")).unwrap();
    assert!(csv.contains("run-panel"));
    assert!(csv.contains("Independent run component"));
    let pdf = String::from_utf8_lossy(&std::fs::read(out.last().unwrap()).unwrap()).into_owned();
    assert!(pdf.contains("run-panel"));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn missing_prices_remain_unknown_in_scope_costs() {
    let (mut p, d) = fixture();
    p.hardware[0].price_cents = None;
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    assert_eq!(e.purchase_total_cents, None);
    assert_eq!(
        purchasing::allocated_cost(&p, &e, "cabinet", "a").unwrap(),
        None
    );
    assert_eq!(
        purchasing::allocated_cost(&p, &e, "run", "run").unwrap(),
        None
    );
}
