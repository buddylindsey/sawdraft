use cabinet_designer::{
    application::Session, defaults, layout, measure::Length, model::*, persistence, planning,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn cabinet(width: &str, count: usize) -> Cabinet {
    let mut c = Cabinet::preset(CabinetKind::Sink, "Vanity");
    c.id = "vanity".into();
    c.width = n(width);
    c.max_width = n("120");
    for _ in 0..count {
        let sink = defaults::example_sink(n("16"), n("20"));
        planning::add_sink(&mut c, sink);
    }
    c
}
fn project(c: Cabinet) -> Project {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Vanity wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("120");
    r.fitting_allowance = Length::ZERO;
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    p
}
fn centers(c: &Cabinet) -> Vec<Length> {
    c.sinks.iter().map(|s| s.center_x).collect()
}

#[test]
fn one_two_and_three_sinks_have_exact_default_centers_without_new_partitions() {
    for (width, count, expected) in [
        ("60", 1, vec!["30"]),
        ("60", 2, vec!["15", "45"]),
        ("96", 3, vec!["16", "48", "80"]),
        ("61 1/2", 2, vec!["15 3/8", "46 1/8"]),
        ("100", 3, vec!["50/3", "50", "250/3"]),
    ] {
        let c = cabinet(width, count);
        assert_eq!(centers(&c), expected.into_iter().map(n).collect::<Vec<_>>());
        assert_eq!(
            c.sections.len(),
            1,
            "Spacing sinks must not split the carcass"
        );
        assert_eq!(
            c.sinks
                .iter()
                .map(|s| &s.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            count
        );
        assert!(planning::evenly_spaced_sinks(&c));
    }
}

#[test]
fn default_resize_count_edits_round_trip_and_history_keep_product_and_site_facts() {
    let mut c = cabinet("60", 2);
    c.sinks[0].installation_verified = true;
    c.sinks[0].source = "Entered product drawing".into();
    c.sinks[0].plumbing.push(Zone {
        name: "Measured drain".into(),
        x: n("12"),
        y: n("8"),
        z: n("5"),
        width: n("3"),
        depth: n("4"),
        height: n("20"),
    });
    let before = c.clone();
    let mut s = Session::new(project(c));
    let mut next = s.project().clone();
    next.cabinet_mut("vanity").unwrap().width = n("72");
    s.apply(s.preview_project(next)).unwrap();
    let c = s.project().cabinet("vanity").unwrap().2;
    assert_eq!(centers(c), [n("18"), n("54")]);
    let mut expected = before.sinks[0].clone();
    expected.center_x = n("18");
    expected.installation_verified = false;
    assert_eq!(c.sinks[0], expected);
    assert_eq!(c.sections, before.sections);
    let reopened =
        persistence::parse_project(&serde_json::to_string(s.project()).unwrap()).unwrap();
    assert_eq!(reopened, *s.project());
    assert!(s.undo());
    assert_eq!(s.project().cabinet("vanity").unwrap().2, &before);
    assert!(s.redo());
    let mut c = s.project().cabinet("vanity").unwrap().2.clone();
    let removed = c.sinks[0].id.clone();
    planning::remove_sink(&mut c, &removed);
    assert_eq!(centers(&c), [n("36")]);
    assert_eq!(c.sinks[0].id, before.sinks[1].id);
    let mut template = before.sinks[0].clone();
    template.installation_verified = true;
    planning::add_sink(&mut c, template);
    assert_eq!(centers(&c), [n("18"), n("54")]);
    assert!(c.sinks[1].plumbing.is_empty());
    assert!(c.sinks[1].support.is_none());
    assert!(!c.sinks[1].installation_verified);
}

#[test]
fn custom_centers_and_explicit_simultaneous_edits_survive_resize_add_remove_and_fit() {
    let mut c = cabinet("60", 2);
    c.sinks[0].center_x = n("14");
    let before = c.clone();
    c.width = n("72");
    planning::sync_sink_positions(&mut c, &before);
    assert_eq!(centers(&c), [n("14"), n("45")]);
    let sink = c.sinks[0].clone();
    planning::add_sink(&mut c, sink);
    assert_eq!(&centers(&c)[..2], &[n("14"), n("45")]);
    let id = c.sinks[2].id.clone();
    planning::remove_sink(&mut c, &id);
    assert_eq!(centers(&c), [n("14"), n("45")]);
    let old = cabinet("60", 2);
    let mut edited = old.clone();
    edited.width = n("72");
    edited.sinks[0].center_x = n("17");
    planning::sync_sink_positions(&mut edited, &old);
    assert_eq!(centers(&edited), [n("17"), n("45")]);
    planning::distribute_sinks(&mut edited);
    assert_eq!(centers(&edited), [n("18"), n("54")]);
    let mut p = project(old.clone());
    p.rooms[0].runs[0].cabinets.clear();
    let gap = layout::gaps(&p, "wall", 0, Length::ZERO, n("36"))[0].clone();
    let fitted = layout::fit_cabinet_to_gap(&p, &gap, &old).unwrap();
    assert_eq!(centers(&fitted), [n("30"), n("90")]);
    let fitted = layout::fit_cabinet_to_gap(&p, &gap, &c).unwrap();
    assert_eq!(centers(&fitted), [n("14"), n("45")]);
}

#[test]
fn width_suggestion_solves_even_centers_edges_and_unequal_envelopes_after_redistribution() {
    let mut c = cabinet("36", 2);
    // Each 16-inch sink plus 1/2-inch clearance and 3/4-inch side needs
    // its quarter-width center at least 9 1/4 inches from the exterior: width >=37 ->39.
    let p = project(c.clone());
    let suggested = planning::sink_cabinet_width(&p, &c);
    assert_eq!(suggested, n("39"));
    let before = c.clone();
    c.width = suggested;
    planning::sync_sink_positions(&mut c, &before);
    assert_eq!(centers(&c), [n("9 3/4"), n("29 1/4")]);
    assert!(c.sinks[0].center_x - c.sinks[0].width / 2 - c.sinks[0].clearance >= n("3/4"));
    assert!(
        c.sinks[1].center_x + c.sinks[1].width / 2 + c.sinks[1].clearance <= c.width - n("3/4")
    );
    c.sinks[1].width = n("24");
    c.sinks[1].bowl_width = Some(n("22"));
    assert_eq!(planning::sink_cabinet_width(&p, &c), n("54")); //4*(12+1/2+3/4)=53 ->54
    c.sinks[0].minimum_cabinet = Some(n("60"));
    assert_eq!(planning::sink_cabinet_width(&p, &c), n("60"));
}
