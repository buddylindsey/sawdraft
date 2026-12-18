use sawdraft::{cutting, defaults, estimate, measure::Length, workshop};
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.hardwood_purchasing.get_mut("poplar").unwrap().mode = HardwoodMode::MeasuredBoards;
    p.id = "shop-house".into();
    p.name = "Kitchen and bathroom".into();
    p.revision = 9;
    p.cutting.trim = Length::ZERO;
    p.cutting.lumber_trim = Length::ZERO;
    p.rooms[0].id = "room".into();
    let mut run = Run::new("Kitchen", RunKind::Wall);
    run.id = "run".into();
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Kitchen drawers");
    cabinet.id = "cab".into();
    run.cabinets.push(cabinet);
    p.rooms[0].runs = vec![run];
    for stock in &mut p.stocks {
        stock.price_cents = Some(1000);
    }
    p
}
fn part(id: &str, material: &str, width: &str, length: &str, qty: u32) -> Part {
    Part {
        id: id.into(),
        cabinet_id: "cab".into(),
        room_id: "room".into(),
        run_id: "run".into(),
        name: format!("Drawer {id}"),
        role: "panel".into(),
        material_id: material.into(),
        width: l(width),
        length: l(length),
        thickness: l("3/4"),
        finished_width: l(width),
        finished_length: l(length),
        finished_thickness: None,
        quantity: qty,
        grain: Grain::AlongLength,
        allow_rotation: false,
        origin: [Length::ZERO; 3],
        axes: [Axis::X, Axis::Z],
        machining: vec![],
        ready: true,
        notes: vec![],
        assembly_step: 1,
        shared_with: vec![],
    }
}
#[test]
fn shopping_counts_package_sheets_and_owned_stock_separately() {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "ply34");
    let stock = &mut p.stocks[0];
    stock.width = l("24");
    stock.length = l("24");
    stock.package_quantity = 2;
    let mut owned = stock.clone();
    owned.id = "owned".into();
    owned.existing = true;
    owned.available = Some(1);
    owned.package_quantity = 1;
    p.stocks.push(owned);
    let d = Design {
        parts: vec![part("side", "ply34", "20", "20", 2)],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let s = workshop::summarize(&p, &d, &cuts, &e);
    assert_eq!(s.total_new_sheets, 2);
    assert_eq!(s.total_existing_sheets, 1);
    assert_eq!(s.sheet_goods[0].allocated_new_pieces, 1);
    assert_eq!(s.sheet_goods[0].purchased_pieces, 2);
    assert_eq!(s.allocated_blanks, 2);
    assert_eq!(s.unallocated_blanks, 0);
}
#[test]
fn hardwood_new_owned_and_additional_reserve_use_independent_volumes() {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "poplar");
    let stock = &mut p.stocks[0];
    stock.width = l("6");
    stock.length = l("24");
    stock.package_quantity = 3;
    stock.price_unit = PriceUnit::Package;
    let mut owned = stock.clone();
    owned.id = "owned-poplar".into();
    owned.existing = true;
    owned.available = Some(1);
    owned.package_quantity = 1;
    p.stocks.push(owned);
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .purchase_allowance_percent = 300.;
    let mut rail = part("rail", "poplar", "5", "20", 2);
    rail.finished_width = l("4 1/2");
    rail.finished_length = l("19 1/2");
    let d = Design {
        parts: vec![rail],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let s = workshop::summarize(&p, &d, &cuts, &e);
    // Each 6 x 24 x 1 rough board is exactly one BF. Three purchased plus one owned.
    assert_eq!(s.total_new_boards, 3);
    assert!((s.new_hardwood_board_feet - 3.).abs() < 1e-9);
    assert!((s.existing_hardwood_board_feet - 1.).abs() < 1e-9);
    // Raw demand 2*5*20*1/144 = 25/18 BF; +300% target = 50/9 BF.
    // Four BF already supplied (including package spares), so extra reserve is 14/9 BF.
    assert!(
        (s.reserve_board_feet - 14. / 9.).abs() < 1e-9,
        "{}",
        s.reserve_board_feet
    );
    let usage = e
        .materials
        .iter()
        .find(|m| m.material_id == "poplar")
        .unwrap();
    assert!((usage.finished_board_feet - 0.9140625).abs() < 1e-9);
    assert!((usage.selected_stock_board_feet - 2.).abs() < 1e-9);
    assert!((usage.estimated_purchase_board_feet - 50. / 9.).abs() < 1e-9);
    let reference = &s.hardwood_usage[0];
    assert!((reference.new_selected_board_feet - 1.).abs() < 1e-9);
    assert!((reference.new_purchased_board_feet - 3.).abs() < 1e-9);
    assert!((reference.existing_board_feet - 1.).abs() < 1e-9);
    let dir = std::env::temp_dir().join(format!("hardwood-reference-{}", new_id("test")));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, true).unwrap();
    let pdf =
        String::from_utf8(std::fs::read(dir.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    assert!(pdf.contains("Hardwood volume reference"));
    assert!(pdf.contains("(0.914)") && pdf.contains("(1.389)") && pdf.contains("(1.556)"));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn blank_batches_combine_only_matching_material_dimensions_and_grain() {
    let p = fixture();
    let a = part("a", "ply34", "10", "20", 2);
    let mut b = a.clone();
    b.id = "b".into();
    b.quantity = 1;
    let mut rotated = a.clone();
    rotated.id = "any-grain".into();
    rotated.grain = Grain::Any;
    rotated.allow_rotation = true;
    rotated.quantity = 1;
    let mut longer = a.clone();
    longer.id = "longer".into();
    longer.length = l("24");
    longer.finished_length = longer.length;
    longer.quantity = 1;
    let mut thin = a.clone();
    thin.id = "thin".into();
    thin.material_id = "ply14".into();
    thin.thickness = l("1/4");
    thin.quantity = 1;
    let d = Design {
        parts: vec![thin, longer, rotated, b, a],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let s = workshop::summarize(&p, &d, &cuts, &e);
    assert_eq!(s.blank_groups.len(), 2);
    let thick = s
        .blank_groups
        .iter()
        .find(|g| g.material.id == "ply34")
        .unwrap();
    assert_eq!(thick.batches.len(), 3);
    assert_eq!(thick.batches[0].length, l("24"));
    let combined = thick.batches.iter().find(|b| b.members.len() == 2).unwrap();
    assert_eq!(combined.quantity, 3);
    assert!(
        thick
            .batches
            .iter()
            .any(|b| b.grain == Grain::Any && b.quantity == 1)
    );
    assert_eq!(s.allocated_blanks, 6);
}
#[test]
fn partial_allocations_and_provisional_parts_are_separate_from_cut_quantity() {
    let mut p = fixture();
    p.stocks.retain(|s| s.material_id == "ply34");
    let stock = &mut p.stocks[0];
    stock.width = l("20");
    stock.length = l("20");
    stock.available = Some(1);
    let mut provisional = part("unfinished", "ply34", "5", "5", 2);
    provisional.ready = false;
    let d = Design {
        parts: vec![part("side", "ply34", "20", "20", 2), provisional],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let s = workshop::summarize(&p, &d, &cuts, &e);
    assert_eq!(s.allocated_blanks, 1);
    assert_eq!(s.unallocated_blanks, 3);
    assert_eq!(s.blank_groups[0].batches[0].quantity, 1);
    assert_eq!(
        s.uncut
            .iter()
            .find(|u| u.part.id == "side")
            .unwrap()
            .quantity,
        1
    );
    assert!(e.purchase_total_cents.is_none());
    let dir = std::env::temp_dir().join(new_id("partial-labels"));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let pdf =
        String::from_utf8(std::fs::read(dir.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    let section = pdf
        .split("(Not released)")
        .nth(1)
        .unwrap()
        .split("endstream")
        .next()
        .unwrap();
    assert!(section.contains("B01-P02"));
    assert!(
        !section.contains("B01-P01"),
        "Unreleased instance must not reuse its mapped sibling's key"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn human_packet_and_grouped_csv_reconcile_with_allocated_quantities_and_labels() {
    let p = fixture();
    let mut a = part("a", "ply34", "10", "20", 2);
    a.name = "Side, \"left\"\nsecond line".into();
    let d = Design {
        parts: vec![a, part("rail", "poplar", "2", "24", 3)],
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("shop-report-{}", new_id("test")));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let schedule = std::fs::read_to_string(dir.join("cut-list-grouped.csv")).unwrap();
    assert!(schedule.contains("\"Side, \"\"left\"\"\nsecond line\""));
    assert!(schedule.contains("10 in,20 in,10 in,20 in,2,"));
    assert!(schedule.contains("Kitchen drawers"));
    let pdf =
        String::from_utf8(std::fs::read(dir.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    let intro = pdf.find("Cabinet index").unwrap();
    let buy = pdf.find("Your shopping list").unwrap();
    let pieces = pdf.find("Raw cut sizes;").unwrap();
    assert!(buy < pieces && pieces < intro);
    assert!(dir.join("cut-maps-revision-9.pdf").exists());
    assert!(dir.join("part-labels-revision-9.pdf").exists());
    assert!(dir.join("machining-reference-revision-9.pdf").exists());
    assert!(pdf.contains("B01 Kitchen drawers"));
    assert!(pdf.contains("B01-P01"));
    let aliases = std::fs::read_to_string(dir.join("aliases.csv")).unwrap();
    assert!(aliases.contains("part,a,1,B01-P01"));
    assert!(aliases.contains("part,a,2,B01-P02"));
    assert!(!pdf.contains("Executable cutting sequence"));
    assert!(!dir.join("cut-sequence.csv").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn long_names_and_large_batches_repeat_headers_without_losing_labels() {
    let mut p = fixture();
    p.materials
        .iter_mut()
        .find(|m| m.id == "ply34")
        .unwrap()
        .name = "Long named cabinet-grade veneer panel with verified actual thickness ".repeat(80);
    let parts = (0..85)
        .map(|i| {
            let mut piece = part(&format!("label-{i:03}"), "ply34", "3", "6", 1);
            piece.name = format!(
                "Long part description {} / cabinet frame and finished veneer reference",
                i
            );
            piece
        })
        .collect();
    let d = Design {
        parts,
        ..Default::default()
    };
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("shop-pagination-{}", new_id("test")));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let source =
        String::from_utf8(std::fs::read(dir.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    assert!(
        source.matches("Raw cut sizes;").count() > 2,
        "Visual cards must paginate with assembly context"
    );
    for line in source
        .lines()
        .filter(|line| line.contains(" Td (") && line.contains(" Tf "))
    {
        let position = line.split(" Tf ").nth(1).unwrap();
        let y = position
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!(y >= 0., "Text must remain on page: {line}");
    }
    assert!(source.contains("B01-P85"));
    assert!(
        std::fs::read_to_string(dir.join("aliases.csv"))
            .unwrap()
            .contains("part,label-084,1,B01-P85")
    );
    assert!(source.contains("continued"));
    let csv = std::fs::read_to_string(dir.join("cut-list-grouped.csv")).unwrap();
    assert!(csv.contains("label-084"));
    assert_eq!(csv.matches("allocated,ply34,").count(), 85);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn overview_paginates_all_named_cabinets_and_respects_cabinet_scope() {
    let mut p = fixture();
    p.rooms[0].runs[0].cabinets[0].name = "W".repeat(50);
    p.rooms[0].runs[0].length = l("240");
    for index in 1..6 {
        let mut c = Cabinet::preset(CabinetKind::Base, &format!("Bathroom cabinet {index}"));
        c.id = format!("bath-{index}");
        c.offset = l("36") * index;
        p.rooms[0].runs[0].cabinets.push(c);
    }
    let d = sawdraft::engine::calculate(&p);
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("cabinet-overview-{}", new_id("test")));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cut-sequence.csv"), "retired instructions").unwrap();
    std::fs::write(dir.join("my-shop-notes.txt"), "keep me").unwrap();
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("cut-sequence.csv")).unwrap(),
        "retired instructions"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("my-shop-notes.txt")).unwrap(),
        "keep me"
    );
    let pdf =
        String::from_utf8(std::fs::read(dir.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    let mut checked_titles = 0;
    for line in pdf.lines().filter(|line| line.contains(" Td (B01 WWWW")) {
        let font = line
            .split(" Tf ")
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        let title = line.split(" Td (").nth(1).unwrap();
        let wide_count = title.chars().filter(|c| *c == 'W').count();
        // Independent standard Helvetica widths: Build - B01 + space = 5.169 em; W=.944, ellipsis=.834.
        assert!(title.contains("..."));
        assert!(wide_count < 50);
        assert!(
            (5.169 + wide_count as f64 * 0.944 + 0.834) * font <= 720.,
            "Long title crossed page bounds: {line}"
        );
        assert_eq!(font, 17.);
        checked_titles += 1;
    }
    assert!(
        checked_titles >= 1,
        "All long-named cabinet continuations need visible, bounded titles"
    );
    assert!(pdf.contains("Cabinet piles"));
    for index in 1..6 {
        assert!(pdf.contains(&format!("B{:02} Bathroom cabinet {index}", index + 1)));
    }
    let target = dir.join("cabinet-scope");
    export_synthetic_project_scope(
        &p, &d, "cabinet", "bath-5", "Bathroom cabinet 5", &target, false,
    )
    .unwrap();
    let pdf =
        String::from_utf8(std::fs::read(target.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    assert!(pdf.contains("B06 Bathroom cabinet 5"));
    assert!(!pdf.contains("B02 Bathroom cabinet 1"));
    let mut long_project = p.clone();
    long_project.name = "W".repeat(500);
    let long_dir = dir.join("long-project");
    export_synthetic_all(&long_project, &d, &cuts, &e, &long_dir, false).unwrap();
    let source =
        String::from_utf8(std::fs::read(long_dir.join("workshop-revision-9.pdf")).unwrap())
            .unwrap();
    let headers: Vec<_> = source
        .lines()
        .filter(|line| line.contains("36.00 555.00 Td"))
        .collect();
    assert!(!headers.is_empty());
    assert!(
        headers
            .iter()
            .all(|line| line.contains("revision 9 | snapshot")),
        "Project name truncation must preserve revision and snapshot context on every page"
    );
    let long_scope_name = format!("{} SELECTED SCOPE END", "W".repeat(500));
    export_synthetic_project_scope(
        &long_project,
        &d,
        "cabinet",
        "bath-5",
        &long_scope_name,
        &target,
        false,
    )
    .unwrap();
    let scoped_pdf =
        String::from_utf8(std::fs::read(target.join("workshop-revision-9.pdf")).unwrap()).unwrap();
    let scoped_headers: Vec<_> = scoped_pdf
        .lines()
        .filter(|line| line.contains("36.00 555.00 Td"))
        .collect();
    assert!(!scoped_headers.is_empty());
    assert!(
        scoped_headers.iter().all(|line| {
            line.contains("Independent buying scope") && line.contains("revision 9 | snapshot")
        }),
        "Long names must not hide the independent purchasing basis"
    );
    assert!(scoped_pdf.contains("Buying scope: Independent buying scope | cabinet:"));
    assert!(scoped_pdf.contains("SELECTED SCOPE END"));
    assert!(scoped_pdf.contains("bath-5"));
    for line in scoped_pdf.lines().filter(|line| {
        line.contains("/F1 9.00 Tf") && line.contains(" Td (") && line.contains("WWWW")
    }) {
        // Standard Helvetica W=.944 em. Even an unbroken wide scope name must fit the page.
        assert!(line.chars().filter(|c| *c == 'W').count() as f64 * 9. * 0.944 <= 720.);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn wall_dividers_precede_their_builds_keep_island_faces_and_respect_scope() {
    let mut p = fixture();
    p.rooms[0].name = "Same room name".into();
    p.rooms[0].runs[0].name = "Same wall name".into();
    p.rooms[0].runs.push(Run::new("Empty wall", RunKind::Wall));
    let mut second = Room::new("Same room name");
    let mut wall = Run::new("Same wall name", RunKind::Wall);
    let mut cabinet = Cabinet::preset(CabinetKind::Upper, "Second wall upper");
    cabinet.id = "second-upper".into();
    wall.cabinets.push(cabinet);
    second.runs.push(wall);
    let mut island = Run::new("Work island", RunKind::Island);
    for face in 0..=1 {
        let mut cabinet = Cabinet::preset(CabinetKind::Base, &format!("Island cabinet {face}"));
        cabinet.row = face;
        island.cabinets.push(cabinet);
    }
    second.runs.push(island);
    p.rooms.push(second);
    let d = sawdraft::application::calculate_safely(&p);
    let before = serde_json::to_value((&p, &d)).unwrap();
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("wall-dividers-{}", new_id("test")));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let source = std::fs::read_to_string(dir.join("workshop-revision-9.pdf")).unwrap();
    let pages: Vec<_> = source.split("endstream").collect();
    let layouts: Vec<_> = pages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.contains("Build pages in this section"))
        .collect();
    assert_eq!(
        layouts.len(),
        3,
        "Same names must not combine distinct walls; empty walls do not get divider pages"
    );
    for ((idx, page), (key, name)) in layouts.iter().zip([
        ("B01", "Kitchen drawers"),
        ("U01", "Second wall upper"),
        ("B02", "Island cabinet 0"),
    ]) {
        assert!(page.contains(&format!("({key}) Tj")));
        assert!(
            pages[idx + 1].contains(&format!("({key} {name})")),
            "Divider must directly precede the first cabinet's plans"
        );
        assert!(!page.contains("Empty space"));
    }
    let island = layouts[2].1;
    assert!(island.contains("(Front face)") && island.contains("(Back face)"));
    assert!(island.contains("(B02) Tj") && island.contains("(B03) Tj"));
    let previous_build = pages
        .iter()
        .rposition(|p| p.contains("B01 Kitchen drawers") && p.contains("Raw cut sizes;"))
        .unwrap();
    assert!(previous_build < layouts[1].0);
    let scoped = dir.join("scoped");
    export_synthetic_project_scope(
        &p,
        &d,
        "cabinet",
        "second-upper",
        "Second wall upper",
        &scoped,
        false,
    )
    .unwrap();
    let scoped = std::fs::read_to_string(scoped.join("workshop-revision-9.pdf")).unwrap();
    assert_eq!(scoped.matches("Build pages in this section").count(), 1);
    assert!(scoped.contains("(U01) Tj"));
    assert!(!scoped.contains("(B01) Tj") && !scoped.contains("Work island"));
    assert_eq!(serde_json::to_value((&p, &d)).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}
