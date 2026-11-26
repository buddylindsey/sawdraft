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
    let mut p = app.session.project().clone();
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
        let c = app.session.project().cabinet("upper").unwrap().2;
        assert_eq!(c.crown.as_ref().unwrap().style, style);
        assert_eq!(c.height, l("50"));
    }
    let before = app.session.project().clone();
    click(&ctx, &mut app, "drawing.preview");
    assert_eq!(*app.session.project(), before);
    assert!(!app.widget_rects.contains_key("crown.style"));
    click(&ctx, &mut app, "drawing.preview");
    click(&ctx, &mut app, "crown.style");
    click(&ctx, &mut app, "crown.style.none");
    assert_eq!(
        app.session.project().cabinet("upper").unwrap().2.height,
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
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("68")
    );
    edit(&ctx, &mut app, "crown.height", "6");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("66")
    );
    click(&ctx, &mut app, "undo");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("68")
    );
    for style in [CrownStyle::AngledShaker, CrownStyle::SoftCove] {
        click(&ctx, &mut app, "crown.style");
        click(&ctx, &mut app, &format!("crown.style.{style:?}"));
        assert_eq!(
            bookcase::group(app.session.project(), &id)
                .unwrap()
                .2
                .crown
                .as_ref()
                .unwrap()
                .style,
            style
        );
    }
    click(&ctx, &mut app, "crown.style");
    click(&ctx, &mut app, "crown.style.none");
    assert_eq!(
        bookcase::group(app.session.project(), &id)
            .unwrap()
            .3
            .height,
        l("72")
    );
    click(&ctx, &mut app, "crown.style");
    click(&ctx, &mut app, "crown.style.SquareStepped");
    let owner = cabinet_designer::crown::owner(app.session.project(), &id).unwrap();
    click(&ctx, &mut app, &format!("drawing.crown:{}", owner.id));
    assert_eq!(
        cabinet_designer::crown::owner(app.session.project(), app.cabinet_id.as_deref().unwrap())
            .unwrap()
            .id,
        owner.id
    );
    let before = app.session.project().clone();
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "destination.Design");
    assert_eq!(*app.session.project(), before);
}

#[test]
fn stacked_lower_and_refrigerator_upper_expose_the_same_working_crown_selector() {
    for fridge in [false, true] {
        let ctx = egui::Context::default();
        let mut app = fixture();
        let mut p = app.session.project().clone();
        let selected = if fridge {
            let mut opening = cabinet_designer::appliances::preset(
                ApplianceKind::Refrigerator,
                &p.rooms[0].runs[0],
                0,
                l("96"),
            );
            opening.id = "fridge".into();
            opening.height = l("84");
            p.rooms[0].runs[0].appliance_openings.push(opening);
            p = cabinet_designer::layout::add_fridge_upper(&p, "fridge").unwrap();
            p.rooms[0].runs[0]
                .cabinets
                .iter()
                .find(|c| c.above_appliance.is_some())
                .unwrap()
                .id
                .clone()
        } else {
            let mut c = Cabinet::preset(CabinetKind::Upper, "Stack");
            c.id = "upper".into();
            c.offset = l("60");
            c.width = l("36");
            c.height = l("54");
            c.mount_height = l("54");
            p.rooms[0].runs[0].cabinets.push(c);
            p = cabinet_designer::planning::stack_upper(&p, "upper", DoorInfill::Wood).unwrap();
            "upper".into()
        };
        app.session = Session::new(p);
        step(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, &format!("drawing.{selected}"));
        click(&ctx, &mut app, "crown.style");
        click(&ctx, &mut app, "crown.style.AngledShaker");
        let owner = cabinet_designer::crown::owner(app.session.project(), &selected).unwrap();
        assert!(cabinet_designer::crown::spec(app.session.project(), &owner).is_some());
        let top = app.session.project().cabinet(&owner.cabinet_id).unwrap().2;
        assert_eq!(top.mount_height + top.height + l("4"), l("108"));
        if fridge {
            assert_eq!(top.height, l("20"));
        } else {
            assert!(
                app.session
                    .project()
                    .cabinet("upper")
                    .unwrap()
                    .2
                    .crown
                    .is_none()
            );
        }
    }
}
