#![cfg(feature = "gui")]
use cabinet_designer::{bookcase, defaults, measure::Length, model::*, ui::DesignerApp};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
fn l(value: &str) -> Length {
    value.parse().unwrap()
}
fn fixture() -> DesignerApp {
    let mut p = defaults::empty_project();
    p.rooms[0].ceiling = l("108");
    p.rooms[0].width = l("240");
    p.rooms[0].depth = l("180");
    let mut run = Run::new("Library", RunKind::Wall);
    run.id = "run".into();
    run.length = l("180");
    run.fitting_allowance = Length::ZERO;
    run.external_top_thickness = l("1");
    let mut c = Cabinet::preset(CabinetKind::Base, "Base");
    c.id = "base".into();
    c.width = l("36");
    c.height = l("35");
    run.cabinets.push(c);
    p.rooms[0].runs = vec![run];
    let mut app = DesignerApp::new(
        p,
        Some(std::env::temp_dir().join(format!("bookcase-ui-{}.json", uuid::Uuid::new_v4()))),
    );
    app.session.path = None;
    app
}
fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>, size: Vec2) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn text(s: &egui::Shape, out: &mut String) {
        match s {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.job.text.as_str());
                out.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    text(s, out)
                }
            }
            _ => {}
        }
    }
    let mut result = String::new();
    for shape in output.shapes {
        text(&shape.shape, &mut result);
    }
    result
}
fn step(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
    frame(ctx, app, events, Vec2::new(1600., 1000.));
}
fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    for _ in 0..3 {
        step(ctx, app, vec![]);
    }
    if key.starts_with("insert.choice.") {
        for _ in 0..12 {
            let (Some(target), Some(view)) = (
                app.widget_rects.get(key).copied(),
                app.widget_rects.get("insert.choices_viewport").copied(),
            ) else {
                break;
            };
            if view.contains(target.center()) {
                break;
            }
            let delta = if target.center().y > view.bottom() {
                -180.
            } else {
                180.
            };
            step(
                ctx,
                app,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., delta),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..6 {
                step(ctx, app, vec![]);
            }
        }
    }
    if key == "insert.choice"
        || key == "bookcase.insert.base"
        || key.starts_with("bookcase.insert.placement.")
    {
        for _ in 0..12 {
            let (Some(target), Some(view)) = (
                app.widget_rects.get(key).copied(),
                app.widget_rects.get("insert.viewport").copied(),
            ) else {
                break;
            };
            if view.contains(target.center()) {
                break;
            }
            step(
                ctx,
                app,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y < view.top() {
                                180.
                            } else {
                                -180.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..6 {
                step(ctx, app, vec![]);
            }
        }
    }
    let p = app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing {key}; {:?}", app.widget_rects.keys()))
        .center();
    click_at(ctx, app, p);
}
fn click_at(ctx: &egui::Context, app: &mut DesignerApp, p: Pos2) {
    for pressed in [true, false] {
        step(
            ctx,
            app,
            vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    step(ctx, app, vec![]);
}
fn edit(ctx: &egui::Context, app: &mut DesignerApp, key: &str, value: &str) {
    for _ in 0..12 {
        let (Some(target), Some(view)) = (
            app.widget_rects.get(key).copied(),
            app.widget_rects
                .get("insert.viewport")
                .or_else(|| app.widget_rects.get("details.viewport"))
                .copied(),
        ) else {
            break;
        };
        if view.contains(target.center()) {
            break;
        }
        let delta = if target.center().y > view.bottom() {
            -180.
        } else {
            180.
        };
        step(
            ctx,
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., delta),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        for _ in 0..3 {
            step(ctx, app, vec![]);
        }
    }
    click(ctx, app, key);
    step(
        ctx,
        app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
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
    step(ctx, app, vec![]);
}
#[test]
fn contextual_add_and_navigation_preserve_bookcase_source() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    step(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, "drawing.base");
    click(&ctx, &mut app, "bookcase.add_above");
    let id = app.session.project.rooms[0].runs[0]
        .cabinets
        .iter()
        .find(|c| c.bookcase.is_some())
        .unwrap()
        .id
        .clone();
    let (_, _, g, root) = bookcase::group(&app.session.project, &id).unwrap();
    assert_eq!((g.base_height, root.height), (l("36"), l("72")));
    click(&ctx, &mut app, "bookcase.height.custom");
    edit(&ctx, &mut app, "bookcase.height", "48");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("48")
    );
    click(&ctx, &mut app, "bookcase.height.fill");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("72")
    );
    edit(&ctx, &mut app, "design.ceiling", "96");
    assert_eq!(
        bookcase::group(&app.session.project, &id).unwrap().3.height,
        l("60")
    );
    let shelf = bookcase::shelves(&app.session.project, &id)[0].0.clone();
    click(&ctx, &mut app, &format!("drawing.shelf.{shelf}"));
    assert_eq!(app.selected, shelf);
    click(&ctx, &mut app, &format!("bookcase.shelf.{shelf}.Fixed"));
    assert_eq!(
        bookcase::shelves(&app.session.project, &id)[0].2,
        ShelfKind::Fixed
    );
    click(&ctx, &mut app, "bookcase.whole");
    let before = app.session.project.clone();
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "destination.Shopping");
    click(&ctx, &mut app, "destination.Design");
    assert_eq!(app.session.project, before);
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
        app.session.project.rooms[0].runs[0]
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
    let original = app.session.project.clone();
    click(&ctx, &mut app, "design.add");
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.Bookcase");
    edit(&ctx, &mut app, "bookcase.insert.width", "bad width");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(app.session.project, original);
    click(&ctx, &mut app, "insert.choice");
    click(&ctx, &mut app, "insert.choice.ThreeDrawers");
    click(&ctx, &mut app, "insert.add");
    assert_eq!(app.session.project.rooms[0].runs[0].cabinets.len(), 2);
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
        app.session.project.rooms[0].runs[0]
            .cabinets
            .iter()
            .any(|c| c.bookcase.is_some())
    );
}

#[test]
fn choosing_another_base_keeps_preview_and_added_position_consistent_with_the_target() {
    let ctx = egui::Context::default();
    let mut app = fixture();
    let mut p = app.session.project.clone();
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
    let case = app.session.project.rooms[0].runs[0]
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
