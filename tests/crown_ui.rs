#![cfg(feature = "gui")]
#[path = "support/bookcase_ui_harness.rs"]
mod harness;
use cabinet_designer::{application::Session, bookcase, model::*};
use eframe::egui;
use harness::{click, edit, fixture, l, step};
#[test]
fn actual_upper_style_picker_changes_all_styles_and_none_restores_height() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let mut p = app.session.project.clone();
    let mut c = Cabinet::preset(CabinetKind::Upper, "Upper");
    c.id = "upper".into();
    c.offset = l("60");
    c.width = l("36");
    c.height = l("54");
    c.mount_height = l("54");
    p.rooms[0].runs[0].cabinets.push(c);
    app.session = Session::new(p);
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "drawing.upper");
    for style in [
        CrownStyle::SquareStepped,
        CrownStyle::AngledShaker,
        CrownStyle::SoftCove,
    ] {
        click(&ctx, &mut app, "crown.style");
        click(&ctx, &mut app, &format!("crown.style.{style:?}"));
        let c = app.session.project.cabinet("upper").unwrap().2;
        assert_eq!(c.crown.as_ref().unwrap().style, style);
        assert_eq!(c.height, l("50"));
    }
    let before = app.session.project.clone();
    click(&ctx, &mut app, "drawing.preview");
    assert_eq!(app.session.project, before);
    assert!(!app.widget_rects.contains_key("crown.style"));
    click(&ctx, &mut app, "drawing.preview");
    click(&ctx, &mut app, "crown.style");
    click(&ctx, &mut app, "crown.style.none");
    assert_eq!(
        app.session.project.cabinet("upper").unwrap().2.height,
        l("54")
    );
}
#[test]
fn bookcase_crown_edits_reserve_height_and_use_normal_undo() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "drawing.base");
    click(&ctx, &mut app, "bookcase.add_above");
    let id = app.cabinet_id.clone().unwrap();
    click(&ctx, &mut app, "crown.style");
    click(&ctx, &mut app, "crown.style.SquareStepped");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("68")
    );
    edit(&ctx, &mut app, "crown.height", "6");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("66")
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("68")
    );
    let owner = cabinet_designer::crown::owner(&app.session.project, &id).unwrap();
    click(&ctx, &mut app, &format!("drawing.crown:{}", owner.id));
    assert_eq!(
        cabinet_designer::crown::owner(&app.session.project, app.cabinet_id.as_deref().unwrap())
            .unwrap()
            .id,
        owner.id
    );
    let before = app.session.project.clone();
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "destination.Design");
    assert_eq!(app.session.project, before);
}
