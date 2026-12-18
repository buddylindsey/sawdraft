use super::*;

fn two_room_project() -> (Project, String, String, String) {
    let mut project = crate::defaults::demo_project();
    let room_a = project.rooms[0].id.clone();
    let mut room = Room::new("Second room");
    let room_b = room.id.clone();
    let run = Run::new("Second wall", RunKind::Wall);
    let run_id = run.id.clone();
    room.runs.push(run);
    project.rooms.push(room);
    (project, room_a, room_b, run_id)
}

#[test]
fn queued_room_action_survives_unrelated_feedback_and_keeps_its_captured_parent() {
    let (project, room_a, room_b, _) = two_room_project();
    let mut app = DesignerApp::new(project, None);
    app.room_id = room_a.clone();
    app.queue_ui_action(UiActionKind::AddRun {
        room_id: room_a.clone(),
        kind: RunKind::Island,
    });

    // Visible feedback and current selection can change after activation without
    // changing the action's captured Session, revision, target or operation.
    app.status = "An unrelated edit was rejected; the original project is safe.".into();
    app.room_id = room_b.clone();
    let mut draft = app.session.project().clone();
    app.dispatch_ui_actions(&mut draft);

    let run_id = app.run_id.clone();
    assert_eq!(crate::layout::run(&draft, &run_id).unwrap().0.id, room_a);
    assert_eq!(app.room_id, room_a);
    assert_eq!(app.selected, run_id);
    assert!(app.status.contains("Island added"));
    assert!(
        draft
            .rooms
            .iter()
            .find(|r| r.id == room_b)
            .unwrap()
            .runs
            .len()
            == 1
    );

    let preview = app.session.preview_project(draft);
    app.session.apply(preview).unwrap();
    assert_eq!(
        crate::layout::run(app.session.project(), &app.run_id)
            .unwrap()
            .0
            .id,
        room_a
    );
}

#[test]
fn stale_session_or_revision_actions_fail_without_redirecting_to_current_selection() {
    for replace_session in [false, true] {
        let (project, room_a, room_b, _) = two_room_project();
        let mut app = DesignerApp::new(project, None);
        app.queue_ui_action(UiActionKind::AddRun {
            room_id: room_a.clone(),
            kind: RunKind::Wall,
        });
        let mut replacement = app.session.project().clone();
        replacement.name = "Replacement project".into();
        if replace_session {
            app.session = Session::new(replacement);
        } else {
            let preview = app.session.preview_project(replacement);
            app.session.apply(preview).unwrap();
        }
        app.room_id = room_b;
        let before = app.session.project().clone();
        let mut draft = before.clone();
        app.dispatch_ui_actions(&mut draft);
        assert_eq!(draft, before);
        assert!(app.status.contains("earlier project view"));
    }
}

#[test]
fn fitting_action_restores_the_captured_wall_and_room_after_selection_changes() {
    let (project, room_a, room_b, target_run) = two_room_project();
    let mut app = DesignerApp::new(project, None);
    app.queue_ui_action(UiActionKind::OpenFittingSettings {
        run_id: target_run.clone(),
    });
    app.room_id = room_a.clone();
    let mut draft = app.session.project().clone();
    app.dispatch_ui_actions(&mut draft);
    assert_eq!(app.room_id, room_b);
    assert_eq!(app.run_id, target_run);
    assert_eq!(app.selected, target_run);
    assert!(app.status.contains("fitting allowance"));
}

#[test]
fn queued_action_is_consumed_once_and_removed_targets_are_harmless() {
    let (project, room_a, room_b, _) = two_room_project();
    let mut app = DesignerApp::new(project, None);
    app.queue_ui_action(UiActionKind::AddRoom);
    let mut draft = app.session.project().clone();
    let starting_rooms = draft.rooms.len();
    app.dispatch_ui_actions(&mut draft);
    app.dispatch_ui_actions(&mut draft);
    assert_eq!(draft.rooms.len(), starting_rooms + 1);

    app.queue_ui_action(UiActionKind::AddRun {
        room_id: room_a.clone(),
        kind: RunKind::Wall,
    });
    let mut removed = app.session.project().clone();
    removed.rooms.retain(|room| room.id != room_a);
    app.room_id = room_b.clone();
    app.dispatch_ui_actions(&mut removed);
    assert!(app.status.contains("room no longer exists"));
    assert!(
        removed
            .rooms
            .iter()
            .find(|room| room.id == room_b)
            .unwrap()
            .runs
            .len()
            == 1
    );
}
