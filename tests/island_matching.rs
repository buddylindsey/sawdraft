use sawdraft::{
    application::Session, defaults, layout, measure::Length, model::*, persistence, placement,
};
fn n(v: &str) -> Length {
    v.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Island", RunKind::Island);
    r.id = "island".into();
    r.length = n("90");
    r.fitting_allowance = n("1/2");
    for (x, w) in [("0", "15"), ("15", "30"), ("45", "44 1/2")] {
        let mut c = Cabinet::preset(CabinetKind::Base, "Front");
        c.width = n(w);
        c.offset = n(x);
        r.cabinets.push(c);
    }
    p.rooms[0].runs = vec![r];
    p
}
#[test]
fn legacy_half_inch_reserve_copy_aligns_physical_edges_and_reuses_independent_bases() {
    let p = fixture();
    let original = p.rooms[0].runs[0].cabinets.clone();
    let next = layout::match_island_back(&p, "island").unwrap();
    let r = &next.rooms[0].runs[0];
    assert_eq!(r.fitting_allowance, Length::ZERO);
    assert_eq!(p.rooms[0].runs[0].fitting_allowance, n("1/2"));
    for (front, back) in original
        .iter()
        .zip(r.cabinets.iter().filter(|c| c.row == 1))
    {
        assert_eq!(front.width, back.width);
        assert_eq!(front.offset, placement::body_origin(&next, r, back)[0]);
        assert_ne!(front.id, back.id);
        assert_ne!(
            front.sections[0].fronts[0].id,
            back.sections[0].fronts[0].id
        );
        assert_eq!(r.cabinets.iter().find(|c| c.id == front.id).unwrap(), front);
    }
    assert!(layout::island_back_matches(r));
    assert_eq!(
        r.platform_spans
            .as_ref()
            .unwrap()
            .iter()
            .filter(|s| s.platform.enabled)
            .count(),
        6
    );
    persistence::validate_references(&next).unwrap();
    assert!(
        !layout::conflicts(&next, "island")
            .iter()
            .any(|i| i.severity == Severity::Error)
    );
    let mut s = Session::new(p.clone());
    s.apply(s.preview_project(next)).unwrap();
    assert!(s.undo());
    assert_eq!(s.project().rooms, p.rooms);
    assert!(s.redo());
    assert!(layout::island_back_matches(&s.project().rooms[0].runs[0]));
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap(),
        *s.project()
    );
}
#[test]
fn existing_back_can_align_without_adding_resizing_or_renewing_any_cabinet() {
    let mut p = fixture();
    let front = p.rooms[0].runs[0].cabinets.clone();
    for mut c in front {
        c.id = new_id("cab");
        for s in &mut c.sections {
            s.id = new_id("section");
            for f in &mut s.fronts {
                f.id = new_id("front");
            }
        }
        c.row = 1;
        p.rooms[0].runs[0].cabinets.push(c);
    }
    let old = p.clone();
    assert!(!layout::island_back_matches(&p.rooms[0].runs[0]));
    let next = layout::match_island_back(&p, "island").unwrap();
    assert!(layout::island_back_matches(&next.rooms[0].runs[0]));
    assert_eq!(next.rooms[0].runs[0].cabinets.len(), 6);
    for before in &old.rooms[0].runs[0].cabinets {
        let mut after = next.cabinet(&before.id).unwrap().2.clone();
        after.offset = before.offset;
        assert_eq!(&after, before);
    }
}
#[test]
fn differing_widths_asymmetric_fillers_and_managed_groups_reject_atomically() {
    let mut p = fixture();
    p.rooms[0].runs[0].filler_left = n("1");
    let before = p.clone();
    assert!(layout::match_island_back(&p, "island").is_err());
    assert_eq!(p, before);
    let mut p = fixture();
    let id = p.rooms[0].runs[0].cabinets[0].id.clone();
    p.cabinet_mut(&id).unwrap().stack_group = Some("managed".into());
    assert!(layout::match_island_back(&p, "island").is_err());
    let mut p = fixture();
    let mut c = Cabinet::preset(CabinetKind::Base, "Wrong back");
    c.row = 1;
    c.width = n("30");
    p.rooms[0].runs[0].cabinets.push(c);
    assert!(layout::match_island_back(&p, "island").is_err());
    assert_eq!(
        Run::new("New island", RunKind::Island).fitting_allowance,
        Length::ZERO
    );
    assert_eq!(Run::new("Wall", RunKind::Wall).fitting_allowance, n("1/2"));
}
