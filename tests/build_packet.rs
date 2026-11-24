use cabinet_designer::{
    build_packet::{AliasMap, BuildPacket, MeasurementKind, format_measurement},
    defaults,
    measure::Length,
    model::*,
};

fn fixture() -> (Project, Design) {
    let mut project = defaults::empty_project();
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
fn ordinary_three_drawer_packet_keeps_three_build_pages_and_every_physical_key() {
    use cabinet_designer::{application, cutting, estimate, export, persistence};
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/three-drawer.cabinet.json");
    let project = persistence::load_project(&path).unwrap();
    let design = application::calculate_safely(&project);
    let cuts = cutting::optimize(&project, &design);
    let costs = estimate::estimate(&project, &design, &cuts);
    let aliases = AliasMap::new(&project, &design);
    let dir = std::env::temp_dir().join(format!("cabinet-compact-packet-{}", uuid::Uuid::new_v4()));
    export::export_all(&project, &design, &cuts, &costs, &dir).unwrap();
    let pdf =
        std::fs::read_to_string(dir.join(format!("workshop-revision-{}.pdf", project.revision)))
            .unwrap();
    assert_eq!(
        pdf.matches("(Build - B01").count(),
        3,
        "An ordinary three-drawer cabinet must fit three readable build pages"
    );
    for (_, _, alias) in aliases.part_rows() {
        assert!(
            pdf.contains(alias),
            "Physical alias {alias} vanished from the ordinary packet"
        );
    }
    assert!(pdf.contains("inside-width deduction 42 mm"));
    // Clear opening 33 inches = 838.2 mm; selected slide deducts exactly 42 mm.
    assert!(pdf.contains("796.2 mm"));
    assert!(pdf.contains("Bottom edge offset 13 mm"));
    assert!(pdf.contains("1:S1 > 2:S2"));
    assert!(pdf.contains("exact rational source dimensions remain in the technical CSV"));
    for part in &design.parts {
        assert!(
            !pdf.contains(&part.id),
            "Native physical IDs belong in technical exports"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
