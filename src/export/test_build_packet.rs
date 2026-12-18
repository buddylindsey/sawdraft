use sawdraft::{
    build_packet::{AliasMap, BuildPacket, MeasurementKind, format_measurement},
    defaults,
    measure::Length,
};

fn fixture() -> (Project, Design) {
    let mut project = defaults::legacy_project();
    let room = &mut project.rooms[0];
    room.id = "room".into();
    let mut run = Run::new("North wall", RunKind::Wall);
    run.id = "run".into();
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "cab-a");
    cabinet.id = "cab-a".into();
    cabinet.name = "Drawer base".into();
    run.cabinets.push(cabinet);
    let mut shared_cabinet = Cabinet::preset(CabinetKind::Base, "cab-b");
    shared_cabinet.id = "cab-b".into();
    shared_cabinet.name = "Adjacent base".into();
    run.cabinets.push(shared_cabinet);
    room.runs.push(run);
    let part = Part {
        id: "side".into(),
        cabinet_id: "cab-a".into(),
        run_id: "run".into(),
        room_id: "room".into(),
        name: "Left side".into(),
        role: "side".into(),
        material_id: "ply34".into(),
        width: Length::inch(23, 1),
        length: Length::inch(34, 1),
        thickness: Length::inch(3, 4),
        finished_width: Length::inch(23, 1),
        finished_length: Length::inch(33, 1),
        finished_thickness: None,
        quantity: 2,
        grain: Grain::AlongLength,
        allow_rotation: false,
        origin: [Length::ZERO; 3],
        axes: [Axis::X, Axis::Z],
        machining: vec![Machining {
            kind: "rabbet".into(),
            face: "inside bottom edge".into(),
            x: Length::ZERO,
            y: Length::ZERO,
            width: Length::inch(1, 4),
            length: Length::inch(23, 1),
            depth: Length::inch(1, 4),
            note: "from bottom reference edge".into(),
        }],
        ready: true,
        notes: vec![],
        assembly_step: 1,
        shared_with: vec![],
    };
    (
        project,
        Design {
            parts: vec![part],
            openings: vec![Opening {
                cabinet_id: "cab-a".into(),
                section_id: "section".into(),
                front_id: "drawer".into(),
                x: Length::ZERO,
                z: Length::ZERO,
                width: Length::inch(18, 1),
                height: Length::inch(8, 1),
                front_width: Length::inch(18, 1),
                front_height: Length::inch(8, 1),
                drawer_inside_width: Some(Length::mm(420, 1)),
                drawer_outside_width: Some(Length::mm(450, 1)),
                drawer_box_height: Some(Length::inch(6, 1)),
            }],
            ..Default::default()
        },
    )
}

fn pdf_text_command_after<'a>(pdf: &'a str, marker: &str, ordinal: usize) -> &'a str {
    let mut found = false;
    let mut remaining = ordinal;
    for line in pdf.lines() {
        if !found {
            if line.contains(marker) {
                found = true;
            }
            continue;
        }
        if line.contains("Tj ET") {
            if remaining == 0 {
                return line;
            }
            remaining -= 1;
        }
    }
    panic!("PDF text command {ordinal} after {marker:?} was not found");
}

#[test]
fn aliases_are_deterministic_and_each_quantity_instance_resolves() {
    let (project, design) = fixture();
    let whole = AliasMap::new(&project, &design);
    let scoped = AliasMap::new(&project, &design);
    assert_eq!(whole.cabinet("cab-a"), Some("B01"));
    assert_eq!(whole.part("side", 1), Some("B01-P01"));
    assert_eq!(whole.part("side", 2), Some("B01-P02"));
    assert_ne!(whole.part("side", 1), whole.part("side", 2));
    assert_eq!(whole.part("side", 2), scoped.part("side", 2));
    assert_eq!(whole.part_rows().count(), 2);
}

#[test]
fn build_packet_keeps_exact_source_machining_and_splits_physical_instances() {
    let (project, design) = fixture();
    let aliases = AliasMap::new(&project, &design);
    let packet = BuildPacket::new(&project, &design, &aliases);
    let sheet = &packet.cabinet_sheets[0];
    assert_eq!(sheet.room.name, project.rooms[0].name);
    assert_eq!(sheet.cabinet.id, "cab-a");
    assert_eq!(
        sheet
            .chunks
            .iter()
            .map(|c| c.parts.iter().map(|part| part.aliases.len()).sum::<usize>())
            .sum::<usize>(),
        2
    );
    let side = &sheet.chunks[0].parts[0];
    assert_eq!(side.part.machining[0].depth, Length::inch(1, 4));
    assert_eq!(side.alias, "B01-P01");
    assert_eq!(sheet.chunks[0].parts[0].aliases[1], "B01-P02");
}

#[test]
fn shared_physical_part_appears_under_each_cabinet_without_new_aliases() {
    let (project, mut design) = fixture();
    design.parts[0].shared_with.push("cab-b".into());
    let aliases = AliasMap::new(&project, &design);
    let packet = BuildPacket::new(&project, &design, &aliases);
    assert_eq!(packet.cabinet_sheets[0].chunks[0].parts[0].alias, "B01-P01");
    assert_eq!(packet.cabinet_sheets[1].chunks[0].parts[0].alias, "B01-P01");
}

#[test]
fn measurement_format_never_hides_rational_precision_or_metric_basis() {
    assert_eq!(
        format_measurement(Length::inch(3, 8), MeasurementKind::Ordinary),
        "3/8 in"
    );
    let thirds = format_measurement(Length::inch(1, 3), MeasurementKind::Ordinary);
    assert!(thirds.contains("~8.4667 mm"));
    assert!(!thirds.contains("technical CSV"));
    assert!(!thirds.contains("/127"));
    let metric = format_measurement(Length::mm(457, 10), MeasurementKind::MetricCritical);
    assert!(metric.contains("mm"));
    assert_eq!(metric, "45.7 mm");
    assert_eq!(
        format_measurement(Length::mm(42, 1), MeasurementKind::Ordinary),
        "42 mm"
    );
    let (project, design) = fixture();
    let packet = BuildPacket::new(&project, &design, &AliasMap::new(&project, &design));
    let drawer_width = packet.cabinet_sheets[0].openings[0]
        .drawer_inside_width
        .unwrap();
    assert_eq!(
        format_measurement(drawer_width, MeasurementKind::MetricCritical),
        "420 mm"
    );
}

#[test]
fn shared_fabrication_policy_covers_fractions_metric_and_critical_values() {
    use sawdraft::{
        build_packet::format_fabrication_measurement,
        measure::DisplayUnits,
    };

    let cases = [
        (Length::inch(1, 16), "1/16 in", "1.5875 mm"),
        (Length::inch(1, 64), "1/64 in", "0.396875 mm"),
        (Length::mm(533, 1), "533 mm", "533 mm"),
        (Length::mm(13, 1), "13 mm", "13 mm"),
        (Length::inch(1, 3), "~8.4667 mm", "~8.4667 mm"),
    ];
    for (value, inches_expected, metric_expected) in cases {
        assert_eq!(
            format_fabrication_measurement(value, DisplayUnits::Inches, MeasurementKind::Ordinary),
            inches_expected,
            "inch display for {value}"
        );
        assert_eq!(
            format_fabrication_measurement(
                value,
                DisplayUnits::Millimeters,
                MeasurementKind::Ordinary
            ),
            metric_expected,
            "metric display for {value}"
        );
    }
    for units in [DisplayUnits::Inches, DisplayUnits::Millimeters] {
        assert_eq!(
            format_fabrication_measurement(
                Length::inch(1, 2),
                units,
                MeasurementKind::MetricCritical
            ),
            "12.7 mm",
            "manufacturer-critical dimensions stay metric"
        );
    }
}

#[test]
fn ordinary_three_drawer_packet_keeps_visual_keys_and_full_machining_reference() {
    use sawdraft::{application, cutting, estimate, persistence};
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/three-drawer.cabinet.json");
    let project = persistence::load_project(&path).unwrap();
    let design = application::calculate_safely(&project);
    let cuts = cutting::optimize(&project, &design);
    let costs = estimate::estimate(&project, &design, &cuts);
    let aliases = AliasMap::new(&project, &design);
    let dir = std::env::temp_dir().join(format!("cabinet-compact-packet-{}", uuid::Uuid::new_v4()));
    let source_snapshot = serde_json::to_value((&project, &design, &cuts)).unwrap();
    export_synthetic_all(&project, &design, &cuts, &costs, &dir, false).unwrap();
    let pdf =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", project.revision)))
            .unwrap();
    assert!(pdf.contains("Your shopping list"));
    assert!(pdf.contains("Cabinet box"));
    let mapped_part = design
        .parts
        .iter()
        .find(|part| part.id.ends_with("/case-left"))
        .expect("three-drawer example has its calculated left case side");
    assert_eq!(mapped_part.width, Length::inch(93, 4));
    assert_eq!(mapped_part.length, Length::inch(61, 2));
    let placement = cuts
        .sheets
        .iter()
        .find_map(|sheet| {
            sheet
                .placements
                .iter()
                .find(|place| place.part_id == mapped_part.id && place.instance == 1)
        })
        .expect("calculated case-left instance has a measured-stock map placement");
    assert_eq!(placement.width, mapped_part.width);
    assert_eq!(placement.length, mapped_part.length);
    let raw_width = "23 1/4 in";
    let raw_length = "30 1/2 in";
    let metric_width = "590.55 mm";
    let metric_length = "774.7 mm";
    for units in [
        sawdraft::measure::DisplayUnits::Inches,
        sawdraft::measure::DisplayUnits::Millimeters,
    ] {
        let (expected_width, expected_length) = match units {
            sawdraft::measure::DisplayUnits::Inches => (raw_width, raw_length),
            sawdraft::measure::DisplayUnits::Millimeters => (metric_width, metric_length),
        };
        assert_eq!(
            sawdraft::build_packet::format_fabrication_measurement(
                mapped_part.width,
                units,
                MeasurementKind::Ordinary,
            ),
            expected_width
        );
        assert_eq!(
            sawdraft::build_packet::format_fabrication_measurement(
                mapped_part.length,
                units,
                MeasurementKind::Ordinary,
            ),
            expected_length
        );
        let scene = sawdraft::build_packet::blank_scene_in_units(mapped_part, units);
        for expected in [
            format!("W {expected_width}"),
            format!("L {expected_length}"),
        ] {
            assert!(scene.shapes.iter().any(|shape| matches!(
                shape,
                sawdraft::drawing::Shape::Text { text, .. } if text == &expected
            )));
        }
    }
    let map_alias = aliases.part_label(&mapped_part.id, placement.instance).unwrap();
    let label_alias = aliases.part(&mapped_part.id, placement.instance).unwrap();
    let cut_maps = std::fs::read_to_string(
        dir.join(format!("cut-maps-revision-{}.pdf", project.revision)),
    )
    .unwrap();
    let map_alias_marker = format!("({map_alias}) Tj ET");
    let map_raw_line = pdf_text_command_after(&cut_maps, &map_alias_marker, 0);
    assert!(
        map_raw_line.contains(&format!("({raw_width} x {raw_length} raw) Tj ET")),
        "map key for {map_alias} prints its raw piece size: {map_raw_line}"
    );
    let labels = std::fs::read_to_string(
        dir.join(format!("part-labels-revision-{}.pdf", project.revision)),
    )
    .unwrap();
    let label_alias_marker = format!("({label_alias}) Tj ET");
    let label_raw_line = pdf_text_command_after(&labels, &label_alias_marker, 1);
    assert!(
        label_raw_line.contains(&format!("(Raw: {raw_width} x {raw_length}) Tj ET")),
        "paper label for {label_alias} prints its raw piece size: {label_raw_line}"
    );
    let csv = std::fs::read_to_string(dir.join("cut-list-grouped.csv")).unwrap();
    assert!(csv.contains(&mapped_part.width.to_string()));
    assert!(csv.contains(&mapped_part.length.to_string()));
    assert_eq!(
        source_snapshot,
        serde_json::to_value((&project, &design, &cuts)).unwrap(),
        "formatting and export preserve calculated geometry and physical identities"
    );
    let reference = std::fs::read_to_string(dir.join(format!(
        "machining-reference-revision-{}.pdf",
        project.revision
    )))
    .unwrap();
    assert!(reference.contains("(Build - B01"));
    for (_, _, alias) in aliases.part_rows() {
        assert!(
            pdf.contains(alias),
            "Physical alias {alias} vanished from the ordinary packet"
        );
    }
    assert!(reference.contains("inside-width deduction 42 mm"));
    // Clear opening 33 inches = 838.2 mm; selected slide deducts exactly 42 mm.
    assert!(reference.contains("796.2 mm"));
    assert!(reference.contains("Bottom edge offset 13 mm"));
    assert!(reference.contains("1:S1 > 2:S2"));
    assert!(reference.contains("exact rational source dimensions remain in the technical CSV"));
    for part in &design.parts {
        assert!(
            !pdf.contains(&part.id),
            "Native physical IDs belong in technical exports"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn section_views_use_actual_case_and_kick_envelopes_and_keep_front_members_separate() {
    use sawdraft::{
        application,
        drawing::{self, Shape, View},
        persistence,
    };
    let project =
        persistence::parse_project(include_str!("../../examples/planning-additions.cabinet.json"))
            .unwrap();
    let design = application::calculate_safely(&project);
    let before = serde_json::to_value((&project, &design)).unwrap();
    let aliases = AliasMap::new(&project, &design);
    let packet = BuildPacket::new(&project, &design, &aliases);
    let sheet = packet
        .cabinet_sheets
        .iter()
        .find(|s| s.cabinet.id == "left")
        .unwrap();
    // 35 installed minus 4 independent base; 24 frame-front minus 3/4 frame.
    for (name, view, expected) in [
        (
            "Carcass",
            View::Front,
            [Length::whole(30), Length::whole(31)],
        ),
        (
            "Carcass",
            View::Right,
            [Length::inch(93, 4), Length::whole(31)],
        ),
        (
            "Kick plate",
            View::Front,
            [Length::whole(30), Length::whole(4)],
        ),
        (
            "Kick plate",
            View::Right,
            [Length::whole(20), Length::whole(4)],
        ),
    ] {
        let chunk = sheet.chunks.iter().find(|c| c.title == name).unwrap();
        let parts: Vec<_> = chunk.parts.iter().map(|p| p.part).collect();
        let scene = drawing::parts_scene(&parts, view);
        let dimensions: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Text {
                    measurement: Some(v),
                    ..
                } => Some(v.values[0]),
                _ => None,
            })
            .collect();
        assert_eq!(dimensions, expected, "{name} {view:?}");
        let ids: std::collections::BTreeSet<_> = scene
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Rect { id: Some(id), .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(ids, parts.iter().map(|p| p.id.as_str()).collect());
    }
    let frame = sheet
        .chunks
        .iter()
        .find(|c| c.title == "Face frame")
        .unwrap();
    assert!(
        frame
            .parts
            .iter()
            .all(|p| !p.part.role.starts_with("front-"))
    );
    let fronts = sheet
        .chunks
        .iter()
        .find(|c| c.title == "Doors and fronts")
        .unwrap();
    assert!(fronts.parts.iter().any(|p| p.part.role == "front-stile"));
    assert!(fronts.parts.iter().any(|p| p.part.role == "front-rail"));
    let upper = packet
        .cabinet_sheets
        .iter()
        .find(|s| s.cabinet.id == "upper-left")
        .unwrap();
    assert!(!upper.chunks.iter().any(|c| c.title == "Kick plate"));
    assert!(
        upper
            .chunks
            .iter()
            .find(|c| c.title == "Carcass")
            .unwrap()
            .parts
            .iter()
            .any(|p| p.part.role == "mounting-rail")
    );
    assert!(
        !upper
            .chunks
            .iter()
            .find(|c| c.title == "Face frame")
            .unwrap()
            .parts
            .iter()
            .any(|p| p.part.role == "mounting-rail")
    );
    assert_eq!(serde_json::to_value((&project, &design)).unwrap(), before);
}

#[test]
fn inset_case_and_upper_views_do_not_use_nominal_width_or_mounting_height() {
    use sawdraft::{
        application,
        drawing::{self, Shape, View},
        persistence,
    };
    let mut project =
        persistence::parse_project(include_str!("../../examples/planning-additions.cabinet.json"))
            .unwrap();
    let mut recipe = project
        .profile(project.cabinet("upper-left").unwrap().2)
        .unwrap()
        .clone();
    recipe.case_inset_left = Length::inch(1, 2);
    recipe.case_inset_right = Length::inch(1, 4);
    project.cabinet_mut("upper-left").unwrap().profile_override = Some(recipe);
    let design = application::calculate_safely(&project);
    let aliases = AliasMap::new(&project, &design);
    let packet = BuildPacket::new(&project, &design, &aliases);
    let upper = packet
        .cabinet_sheets
        .iter()
        .find(|s| s.cabinet.id == "upper-left")
        .unwrap();
    let parts: Vec<_> = upper
        .chunks
        .iter()
        .find(|c| c.title == "Carcass")
        .unwrap()
        .parts
        .iter()
        .map(|p| p.part)
        .collect();
    for (view, expected) in [
        (
            View::Front,
            [Length::inch(117, 4), "38 1/16".parse().unwrap()],
        ),
        (
            View::Right,
            [Length::inch(45, 4), "38 1/16".parse().unwrap()],
        ),
    ] {
        let scene = drawing::parts_scene(&parts, view);
        let dims: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Text {
                    measurement: Some(m),
                    ..
                } => Some(m.values[0]),
                _ => None,
            })
            .collect();
        assert_eq!(
            dims, expected,
            "30 frame width minus 3/4 combined insets; 12 frame-front depth minus 3/4; local box height excludes 54 mounting height"
        );
    }
}

#[test]
fn pictured_blank_uses_raw_size_and_assembly_keeps_finished_geometry() {
    use sawdraft::{
        build_packet as bp,
        drawing::{Shape, View},
    };
    let (p, d) = fixture();
    let before = serde_json::to_value((&p, &d)).unwrap();
    let scene = bp::blank_scene(&d.parts[0]);
    let rect = scene
        .shapes
        .iter()
        .find_map(|s| {
            if let Shape::Rect { w, h, .. } = s {
                Some((*w, *h))
            } else {
                None
            }
        })
        .unwrap();
    assert!(
        (rect.0 / rect.1 - 34. / 23.).abs() < 1e-10,
        "Raw 23 x 34 blank, length horizontal"
    );
    assert!(
        scene
            .shapes
            .iter()
            .any(|s| matches!(s,Shape::Text{text,..} if text=="L 34 in"))
    );
    assert!(
        scene
            .shapes
            .iter()
            .any(|s| matches!(s,Shape::Text{text,..} if text=="W 23 in"))
    );
    let metric =
        bp::blank_scene_in_units(&d.parts[0], sawdraft::measure::DisplayUnits::Millimeters);
    assert!(
        metric
            .shapes
            .iter()
            .any(|s| matches!(s, Shape::Text{text,..} if text == "L 863.6 mm"))
    );
    assert!(
        metric
            .shapes
            .iter()
            .any(|s| matches!(s, Shape::Text{text,..} if text == "W 584.2 mm"))
    );
    let aliases = AliasMap::new(&p, &d);
    let packet = BuildPacket::new(&p, &d, &aliases);
    let assembly =
        bp::labelled_assembly_scene(&packet.cabinet_sheets[0].chunks[0], View::Front, &["side"]);
    let text = assembly
        .shapes
        .iter()
        .filter_map(|s| {
            if let Shape::Text { text, .. } = s {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("B01-P01, B01-P02"));
    assert!(assembly.shapes.iter().any(
        |s| matches!(s,Shape::Text{measurement:Some(m),..} if m.values.contains(&Length::whole(33)))
    ));
    assert_eq!(serde_json::to_value((&p, &d)).unwrap(), before);
}

#[test]
fn paper_labels_exclude_held_instances_and_keep_bulk_hardwood_and_source_quantities() {
    use sawdraft::{
        build_packet::{CutDisposition as C, cut_instances},
        cutting, estimate,
    };
    let (mut p, mut d) = fixture();
    p.cutting.trim = Length::ZERO;
    p.stocks.retain(|s| s.material_id == "ply34");
    p.stocks[0].width = Length::whole(23);
    p.stocks[0].length = Length::whole(34);
    p.stocks[0].available = Some(1);
    d.parts[0].quantity = 3;
    let mut rail = d.parts[0].clone();
    rail.id = "rails".into();
    rail.name = "Walnut rail".into();
    rail.quantity = 2;
    rail.width = Length::whole(2);
    rail.length = Length::whole(20);
    rail.finished_width = rail.width;
    rail.finished_length = rail.length;
    rail.material_id = "poplar".into();
    rail.machining.clear();
    p.hardwood_purchasing.get_mut("poplar").unwrap().mode = HardwoodMode::BulkBoardFeet;
    let mut held = rail.clone();
    held.id = "held".into();
    held.quantity = 1;
    held.ready = false;
    d.parts.extend([rail, held]);
    let before = serde_json::to_value((&p, &d)).unwrap();
    let cuts = cutting::optimize(&p, &d);
    assert_eq!(
        cut_instances(&d.parts[0], &cuts),
        vec![(1, C::Mapped), (2, C::Held), (3, C::Held)]
    );
    assert_eq!(
        cut_instances(&d.parts[1], &cuts),
        vec![(1, C::ScheduleOnly), (2, C::ScheduleOnly)]
    );
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("visual-labels-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let labels =
        std::fs::read_to_string(dir.join(format!("part-labels-revision-{}.pdf", p.revision)))
            .unwrap();
    for key in ["B01-P01", "B01-P04", "B01-P05"] {
        assert_eq!(labels.matches(&format!("({key}) Tj")).count(), 1);
    }
    for key in ["B01-P02", "B01-P03", "B01-P06"] {
        assert!(
            !labels.contains(key),
            "Held label {key} was printed as released"
        );
    }
    assert!(labels.contains("Bulk stock"));
    let guide =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    for n in 1..=6 {
        assert!(guide.contains(&format!("B01-P{n:02}")));
    }
    assert!(guide.contains("DO NOT CUT"));
    assert!(guide.contains("Finish: 23 in x 33 in"));
    let manifest = std::fs::read_to_string(dir.join("labels.csv")).unwrap();
    assert!(manifest.contains("piece_label,cabinet_label,cut_disposition"));
    assert!(manifest.contains("B01-P03,B01,HOLD"));
    assert_eq!(serde_json::to_value((&p, &d)).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn scoped_shared_labels_keep_whole_project_keys_and_print_each_piece_once() {
    use sawdraft::{cutting, estimate};
    let (mut p, mut d) = fixture();
    // Consumer precedes owner: cut cards still belong to the owning cabinet.
    p.rooms[0].runs.last_mut().unwrap().cabinets.swap(0, 1);
    d.parts[0].shared_with.push("cab-b".into());
    let mut second = d.parts[0].clone();
    second.id = "second".into();
    second.cabinet_id = "cab-b".into();
    second.quantity = 1;
    second.shared_with.clear();
    d.parts.push(second);
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("visual-scope-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let scoped = dir.join("scoped");
    export_synthetic_project_scope(&p, &d, "cabinet", "cab-b", "Adjacent base", &scoped, false)
        .unwrap();
    for folder in [&dir, &scoped] {
        let labels = std::fs::read_to_string(
            folder.join(format!("part-labels-revision-{}.pdf", p.revision)),
        )
        .unwrap();
        for key in ["B02-P01", "B02-P02", "B01-P01"] {
            assert_eq!(labels.matches(&format!("({key}) Tj")).count(), 1);
        }
        assert!(labels.contains("North wall"));
        assert!(
            labels.find("(B01-P01) Tj").unwrap() < labels.find("(B02-P01) Tj").unwrap(),
            "Printed labels grouped in project cabinet order, not interspersed source order"
        );
        let guide =
            std::fs::read_to_string(folder.join(format!("workshop-revision-{}.pdf", p.revision)))
                .unwrap();
        assert!(guide.contains("B02"));
        assert!(guide.contains("B01-P01"));
    }
    let full =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    let shared_cut_page = full
        .split("endstream")
        .find(|page| page.contains("Cut 2 |"))
        .unwrap();
    assert!(
        shared_cut_page.contains("B02 Drawer base"),
        "Shared blanks cut under owner, even when consumer precedes it"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn large_quantity_label_lists_paginate_without_losing_physical_instances() {
    use sawdraft::{cutting, estimate};
    let (p, mut d) = fixture();
    d.parts[0].quantity = 85;
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    assert!(cuts.exclusions.is_empty());
    let dir = std::env::temp_dir().join(format!("visual-quantity-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let labels =
        std::fs::read_to_string(dir.join(format!("part-labels-revision-{}.pdf", p.revision)))
            .unwrap();
    let guide =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    for n in 1..=85 {
        let key = format!("B01-P{n:02}");
        assert_eq!(labels.matches(&format!("({key}) Tj")).count(), 1);
        assert!(guide.contains(&key));
    }
    assert!(guide.contains("continued"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nominal_material_legend_distinguishes_stock_without_changing_cut_geometry() {
    use sawdraft::{cutting, estimate};
    let (mut p, mut d) = fixture();
    let material = p.materials.iter_mut().find(|m| m.id == "ply34").unwrap();
    material.name = "Birch plywood".into();
    material.nominal = "3/4 in".into();
    material.thickness = Length::inch(23, 32);
    let mut maple = material.clone();
    maple.id = "maple".into();
    maple.name = "Maple plywood".into();
    p.materials.push(maple);
    d.parts[0].thickness = Length::inch(23, 32);
    let mut other = d.parts[0].clone();
    other.id = "maple-side".into();
    other.material_id = "maple".into();
    other.quantity = 1;
    let mut rail = other.clone();
    rail.id = "hardwood-rail".into();
    rail.material_id = "poplar".into();
    rail.thickness = Length::inch(3, 4);
    d.parts.extend([other, rail]);
    let before = serde_json::to_value((&p, &d)).unwrap();
    let cuts = cutting::optimize(&p, &d);
    let e = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("nominal-materials-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &e, &dir, false).unwrap();
    let pdf =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    let legend = pdf
        .split("(Materials used)")
        .nth(1)
        .unwrap()
        .split("endstream")
        .next()
        .unwrap();
    assert!(legend.contains("23/32 in"));
    assert!(legend.contains("Birch plywood") && legend.contains("Maple plywood"));
    assert!(legend.contains("3/4 plywood \\(1\\)") && legend.contains("3/4 plywood \\(2\\)"));
    assert!(legend.contains("4/4 hardwood"));
    let piece_pages = pdf
        .split("endstream")
        .filter(|page| page.contains("Raw cut sizes;"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !piece_pages.contains("23/32"),
        "Actual stock thickness belongs in the legend, not on every piece"
    );
    assert!(!piece_pages.contains("Grain along") && !piece_pages.contains("machining operations"));
    assert!(piece_pages.contains("(23 in)") && piece_pages.contains("(34 in)"));
    assert!(piece_pages.contains("Finish: 23 in x 33 in"));
    assert!(piece_pages.contains("B01-P01") && piece_pages.contains("B01-P04"));
    assert_eq!(serde_json::to_value((&p, &d)).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn workshop_combines_equal_brace_blanks_but_keeps_both_machining_recipes() {
    use sawdraft::{cutting, estimate};
    let (p, mut d) = fixture();
    let mut front = d.parts[0].clone();
    front.id = "brace-front".into();
    front.name = "top-front brace".into();
    front.role = "brace".into();
    front.quantity = 1;
    front.width = Length::inch(45, 2);
    front.length = Length::whole(4);
    front.finished_width = front.width;
    front.finished_length = front.length;
    front.axes = [Axis::X, Axis::Y];
    front.machining.clear();
    let mut back = front.clone();
    back.id = "brace-back".into();
    back.name = "top-back brace".into();
    back.origin[1] = Length::whole(20);
    back.machining = d.parts[0].machining.clone();
    back.machining[0].note = "Distinct rear brace groove must survive grouping".into();
    d.parts = vec![front, back];
    let before = serde_json::to_value(&d).unwrap();
    let cuts = cutting::optimize(&p, &d);
    let costs = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("merged-braces-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &costs, &dir, false).unwrap();
    let guide =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    assert_eq!(guide.matches("(Top front & back braces)").count(), 1);
    let page = guide
        .split("endstream")
        .find(|p| p.contains("(Top front & back braces)"))
        .unwrap();
    assert!(page.contains("Cut 2 |") && page.contains("B01-P01") && page.contains("B01-P02"));
    assert!(page.contains("(22 1/2 in)") && page.contains("(4 in)"));
    let reference = std::fs::read_to_string(
        dir.join(format!("machining-reference-revision-{}.pdf", p.revision)),
    )
    .unwrap();
    assert!(reference.contains("Distinct rear brace groove"));
    assert_eq!(serde_json::to_value(&d).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn frame_drawing_combines_rails_and_stiles_with_actual_tenon_inclusive_cut_lengths() {
    use sawdraft::{cutting, estimate};
    let (p, mut d) = fixture();
    let proto = d.parts[0].clone();
    d.parts = [
        (
            "stile-left",
            "front-stile",
            "left stile",
            "2 1/4",
            "12",
            "0",
            "0",
            [Axis::X, Axis::Z],
        ),
        (
            "stile-right",
            "front-stile",
            "right stile",
            "2 1/4",
            "12",
            "21 3/4",
            "0",
            [Axis::X, Axis::Z],
        ),
        (
            "rail-bottom",
            "front-rail",
            "bottom rail",
            "2 1/4",
            "21",
            "1 1/2",
            "0",
            [Axis::Z, Axis::X],
        ),
        (
            "rail-top",
            "front-rail",
            "top rail",
            "2 1/4",
            "21",
            "1 1/2",
            "9 3/4",
            [Axis::Z, Axis::X],
        ),
    ]
    .into_iter()
    .map(|(id, role, name, w, l, x, z, axes)| {
        let mut part = proto.clone();
        part.id = format!("front/{id}");
        part.role = role.into();
        part.name = format!("drawer front {name}");
        part.quantity = 1;
        part.width = w.parse().unwrap();
        part.length = l.parse().unwrap();
        part.finished_width = part.width;
        part.finished_length = part.length;
        part.origin = [x.parse().unwrap(), Length::ZERO, z.parse().unwrap()];
        part.axes = axes;
        part.machining.clear();
        part
    })
    .collect();
    let before = serde_json::to_value(&d).unwrap();
    let dir = std::env::temp_dir().join(format!("frame-kit-{}", uuid::Uuid::new_v4()));
    for variant in [
        "matching",
        "tenons",
        "unsupported-joint",
        "allowance",
        "planing",
        "held",
    ] {
        let mut design = d.clone();
        if matches!(variant, "tenons" | "unsupported-joint") {
            for rail in &mut design.parts[2..] {
                rail.machining.push(Machining {
                    kind: "tenon".into(),
                    face: "both_ends".into(),
                    x: Length::ZERO,
                    y: Length::ZERO,
                    width: rail.width,
                    length: Length::inch(3, 4),
                    depth: Length::inch(3, 16),
                    note: if variant == "tenons" {
                        "Centered tongue; length includes engagement at both ends."
                    } else {
                        "Custom offset tongue."
                    }
                    .into(),
                });
            }
        }
        if variant == "allowance" {
            design.parts[2].length = Length::inch(85, 4);
        }
        if variant == "held" {
            design.parts[0].ready = false;
        }
        if variant == "planing" {
            for part in &mut design.parts {
                part.finished_thickness = Some(Length::inch(1, 2));
            }
        }
        let cuts = cutting::optimize(&p, &design);
        let cost = estimate::estimate(&p, &design, &cuts);
        let folder = dir.join(variant);
        export_synthetic_all(&p, &design, &cuts, &cost, &folder, false).unwrap();
        let guide =
            std::fs::read_to_string(folder.join(format!("workshop-revision-{}.pdf", p.revision)))
                .unwrap();
        for n in 1..=4 {
            assert!(guide.contains(&format!("B01-P{n:02}")));
        }
        if matches!(variant, "tenons" | "unsupported-joint") {
            if variant == "tenons" {
                assert!(guide.contains("Each end: 3/4 in long"));
                assert!(
                    guide.contains("Tenon: 3/8 in thick"),
                    "Tongue thickness is stock minus BOTH cheek depths"
                );
                assert!(guide.contains("19 1/2 in between shoulders"));
            } else {
                assert!(!guide.contains("Rail tenons - side detail"));
                assert!(guide.contains("no standard tenon assumed"));
            }
        } else if variant == "matching" {
            assert!(!guide.contains("Rail tenons - side detail"));
            let frame = guide
                .split("endstream")
                .find(|page| page.contains("(Doors - 1 frame)"))
                .unwrap();
            assert!(frame.contains("2 stiles + 2 rails"));
            assert!(
                frame.contains("(21 in rail cut)")
                    && frame.contains("(12 in)")
                    && frame.contains("(2 1/4 in)")
            );
            assert!(
                !frame.contains("(19 1/2 in)"),
                "Rail length is the cut length including two 3/4-inch tenons, not the visible span"
            );
        } else {
            assert!(
                !guide.contains("(Doors - 1 frame)"),
                "Nonmatching/partially held frames retain individual cut details"
            );
        }
    }
    assert_eq!(serde_json::to_value(&d).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeated_build_checks_print_once_with_only_the_affected_cabinets() {
    use sawdraft::{cutting, estimate};
    let (mut p, mut d) = fixture();
    let mut third = Cabinet::preset(CabinetKind::Base, "cab-c");
    third.id = "cab-c".into();
    third.name = "Unrelated cabinet".into();
    p.rooms[0].runs.last_mut().unwrap().cabinets.push(third);
    let message = "Confirm this mounting block before assembly.";
    for id in ["cab-a", "cab-b"] {
        d.issues.push(Issue {
            severity: Severity::Provisional,
            entity_id: id.into(),
            field: "mounting".into(),
            message: message.into(),
        });
    }
    let cuts = cutting::optimize(&p, &d);
    let costs = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("grouped-checks-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &costs, &dir, false).unwrap();
    let guide =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    let checks = guide
        .split("endstream")
        .filter(|page| page.contains("(Build checks)"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(checks.matches(message).count(), 1);
    assert!(checks.contains("(B01, B02)"));
    assert!(
        !checks.contains("(B01, B02, B03)"),
        "The unrelated cabinet must not acquire another cabinet's check"
    );
    assert!(
        !guide.contains("check before assembly)"),
        "Do not add a mostly repeated check page to every cabinet"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cabinet_sections_share_pages_and_retained_piece_keys_have_one_cabinet_context() {
    use sawdraft::{application, cutting, estimate, persistence};
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/three-drawer.cabinet.json");
    let p = persistence::load_project(&path).unwrap();
    let d = application::calculate_safely(&p);
    let aliases = AliasMap::new(&p, &d);
    let cuts = cutting::optimize(&p, &d);
    let costs = estimate::estimate(&p, &d, &cuts);
    let dir = std::env::temp_dir().join(format!("flowing-cabinet-{}", uuid::Uuid::new_v4()));
    export_synthetic_all(&p, &d, &cuts, &costs, &dir, false).unwrap();
    let guide =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", p.revision))).unwrap();
    assert!(
        guide
            .split("endstream")
            .any(|page| page.contains("(Kick plate)") && page.contains("(Cabinet box)")),
        "Do not force a new page between small subassemblies"
    );
    for (_, _, key) in aliases.part_rows() {
        assert!(guide.contains(key), "Missing {key}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mnemonic_labels_follow_physical_drawer_and_door_families_without_changing_source() {
    use sawdraft::application;
    let p = defaults::demo_project();
    let mut d = application::calculate_safely(&p);
    let before = serde_json::to_value((&p, &d)).unwrap();
    let labels = AliasMap::new(&p, &d);
    let cabinets = &p.rooms[0].runs[0].cabinets;
    let c = &cabinets[1];
    for (n, f) in c.sections[0].fronts.iter().enumerate() {
        let stem = format!("{}/{}", c.id, f.id);
        for (tail, key) in [("front/stile-left", "DF{}-SL"), ("box-side-left", "DB{}-L")] {
            let key = format!("B02-{}", key.replace("{}", &(n + 1).to_string()));
            assert_eq!(
                labels.part(&format!("{stem}/{tail}"), 1),
                Some(key.as_str())
            );
        }
    }
    let c = &cabinets[2];
    for n in 1..=2 {
        let key = format!("B03-DO{n}-SL");
        assert_eq!(
            labels.part(
                &format!(
                    "{}/{}/door-{n}/stile-left",
                    c.id, c.sections[0].fronts[1].id
                ),
                1
            ),
            Some(key.as_str())
        );
    }
    assert_eq!(
        labels.part(&format!("{}/case-left", c.id), 1),
        Some("B03-CL")
    );
    let keys: std::collections::BTreeSet<_> = labels.part_rows().map(|(_, _, key)| key).collect();
    assert_eq!(
        keys.len(),
        d.parts.iter().map(|p| p.quantity as usize).sum::<usize>()
    );
    assert_eq!(serde_json::to_value((&p, &d)).unwrap(), before);
    // Known semantic labels depend on project assemblies, not source iteration or names.
    d.parts.reverse();
    for p in &mut d.parts {
        p.name = "An edited description".into();
    }
    let reordered = AliasMap::new(&p, &d);
    for (id, instance, key) in labels.part_rows().filter(|(_, _, k)| !k.contains("-P")) {
        assert_eq!(reordered.part(id, instance), Some(key));
    }
    // A custom part with a familiar suffix but a different role stays a fallback.
    let (p, mut d) = fixture();
    d.parts[0].id = "custom/case-left".into();
    let keys = AliasMap::new(&p, &d);
    assert_eq!(keys.part("custom/case-left", 1), Some("B01-P01"));
    assert_eq!(keys.part("custom/case-left", 2), Some("B01-P02"));
}

#[test]
fn assembled_preview_selection_keeps_geometry_and_dimensions_without_leader_labels() {
    use sawdraft::{
        build_packet::assembly_preview_scene,
        drawing::{Shape, View},
    };
    let (p, d) = fixture();
    let aliases = AliasMap::new(&p, &d);
    let packet = BuildPacket::new(&p, &d, &aliases);
    let chunk = &packet.cabinet_sheets[0].chunks[0];
    for view in [View::Front, View::Right, View::Top] {
        let plain = assembly_preview_scene(chunk, view, &[]);
        let selected = assembly_preview_scene(chunk, view, &["side"]);
        assert_eq!(
            (plain.width, plain.height),
            (selected.width, selected.height)
        );
        assert!(selected.shapes.iter().any(
            |s| matches!(s,Shape::Rect{id:Some(id),fill,..} if id=="side" && fill=="#dce6d4")
        ));
        // Selection adds only overlaid members, not external labels or leader lines.
        assert!(
            selected.shapes[plain.shapes.len()..]
                .iter()
                .all(|s| matches!(s, Shape::Rect { .. }))
        );
        let dimensions = |scene: &sawdraft::drawing::Scene| {
            scene
                .shapes
                .iter()
                .filter_map(|s| {
                    if let Shape::Text {
                        text,
                        measurement: Some(_),
                        ..
                    } = s
                    {
                        Some(text.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(dimensions(&plain), dimensions(&selected));
        assert!(!dimensions(&plain).is_empty());
    }
}
