//! Native actual-input walkthrough for issue #51. Run under Xvfb or a desktop.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{defaults, model::*, persistence, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

enum Action {
    Click(String),
    Type(String),
    Tab,
    Capture(&'static str),
    Unchanged,
    Accept,
    Error,
    Saved,
}
struct Audit {
    app: DesignerApp,
    accepted: Project,
    output: PathBuf,
    path: PathBuf,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let target = self.app.widget_rects[key];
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
                if (key.starts_with("catalog.") || key == "material.select")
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
        if self.frames < 8 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native family catalog {:?}: draft, exact thickness, missing buying details, validation, cancel, browsing, keyboard and scrolling",
                ctx.content_rect().size()
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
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
            Action::Accept => {
                let p = self.app.session.project();
                assert_eq!(p.plywood_families.len(), 41);
                let family = p.plywood_families.last().unwrap();
                assert_eq!(
                    family.name,
                    "Workshop custom plywood — measured stock without buying offers"
                );
                assert_eq!(family.variants.len(), 1);
                assert_eq!(family.variants[0].nominal_thickness, l("3/4"));
                assert_eq!(p.material("shop-ply").unwrap().thickness, l("18.25625 mm"));
                assert_eq!(p.profiles, self.accepted.profiles);
                assert_eq!(p.rooms, self.accepted.rooms);
                assert_eq!(p.stocks, self.accepted.stocks);
                assert!(p.plywood_defaults.is_none());
                assert_eq!(p.plywood_families[..40], self.accepted.plywood_families);
                self.accepted = p.clone();
                true
            }
            Action::Error => {
                assert!(self.app.widget_rects.contains_key("catalog.family.error"));
                assert_eq!(self.app.session.project(), &self.accepted);
                true
            }
            Action::Saved => {
                persistence::load_project(&self.path).is_ok_and(|p| p == self.accepted)
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 1800, "native action stalled");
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
    let mut run = Run::new("Profile kitchen", RunKind::Wall);
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Existing cabinet"));
    p.rooms[0].runs = vec![run];
    let mut material = p.material("ply34").unwrap().clone();
    material.id = "shop-ply".into();
    material.name = "Custom stock — no species or nominal size supplied".into();
    material.nominal = "Unspecified shop label".into();
    p.materials.push(material);
    p.plywood_families = (0..40).map(|i| PlywoodFamily {
        id: format!("family-{i:02}"),
        name: format!("Family {i:02} — exceptionally long custom cabinet plywood description for a small workshop"),
        variants: vec![PlywoodVariant { nominal_thickness: l("3/4"), material_id: "shop-ply".into() }], appearance: None,
    }).collect();
    let mut app = DesignerApp::new(p, Some(path.clone()));
    app.session.save_as(&path).unwrap();
    let accepted = app.session.project().clone();
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, key: &str| a.push_back(Action::Click(key.into()));
    let edit = |a: &mut VecDeque<Action>, key: &str, value: &str| {
        click(a, key);
        a.push_back(Action::Type(value.into()));
        a.push_back(Action::Tab);
    };
    for key in [
        "file.menu",
        "settings.project",
        "setup.tab.0",
        "project.materials",
        "catalog.family.select",
    ] {
        click(&mut actions, key);
    }
    actions.push_back(Action::Capture("families"));
    click(&mut actions, "catalog.family.select.family-39");
    click(&mut actions, "catalog.family.name");
    actions.push_back(Action::Capture("last-family"));
    edit(
        &mut actions,
        "catalog.family.name",
        "Last family keyboard draft",
    );
    edit(&mut actions, "catalog.variant.0.actual", "11/16");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "catalog.family.cancel");
    click(&mut actions, "catalog.family.add");
    edit(
        &mut actions,
        "catalog.family.name",
        "Workshop custom plywood — measured stock without buying offers",
    );
    click(&mut actions, "catalog.variant.add");
    click(&mut actions, "catalog.variant.0.material");
    click(&mut actions, "catalog.variant.0.material.shop-ply");
    edit(&mut actions, "catalog.variant.0.nominal", "3/4");
    edit(&mut actions, "catalog.variant.0.actual", "23/32");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("draft"));
    click(&mut actions, "catalog.family.apply");
    actions.push_back(Action::Accept);
    actions.push_back(Action::Saved);
    actions.push_back(Action::Capture("accepted"));
    click(&mut actions, "catalog.variant.add");
    click(&mut actions, "catalog.variant.1.material");
    click(&mut actions, "catalog.variant.1.material.shop-ply");
    edit(&mut actions, "catalog.variant.1.nominal", "19.05 mm");
    edit(&mut actions, "catalog.variant.1.actual", "23/32");
    click(&mut actions, "catalog.family.apply");
    actions.push_back(Action::Error);
    actions.push_back(Action::Capture("duplicate-error"));
    click(&mut actions, "catalog.family.cancel");
    for invalid in ["0", "-1/4", "1/0"] {
        click(&mut actions, "catalog.family.select");
        click(&mut actions, "catalog.family.select.family-39");
        edit(&mut actions, "catalog.variant.0.actual", invalid);
        click(&mut actions, "catalog.family.apply");
        actions.push_back(Action::Error);
        actions.push_back(Action::Capture("invalid-error"));
        click(&mut actions, "catalog.family.cancel");
    }
    for _ in 0..2 {
        for key in [
            "catalog.family.select",
            "catalog.family.select.family-00",
            "catalog.family.select",
            "catalog.family.select.family-39",
        ] {
            click(&mut actions, key);
        }
        edit(&mut actions, "catalog.family.name", "Discarded rename");
        click(&mut actions, "catalog.family.cancel");
        click(&mut actions, "catalog.family.add");
        edit(&mut actions, "catalog.family.name", "Discarded new family");
        for key in [
            "catalog.family.cancel",
            "setup.close",
            "file.menu",
            "settings.project",
            "setup.tab.0",
            "project.materials",
        ] {
            click(&mut actions, key);
        }
        actions.push_back(Action::Unchanged);
    }
    click(&mut actions, "material.select");
    click(&mut actions, "material.select.poplar");
    actions.push_back(Action::Capture("hardwood"));
    actions.push_back(Action::Saved);
    eframe::run_native(
        "SawDraft plywood catalog audit",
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
                path,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
            }))
        }),
    )
}
