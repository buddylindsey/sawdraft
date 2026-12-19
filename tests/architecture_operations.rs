use sawdraft::{
    application::{Session, SinkCheck},
    defaults,
    measure::Length,
    model::*,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Sink wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n("120");
    let mut c = Cabinet::preset(CabinetKind::Sink, "Sink base");
    c.id = "base".into();
    c.width = n("60");
    let mut s = defaults::example_sink(n("16"), n("24"));
    s.id = "sink".into();
    s.center_x = n("30");
    s.bowl_width = Some(n("12"));
    s.bowl_front_back = Some(n("8"));
    s.mount = SinkMount::DropIn;
    s.source = "Checked product drawing".into();
    s.installation_verified = true;
    s.plumbing.push(Zone {
        name: "Drain".into(),
        x: n("28"),
        y: n("12"),
        z: n("4"),
        width: n("2"),
        depth: n("2"),
        height: n("2"),
    });
    s.support = Some(SinkSupport {
        material_id: "ply34".into(),
        width: n("1"),
        thickness: n("3/4"),
        elevation: n("10"),
        verified: true,
        notes: "Product support detail".into(),
    });
    s.apron = Some(ApronSpec {
        opening_width: n("57"),
        opening_height: n("9"),
        remove_front_stretcher: false,
        verified: true,
    });
    c.sinks.push(s);
    r.cabinets.push(c);
    p.rooms[0].runs = vec![r];
    p
}
fn sink(p: &Project) -> &Sink {
    &p.cabinet("base").unwrap().2.sinks[0]
}
fn sink_mut(p: &mut Project) -> &mut Sink {
    &mut p.cabinet_mut("base").unwrap().sinks[0]
}
fn verified(sink: &Sink, check: SinkCheck) -> bool {
    match check {
        SinkCheck::Installation => sink.installation_verified,
        SinkCheck::Apron => sink.apron.as_ref().unwrap().verified,
        SinkCheck::Support => sink.support.as_ref().unwrap().verified,
    }
}
fn set_verified(sink: &mut Sink, check: SinkCheck, value: bool) {
    match check {
        SinkCheck::Installation => sink.installation_verified = value,
        SinkCheck::Apron => sink.apron.as_mut().unwrap().verified = value,
        SinkCheck::Support => sink.support.as_mut().unwrap().verified = value,
    }
}
#[test]
fn installation_checks_follow_shared_edits_and_preserve_entered_facts() {
    let session = Session::new(fixture());
    let edits: Vec<fn(&mut Sink)> = vec![
        |s| s.bowl_width = Some(n("11")),
        |s| s.bowl_front_back = Some(n("7")),
        |s| s.bowl_depth = Some(n("8")),
        |s| s.minimum_cabinet = Some(n("25")),
        |s| s.center_x = n("31"),
        |s| s.center_y = n("13"),
        |s| s.clearance = n("3/4"),
        |s| s.mount = SinkMount::Undermount,
        |s| s.source = "Replacement product drawing".into(),
        |s| s.plumbing[0].x = n("27"),
        |s| s.support.as_mut().unwrap().width = n("2"),
        |s| s.apron.as_mut().unwrap().opening_height = n("8"),
    ];
    for edit in edits {
        let mut draft = session.project().clone();
        edit(sink_mut(&mut draft));
        let expected = sink(&draft).clone();
        let preview = session.preview_project(draft);
        let actual = sink(preview.project());
        assert!(!actual.installation_verified);
        assert_eq!(actual.source, expected.source);
        assert_eq!(actual.plumbing, expected.plumbing);
        let mut facts = actual.clone();
        facts.installation_verified = expected.installation_verified;
        facts.support.as_mut().unwrap().verified = expected.support.as_ref().unwrap().verified;
        facts.apron.as_mut().unwrap().verified = expected.apron.as_ref().unwrap().verified;
        assert_eq!(facts, expected);
    }
    assert!(sink(session.project()).installation_verified);
}
#[test]
fn independent_checks_invalidate_only_when_their_basis_changes() {
    let mut project = fixture();
    for check in [
        SinkCheck::Installation,
        SinkCheck::Apron,
        SinkCheck::Support,
    ] {
        set_verified(sink_mut(&mut project), check, false);
    }
    let mut session = Session::new(project);
    for check in [
        SinkCheck::Installation,
        SinkCheck::Apron,
        SinkCheck::Support,
    ] {
        let request = session.sink_check_request("sink", check, true);
        let preview =
            session.preview_project_with_sink_checks(session.project().clone(), &[request]);
        session.apply(preview).unwrap();
    }
    assert!(sink(session.project()).installation_verified);
    assert!(sink(session.project()).apron.as_ref().unwrap().verified);
    assert!(sink(session.project()).support.as_ref().unwrap().verified);

    let mut draft = session.project().clone();
    sink_mut(&mut draft).support.as_mut().unwrap().width = n("2");
    let preview = session.preview_project(draft);
    assert!(!sink(preview.project()).installation_verified);
    assert!(!sink(preview.project()).support.as_ref().unwrap().verified);
    assert!(sink(preview.project()).apron.as_ref().unwrap().verified);
    let mut draft = session.project().clone();
    sink_mut(&mut draft).apron.as_mut().unwrap().opening_height = n("8");
    let preview = session.preview_project(draft);
    assert!(!sink(preview.project()).apron.as_ref().unwrap().verified);
    assert!(sink(preview.project()).support.as_ref().unwrap().verified);
}
#[test]
fn physical_interior_changes_clear_checks_but_prices_and_appearance_do_not() {
    let session = Session::new(fixture());
    for change in [0, 1, 2] {
        let mut draft = session.project().clone();
        match change {
            0 => draft.cabinet_mut("base").unwrap().depth = n("25"),
            1 => draft.profiles[0].back_setback = n("1"),
            _ => {
                draft
                    .materials
                    .iter_mut()
                    .find(|m| m.id == "ply34")
                    .unwrap()
                    .thickness = n("11/16")
            }
        }
        assert!(!sink(session.preview_project(draft).project()).installation_verified);
    }
    let mut draft = session.project().clone();
    draft.stocks[0].price_cents = Some(9000);
    draft.rooms[0].runs[0].countertop_color = [90, 80, 70];
    sink_mut(&mut draft).faucet_count = 2;
    assert!(sink(session.preview_project(draft).project()).installation_verified);
    let mut p = fixture();
    p.cabinet_mut("base").unwrap().sections[0].fronts[0].kind = FrontKind::Drawer;
    let drawer_session = Session::new(p);
    let mut draft = drawer_session.project().clone();
    let slide = draft
        .hardware
        .iter_mut()
        .find(|h| h.kind == HardwareKind::Slide)
        .unwrap();
    slide.slide.as_mut().unwrap().drawer_length = n("20");
    assert!(!sink(drawer_session.preview_project(draft).project()).installation_verified);
    let mut draft = drawer_session.project().clone();
    draft.profiles[0].drawer_bottom_recess = n("1/2");
    assert!(!sink(drawer_session.preview_project(draft).project()).installation_verified);
    assert_eq!(
        session.preview_project(session.project().clone()).project(),
        session.project()
    );
}
#[test]
fn deliberate_checks_apply_after_sizing_and_are_not_retained_after_cancellation() {
    let session = Session::new(fixture());
    let mut draft = session.project().clone();
    draft.cabinet_mut("base").unwrap().width = n("66");
    let requests = [session.sink_check_request("sink", SinkCheck::Installation, true)];
    let preview = session.preview_project_with_sink_checks(draft.clone(), &requests);
    assert_eq!(sink(preview.project()).center_x, n("33"));
    assert!(sink(preview.project()).installation_verified);
    drop(preview); // Cancel: no change and no request carried into the next candidate.
    assert_eq!(sink(session.project()).center_x, n("30"));
    assert!(!sink(session.preview_project(draft).project()).installation_verified);
    let preview = session.preview_project_with_sink_checks(
        session.project().clone(),
        &[session.sink_check_request("missing", SinkCheck::Support, true)],
    );
    assert!(session.validate_change(&preview).is_err());
}

#[test]
fn old_check_requests_cannot_approve_a_later_project_or_session() {
    let mut session = Session::new(fixture());
    let request = session.sink_check_request("sink", SinkCheck::Installation, true);
    let mut draft = session.project().clone();
    sink_mut(&mut draft).bowl_width = Some(n("11"));
    session.apply(session.preview_project(draft)).unwrap();
    let preview = session.preview_project_with_sink_checks(
        session.project().clone(),
        std::slice::from_ref(&request),
    );
    assert!(
        session
            .validate_change(&preview)
            .unwrap_err()
            .contains("out of date")
    );
    assert!(!sink(preview.project()).installation_verified);
    let other = Session::new(session.project().clone());
    assert!(
        other
            .validate_change(
                &other.preview_project_with_sink_checks(other.project().clone(), &[request])
            )
            .is_err()
    );
}

#[test]
fn moving_a_known_sink_to_another_cabinet_rechecks_its_new_host() {
    let mut p = fixture();
    p.rooms[0].runs[0].length = n("180");
    let mut other = p.cabinet("base").unwrap().2.clone();
    other.id = "other".into();
    other.offset = n("60");
    other.depth = n("26");
    other.sinks.clear();
    for section in &mut other.sections {
        section.id = new_id("section");
        for f in &mut section.fronts {
            f.id = new_id("front");
        }
    }
    p.rooms[0].runs[0].cabinets.push(other);
    let session = Session::new(p);
    let mut draft = session.project().clone();
    let moved = draft.cabinet_mut("base").unwrap().sinks.remove(0);
    draft
        .cabinet_mut("other")
        .unwrap()
        .sinks
        .push(moved.clone());
    let preview = session.preview_project(draft);
    let moved_to = &preview.project().cabinet("other").unwrap().2.sinks[0];
    assert!(!moved_to.installation_verified);
    assert!(!moved_to.apron.as_ref().unwrap().verified);
    assert!(!moved_to.support.as_ref().unwrap().verified);
    assert_eq!(moved_to.id, moved.id);
    assert_eq!(moved_to.source, moved.source);
    assert_eq!(moved_to.plumbing, moved.plumbing);
    assert!(sink(session.project()).installation_verified);
}
#[test]
fn changing_external_handles_or_hinge_counts_preserves_installation_checks() {
    let session = Session::new(fixture());
    let mut draft = session.project().clone();
    let pull = draft
        .hardware
        .iter()
        .find(|h| h.kind == HardwareKind::Pull)
        .unwrap()
        .id
        .clone();
    let front = draft.cabinet_mut("base").unwrap().sections[0]
        .fronts
        .iter_mut()
        .find(|f| matches!(f.kind, FrontKind::Door | FrontKind::DoorPair))
        .unwrap();
    front.pull_id = Some(pull);
    front.hinges_per_door += 1;
    let preview = session.preview_project(draft);
    let sink = sink(preview.project());
    assert!(sink.installation_verified);
    assert!(sink.apron.as_ref().unwrap().verified);
    assert!(sink.support.as_ref().unwrap().verified);
}

#[test]
fn all_sink_checks_accept_withdraw_undo_redo_and_survive_save_reopen() {
    let checks = [
        SinkCheck::Installation,
        SinkCheck::Apron,
        SinkCheck::Support,
    ];
    let mut project = fixture();
    for check in checks {
        set_verified(sink_mut(&mut project), check, false);
    }
    let mut session = Session::new(project);
    let entered = sink(session.project()).clone();
    for check in checks {
        let request = session.sink_check_request("sink", check, true);
        let preview =
            session.preview_project_with_sink_checks(session.project().clone(), &[request]);
        assert!(verified(sink(preview.project()), check));
        session.validate_change(&preview).unwrap();
        session.apply(preview).unwrap();
        assert!(verified(sink(session.project()), check));
        assert_eq!(sink(session.project()).source, entered.source);
        assert_eq!(sink(session.project()).plumbing, entered.plumbing);
        assert_eq!(
            sink(session.project()).support.as_ref().unwrap().notes,
            entered.support.as_ref().unwrap().notes
        );
        assert!(session.undo());
        assert!(!verified(sink(session.project()), check));
        assert!(session.redo());
        assert!(verified(sink(session.project()), check));
    }

    let path = std::env::temp_dir().join(format!("sink-checks-{}.json", uuid::Uuid::new_v4()));
    session.save_as(&path).unwrap();
    let saved = sawdraft::persistence::load_project(&path).unwrap();
    for check in checks {
        assert!(verified(sink(&saved), check));
    }

    for check in checks {
        let request = session.sink_check_request("sink", check, false);
        let preview =
            session.preview_project_with_sink_checks(session.project().clone(), &[request]);
        session.apply(preview).unwrap();
        assert!(!verified(sink(session.project()), check));
        assert!(session.undo());
        assert!(verified(sink(session.project()), check));
        assert!(session.redo());
        assert!(!verified(sink(session.project()), check));
    }
    session.save_as(&path).unwrap();
    drop(session); // Close the owner before reopening the same project file.
    let mut reopened = Session::new(fixture());
    reopened.open(&path).unwrap();
    for check in checks {
        assert!(!verified(sink(reopened.project()), check));
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cancellation_stale_requests_and_removed_sink_configurations_are_atomic_for_each_check() {
    for check in [
        SinkCheck::Installation,
        SinkCheck::Apron,
        SinkCheck::Support,
    ] {
        let mut project = fixture();
        set_verified(sink_mut(&mut project), check, false);
        let mut session = Session::new(project);
        let before = session.project().clone();
        let request = session.sink_check_request("sink", check, true);
        let cancelled = session.preview_project_with_sink_checks(
            session.project().clone(),
            std::slice::from_ref(&request),
        );
        assert!(verified(sink(cancelled.project()), check));
        drop(cancelled);
        assert_eq!(session.project(), &before);

        let mut changed = session.project().clone();
        changed.stocks[0].price_cents = Some(9000);
        session.apply(session.preview_project(changed)).unwrap();
        let accepted = session.project().clone();
        let stale = session.preview_project_with_sink_checks(session.project().clone(), &[request]);
        assert!(
            session
                .validate_change(&stale)
                .unwrap_err()
                .contains("out of date")
        );
        assert_eq!(session.project(), &accepted);

        let other = Session::new(accepted.clone());
        let matching_request = session.sink_check_request("sink", check, true);
        let replaced =
            other.preview_project_with_sink_checks(other.project().clone(), &[matching_request]);
        assert!(other.validate_change(&replaced).is_err());
        assert_eq!(other.project(), &accepted);
    }

    for check in [SinkCheck::Apron, SinkCheck::Support] {
        let session = Session::new(fixture());
        let before = session.project().clone();
        let mut candidate = session.project().clone();
        let target = sink_mut(&mut candidate);
        if matches!(check, SinkCheck::Apron) {
            target.apron = None;
        } else {
            target.support = None;
        }
        let request = session.sink_check_request("sink", check, true);
        let preview = session.preview_project_with_sink_checks(candidate, &[request]);
        let expected = if matches!(check, SinkCheck::Apron) {
            "apron opening"
        } else {
            "sink support"
        };
        assert!(
            session
                .validate_change(&preview)
                .unwrap_err()
                .contains(expected)
        );
        assert_eq!(session.project(), &before);
    }

    let session = Session::new(fixture());
    let before = session.project().clone();
    let mut candidate = session.project().clone();
    candidate.cabinet_mut("base").unwrap().sinks.clear();
    let request = session.sink_check_request("sink", SinkCheck::Installation, true);
    let preview = session.preview_project_with_sink_checks(candidate, &[request]);
    assert!(
        session
            .validate_change(&preview)
            .unwrap_err()
            .contains("no longer exists")
    );
    assert_eq!(session.project(), &before);
}
