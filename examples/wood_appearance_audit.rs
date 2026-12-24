//! Native actual-input walkthrough for issue #57. Run under Xvfb or a desktop.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{defaults, model::*, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

#[derive(Debug)]
enum Action {
    Click(String),
    Type(String),
    Tab,
    Capture(&'static str),
    Unchanged,
    Mixed,
    Island,
    Missing,
}
struct Audit {
    app: DesignerApp,
    accepted: Project,
    output: PathBuf,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let target = *self
            .app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("Missing native control: {key}"));
        let popup = if key.starts_with("catalog.family.select.") {
            Some("catalog.family.options".to_owned())
        } else if key.starts_with("catalog.variant.") && key.contains(".material.") {
            Some(format!(
                "{}.options",
                key.split(".material.").next().unwrap()
            ))
        } else if key.starts_with("material.select.") {
            Some("settings.material.details.options".into())
        } else {
            None
        };
        let view = popup
            .as_ref()
            .and_then(|k| self.app.widget_rects.get(k))
            .or_else(|| {
                if (key.starts_with("catalog.") || key.starts_with("material."))
                    && !matches!(key, "catalog.family.apply" | "catalog.family.cancel")
                {
                    self.app.widget_rects.get("setup.viewport")
                } else {
                    None
                }
            });
        if let Some(view) = view
            && !view.contains(target.center())
        {
            self.events.extend([
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if target.center().y < view.top() {
                            160.
                        } else {
                            -160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            return false;
        }
        assert!(
            ctx.content_rect().contains_rect(target),
            "clipped {key}: {target:?}"
        );
        self.events.push(Event::PointerMoved(target.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: target.center(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }
    fn capture(&mut self, ctx: &egui::Context, name: &str) -> bool {
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            image::RgbaImage::from_raw(
                image.size[0] as u32,
                image.size[1] as u32,
                image.pixels.iter().flat_map(|p| p.to_array()).collect(),
            )
            .unwrap()
            .save(self.output.join(format!("{name}.png")))
            .unwrap();
            self.screenshot = false;
            true
        } else {
            if !self.screenshot {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.screenshot = true;
            }
            false
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
        input.modifiers = input
            .events
            .iter()
            .find_map(|e| match e {
                Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if self.frames < 3 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native wood appearance {:?}: coordinated/mixed woods, selection, family and material drafts",
                ctx.content_rect().size()
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        if self.frames == 3 {
            eprintln!("Native action: {action:?}");
        }
        let done = match &action {
            Action::Click(key) => self.click(ctx, key),
            Action::Type(value) => {
                self.events.push(Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers {
                        ctrl: true,
                        command: true,
                        ..Modifiers::NONE
                    },
                });
                self.events.push(Event::Text(value.clone()));
                true
            }
            Action::Tab => {
                self.events.push(Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
                true
            }
            Action::Capture(name) => self.capture(ctx, name),
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.accepted);
                true
            }
            Action::Mixed => {
                let mut p = self.app.session.project().clone();
                p.plywood_families[0].appearance = Some(PlywoodAppearance {
                    color: "#C9AA72".into(),
                });
                self.app
                    .session
                    .apply(self.app.session.preview_project(p))
                    .unwrap();
                self.accepted = self.app.session.project().clone();
                true
            }
            Action::Missing => {
                let mut p = self.app.session.project().clone();
                p.plywood_families[0]
                    .variants
                    .retain(|v| v.nominal_thickness != l("3/4"));
                self.app
                    .session
                    .apply(self.app.session.preview_project(p))
                    .unwrap();
                self.accepted = self.app.session.project().clone();
                true
            }
            Action::Island => {
                let mut p = self.app.session.project().clone();
                p.rooms[0].runs[0].kind = RunKind::Island;
                p.rooms[0].runs[0].cabinets[0].offset = l("1");
                p.rooms[0].runs[0].cabinets[0].surfaces.left = Surface::PlainPanel;
                p.rooms[0].runs[0].cabinets[0].surfaces.panel_material = Some("ply14".into());
                p.materials
                    .iter_mut()
                    .find(|m| m.id == "ply14")
                    .unwrap()
                    .appearance = Some(PlywoodAppearance {
                    color: "#A5B2BD".into(),
                });
                self.app
                    .session
                    .apply(self.app.session.preview_project(p))
                    .unwrap();
                self.accepted = self.app.session.project().clone();
                true
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 180, "native action stalled: {action:?}");
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let path = output.join(format!("catalog-{}.json", uuid::Uuid::new_v4()));
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Mixed woods", RunKind::Wall);
    run.id = "wall".into();
    let mut closed = Cabinet::preset(CabinetKind::Base, "Shaker custom stock");
    closed.id = "closed".into();
    closed.sections[0].fronts = vec![Front::new(FrontKind::Drawer), Front::new(FrontKind::Door)];
    closed.sections[0].fronts[0].height = Some(l("8"));
    let mut open = Cabinet::preset(CabinetKind::Upper, "Long custom open shelving description");
    open.id = "open".into();
    open.offset = l("40");
    open.sections[0].fronts = vec![Front::new(FrontKind::Open)];
    open.sections[0].shelves = vec![Shelf {
        id: "visible-shelf".into(),
        kind: ShelfKind::Fixed,
        elevation: l("18"),
        depth: l("10"),
    }];
    run.cabinets = vec![closed, open];
    p.rooms[0].runs = vec![run];
    p.plywood_families = ["a", "b"]
        .into_iter()
        .map(|id| PlywoodFamily {
            id: id.into(),
            name: format!("Custom {id}"),
            variants: vec![
                PlywoodVariant {
                    nominal_thickness: l("3/4"),
                    material_id: "ply34".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("1/4"),
                    material_id: "ply14".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("1/2"),
                    material_id: "mdf12".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("5/8"),
                    material_id: "drawer58".into(),
                },
            ],
            appearance: Some(PlywoodAppearance {
                color: if id == "a" { "#76543B" } else { "#C9AA72" }.into(),
            }),
        })
        .collect();
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("a".into()),
        ..Default::default()
    });
    p.plywood_families[0].name =
        "Workshop walnut — exceptionally long custom illustrative plywood name".into();
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .appearance = Some(PlywoodAppearance {
        color: "#76543B".into(),
    });
    let mut app = DesignerApp::new(p, Some(path.clone()));
    app.session.save_as(&path).unwrap();
    sawdraft::export::export_all(&app.session.report_source(), &output.join("print")).unwrap();
    let accepted = app.session.project().clone();
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, key: &str| a.push_back(Action::Click(key.into()));
    let edit = |a: &mut VecDeque<Action>, key: &str, value: &str| {
        click(a, key);
        a.push_back(Action::Type(value.into()));
        a.push_back(Action::Tab);
    };
    actions.push_back(Action::Capture("walnut"));
    click(&mut actions, "drawing.closed");
    actions.push_back(Action::Capture("selected"));
    actions.push_back(Action::Mixed);
    actions.push_back(Action::Capture("mixed"));
    click(&mut actions, "drawing.open");
    actions.push_back(Action::Capture("shelves"));
    for key in [
        "file.menu",
        "settings.project",
        "setup.tab.0",
        "project.materials",
    ] {
        click(&mut actions, key);
    }
    click(&mut actions, "catalog.family.select");
    click(&mut actions, "catalog.family.select.a");
    edit(&mut actions, "catalog.family.appearance", "#AABBCC");
    actions.push_back(Action::Capture("family-draft"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "catalog.family.cancel");
    click(&mut actions, "material.select");
    click(&mut actions, "material.select.poplar");
    edit(&mut actions, "material.poplar.appearance", "#DDBB88");
    actions.push_back(Action::Capture("hardwood-draft"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "material.poplar.appearance.cancel");
    click(&mut actions, "setup.close");
    actions.push_back(Action::Island);
    click(&mut actions, "island.view.left");
    actions.push_back(Action::Capture("applied-panel"));
    click(&mut actions, "layout.row.0");
    actions.push_back(Action::Missing);
    actions.push_back(Action::Capture("missing-variant"));
    if args.get(4).is_some_and(|arg| arg == "--ends-only") {
        while !matches!(actions.front(), Some(Action::Island)) {
            actions.pop_front();
        }
    }
    eframe::run_native(
        "SawDraft wood appearance audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                accepted,
                output,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
            }))
        }),
    )
}
