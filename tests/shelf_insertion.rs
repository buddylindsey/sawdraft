use sawdraft::{
    application::Session, defaults, engine, measure::Length, model::*, persistence, planning,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture(kind: CabinetKind) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Wall", RunKind::Wall);
    r.id = "wall".into();
    r.fitting_allowance = Length::ZERO;
    let mut c = Cabinet::preset(kind, "Shelf cabinet");
    c.id = "cab".into();
    c.width = n("36");
    c.height = n("36");
    c.depth = n("12");
    c.sections[0].id = "section".into();
    c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn repeated_shelves_preserve_old_measurements_and_use_worked_free_intervals() {
    let mut p = fixture(CabinetKind::Upper);
    p.cabinet_mut("cab").unwrap().sections[0]
        .shelves
        .push(Shelf {
            id: "old".into(),
            kind: ShelfKind::Adjustable,
            elevation: n("18"),
            depth: n("10"),
        });
    let old = p.cabinet("cab").unwrap().2.sections[0].shelves[0].clone();
    let p = planning::add_shelf(&p, "cab", "section").unwrap();
    assert_eq!(
        p.cabinet("cab").unwrap().2.sections[0].shelves[1].elevation,
        n("9")
    );
    let p = planning::add_shelf(&p, "cab", "section").unwrap();
    let shelves = &p.cabinet("cab").unwrap().2.sections[0].shelves;
    assert_eq!(shelves[0], old);
    assert_eq!(shelves[2].elevation, n("26 5/8"));
    // Depth =12 -3/4 frame -3/4 rear setback -1/4 back =10 1/4.
    assert_eq!(shelves[1].depth, n("10 1/4"));
    let mut session = Session::new(p.clone());
    session
        .apply(session.preview_project(planning::add_shelf(&p, "cab", "section").unwrap()))
        .unwrap();
    assert!(session.undo());
    assert_eq!(session.project().rooms, p.rooms);
    assert!(session.redo());
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(session.project()).unwrap()).unwrap(),
        *session.project()
    );
}
#[test]
fn base_platform_and_nondefault_materials_use_actual_derived_geometry() {
    for diy in [false, true] {
        let mut p = if diy {
            defaults::empty_project()
        } else {
            defaults::legacy_project()
        };
        let id = p.profiles[0].case_material.clone();
        p.materials
            .iter_mut()
            .find(|m| m.id == id)
            .unwrap()
            .thickness = n("1/2");
        let id = p.profiles[0].frame_material.clone();
        p.materials
            .iter_mut()
            .find(|m| m.id == id)
            .unwrap()
            .thickness = n("7/8");
        let id = p.profiles[0].back_material.clone();
        p.materials
            .iter_mut()
            .find(|m| m.id == id)
            .unwrap()
            .thickness = n("3/8");
        p.profiles[0].back_setback = n("1/2");
        p.profiles[0].case_rabbet_depth = n("1/4");
        let mut r = Run::new("Base", RunKind::Wall);
        r.id = "base".into();
        r.platform.height = n("6");
        let mut c = Cabinet::preset(CabinetKind::Base, "Base");
        c.id = "cab".into();
        c.height = n("36");
        c.depth = n("24");
        c.sections[0].id = "section".into();
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        let next = planning::add_shelf(&p, "cab", "section").unwrap();
        let s = &next.cabinet("cab").unwrap().2.sections[0].shelves[0];
        assert_eq!(s.elevation, n("14 3/4")); // (30-inch box -1/2 shelf)/2
        assert_eq!(s.depth, n("22 1/4")); //24 -7/8 -1/2 -3/8
        assert!(
            !engine::calculate(&next)
                .issues
                .iter()
                .any(|i| i.severity == Severity::Error),
            "{:?}",
            engine::calculate(&next).issues
        );
    }
}
#[test]
fn no_space_rejects_atomically_then_removing_a_shelf_allows_retry() {
    let mut p = fixture(CabinetKind::Upper);
    let c = p.cabinet_mut("cab").unwrap();
    c.height = n("4 1/2");
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    for (id, z) in [("a", "3/4"), ("b", "1 1/2"), ("c", "2 1/4"), ("d", "3")] {
        c.sections[0].shelves.push(Shelf {
            id: id.into(),
            kind: ShelfKind::Fixed,
            elevation: n(z),
            depth: n("10"),
        });
    }
    let before = p.clone();
    assert!(
        planning::add_shelf(&p, "cab", "section")
            .unwrap_err()
            .contains("No room")
    );
    assert_eq!(p, before);
    p.cabinet_mut("cab").unwrap().sections[0].shelves.remove(1);
    let next = planning::add_shelf(&p, "cab", "section").unwrap();
    assert_eq!(
        next.cabinet("cab").unwrap().2.sections[0]
            .shelves
            .last()
            .unwrap()
            .elevation,
        n("1 1/2")
    );
}
#[test]
fn drawer_volumes_and_tall_structural_middle_remain_protected() {
    let mut drawers = fixture(CabinetKind::Base);
    drawers.cabinet_mut("cab").unwrap().sections[0].fronts = vec![Front::new(FrontKind::Drawer)];
    drawers.cabinet_mut("cab").unwrap().depth = n("24");
    match planning::add_shelf(&drawers, "cab", "section") {
        Ok(next) => assert!(
            !engine::calculate(&next)
                .issues
                .iter()
                .any(|i| i.severity == Severity::Error && i.field == "interior.interference")
        ),
        Err(e) => assert!(e.contains("No room")),
    }
    let mut tall = fixture(CabinetKind::Tall);
    tall.cabinet_mut("cab").unwrap().height = n("84");
    let next = planning::add_shelf(&tall, "cab", "section").unwrap();
    let d = engine::calculate(&next);
    assert!(d.parts.iter().any(|p| p.role == "fixed-shelf"));
    assert!(
        !d.issues
            .iter()
            .any(|i| i.severity == Severity::Error && i.field == "interior.interference")
    );
}
#[test]
fn repeated_adjustable_shelf_bores_stay_within_actual_partition_supports() {
    let mut p = fixture(CabinetKind::Upper);
    let mut second = p.cabinet("cab").unwrap().2.sections[0].clone();
    second.id = "other".into();
    second.fronts = vec![Front::new(FrontKind::Door)];
    p.cabinet_mut("cab").unwrap().sections[0].fronts = vec![Front::new(FrontKind::Door)];
    p.cabinet_mut("cab").unwrap().sections.push(second);
    let pin = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::ShelfPin)
        .unwrap();
    pin.verified = true;
    pin.source = "Synthetic verified support for dimension tests".into();
    pin.pin = Some(PinRules {
        diameter: n("1/4"),
        depth: Length::mm(8, 1),
        front_offset: n("2"),
        rear_offset: n("2"),
    });
    let id = pin.id.clone();
    p.cabinet_mut("cab").unwrap().shelf_pin_id = Some(id);
    p.cabinet_mut("cab").unwrap().sections[0]
        .shelves
        .push(Shelf {
            id: "reference-shelf".into(),
            kind: ShelfKind::Adjustable,
            elevation: n("18"),
            depth: n("10"),
        });
    for _ in 0..5 {
        for section in ["section", "other"] {
            p = planning::add_shelf(&p, "cab", section).unwrap();
        }
    }
    let d = engine::calculate(&p);
    assert!(!d.issues.iter().any(|i| i.severity == Severity::Error));
    let mut count = 0;
    for part in &d.parts {
        for bore in part.machining.iter().filter(|m| m.kind == "shelf_pin") {
            count += 1;
            assert!(bore.y >= Length::ZERO && bore.y + bore.length <= part.finished_length);
        }
    }
    assert_eq!(count, 11 * 4);
    let shelves = p
        .cabinet("cab")
        .unwrap()
        .2
        .sections
        .iter()
        .flat_map(|s| s.shelves.iter())
        .map(|s| s.elevation)
        .collect::<Vec<_>>();
    for part in &d.parts {
        for bore in part.machining.iter().filter(|m| m.kind == "shelf_pin") {
            assert!(shelves.contains(&(part.origin[2] + bore.y + n("1/8"))));
        }
    }
    assert!(d.parts.iter().filter(|p| p.role == "case-side").any(|p| {
        p.machining
            .iter()
            .any(|m| m.kind == "shelf_pin" && m.y == n("17 7/8"))
    }));
    assert!(d.parts.iter().filter(|p| p.role == "partition").any(|p| {
        p.machining
            .iter()
            .any(|m| m.kind == "shelf_pin" && m.y == n("17 1/8"))
    }));
}

#[test]
fn selected_pin_diameter_also_bounds_low_shelf_positions() {
    let mut p = fixture(CabinetKind::Upper);
    let c = p.cabinet_mut("cab").unwrap();
    c.height = n("6");
    c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    for z in ["1 3/4", "3 1/4", "4 1/2"] {
        c.sections[0].shelves.push(Shelf {
            id: new_id("fixed"),
            kind: ShelfKind::Fixed,
            elevation: n(z),
            depth: n("10"),
        });
    }
    let pin = p
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::ShelfPin)
        .unwrap();
    pin.verified = true;
    pin.source = "Synthetic boundary-only geometry test, not a purchasing recommendation".into();
    pin.pin = Some(PinRules {
        diameter: n("2"),
        depth: n("1/4"),
        front_offset: n("2"),
        rear_offset: n("2"),
    });
    let id = pin.id.clone();
    p.cabinet_mut("cab").unwrap().shelf_pin_id = Some(id);
    let next = planning::add_shelf(&p, "cab", "section").unwrap();
    assert_eq!(
        next.cabinet("cab").unwrap().2.sections[0]
            .shelves
            .last()
            .unwrap()
            .elevation,
        n("1")
    );
    let d = engine::calculate(&next);
    assert!(
        !d.issues.iter().any(|i| i.severity == Severity::Error),
        "{:?}",
        d.issues
    );
    let bores = d
        .parts
        .iter()
        .flat_map(|p| {
            p.machining
                .iter()
                .filter(|m| m.kind == "shelf_pin")
                .map(move |m| (p, m))
        })
        .collect::<Vec<_>>();
    assert_eq!(bores.len(), 4);
    assert!(
        bores
            .iter()
            .all(|(p, m)| m.y >= Length::ZERO && m.y + m.length <= p.finished_length)
    );
}
