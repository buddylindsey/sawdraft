use super::*;
#[path = "../support/island_variations.rs"]
mod variations;
fn island_app() -> DesignerApp {
    with_project(variations::fixture("standard"))
}
fn drag_to(ctx: &egui::Context, a: &mut DesignerApp, size: Vec2, from: &str, to: &str) {
    settle(ctx, a, size);
    let start = a.widget_rects[from].center();
    let end = a.widget_rects[to].center();
    frame(
        ctx,
        a,
        size,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(ctx, a, size, vec![Event::PointerMoved(end)]);
    frame(
        ctx,
        a,
        size,
        vec![Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    settle(ctx, a, size);
}
#[test]
fn island_view_buttons_repeat_and_never_change_project_reports_or_wall_navigation() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = island_app();
        settle(&ctx, &mut a, size);
        let before = a.session.project().clone();
        for _ in 0..3 {
            for key in [
                "layout.row.1",
                "island.view.top",
                "island.view.left",
                "island.view.right",
                "layout.row.0",
            ] {
                click(&ctx, &mut a, size, key);
                assert!(a.widget_rects["drawing.canvas"].height() > 150.);
            }
            click(&ctx, &mut a, size, "island.view.top");
            click(&ctx, &mut a, size, "drawing.preview");
            assert!(!a.widget_rects.keys().any(|k| k.starts_with("drawing.gap:")));
            assert!(
                !a.widget_rects
                    .keys()
                    .any(|k| k.starts_with("island.dimension."))
            );
            click(&ctx, &mut a, size, "drawing.preview");
            click(&ctx, &mut a, size, "drawing.zoom_in");
            click(&ctx, &mut a, size, "drawing.fit");
            for tab in ["Plans", "Shopping", "Design"] {
                click(&ctx, &mut a, size, &format!("destination.{tab}"));
            }
            assert_eq!(*a.session.project(), before);
        }
        click(&ctx, &mut a, size, "island.view.left");
        click(&ctx, &mut a, size, "drawing.front-a");
        assert_eq!(a.selected, "front-a");
        click(&ctx, &mut a, size, "island.view.right");
        click(&ctx, &mut a, size, "drawing.dishwasher");
        assert_eq!(a.selected, "dishwasher");
        click(&ctx, &mut a, size, "design.run");
        click(&ctx, &mut a, size, "run.wall");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Separate wall · Elevation"));
        assert!(!a.widget_rects.contains_key("island.view.top"));
    }
}
#[test]
fn island_top_selects_both_faces_adds_to_a_mirrored_back_gap_and_can_repeat_duplicate_delete() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = island_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "island.view.top");
        let front = a.widget_rects["drawing.front-a"];
        let rear = a.widget_rects["drawing.back-a"];
        assert!(front.left() < rear.left());
        click(&ctx, &mut a, size, "drawing.back-a");
        assert_eq!(a.selected, "back-a");
        assert!(a.widget_rects.contains_key("island.view.top"));
        for _ in 0..3 {
            click(&ctx, &mut a, size, "cabinet.duplicate");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 5);
            let id = a.selected.clone();
            assert_eq!(a.session.project().cabinet(&id).unwrap().2.row, 1);
            assert_eq!(a.session.project().cabinet(&id).unwrap().2.offset, l("60"));
            click(&ctx, &mut a, size, "cabinet.delete");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 4);
            click(&ctx, &mut a, size, "undo");
            assert!(a.session.project().cabinet(&id).is_some());
            click(&ctx, &mut a, size, "redo");
            assert!(a.session.project().cabinet(&id).is_none());
            click(&ctx, &mut a, size, "drawing.back-a");
        }
        let gap = sawdraft::layout::gaps(a.session.project(), "island", 1, Length::ZERO, l("35"))
            .remove(0);
        let key = format!("drawing.{}", sawdraft::drawing::gap_id(&gap));
        assert!(a.widget_rects[&key].left() < a.widget_rects["drawing.back-a"].left());
        click(&ctx, &mut a, size, &key);
        click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
        edit(&ctx, &mut a, size, "insert.width", "30");
        click(&ctx, &mut a, size, "insert.add");
        let c = a
            .session
            .project()
            .cabinet(a.cabinet_id.as_deref().unwrap())
            .unwrap()
            .2;
        assert_eq!((c.row, c.offset, c.width), (1, l("60"), l("30")));
        let dir = std::env::temp_dir().join(format!("sawdraft-island-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("Island.cabinet.json");
        a.session.save_as(&path).unwrap();
        assert_eq!(
            sawdraft::persistence::load_project(&path).unwrap(),
            *a.session.project()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
#[test]
fn both_island_elevations_can_swap_neighbors_without_changing_the_other_side() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = island_app();
        settle(&ctx, &mut a, size);
        for (face, first, second, expected) in [
            ("layout.row.0", "front-a", "front-b", "30"),
            ("layout.row.1", "back-a", "back-b", "24"),
        ] {
            click(&ctx, &mut a, size, face);
            click(&ctx, &mut a, size, &format!("drawing.{first}"));
            let before = a.session.project().clone();
            drag_to(
                &ctx,
                &mut a,
                size,
                &format!("drawing.{first}"),
                &format!("drawing.{second}"),
            );
            assert_eq!(
                a.session.project().cabinet(first).unwrap().2.offset,
                l(expected)
            );
            assert_eq!(
                a.session.project().cabinet(second).unwrap().2.offset,
                Length::ZERO
            );
            for c in before.rooms[0].runs[0]
                .cabinets
                .iter()
                .filter(|c| c.id != first && c.id != second)
            {
                assert_eq!(a.session.project().cabinet(&c.id).unwrap().2, c);
            }
            click(&ctx, &mut a, size, "undo");
            assert_eq!(a.session.project().rooms, before.rooms);
        }
    }
}
#[test]
fn island_copy_front_to_back_gives_a_reusable_guard_and_undo_without_overlap() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut p = variations::fixture("standard");
        p.rooms[0].runs[0].cabinets.retain(|c| c.row == 0);
        let mut a = with_project(p);
        settle(&ctx, &mut a, size);
        for _ in 0..3 {
            click(&ctx, &mut a, size, "space.menu");
            click(&ctx, &mut a, size, "space.run_details");
            let before = a.session.project().clone();
            click(&ctx, &mut a, size, "run.opposing");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 4);
            let copied = a.session.project().clone();
            click(&ctx, &mut a, size, "run.opposing");
            let text = settle(&ctx, &mut a, size);
            assert!(text.contains("Back matches front"), "{text}");
            assert_eq!(*a.session.project(), copied);
            click(&ctx, &mut a, size, "undo");
            assert_eq!(a.session.project().rooms, before.rooms);
        }
    }
}
#[test]
fn island_top_multi_selection_stays_on_one_side_with_explanation_and_atomic_delete() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = island_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "island.view.top");
        click(&ctx, &mut a, size, "drawing.front-a");
        let ctrl = Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };
        modifier_click(&ctx, &mut a, size, "drawing.front-b", ctrl);
        assert!(a.widget_rects.contains_key("selection.delete"));
        modifier_click(&ctx, &mut a, size, "drawing.back-a", ctrl);
        let text = settle(&ctx, &mut a, size);
        assert!(
            text.contains("Multiple selection stays on one island side"),
            "{text}"
        );
        let before = a.session.project().clone();
        click(&ctx, &mut a, size, "selection.delete");
        assert!(a.session.project().cabinet("front-a").is_none());
        assert!(a.session.project().cabinet("front-b").is_none());
        assert!(a.session.project().cabinet("back-a").is_some());
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms, before.rooms);
    }
}
#[test]
fn creating_an_island_from_the_toolbar_supports_back_appliances_and_repeated_actions() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        settle(&ctx, &mut a, size);
        let wall = a.session.project().rooms[0].runs[0].clone();
        click(&ctx, &mut a, size, "space.add_options");
        click(&ctx, &mut a, size, "space.add_island_direct");
        let island = a.run_id.clone();
        edit(&ctx, &mut a, size, "design.run_length", "96");
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.ThreeDrawers");
        edit(&ctx, &mut a, size, "insert.width", "30");
        click(&ctx, &mut a, size, "insert.add");
        let id = a.cabinet_id.clone().unwrap();
        click(&ctx, &mut a, size, "island.view.top");
        let gap = sawdraft::layout::gaps(a.session.project(), &island, 1, Length::ZERO, l("35"))
            .remove(0);
        click(
            &ctx,
            &mut a,
            size,
            &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
        );
        click(&ctx, &mut a, size, "insert.category.1");
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        click(&ctx, &mut a, size, "insert.add");
        let opening = a.selected.clone();
        assert_eq!(
            sawdraft::layout::appliance(a.session.project(), &opening)
                .unwrap()
                .2
                .row,
            1
        );
        for _ in 0..3 {
            click(&ctx, &mut a, size, &format!("drawing.{opening}"));
            click(&ctx, &mut a, size, "layout.opening.duplicate");
            let copy = a.selected.clone();
            assert_ne!(copy, opening);
            assert_eq!(
                sawdraft::layout::appliance(a.session.project(), &copy)
                    .unwrap()
                    .2
                    .row,
                1
            );
            click(&ctx, &mut a, size, "layout.opening.delete");
            click(&ctx, &mut a, size, "undo");
            assert!(sawdraft::layout::appliance(a.session.project(), &copy).is_some());
            click(&ctx, &mut a, size, "redo");
            assert!(sawdraft::layout::appliance(a.session.project(), &copy).is_none());
        }
        click(&ctx, &mut a, size, &format!("drawing.{id}"));
        let before = a.session.project().clone();
        drag_to(
            &ctx,
            &mut a,
            size,
            &format!("drawing.{id}"),
            &format!("drawing.{opening}"),
        );
        assert_eq!(*a.session.project(), before);
        assert!(settle(&ctx, &mut a, size).contains("Use Front or Back to drag"));
        frame(
            &ctx,
            &mut a,
            size,
            vec![Event::Key {
                key: Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        settle(&ctx, &mut a, size);
        assert!(a.session.project().cabinet(&id).is_none());
        click(&ctx, &mut a, size, "undo");
        assert_eq!(a.session.project().rooms, before.rooms);
        assert_eq!(a.session.project().rooms[0].runs[0], wall);
        click(&ctx, &mut a, size, "layout.row.1");
        click(&ctx, &mut a, size, "island.view.top");
        click(&ctx, &mut a, size, "fit.band.true");
        click(&ctx, &mut a, size, "space.add_options");
        click(&ctx, &mut a, size, "space.add_island_direct");
        let text = settle(&ctx, &mut a, size);
        assert!(text.contains("Island 2 · Front elevation"), "{text}");
        click(&ctx, &mut a, size, "design.add");
        assert!(a.widget_rects.contains_key("insert.choice.ThreeDrawers"));
        click(&ctx, &mut a, size, "insert.cancel");
    }
}
