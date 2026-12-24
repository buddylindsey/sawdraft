//! #58: exported facts from accepted Session snapshots, not hand-edited Designs.
use sawdraft::{
    appliances,
    application::{PurchaseBasis, ReportSource, Session},
    construction::MaterialRole,
    defaults, export,
    measure::Length,
    model::*,
    project_work,
};
use std::{collections::BTreeMap, path::PathBuf};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.id = "material-demand".into();
    p.rooms[0].ceiling = l("108");
    p.rooms[0].width = l("300");
    let mut run = Run::new("Controlled wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("240");
    run.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![run];
    p.cutting.trim = l("1/4");
    p.cutting.kerf = l("1/8");
    p.cutting.max_panel_width = l("48");
    p.cutting.max_panel_length = l("96");
    p.cutting.use_offcuts = true;
    for profile in &mut p.profiles {
        profile.edge_allowance = Length::ZERO;
    }
    for (id, thickness) in [
        ("birch", "3/4"),
        ("walnut", "23/32"),
        ("walnut-thin", "1/2"),
    ] {
        let mut m = p.material("ply34").unwrap().clone();
        m.id = id.into();
        // Identical labels deliberately cannot serve as physical identity.
        m.name = match id { "birch" => "Birch select plywood", "walnut" => "Walnut architectural veneer plywood with balanced core and matched faces from the specially ordered workshop catalog", _ => "Walnut utility plywood" }.into();
        m.nominal = if id == "walnut-thin" { "1/2" } else { "3/4" }.into();
        m.thickness = l(thickness);
        m.purchase_allowance_percent = 0.;
        p.materials.push(m);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply34")
            .unwrap()
            .clone();
        stock.id = format!("offer-{id}");
        stock.material_id = id.into();
        stock.width = l("48");
        stock.length = l("96");
        stock.price_unit = PriceUnit::Each;
        stock.package_quantity = 1;
        stock.price_cents = Some(match id {
            "birch" => 5000,
            "walnut" => 8000,
            _ => 0,
        });
        stock.available = None;
        stock.existing = false;
        p.stocks.push(stock);
    }
    p.plywood_families.push(PlywoodFamily {
        id: "walnut-family".into(),
        name: "Walnut".into(),
        appearance: None,
        variants: vec![
            PlywoodVariant {
                nominal_thickness: l("3/4"),
                material_id: "walnut".into(),
            },
            PlywoodVariant {
                nominal_thickness: l("1/2"),
                material_id: "walnut-thin".into(),
            },
        ],
    });
    p
}

// Verified test panels are explicit resolved parts, not manufactured by mutating Design.
fn panel(p: &mut Project, id: &str, material: &str, offset: i64) {
    let run = &mut p.rooms[0].runs[0];
    let mut opening = appliances::preset(ApplianceKind::Other, run, 0, Length::whole(offset));
    opening.id = id.into();
    opening.model = "Controlled test appliance".into();
    opening.source = "Synthetic installation envelope for panel-demand test".into();
    opening.body_width = Some(opening.width);
    opening.body_height = Some(opening.height);
    opening.body_depth = Some(opening.depth);
    opening.clearance_left = Some(Length::ZERO);
    opening.clearance_right = Some(Length::ZERO);
    opening.clearance_top = Some(Length::ZERO);
    opening.clearance_back = Some(Length::ZERO);
    opening.clearances_verified = true;
    opening.enclosure_panels.push(EnclosurePanel {
        id: format!("panel-{id}"),
        side: Alignment::Left,
        material_id: material.into(),
        height: l("80"),
        depth: l("40"),
        mount_height: Length::ZERO,
        verified: true,
        source: "Controlled test blank: 40 by 80, no allowance".into(),
    });
    run.appliance_openings.push(opening);
}

fn mixed() -> Project {
    let mut p = fixture();
    for (id, material, offset) in [
        ("b", "birch", 10),
        ("w", "walnut", 60),
        ("t", "walnut-thin", 110),
    ] {
        panel(&mut p, id, material, offset);
    }
    p
}
fn held() -> Project {
    let mut p = mixed();
    p.plywood_families.push(PlywoodFamily {
        id: "missing-family".into(),
        name: "Orchard veneer".into(),
        appearance: None,
        variants: vec![],
    });
    let mut run = Run::new("Held wall", RunKind::Wall);
    run.id = "held-wall".into();
    run.length = l("180");
    run.y = l("120");
    for (id, offset) in [("known-case", "0"), ("unknown-case", "40")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = l(offset);
        c.width = l("30");
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        c.sections[0].shelves.clear();
        c.plywood_context.insert(
            MaterialRole::Back,
            PlywoodChoice::FamilyId("missing-family".into()),
        );
        c.plywood_context.insert(
            MaterialRole::Case,
            if id == "known-case" {
                PlywoodChoice::MaterialId("walnut".into())
            } else {
                PlywoodChoice::FamilyId("missing-family".into())
            },
        );
        run.cabinets.push(c);
    }
    p.rooms[0].runs.push(run);
    p
}
fn publish(source: &ReportSource, label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("issue58-{label}-{}", uuid::Uuid::new_v4()));
    let files = if source.key().purchase_basis == PurchaseBasis::WholeProject {
        export::export_all(source, &dir)
    } else {
        export::export_scoped_plan(source, &dir, false)
    }
    .unwrap();
    let packet = files[0].parent().unwrap().to_path_buf();
    eprintln!("Retained export: {}", packet.display());
    packet
}
fn pdf(dir: &std::path::Path, stem: &str) -> String {
    let file = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name().unwrap().to_str().unwrap().starts_with(stem)
                && p.extension().is_some_and(|e| e == "pdf")
        })
        .unwrap();
    // The exporter writes one uncompressed content stream per page, in page order.
    // Inspect its text commands as src/export/test_build_packet.rs does. Preserve
    // page boundaries and one line per command for the cover/held-page assertions.
    let source = std::fs::read_to_string(file).unwrap();
    assert!(
        !source.contains("/Filter"),
        "expected uncompressed PDF streams"
    );
    let pages = source
        .split("\nstream\n")
        .skip(1)
        .map(|stream| {
            let (content, _) = stream.split_once("endstream").unwrap();
            let lines = content
                .lines()
                .filter_map(|line| {
                    let command = line.strip_suffix(") Tj ET")?;
                    let (_, literal) = command.split_once('(').unwrap();
                    Some(pdf_literal(literal))
                })
                .collect::<Vec<_>>();
            assert!(!lines.is_empty(), "PDF page must contain text commands");
            lines.join("\n")
        })
        .collect::<Vec<_>>();
    assert!(!pages.is_empty(), "PDF must contain page streams");
    pages.join("\u{c}")
}

// Decode exactly the escapes emitted by export::pdf_escape (WinAnsi currency
// bytes plus literal backslashes/parentheses); fail on unexpected encoding.
fn pdf_literal(literal: &str) -> String {
    let mut result = String::new();
    let mut chars = literal.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            result.push(ch);
            continue;
        }
        match chars.next().expect("complete PDF escape") {
            ch @ ('\\' | '(' | ')') => result.push(ch),
            '2' => {
                let octal = (chars.next(), chars.next());
                result.push(match octal {
                    (Some('0'), Some('0')) => '€',
                    (Some('4'), Some('3')) => '£',
                    _ => panic!("unexpected PDF octal escape: {octal:?}"),
                });
            }
            ch => panic!("unexpected PDF escape: {ch:?}"),
        }
    }
    result
}
// CSV reader handles quoted names, commas, escaped quotes and multiline notes.
fn csv(dir: &std::path::Path, name: &str) -> Vec<BTreeMap<String, String>> {
    let data = std::fs::read_to_string(dir.join(name)).unwrap();
    let mut rows = vec![];
    let mut row = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = data.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' if !quoted => {}
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    let headers = rows.remove(0);
    rows.into_iter()
        .map(|r| {
            assert_eq!(r.len(), headers.len());
            headers.iter().cloned().zip(r).collect()
        })
        .collect()
}
fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn buying(source: &ReportSource) -> project_work::ProcurementSummary {
    let c = source.calculations().unwrap();
    project_work::procurement(
        source.project(),
        source.design(),
        &c.cuts,
        &c.estimate,
        &source.key().scope_id,
    )
}
fn panel_contract(source: &ReportSource, dir: &std::path::Path, missing_price: bool) {
    let cuts = &source.calculations().unwrap().cuts;
    assert_eq!(cuts.sheets.len(), 3);
    assert!(cuts.exclusions.is_empty());
    let rows = csv(dir, "cut-list-grouped.csv");
    assert_eq!(rows.len(), 3);
    for (id, thickness) in [
        ("birch", "3/4"),
        ("walnut", "23/32"),
        ("walnut-thin", "1/2"),
    ] {
        let row = rows.iter().find(|r| r["material_id"] == id).unwrap();
        assert_eq!(row["quantity"], "1");
        assert_eq!(row["raw_width_in"].parse::<Length>().unwrap(), l("40"));
        assert_eq!(row["raw_length_in"].parse::<Length>().unwrap(), l("80"));
        assert_eq!(
            row["actual_thickness_in"].parse::<Length>().unwrap(),
            l(thickness)
        );
        assert_eq!(
            row["finished_thickness_in"].parse::<Length>().unwrap(),
            l(thickness)
        );
        let sheet = cuts.sheets.iter().find(|s| s.material_id == id).unwrap();
        assert_eq!(sheet.placements.len(), 1);
        assert_eq!(sheet.thickness, l(thickness));
    }
    let purchases = csv(dir, "purchases.csv");
    assert_eq!(purchases.len(), 3);
    assert!(purchases.iter().all(|r| r["required"] == "1"
        && r["purchase_coverage"] == "1"
        && r["still_to_order"] == "1"));
    let mut costs = purchases
        .iter()
        .map(|r| r["remaining_cost_cents"].clone())
        .collect::<Vec<_>>();
    costs.sort();
    assert_eq!(
        costs,
        if missing_price {
            vec!["5000", "8000", "unknown"]
        } else {
            vec!["0", "5000", "8000"]
        }
    );
    assert_eq!(buying(source).known_cost_cents, 13000);
    assert_eq!(
        buying(source).total_cost_cents,
        if missing_price { None } else { Some(13000) }
    );
    let maps = pdf(dir, "cut-maps-");
    let labels = pdf(dir, "part-labels-");
    for part in &source.design().parts {
        assert_eq!(
            (part.width, part.length, part.quantity),
            (l("40"), l("80"), 1)
        );
        let alias = source.aliases().part(&part.id, 1).unwrap();
        assert!(maps.contains(alias), "map lost {alias}");
        assert!(labels.contains(alias), "paper label lost {alias}");
    }
}
#[test]
fn mixed_exports_preserve_descriptive_nominal_labels_and_exact_physical_facts() {
    let s = Session::new(mixed());
    let source = s.report_source();
    let dir = publish(&source, "complete");
    panel_contract(&source, &dir, false);
    let text = pdf(&dir, "workshop-");
    let legend = text
        .split('\u{c}')
        .find(|p| p.contains("Materials used") && p.contains("On the drawings"))
        .unwrap();
    assert!(
        legend.to_lowercase().matches("birch").count() >= 2
            && legend.to_lowercase().matches("walnut").count() >= 4,
        "drawing legend must identify catalog wood in both compact and full labels: {legend}"
    );
    assert!(legend.contains("3/4") && legend.contains("1/2") && legend.contains("23/32"));
    let full_name = &source.project().material("walnut").unwrap().name;
    assert!(
        full_name
            .split_whitespace()
            .all(|word| compact(legend).contains(word)),
        "full long catalog name must survive wrapping/continuation"
    );
    let cover = text.split('\u{c}').next().unwrap();
    assert!(cover.contains("3 sheets") && cover.contains("130.00"));
}
#[test]
fn unknown_price_keeps_complete_sheet_quantities_and_a_known_cost_subtotal() {
    let mut s = Session::new(mixed());
    let captured = s.report_source();
    let mut next = s.project().clone();
    next.stocks
        .iter_mut()
        .find(|x| x.id == "offer-walnut-thin")
        .unwrap()
        .price_cents = None;
    s.apply(s.preview_project(next)).unwrap();
    let source = s.report_source();
    let dir = publish(&source, "unknown-price");
    panel_contract(&source, &dir, true);
    assert_eq!(buying(&captured).total_cost_cents, Some(13000));
    let text = pdf(&dir, "workshop-");
    let cover = text.split('\u{c}').next().unwrap();
    assert!(
        cover.contains("130.00") && cover.to_lowercase().contains("known"),
        "shopping cover must retain the known 130.00 subtotal when cost is incomplete: {cover}"
    );
    assert!(cover.to_lowercase().contains("incomplete") && cover.contains("Price needed"));
    assert!(cover.contains("3 sheets"));
    assert!(!cover.to_lowercase().contains("quantities incomplete"));
}
#[test]
fn unresolved_rows_describe_each_requirement_without_erasing_known_case_stock() {
    let s = Session::new(held());
    let source = s.report_source();
    let dir = publish(&source, "provenance");
    let rows = csv(&dir, "cut-list-grouped.csv");
    let all = csv(&dir, "parts-all.csv");
    let known = source
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "known-case" && p.role == "case-side")
        .unwrap();
    assert!(!known.ready);
    assert_eq!(known.material_id, "walnut");
    assert_eq!(known.thickness, l("23/32"));
    let row = rows.iter().find(|r| r["part_id"] == known.id).unwrap();
    assert_eq!(
        row["material"],
        source.project().material("walnut").unwrap().name
    );
    assert_eq!(
        row["actual_thickness_in"].parse::<Length>().unwrap(),
        l("23/32")
    );
    let known_detail = all.iter().find(|r| r["part_id"] == known.id).unwrap();
    assert_eq!(
        known_detail["actual_thickness"].parse::<Length>().unwrap(),
        l("23/32")
    );
    let unknown_side = source
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "unknown-case" && p.role == "case-side")
        .unwrap();
    let requirements = &source.design().unresolved_plywood[&unknown_side.id];
    assert!(
        requirements
            .iter()
            .any(|r| r.nominal_thickness == Some(l("3/4")))
    );
    assert!(
        requirements
            .iter()
            .any(|r| r.nominal_thickness == Some(l("1/4")))
    );
    // Same family, distinct nominal requirements: never choose its first entry for all roles.
    for (cabinet, role, nominal) in [
        ("known-case", "case-back", "1/4"),
        ("unknown-case", "case-side", "3/4"),
        ("unknown-case", "case-back", "1/4"),
    ] {
        let part = source
            .design()
            .parts
            .iter()
            .find(|p| p.cabinet_id == cabinet && p.role == role)
            .unwrap();
        assert!(!part.ready);
        let row = rows.iter().find(|r| r["part_id"] == part.id).unwrap();
        let description = row["material"].to_lowercase();
        assert!(
            description.contains("orchard veneer")
                && description.contains(nominal)
                && description.contains(if role == "case-back" { "back" } else { "case" }),
            "unresolved CSV material must name family, own role and required nominal thickness: {row:?}"
        );
        for value in [&row["actual_thickness_in"], &row["finished_thickness_in"]] {
            assert!(
                value.parse::<Length>().is_err(),
                "unknown physical thickness must not be numeric: {row:?}"
            );
        }
        let detail = all.iter().find(|r| r["part_id"] == part.id).unwrap();
        assert!(detail["actual_thickness"].parse::<Length>().is_err());
        assert!(detail["finished_thickness"].parse::<Length>().is_err());
    }
    let reason = row["reason_not_released"].to_lowercase();
    assert!(reason.contains("orchard veneer") && reason.contains("back") && reason.contains("1/4"));
    let reason = &rows
        .iter()
        .find(|r| r["part_id"] == unknown_side.id)
        .unwrap()["reason_not_released"];
    assert!(
        reason.contains("3/4") && reason.contains("1/4"),
        "all captured machining dependencies must remain named: {reason}"
    );
    let workshop = pdf(&dir, "workshop-");
    let machining = pdf(&dir, "machining-reference-");
    for part in [known, unknown_side] {
        let alias = source.aliases().part(&part.id, 1).unwrap();
        let page = machining
            .split('\u{c}')
            .find(|page| page.contains(alias))
            .unwrap();
        let lower = page.to_lowercase();
        assert!(
            [
                "held",
                "provisional",
                "not released",
                "do not",
                "illustrative"
            ]
            .iter()
            .any(|word| lower.contains(word)),
            "machining page must mark held work: {alias}"
        );
    }
    for text in [&workshop, &machining] {
        assert!(
            !text.contains("Missing material") && !text.contains("Unknown material"),
            "PDF must name captured unresolved requirements"
        );
        assert!(
            !text.contains("T 0;"),
            "unknown stock is not a physical zero-thickness machining blank"
        );
        assert!(
            text.to_lowercase().contains("held") || text.to_lowercase().contains("not released")
        );
        assert!(text.contains("Orchard") && text.contains("1/4") && text.contains("3/4"));
    }
}
#[test]
fn held_work_qualifies_buying_totals_and_does_not_poison_independent_scope() {
    let s = Session::new(held());
    let whole = s.report_source();
    let dir = publish(&whole, "held-scope");
    let ready = csv(&dir, "parts-ready.csv");
    let layouts = csv(&dir, "cut-layouts.csv");
    let labels = pdf(&dir, "part-labels-");
    let maps = pdf(&dir, "cut-maps-");
    for part in whole.design().parts.iter().filter(|p| !p.ready) {
        assert!(!ready.iter().any(|r| r["part_id"] == part.id));
        assert!(!layouts.iter().any(|r| r["part_id"] == part.id));
        for n in 1..=part.quantity {
            let alias = whole.aliases().part(&part.id, n).unwrap();
            assert!(!labels.contains(alias));
            assert!(!maps.contains(alias));
        }
    }
    let independent = whole
        .with_scope(
            "run",
            "wall",
            "Controlled wall",
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    let scoped_dir = publish(&independent, "independent");
    panel_contract(&independent, &scoped_dir, false);
    for row in csv(&scoped_dir, "parts-all.csv") {
        assert_eq!(row["report_scope_id"], "wall");
        assert_eq!(row["purchase_basis"], "standalone_scope_plan");
        let id = &row["part_id"];
        assert_eq!(
            independent.aliases().part(id, 1),
            whole.aliases().part(id, 1)
        );
    }
    let allocation = whole
        .with_scope(
            "run",
            "wall",
            "Controlled wall",
            PurchaseBasis::CombinedAllocation,
        )
        .unwrap();
    let allocation_dir =
        std::env::temp_dir().join(format!("issue58-allocation-{}", uuid::Uuid::new_v4()));
    let files = export::export_allocation(&allocation, &allocation_dir).unwrap();
    assert!(
        !files
            .iter()
            .any(|p| p.file_name().unwrap() == "cut-layouts.csv")
    );
    let records = csv(files[0].parent().unwrap(), "allocation.csv");
    assert_eq!(records[0]["purchase_basis"], "combined_project_allocation");
    let text = pdf(&dir, "workshop-");
    let cover = text.split('\u{c}').next().unwrap();
    let count_line = cover
        .lines()
        .find(|line| line.contains("sheets"))
        .unwrap()
        .trim()
        .split("  ")
        .next()
        .unwrap()
        .to_lowercase();
    assert!(
        ["known", "partial", "incomplete", "at least"]
            .iter()
            .any(|word| count_line.contains(word)),
        "held requirements must qualify the prominent sheet count as known or partial: {count_line}"
    );
    // Detailed export has a second buying summary; it must not undo the warning.
    let detailed_root =
        std::env::temp_dir().join(format!("issue58-detailed-{}", uuid::Uuid::new_v4()));
    let files = export::export_all_with_options(&whole, &detailed_root, true).unwrap();
    let detailed_dir = files[0].parent().unwrap();
    let detailed = pdf(detailed_dir, "workshop-");
    for line in detailed.lines().filter(|l| l.contains("TOTAL TO BUY")) {
        let lower = line.to_lowercase();
        assert!(
            ["known", "partial", "incomplete", "at least"]
                .iter()
                .any(|word| lower.contains(word)),
            "unqualified held total: {line}"
        );
    }
}
