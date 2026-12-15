use sawdraft::{
    application::Session,
    defaults,
    model::*,
    planning::{self, BASE_FRONT_LAYOUTS},
};
#[test]
fn layout_names_follow_generated_fronts_and_preserve_custom_labels_with_undo_and_reload() {
    for from in BASE_FRONT_LAYOUTS {
        for to in BASE_FRONT_LAYOUTS {
            let mut p = defaults::empty_project();
            let mut run = Run::new("Wall", RunKind::Wall);
            let mut c = Cabinet::preset(CabinetKind::Base, from.label());
            from.apply(&mut c);
            c.width = "29 1/2".parse().unwrap();
            c.height = "35".parse().unwrap();
            c.depth = "24 1/4".parse().unwrap();
            c.offset = "6 3/4".parse().unwrap();
            let before = c.clone();
            let id = c.id.clone();
            run.cabinets.push(c);
            p.rooms[0].runs.push(run);
            let mut session = Session::new(p.clone());
            let mut next = p.clone();
            to.apply(next.cabinet_mut(&id).unwrap());
            session.apply(session.preview_project(next)).unwrap();
            assert_eq!(session.project().cabinet(&id).unwrap().2.name, to.label());
            let mut unchanged_shell = session.project().cabinet(&id).unwrap().2.clone();
            unchanged_shell.name = before.name.clone();
            unchanged_shell.sections[0].fronts = before.sections[0].fronts.clone();
            assert_eq!(
                unchanged_shell, before,
                "Replacement changed the cabinet shell or dimensions"
            );
            assert_eq!(
                sawdraft::persistence::parse_project(
                    &serde_json::to_string(session.project()).unwrap()
                )
                .unwrap(),
                *session.project()
            );
            if from != to {
                assert!(session.undo());
                let mut restored = session.project().clone();
                restored.revision = p.revision; // undo creates a new monotonic project revision
                assert_eq!(restored, p);
            }
            let mut c = session.project().cabinet(&id).unwrap().2.clone();
            c.name = "Trash 2 left of sink".into();
            to.apply(&mut c);
            assert_eq!(c.name, "Trash 2 left of sink");
        }
    }
}
#[test]
fn repeated_duplicates_are_short_distinct_and_do_not_strip_custom_numbers() {
    let mut p = defaults::empty_project();
    let mut run = Run::new("Wall", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Base, "Drawer above doors");
    run.cabinets.push(c.clone());
    p.rooms[0].runs.push(run);
    for n in 2..=4 {
        let name = planning::duplicate_cabinet_name(&p, &c.name);
        assert_eq!(name, format!("Drawer above doors · {n}"));
        c.id = new_id("cab");
        c.name = name;
        p.rooms[0].runs[0].cabinets.push(c.clone());
    }
    assert_eq!(
        planning::duplicate_cabinet_name(&p, "Trash 2"),
        "Trash 2 · 2"
    );
    planning::BaseFrontLayout::Doors.apply(&mut c);
    assert_eq!(c.name, "Doors-only cabinet · 4");
}
