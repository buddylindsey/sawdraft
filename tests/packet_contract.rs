use sawdraft::{
    build_packet::{AliasMap, BuildPacket},
    defaults, engine,
    model::*,
};
#[test]
fn shared_build_patterns_preserve_sources_and_separate_changed_machining() {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Test", RunKind::Wall);
    let c = Cabinet::preset(CabinetKind::Base, "Drawers");
    let id = c.id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    let mut d = engine::calculate(&p);
    let mut a = d
        .parts
        .iter()
        .find(|p| p.cabinet_id == id && p.role == "case-side")
        .unwrap()
        .clone();
    a.id = "source-a".into();
    a.quantity = 2;
    let mut b = a.clone();
    b.id = "source-b".into();
    b.quantity = 1;
    b.name = "Matching second source".into();
    let mut different = b.clone();
    different.id = "different-joint".into();
    different.machining[0].depth = different.machining[0].depth / 2;
    d.parts = vec![a, b, different];
    let aliases = AliasMap::new(&p, &d);
    let packet = BuildPacket::new(&p, &d, &aliases);
    let chunk = packet.cabinet_sheets[0]
        .chunks
        .iter()
        .find(|c| c.parts.iter().any(|p| p.part.id == "source-a"))
        .unwrap();
    let grouped = chunk.grouped_parts();
    assert_eq!(grouped.len(), 2);
    let matching = grouped.iter().find(|g| g.sources.len() == 2).unwrap();
    assert_eq!(matching.aliases.len(), 3);
    assert_eq!(
        matching
            .sources
            .iter()
            .map(|p| p.id.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from(["source-a", "source-b"])
    );
    assert!(matching.aliases.iter().all(|a| a.starts_with("B01-P")));
}
#[test]
fn zero_quantity_does_not_invent_a_physical_label() {
    let p = defaults::legacy_demo_project();
    let mut d = engine::calculate(&p);
    d.parts.truncate(1);
    d.parts[0].quantity = 0;
    let aliases = AliasMap::new(&p, &d);
    assert_eq!(aliases.part_rows().count(), 0);
}
#[test]
fn pocket_joint_recipe_never_tells_a_builder_to_drill_zero_depth() {
    let p = defaults::legacy_demo_project();
    let d = engine::calculate(&p);
    let part = d
        .parts
        .iter()
        .find(|p| {
            p.machining
                .iter()
                .any(|m| m.kind == "pocket_holes" && m.depth == sawdraft::measure::Length::ZERO)
        })
        .unwrap();
    let operation = part
        .machining
        .iter()
        .find(|m| m.kind == "pocket_holes")
        .unwrap();
    let text = sawdraft::build_packet::format_machining(part, operation);
    assert!(text.contains("jig"));
    assert!(text.contains("Bore depth follows"));
    assert!(!text.contains("x 0"));
    assert_eq!(operation.depth, sawdraft::measure::Length::ZERO);
}

#[test]
fn selected_guide_matches_export_sheet_including_shared_parts_and_checks() {
    let p = defaults::legacy_demo_project();
    let d = engine::calculate(&p);
    let aliases = AliasMap::new(&p, &d);
    let all = BuildPacket::new(&p, &d, &aliases);
    for sheet in &all.cabinet_sheets {
        let selected = BuildPacket::for_cabinet(&p, &d, &aliases, &sheet.cabinet.id).unwrap();
        assert_eq!(format!("{selected:?}"), format!("{sheet:?}"));
        let (scope, design) =
            sawdraft::application::scoped_export(&p, &d, "cabinet", &sheet.cabinet.id).unwrap();
        let scoped =
            BuildPacket::for_cabinet(&scope, &design, &aliases, &sheet.cabinet.id).unwrap();
        assert_eq!(
            scoped
                .chunks
                .iter()
                .flat_map(|c| c.parts.iter().map(|p| (&p.part.id, &p.aliases)))
                .collect::<Vec<_>>(),
            selected
                .chunks
                .iter()
                .flat_map(|c| c.parts.iter().map(|p| (&p.part.id, &p.aliases)))
                .collect::<Vec<_>>()
        );
    }
    assert!(BuildPacket::for_cabinet(&p, &d, &aliases, "missing").is_none());
}

#[test]
fn machining_diagram_preserves_exact_blank_and_groove_and_does_not_invent_jig_holes() {
    use sawdraft::{build_packet::machining_scene, drawing::Shape, measure::Length};
    let mut p = defaults::empty_project();
    let mut r = Run::new("Test wall", RunKind::Wall);
    r.cabinets
        .push(Cabinet::preset(CabinetKind::Upper, "Upper"));
    p.rooms[0].runs.push(r);
    let d = engine::calculate(&p);
    let side = d.parts.iter().find(|p| p.role == "case-side").unwrap();
    let scene = machining_scene(side);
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
    assert_eq!(dims, vec![side.width, side.length]);
    let groove = side.machining.iter().find(|m| m.kind == "groove").unwrap();
    // Approved default: actual 23/32 stock setback, quarter-inch back and groove depth.
    assert_eq!(groove.x, "23/32".parse::<Length>().unwrap());
    assert_eq!(groove.width, "1/4".parse::<Length>().unwrap());
    assert_eq!(groove.depth, "1/4".parse::<Length>().unwrap());
    let scale = (82. / side.width.inches().max(1.)).min(52. / side.length.inches().max(1.));
    let rectangles: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|s| {
            if let Shape::Rect { x, y, w, h, .. } = s {
                Some((*x, *y, *w, *h))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        rectangles.len(),
        2,
        "One blank and one actual groove; pocket jig operations must not draw freehand holes"
    );
    assert!((rectangles[1].0 - (16. + 23. / 32. * scale)).abs() < 1e-9);
    assert!((rectangles[1].2 - 0.25 * scale).abs() < 1e-9);
    assert!(
        !scene
            .shapes
            .iter()
            .any(|s| matches!(s, Shape::Circle { .. }))
    );
    let rail = d.parts.iter().find(|p| p.role == "front-rail").unwrap();
    assert!(rail.machining.iter().any(|m| m.face == "both_ends"));
    assert_eq!(
        machining_scene(rail)
            .shapes
            .iter()
            .filter(|s| matches!(s, Shape::Rect { .. }))
            .count(),
        1,
        "Edge grooves and both-end tenons cannot be flattened into a single face cut"
    );
}

#[test]
fn shelf_bores_keep_their_centers_and_machining_references_exclude_trim_allowance() {
    use sawdraft::{build_packet::machining_scene, drawing::Shape, measure::Length};
    let n = |s: &str| s.parse::<Length>().unwrap();
    let mut p = defaults::empty_project();
    p.profiles[0].edge_allowance = n("1/8");
    let pin = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::ShelfPin)
        .unwrap();
    pin.verified = true;
    pin.source = "Synthetic dimensional test profile".into();
    pin.pin = Some(PinRules {
        diameter: n("1/4"),
        depth: Length::mm(8, 1),
        front_offset: n("2"),
        rear_offset: n("2"),
    });
    let pin_id = pin.id.clone();
    let mut r = Run::new("Upper wall", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Upper, "Shelved upper");
    c.shelf_pin_id = Some(pin_id);
    c.sections[0].shelves = vec![Shelf {
        id: "shelf".into(),
        kind: ShelfKind::Adjustable,
        elevation: n("18"),
        depth: n("10"),
    }];
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    let d = engine::calculate(&p);
    let side = d.parts.iter().find(|p| p.role == "case-side").unwrap();
    let holes: Vec<_> = side
        .machining
        .iter()
        .filter(|m| m.kind == "shelf_pin")
        .collect();
    assert_eq!(holes.len(), 2);
    assert!(holes.iter().all(|m| m.y == n("17 7/8")));
    assert_eq!(side.width - side.finished_width, n("1/4"));
    let scene = machining_scene(side);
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
    assert_eq!(dims, vec![side.finished_width, side.finished_length]);
    let circles: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Circle { x, y, r, .. } => Some((*x, *y, *r)),
            _ => None,
        })
        .collect();
    assert_eq!(circles.len(), 2);
    let scale = (82. / side.finished_width.inches().max(1.))
        .min(52. / side.finished_length.inches().max(1.));
    for (circle, bore) in circles.iter().zip(holes) {
        assert!((circle.0 - (16. + bore.x.inches() * scale)).abs() < 1e-9);
        assert!((circle.1 - (8. + (side.finished_length.inches() - 17.875) * scale)).abs() < 1e-9);
        assert!((circle.2 - 0.125 * scale).abs() < 1e-9);
    }
}
