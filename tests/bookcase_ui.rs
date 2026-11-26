#![cfg(feature = "gui")]
#[path = "support/bookcase_ui_harness.rs"]
mod harness;
use cabinet_designer::{bookcase, model::*};
use eframe::egui;
use harness::{click, edit, fixture, l, step};
#[test]
fn contextual_add_and_navigation_preserve_bookcase_source() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "drawing.base");
    click(&ctx, &mut app, "bookcase.add_above");
    let id = app.session.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap()
        .id
        .clone();
    let (_, _, g, root) = bookcase::group(app.session.project(), &id).unwrap();
    assert_eq!((g.base_height, root.height), (l("36"), l("72")));
    click(&ctx, &mut app, "bookcase.height.custom");
    edit(&ctx, &mut app, "bookcase.height", "48");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("48")
    );
    click(&ctx, &mut app, "bookcase.height.fill");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("72")
    );
    edit(&ctx, &mut app, "design.ceiling", "96");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("60")
    );
    let shelf = bookcase::shelves(app.session.project(), &id)[0].0.clone();
    click(&ctx, &mut app, &format!("drawing.shelf.{shelf}"));
    assert_eq!(app.selected, shelf);
    click(&ctx, &mut app, &format!("bookcase.shelf.{shelf}.Fixed"));
    assert_eq!(
        bookcase::shelves(app.session.project(), &id)[0].2,
        ShelfKind::Fixed
    );
    click(&ctx, &mut app, "bookcase.whole");
    let before = app.session.project().clone();
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "destination.Design");
    assert_eq!(*app.session.project(), before);
}
#[test]
fn add_floor_bookcase_through_insert_dialog() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    edit(&ctx, &mut app, "bookcase.insert.width", "36");
    click(&ctx, &mut app, "insert.add");
    assert!(
        app.session.project().rooms[0].runs[0]
            .cabinets
            .iter()
            .any(|c| c
                .bookcase
                .as_ref()
                .is_some_and(|b| b.base_cabinet_id.is_none()))
    );
}

#[test]
fn rejected_bookcase_width_does_not_block_another_choice_or_a_reopened_dialog() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    let original = app.session.project().clone();
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    edit(&ctx, &mut app, "bookcase.insert.width", "bad width");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(*app.session.project(), original);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(app.session.project().rooms[0].runs[0].cabinets.len(), 2);
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    edit(&ctx, &mut app, "bookcase.insert.width", "bad");
    click(&ctx, &mut app, "insert.cancel");
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    edit(&ctx, &mut app, "bookcase.insert.width", "24");
    click(&ctx, &mut app, "insert.add");
    assert!(
        app.session.project().rooms[0].runs[0]
            .cabinets
            .iter()
            .any(|c| c.bookcase.is_some())
    );
}

#[test]
fn choosing_another_base_keeps_preview_and_added_position_consistent_with_the_target() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let mut p = app.session.project().clone();
    let mut base = Cabinet::preset(CabinetKind::Base, "Second base");
    base.id = "base2".into();
    base.offset = l("72");
    base.width = l("36");
    base.height = l("35");
    p.rooms[0].runs[0].cabinets.push(base);
    app.session = cabinet_designer::application::Session::new(p);
    step(&ctx, &mut app, vec![]);
    let gap = app
        .widget_rects
        .keys()
        .find(|key| key.starts_with("drawing.gap:") && key.contains(":54 in:0 in:180 in"))
        .unwrap()
        .clone();
    click(&ctx, &mut app, &gap);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    let first = app.widget_rects["bookcase.insert.preview"];
    click(&ctx, &mut app, "bookcase.insert.base");
    click(&ctx, &mut app, "bookcase.insert.base.base2");
    let second = app.widget_rects["bookcase.insert.preview"];
    assert!(second.left() > first.left());
    assert!((second.width() - first.width()).abs() < 0.1);
    click(&ctx, &mut app, "insert.add");
    let case = app.session.project().rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap();
    assert_eq!(case.offset, l("72"));
    assert_eq!(
        case.bookcase.as_ref().unwrap().base_cabinet_id.as_deref(),
        Some("base2")
    );
}
