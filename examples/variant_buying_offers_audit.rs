//! Repeatable issue #61 native buying walkthrough. Outputs native captures, accepted JSON and PDFs.
#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{defaults, model::*, persistence, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

enum Action {
    Click(String),
    Type(String),
    Tab,
    CloseSettings,
    Capture(&'static str),
    Unchanged,
    Accept,
    Export,
    Number(String, String),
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
        let family = self
            .app
            .session
            .project()
            .plywood_families
            .first()
            .map(|f| f.id.clone())
            .unwrap_or_default();
        let stock = self
            .app
            .widget_rects
            .keys()
            .find_map(|k| k.strip_prefix("catalog.stock.")?.strip_suffix(".name"))
            .unwrap_or("")
            .to_owned();
        let alternate = self
            .app
            .session
            .project()
            .plywood_families
            .last()
            .map(|f| f.id.as_str())
            .unwrap_or("");
        let key = key
            .replace("@family", &family)
            .replace("@alternate", alternate)
            .replace("@stock", &stock);
        let key = key.as_str();
        let Some(&target) = self.app.widget_rects.get(key) else {
            return false;
        };
        let popup = if key.starts_with("catalog.family.select.") {
            Some("catalog.family.options".to_owned())
        } else if key.starts_with("catalog.variant.") && key.contains(".material.") {
            Some(format!(
                "{}.options",
                key.split(".material.").next().unwrap()
            ))
        } else if key.starts_with("material.select.") {
            Some("settings.material.details.options".into())
        } else if key.contains(".option.") {
            Some(format!("{}.options", key.split(".option.").next().unwrap()))
        } else {
            None
        };
        let view = popup
            .as_ref()
            .and_then(|k| self.app.widget_rects.get(k))
            .or_else(|| {
                if key.starts_with("details.plywood.") {
                    return self.app.widget_rects.get("details.viewport");
                }
                if (key.starts_with("catalog.")
                    || key.starts_with("stock.")
                    || key.starts_with("price.")
                    || key.starts_with("plywood.")
                    || key == "material.select")
                    && !matches!(
                        key,
                        "catalog.family.apply"
                            | "catalog.family.cancel"
                            | "stock.apply"
                            | "stock.cancel"
                            | "plywood.apply"
                            | "plywood.cancel"
                    )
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
            println!("PASS native buying offers {:?}", ctx.content_rect().size());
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
            Action::CloseSettings => {
                let rect = ctx
                    .memory(|m| m.area_rect(egui::Id::new("project_setup")))
                    .unwrap();
                let pos = egui::pos2(rect.right() - 24., rect.top() + 24.);
                self.events.push(Event::PointerMoved(pos));
                for pressed in [true, false] {
                    self.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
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
                self.accepted = self.app.session.project().clone();
                true
            }
            Action::Export => {
                self.app.session.save_as(&self.path).unwrap();
                let p = self.app.session.project();
                let f = p.plywood_families.first().unwrap();
                assert_eq!(f.variants.len(), 2);
                assert_eq!(
                    p.material(&f.variants[0].material_id).unwrap().thickness,
                    "23/32".parse().unwrap()
                );
                assert_eq!(
                    p.material(&f.variants[1].material_id).unwrap().thickness,
                    "7/32".parse().unwrap()
                );
                assert_ne!(f.variants[0].material_id, f.variants[1].material_id);
                let offers: Vec<_> = p
                    .stocks
                    .iter()
                    .filter(|s| f.variants.iter().any(|v| v.material_id == s.material_id))
                    .collect();
                assert_eq!(offers.len(), 3);
                assert!(offers.iter().any(|s| s.price_cents.is_none()));
                assert!(offers.iter().any(|s| s.price_cents == Some(0)));
                assert!(offers.iter().any(|s| s.price_cents == Some(6525)));
                assert!(!p.cabinet("one").unwrap().2.plywood_context.is_empty());
                sawdraft::export::export_all(
                    &self.app.session.report_source(),
                    &self.output.join("print"),
                )
                .unwrap();
                true
            }
            Action::Number(key, value) => {
                if self.click(ctx, key) {
                    // Two native clicks in the same input frame enter DragValue keyboard mode.
                    self.click(ctx, key);
                    self.actions.push_front(Action::Tab);
                    self.actions.push_front(Action::Type(value.clone()));
                    true
                } else {
                    false
                }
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
    let path = output.join("mixed-project.cabinet.json");
    let mut p = defaults::empty_project();
    p.currency = "CAD".into();
    p.name = "Variant buying acceptance".into();
    let mut run = Run::new("Shared plywood wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = "180".parse().unwrap();
    for (id, offset) in [("one", "0"), ("two", "40")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.width = "30".parse().unwrap();
        c.height = "36".parse().unwrap();
        c.offset = offset.parse().unwrap();
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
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
        "catalog.family.add",
    ] {
        click(&mut actions, key);
    }
    edit(&mut actions, "catalog.family.name", "Measured walnut");
    for (i, nominal, actual) in [(0, "3/4", "23/32"), (1, "1/4", "7/32")] {
        click(&mut actions, "catalog.variant.add");
        click(&mut actions, &format!("catalog.variant.{i}.create"));
        edit(
            &mut actions,
            &format!("catalog.variant.{i}.name"),
            "Measured walnut sheet",
        );
        edit(
            &mut actions,
            &format!("catalog.variant.{i}.nominal"),
            nominal,
        );
        edit(&mut actions, &format!("catalog.variant.{i}.actual"), actual);
    }
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("new-wood-draft"));
    click(&mut actions, "catalog.family.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "catalog.variant.0.offers");
    click(&mut actions, "stock.add");
    edit(
        &mut actions,
        "catalog.stock.@stock.name",
        "Walnut 48 x 96 — unknown price",
    );
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("unknown-price"));
    click(&mut actions, "settings.saw");
    actions.push_back(Action::Capture("saw-settings-with-offer-draft"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "project.stocks");
    actions.push_back(Action::Capture("resumed-offer-draft"));
    click(&mut actions, "stock.add");
    edit(
        &mut actions,
        "catalog.stock.@stock.name",
        "Walnut 60 x 120 — package of two",
    );
    edit(&mut actions, "stock.@stock.width", "60");
    edit(&mut actions, "stock.@stock.length", "120");
    click(&mut actions, "price.@stock.known");
    actions.push_back(Action::Number("price.@stock.amount".into(), "65.25".into()));
    click(&mut actions, "price.@stock.unit");
    actions.push_back(Action::Capture("selling-units"));
    click(&mut actions, "price.@stock.unit.option.package");
    actions.push_back(Action::Number("price.@stock.quantity".into(), "2".into()));
    actions.push_back(Action::Capture("positive-price"));
    click(&mut actions, "stock.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "catalog.variant.1.offers");
    click(&mut actions, "stock.add");
    edit(
        &mut actions,
        "catalog.stock.@stock.name",
        "Thin walnut 48 x 96 — zero price",
    );
    click(&mut actions, "price.@stock.known");
    actions.push_back(Action::Capture("zero-price"));
    click(&mut actions, "stock.apply");
    actions.push_back(Action::Accept);
    // Repeated edits, new-offer removal, Cancel and Done all preserve accepted state.
    for exit in ["stock.cancel", "setup.close", "title-close"] {
        click(&mut actions, "catalog.variant.0.offers");
        click(&mut actions, "stock.add");
        edit(&mut actions, "stock.@stock.width", "1");
        click(&mut actions, "catalog.stock.@stock.remove");
        if exit == "title-close" {
            actions.push_back(Action::CloseSettings);
        } else {
            click(&mut actions, exit);
        }
        actions.push_back(Action::Unchanged);
        if exit != "stock.cancel" {
            for key in [
                "file.menu",
                "settings.project",
                "setup.tab.0",
                "project.materials",
                "catalog.family.select",
                "catalog.family.select.@family",
            ] {
                click(&mut actions, key);
            }
        }
    }
    click(&mut actions, "catalog.family.add");
    edit(
        &mut actions,
        "catalog.family.name",
        "Alternate back plywood",
    );
    click(&mut actions, "catalog.variant.add");
    click(&mut actions, "catalog.variant.0.material");
    click(&mut actions, "catalog.variant.0.material.ply14");
    edit(&mut actions, "catalog.variant.0.nominal", "1/4");
    click(&mut actions, "catalog.family.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "settings.material.choices");
    click(&mut actions, "plywood.project.general");
    click(&mut actions, "plywood.project.general.option.@family");
    actions.push_back(Action::Capture("inherited-default-draft"));
    click(&mut actions, "plywood.repair.price.stock-diy-ply34");
    edit(&mut actions, "stock.@stock.width", "50");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "stock.cancel");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "plywood.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "setup.close");
    click(&mut actions, "drawing.one");
    click(&mut actions, "details.plywood.customize");
    click(&mut actions, "details.plywood.parts");
    click(&mut actions, "details.plywood.back");
    click(&mut actions, "details.plywood.back.option.@alternate");
    click(&mut actions, "details.plywood.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "details.plywood.general.effective");
    actions.push_back(Action::Capture("mixed-details"));
    click(&mut actions, "destination.Shopping");
    actions.push_back(Action::Capture("shopping"));
    actions.push_back(Action::Export);
    actions.push_back(Action::Saved);
    eframe::run_native(
        "SawDraft variant buying audit",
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
