#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    defaults, layout,
    measure::Length,
    model::*,
    persistence,
    ui::{DesignerApp, Workspace},
};
fn project(width: &str) -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Measured wall", RunKind::Wall);
    r.length = l(width);
    r.fitting_allowance = Length::ZERO;
    p.rooms[0].runs.push(r);
    p
}
fn app(p: Project) -> DesignerApp {
    let mut a = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("sizing-{}.json", new_id("test")))),
    );
    a.session.path = None;
    a
}
fn frame(ctx: &egui::Context, a: &mut DesignerApp, events: Vec<Event>) {
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1650., 1100.))),
            events,
            ..Default::default()
        },
        |ctx| a.show(ctx),
    );
}
fn click(ctx: &egui::Context, a: &mut DesignerApp, key: &str) {
    if key.starts_with("insert.choice.") && !a.widget_rects.contains_key(key) {
        let category = if matches!(key, "insert.choice.Bookcase" | "insert.choice.Reserved") {
            2
        } else if matches!(
            key,
            "insert.choice.Range"
                | "insert.choice.Dishwasher"
                | "insert.choice.Refrigerator"
                | "insert.choice.Freezer"
                | "insert.choice.IceMachine"
                | "insert.choice.WineCooler"
                | "insert.choice.UndercounterFridge"
                | "insert.choice.UndercounterAppliance"
        ) {
            1
        } else {
            0
        };
        click(ctx, a, &format!("insert.category.{category}"));
    }
    if matches!(
        key,
        "bookcase.add_above" | "appliance.add_cooktop" | "cabinet.stack"
    ) && !a.widget_rects.contains_key(key)
    {
        click(ctx, a, "cabinet.add_above");
    }

    for _ in 0..5 {
        frame(ctx, a, vec![]);
    }
    if (key.starts_with("insert.") || key == "preset.vanity")
        && !matches!(key, "insert.add" | "insert.cancel")
    {
        for _ in 0..20 {
            let (Some(target), Some(view)) = (
                a.widget_rects.get(key).copied(),
                a.widget_rects.get("insert.viewport").copied(),
            ) else {
                break;
            };
            if view.shrink(4.).contains(target.center()) {
                break;
            }
            frame(
                ctx,
                a,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y > view.bottom() {
                                -130.
                            } else {
                                130.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..12 {
                frame(ctx, a, vec![]);
            }
        }
    }
    let pos = a
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing {key}; keys {:?}", a.widget_rects.keys()))
        .center();
    for pressed in [true, false] {
        frame(
            ctx,
            a,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    for _ in 0..20 {
        frame(ctx, a, vec![]);
    }
}
fn choose_preset(ctx: &egui::Context, a: &mut DesignerApp, upper: bool) {
    if !a.widget_rects.contains_key("insert.choice") {
        click(ctx, a, "design.add");
    }
    if upper {
        click(ctx, a, "insert.band.upper");
    }
    click(ctx, a, "insert.choice");
    click(
        ctx,
        a,
        if upper {
            "insert.choice.Upper"
        } else {
            "insert.choice.ThreeDrawers"
        },
    );
}
fn edit(ctx: &egui::Context, a: &mut DesignerApp, key: &str, value: &str) {
    click(ctx, a, key);
    let command = Modifiers {
        ctrl: true,
        command: true,
        ..Default::default()
    };
    frame(
        ctx,
        a,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: command,
            },
            Event::Text(value.into()),
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(ctx, a, vec![]);
}
fn select_empty(ctx: &egui::Context, a: &mut DesignerApp) {
    frame(ctx, a, vec![]);
    let gap = layout::gaps(a.session.project(), &a.run_id, 0, Length::ZERO, l("36"))[0].clone();
    click(
        ctx,
        a,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
}
#[test]
fn thirty_inch_space_prompts_before_add_and_cancel_escape_and_undo_are_safe() {
    let ctx = egui::Context::default();
    let mut a = app(project("30"));
    frame(&ctx, &mut a, vec![]);
    let before = a.session.project().clone();
    choose_preset(&ctx, &mut a, false);
    assert_eq!(*a.session.project(), before);
    assert!(a.widget_rects.contains_key("insert.width"));
    click(&ctx, &mut a, "insert.cancel");
    assert_eq!(*a.session.project(), before);
    choose_preset(&ctx, &mut a, false);
    frame(
        &ctx,
        &mut a,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    frame(&ctx, &mut a, vec![]);
    assert_eq!(*a.session.project(), before);
    assert!(!a.widget_rects.contains_key("insert.width"));
    choose_preset(&ctx, &mut a, false);
    click(&ctx, &mut a, "insert.add");
    let cabinet = a
        .session
        .project()
        .cabinet(a.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(cabinet.width, l("30"));
    assert_eq!(cabinet.offset, Length::ZERO);
    assert_eq!(cabinet.sections[0].fronts.len(), 3);
    assert_eq!(
        persistence::parse_project(&serde_json::to_string(a.session.project()).unwrap()).unwrap(),
        a.session.project().clone()
    );
    click(&ctx, &mut a, "undo");
    assert!(a.session.project().rooms[0].runs[0].cabinets.is_empty());
}
#[test]
fn narrow_upper_preserves_mount_envelope_and_adjustable_shelf() {
    let ctx = egui::Context::default();
    let mut a = app(project("30"));
    frame(&ctx, &mut a, vec![]);
    let (expected_z, expected_height) = {
        let r = &a.session.project().rooms[0].runs[0];
        (
            r.counter_height + r.upper_gap,
            r.upper_height(a.session.project().rooms[0].ceiling),
        )
    };
    let before = a.session.project().clone();
    choose_preset(&ctx, &mut a, true);
    assert_eq!(*a.session.project(), before);
    edit(&ctx, &mut a, "insert.width", "28");
    click(&ctx, &mut a, "insert.add");
    let c = a
        .session
        .project()
        .cabinet(a.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(c.kind, CabinetKind::Upper);
    assert_eq!(c.width, l("28"));
    assert_eq!(c.mount_height, expected_z);
    assert_eq!(c.height, expected_height);
    assert_eq!(c.sections[0].shelves.len(), 1);
    assert_eq!(c.sections[0].shelves[0].elevation, c.height / 2);
    assert_eq!(c.slide_id, "");
    assert_eq!(c.hinge_id, "");
}
#[test]
fn fitting_accounts_for_both_scribes_and_applied_panels_and_stale_targets() {
    let p = project("30");
    let gap = layout::gaps(&p, &p.rooms[0].runs[0].id, 0, Length::ZERO, l("36"))[0].clone();
    let mut c = Cabinet::preset(CabinetKind::Base, "Proposed");
    c.surfaces.left = Surface::PlainPanel;
    c.surfaces.right = Surface::PlainPanel;
    c.scribe_left = l("1/2");
    c.scribe_right = l("1/4");
    let fitted = layout::fit_cabinet_to_gap(&p, &gap, &c).unwrap();
    assert_eq!(fitted.offset, l("1 1/4"));
    assert_eq!(fitted.width, l("27 3/4"));
    assert_eq!(fitted.id, c.id);
    let next = layout::place_in_gap(&p, &gap, &layout::GapItem::cabinet(fitted)).unwrap();
    assert!(
        layout::fit_cabinet_to_gap(&next, &gap, &c)
            .unwrap_err()
            .contains("changed")
    );
}
#[test]
fn changed_revision_invalidates_width_dialog_without_adding_anything() {
    let ctx = egui::Context::default();
    let mut a = app(project("30"));
    frame(&ctx, &mut a, vec![]);
    choose_preset(&ctx, &mut a, false);
    let mut next = a.session.project().clone();
    next.name = "Changed while choosing a width".into();
    a.session.apply(a.session.preview_project(next)).unwrap();
    let before = a.session.project().clone();
    frame(&ctx, &mut a, vec![]);
    click(&ctx, &mut a, "insert.add");
    assert_eq!(*a.session.project(), before);
    assert!(a.widget_rects.contains_key("insert.cancel"));
}
#[test]
fn undercounter_presets_allow_custom_labels_and_dimensions_without_full_height_fridge_links() {
    for (choice, label) in [
        ("UndercounterFridge", "Beverage refrigerator"),
        ("UndercounterAppliance", "Ice maker"),
    ] {
        let ctx = egui::Context::default();
        let mut a = app(project("60"));
        select_empty(&ctx, &mut a);
        click(&ctx, &mut a, "insert.choice");
        click(&ctx, &mut a, &format!("insert.choice.{choice}"));
        edit(&ctx, &mut a, "insert.name", label);
        edit(&ctx, &mut a, "insert.width", "30");
        edit(&ctx, &mut a, "insert.height", "33");
        edit(&ctx, &mut a, "insert.depth", "25");
        assert!(
            a.session.project().rooms[0].runs[0]
                .appliance_openings
                .is_empty()
        );
        click(&ctx, &mut a, "insert.add");
        let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
        assert_eq!(o.kind, ApplianceKind::Other);
        assert_eq!(o.name, label);
        assert_eq!(o.width, l("30"));
        assert_eq!(o.height, l("33"));
        assert_eq!(o.depth, l("25"));
        assert!(!o.reserved_space && !o.clearances_verified);
        assert!(
            a.session
                .design()
                .issues
                .iter()
                .any(|i| i.entity_id == o.id && i.severity == Severity::Provisional)
        );
        assert!(
            !a.widget_rects
                .contains_key("layout.opening.add_fridge_upper")
        );
        assert_eq!(
            persistence::parse_project(&serde_json::to_string(a.session.project()).unwrap())
                .unwrap(),
            a.session.project().clone()
        );
        assert_eq!(a.workspace, Workspace::Elevation);
    }
}

#[test]
fn failed_vanity_preserves_selected_space_for_the_next_individual_cabinet() {
    let ctx = egui::Context::default();
    let mut a = app(project("60"));
    select_empty(&ctx, &mut a);
    let before = a.session.project().clone();
    let selected = a.selected.clone();
    click(&ctx, &mut a, "insert.category.2");
    click(&ctx, &mut a, "preset.vanity");
    assert_eq!(*a.session.project(), before);
    assert_eq!(a.selected, selected);
    choose_preset(&ctx, &mut a, false);
    click(&ctx, &mut a, "insert.add");
    let c = a
        .session
        .project()
        .cabinet(a.cabinet_id.as_ref().unwrap())
        .unwrap()
        .2;
    assert_eq!(c.width, l("36"));
    assert_eq!(c.offset, Length::ZERO);
}

#[test]
fn changing_bands_never_falls_back_to_an_unrelated_interval() {
    let mut p = project("120");
    let mut lower = Cabinet::preset(CabinetKind::Base, "Existing lower");
    lower.width = l("60");
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Upper obstruction");
    upper.offset = l("60");
    upper.width = l("30");
    upper.mount_height = l("54");
    upper.height = l("54");
    p.rooms[0].runs[0].cabinets = vec![lower, upper];
    let gap = layout::gaps(&p, &p.rooms[0].runs[0].id, 0, Length::ZERO, l("36"))[0].clone();
    assert_eq!(gap.start, l("60"));
    let mut a = app(p);
    let ctx = egui::Context::default();
    frame(&ctx, &mut a, vec![]);
    click(
        &ctx,
        &mut a,
        &format!("drawing.{}", sawdraft::drawing::gap_id(&gap)),
    );
    choose_preset(&ctx, &mut a, false);
    let before = a.session.project().clone();
    let selected = a.selected.clone();
    click(&ctx, &mut a, "insert.band.upper");
    assert_eq!(
        a.selected, selected,
        "A different band's first free gap is not the selected location"
    );
    assert_eq!(*a.session.project(), before);
    click(&ctx, &mut a, "insert.add");
    assert_eq!(
        *a.session.project(),
        before,
        "An unavailable band cannot commit the previous draft"
    );
    click(&ctx, &mut a, "insert.cancel");
    assert_eq!(*a.session.project(), before);
}
