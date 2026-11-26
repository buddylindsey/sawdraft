use cabinet_designer::{defaults, measure::Length, model::*, ui::DesignerApp};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
pub fn l(value: &str) -> Length {
    value.parse().unwrap()
}
pub fn fixture() -> DesignerApp {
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
pub fn frame(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>, size: Vec2) -> String {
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
pub fn step(ctx: &egui::Context, app: &mut DesignerApp, events: Vec<Event>) {
    frame(ctx, app, events, Vec2::new(1600., 1000.));
}
pub fn click(ctx: &egui::Context, app: &mut DesignerApp, key: &str) {
    if key.starts_with("insert.choice.") && !app.widget_rects.contains_key(key) {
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
        click(ctx, app, &format!("insert.category.{category}"));
    }
    if matches!(
        key,
        "bookcase.add_above" | "appliance.add_cooktop" | "cabinet.stack"
    ) && !app.widget_rects.contains_key(key)
    {
        click(ctx, app, "cabinet.add_above");
    }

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
    if key == "cabinet.add_above"
        || key == "bookcase.add_above"
        || key == "insert.choice"
        || key == "crown.style"
        || key == "bookcase.insert.base"
        || key.starts_with("bookcase.insert.placement.")
    {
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
pub fn edit(ctx: &egui::Context, app: &mut DesignerApp, key: &str, value: &str) {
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
