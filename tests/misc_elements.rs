use sawdraft::{
    appliances, application::Session, defaults, drawing, engine, layout, measure::Length, model::*,
    persistence,
};
fn n(v: i64) -> Length {
    Length::whole(v)
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Living room", RunKind::Wall);
    r.id = "wall".into();
    r.length = n(144);
    r.fitting_allowance = n(0);
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn misc_elements_use_exact_envelopes_and_roundtrip_without_parts_or_appliance_readiness() {
    for kind in ApplianceKind::MISC {
        let p = fixture();
        let mut o = appliances::preset(kind, &p.rooms[0].runs[0], 0, n(30));
        o.width = "47 1/2".parse().unwrap();
        o.height = n(27);
        o.depth = n(4);
        o.mount_height = n(48);
        let next = appliances::place(&p, "wall", &o).unwrap();
        assert!(!o.supports_linked_upper());
        assert!(layout::add_fridge_upper(&next, &o.id).is_err());
        let mut s = Session::new(p.clone());
        s.apply(s.preview_project(next)).unwrap();
        assert_eq!(
            s.project().rooms[0].runs[0].appliance_openings,
            vec![o.clone()]
        );
        let d = engine::calculate(s.project());
        let before = engine::calculate(&p);
        assert_eq!(d.parts, before.parts);
        assert_eq!(d.hardware, before.hardware);
        assert!(!d.issues.iter().any(|i| i.entity_id == o.id));
        let scene = drawing::elevation_scene(s.project(), &d, "wall", 0, None, true);
        assert!(scene.shapes.iter().any(|s| matches!(s, drawing::Shape::Rect {label,..} if label == match kind { ApplianceKind::Television => "TV screen", ApplianceKind::Fireplace => "Fireplace firebox", ApplianceKind::Mirror => "Mirror glass", _ => "Custom element envelope" })));
        assert!(!scene.shapes.iter().any(|s| matches!(s, drawing::Shape::Rect{label,..} if label.starts_with("Countertop preview"))));
        let saved =
            persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
        assert_eq!(saved, *s.project());
        assert!(s.undo());
        assert!(s.project().rooms[0].runs[0].appliance_openings.is_empty());
        assert!(s.redo());
        assert_eq!(s.project().rooms[0].runs[0].appliance_openings[0], o);
        // A real overlap and an overshoot above the measured ceiling must reject.
        assert!(appliances::place(s.project(), "wall", &o).is_err());
        o.id = new_id("element");
        o.offset = n(90);
        o.mount_height = n(90);
        assert!(appliances::place(s.project(), "wall", &o).is_err());
    }
}
#[test]
fn tv_above_base_and_fireplace_below_it_do_not_invent_counters_or_cabinet_parts() {
    let mut p = fixture();
    let mut base = Cabinet::preset(CabinetKind::Base, "Side cabinets");
    base.width = n(30);
    base.height = n(35);
    p.rooms[0].runs[0].cabinets.push(base);
    let before = engine::calculate(&p);
    let tv = appliances::preset(ApplianceKind::Television, &p.rooms[0].runs[0], 0, n(0));
    p = appliances::place(&p, "wall", &tv).unwrap();
    let mut fire = appliances::preset(ApplianceKind::Fireplace, &p.rooms[0].runs[0], 0, n(30));
    fire.width = n(48);
    fire.height = n(32);
    p = appliances::place(&p, "wall", &fire).unwrap();
    let after = engine::calculate(&p);
    assert_eq!(after.parts, before.parts);
    assert_eq!(after.hardware, before.hardware);
    let scene = drawing::elevation_scene(&p, &after, "wall", 0, None, true);
    let counters: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|s| match s {
            drawing::Shape::Rect { label, w, .. } if label.starts_with("Countertop preview") => {
                Some(*w)
            }
            _ => None,
        })
        .collect();
    assert_eq!(counters, vec![30.]);
}
#[test]
fn v14_stays_frozen_and_migrates_without_changing_existing_sink_fronts() {
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Sink, "Existing custom sink");
    c.sections[0].fronts[0].height = Some(n(8));
    p.rooms[0].runs[0].cabinets.push(c.clone());
    let mut v = serde_json::to_value(&p).unwrap();
    v["format_version"] = 14.into();
    let loaded = persistence::parse_project(&v.to_string()).unwrap();
    assert_eq!(loaded.format_version, 19);
    assert_eq!(loaded.rooms, p.rooms);
    let tv = appliances::preset(ApplianceKind::Television, &p.rooms[0].runs[0], 0, n(48));
    v["rooms"][0]["runs"][0]["appliance_openings"] = serde_json::json!([tv]);
    assert!(persistence::parse_project(&v.to_string()).is_err());
    v["format_version"] = 15.into();
    assert!(persistence::parse_project(&v.to_string()).is_ok());
    let mut legacy_auto = serde_json::to_value(&p).unwrap();
    legacy_auto["format_version"] = 14.into();
    legacy_auto["rooms"][0]["runs"][0]["cabinets"][0]["sections"][0]["fronts"][0]["height"] =
        serde_json::Value::Null;
    assert_eq!(
        persistence::parse_project(&legacy_auto.to_string())
            .unwrap()
            .rooms[0]
            .runs[0]
            .cabinets[0]
            .sections[0]
            .fronts[0]
            .height,
        None
    );
}
#[test]
fn new_sink_false_drawer_is_six_inches_in_the_actual_derived_front() {
    let mut p = fixture();
    let c = Cabinet::preset(CabinetKind::Sink, "New sink");
    let front = c.sections[0].fronts[0].id.clone();
    p.rooms[0].runs[0].cabinets.push(c);
    let d = engine::calculate(&p);
    let o = d.openings.iter().find(|o| o.front_id == front).unwrap();
    assert_eq!(o.front_height, n(6));
    assert_eq!(o.height, n(5)); // two half-inch overlays
    assert!(!d.issues.iter().any(|i| i.severity == Severity::Error));
}

#[test]
fn mirror_above_vanity_moves_without_changing_build_parts_and_rejects_overlaps() {
    let mut p = fixture();
    let mut sink = Cabinet::preset(CabinetKind::Sink, "Vanity");
    sink.id = "vanity".into();
    sink.width = n(72);
    sink.height = n(35);
    p.rooms[0].runs[0].cabinets.push(sink);
    let before = engine::calculate(&p);
    let mut mirror = appliances::preset(ApplianceKind::Mirror, &p.rooms[0].runs[0], 0, n(6));
    assert_eq!(
        (
            mirror.width,
            mirror.height,
            mirror.depth,
            mirror.mount_height
        ),
        (n(24), n(36), n(1), n(40))
    );
    let id = mirror.id.clone();
    p = appliances::place(&p, "wall", &mirror).unwrap();
    let moved = layout::move_or_reorder_item(&p, &id, n(18)).unwrap();
    let o = layout::appliance(&moved, &id).unwrap().2;
    assert_eq!(
        (o.offset, o.mount_height, o.width, o.height, o.depth),
        (n(18), n(40), n(24), n(36), n(1))
    );
    let after = engine::calculate(&moved);
    assert_eq!(before.parts, after.parts);
    assert_eq!(before.hardware, after.hardware);
    mirror.id = new_id("mirror");
    mirror.offset = n(24);
    assert!(appliances::place(&moved, "wall", &mirror).is_err());
    mirror.offset = n(90);
    mirror.mount_height = n(90);
    assert!(appliances::place(&moved, "wall", &mirror).is_err());
    mirror.offset = n(0);
    mirror.mount_height = n(20);
    assert!(appliances::place(&moved, "wall", &mirror).is_err());
    let mut renamed = moved.clone();
    renamed.rooms[0].runs[0].appliance_openings[0].name = "Guest vanity reflection".into();
    let saved = persistence::parse_project(&serde_json::to_string(&renamed).unwrap()).unwrap();
    assert_eq!(saved, renamed);
    assert_eq!(
        saved.rooms[0].runs[0].appliance_openings[0].kind,
        ApplianceKind::Mirror
    );
}

#[test]
fn v15_migrates_unchanged_and_only_v16_accepts_mirror_kind() {
    let mut p = fixture();
    let tv = appliances::preset(ApplianceKind::Television, &p.rooms[0].runs[0], 0, n(6));
    p.rooms[0].runs[0].appliance_openings.push(tv);
    let mut v = serde_json::to_value(&p).unwrap();
    v["format_version"] = 15.into();
    let loaded = persistence::parse_project(&v.to_string()).unwrap();
    assert_eq!(loaded.rooms, p.rooms);
    assert_eq!(loaded.format_version, 19);
    v["rooms"][0]["runs"][0]["appliance_openings"][0]["kind"] = "mirror".into();
    assert!(persistence::parse_project(&v.to_string()).is_err());
    v["format_version"] = 16.into();
    assert_eq!(
        persistence::parse_project(&v.to_string()).unwrap().rooms[0].runs[0].appliance_openings[0]
            .kind,
        ApplianceKind::Mirror
    );
}
