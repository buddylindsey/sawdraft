//! Native Details material walkthrough; actual egui input in a native renderer.
#[path = "../tests/support/type_plywood.rs"]
mod fixture;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{construction::MaterialRole, model::*, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf, time::Duration};
#[derive(Debug)]
enum Action {
    Click(String),
    Capture(&'static str),
    Unchanged,
    CheckBack,
    CheckGeneral,
    CheckReset,
    CheckRails(bool),
    Tab,
}
struct Audit {
    app: DesignerApp,
    accepted: Project,
    output: PathBuf,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
    root: String,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let Some(&target) = self.app.widget_rects.get(key) else {
            return false;
        };
        let popup = if key.starts_with("settings.profile.") {
            Some("settings.profile.options".to_owned())
        } else if key.starts_with("catalog.family.select.") {
            Some("catalog.family.options".to_owned())
        } else if key.starts_with("catalog.variant.") && key.contains(".material.") {
            Some(format!(
                "{}.options",
                key.split(".material.").next().unwrap()
            ))
        } else if key.starts_with("material.select.") {
            Some("settings.material.details.options".into())
        } else if key.starts_with("details.plywood.") && key.contains(".option.") {
            Some(format!("{}.options", key.split(".option.").next().unwrap()))
        } else {
            None
        };
        let view = popup
            .as_ref()
            .and_then(|k| self.app.widget_rects.get(k))
            .or_else(|| {
                if key.starts_with("details.plywood.")
                    || key.starts_with("plywood.repair.")
                    || key.starts_with("cabinet.")
                    || key.starts_with("front.")
                        && !key.ends_with(".full")
                        && !key.ends_with(".auto")
                {
                    return self.app.widget_rects.get("details.viewport");
                }
                if (key.starts_with("catalog.")
                    || key.starts_with("material.")
                    || key.starts_with("price.")
                    || key.starts_with("stock.")
                    || key.starts_with("plywood.")
                    || key == "settings.profile"
                    || key.starts_with("setup.profile."))
                    && !matches!(
                        key,
                        "catalog.family.apply"
                            | "catalog.family.cancel"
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
            && !view.contains_rect(target)
        {
            self.events.extend([
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if target.top() < view.top() {
                            160.
                        } else {
                            -160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            // Let native smooth scrolling settle before measuring and clicking again.
            self.frames = 0;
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
        if self.frames < 24 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native cabinet materials {:?}: all scripted inputs, captures and state assertions completed",
                ctx.content_rect().size()
            );
            std::process::exit(0);
        };
        if self.frames == 24 {
            eprintln!("Native action: {action:?}");
        }
        let done = match &action {
            Action::Click(key) => self.click(ctx, key),
            Action::Tab => {
                for pressed in [true, false] {
                    self.events.push(Event::Key {
                        key: Key::Tab,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
                true
            }
            Action::Capture(name) => self.capture(ctx, name),
            Action::CheckRails(full) => {
                let project = self.app.session.project();
                let cabinet = project.cabinet("drawers").unwrap().2;
                let choice = full.then(|| project.profile(cabinet).unwrap().front_frame_width);
                let mut expected = self.accepted.clone();
                expected.cabinet_mut("drawers").unwrap().sections[0].fronts[0].drawer_rail_width =
                    choice;
                expected.revision += 1;
                assert_eq!(
                    project, &expected,
                    "Only the selected drawer rail choice changes"
                );
                self.accepted = project.clone();
                true
            }
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.accepted);
                true
            }
            Action::CheckBack | Action::CheckGeneral | Action::CheckReset => {
                let p = self.app.session.project();
                let root = p.cabinet(&self.root).unwrap().2;
                let view = p.construction(root).unwrap();
                match action {
                    Action::CheckBack => {
                        assert_eq!(view.family_id(MaterialRole::Back), Some("oak"));
                        assert_eq!(view.family_id(MaterialRole::Case), Some("birch"));
                    }
                    Action::CheckGeneral => {
                        assert_eq!(view.family_id(MaterialRole::Back), Some("maple"));
                        assert_eq!(view.family_id(MaterialRole::Case), Some("maple"));
                    }
                    Action::CheckReset => {
                        assert_eq!(view.family_id(MaterialRole::Back), Some("birch"));
                        assert!(root.plywood_context.is_empty());
                        assert!(root.plywood_general_id.is_none());
                    }
                    _ => unreachable!(),
                }
                assert_eq!(
                    p.cabinet("support").unwrap().2,
                    self.accepted.cabinet("support").unwrap().2
                );
                self.accepted = p.clone();
                true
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
    let f = fixture::fixture();
    let root = f.supported;
    let mut project = f.project;
    for stock in &mut project.stocks {
        stock.price_cents = Some(6500);
    }
    project
        .plywood_families
        .iter_mut()
        .find(|f| f.id == "oak")
        .unwrap()
        .name = "Oak plywood with a very long supplier, grade and finish description".into();
    let mode = args.get(4).map(String::as_str);
    let pin = mode.filter(|m| m.starts_with("pin-"));
    let mut selected_pin = root.clone();
    if let Some(mode) = pin {
        selected_pin = if mode == "pin-root" {
            root.clone()
        } else {
            fixture::modules(&project, &f.floor)
                .into_iter()
                .find(|id| id != &f.floor)
                .unwrap()
        };
        let choice = if mode == "pin-family" {
            PlywoodChoice::FamilyId("oak".into())
        } else {
            PlywoodChoice::MaterialId("oak-14".into())
        };
        project
            .cabinet_mut(&selected_pin)
            .unwrap()
            .plywood_context
            .insert(MaterialRole::Back, choice);
    }
    if mode == Some("mixed") {
        let cabinet = project.cabinet_mut(&root).unwrap();
        cabinet.plywood_general_id = Some("walnut".into());
        cabinet
            .plywood_context
            .insert(MaterialRole::Case, PlywoodChoice::FamilyId("oak".into()));
    }
    let repair = mode.filter(|m| !m.starts_with("pin-") && *m != "mixed" && *m != "drawers");
    if let Some(mode) = repair {
        project.cabinet_mut("upper").unwrap().plywood_general_id = Some("oak".into());
        match mode {
            "variant" => project
                .plywood_families
                .iter_mut()
                .find(|f| f.id == "oak")
                .unwrap()
                .variants
                .retain(|v| v.nominal_thickness != l("3/4")),
            "unknown" => {
                let mut material = project.material("ply34").unwrap().clone();
                material.id = "unknown-nominal".into();
                material.nominal = "supplier did not specify".into();
                let mut profile = project
                    .profile(project.cabinet("upper").unwrap().2)
                    .unwrap()
                    .clone();
                profile.case_material = material.id.clone();
                project.materials.push(material);
                project.cabinet_mut("upper").unwrap().profile_override = Some(profile);
            }
            "offer" => project.stocks.retain(|s| s.material_id != "oak-34"),
            "price" => {
                project
                    .stocks
                    .iter_mut()
                    .find(|s| s.id == "stock-oak-34")
                    .unwrap()
                    .price_cents = None
            }
            _ => panic!("unknown repair mode"),
        }
    }
    let accepted = project.clone();
    let mut app = DesignerApp::new(project, None);
    app.set_view_for_capture("elevation");
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, k: &str| a.push_back(Action::Click(k.into()));
    click(&mut actions, &format!("drawing.{root}"));
    click(&mut actions, "details.plywood.general.effective");
    actions.push_back(Action::Capture("details"));
    click(&mut actions, "details.plywood.customize");
    actions.push_back(Action::Tab);
    actions.push_back(Action::Unchanged);
    click(&mut actions, "details.plywood.parts");
    click(&mut actions, "details.plywood.back");
    actions.push_back(Action::Capture("back-options"));
    click(&mut actions, "details.plywood.back.option.oak");
    actions.push_back(Action::Capture("back-draft"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "details.plywood.cancel");
    actions.push_back(Action::Unchanged);
    for key in [
        "details.plywood.customize",
        "details.plywood.parts",
        "details.plywood.back",
        "details.plywood.back.option.oak",
        "details.plywood.apply",
    ] {
        click(&mut actions, key);
    }
    actions.push_back(Action::CheckBack);
    actions.push_back(Action::Capture("back-accepted"));
    for key in [
        "details.plywood.customize",
        "details.plywood.general",
        "details.plywood.general.option.maple",
        "details.plywood.apply",
    ] {
        click(&mut actions, key);
    }
    actions.push_back(Action::CheckGeneral);
    actions.push_back(Action::Capture("whole-accepted"));
    click(&mut actions, "details.plywood.reset");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("reset-draft"));
    click(&mut actions, "details.plywood.apply");
    actions.push_back(Action::CheckReset);
    actions.push_back(Action::Capture("reset-accepted"));
    if let Some(mode) = repair {
        actions.clear();
        click(&mut actions, "drawing.upper");
        actions.push_back(Action::Capture("repair-details"));
        let key = match mode {
            "variant" => "plywood.repair.variant.oak.case",
            "unknown" => "plywood.repair.choose.case",
            "offer" => "plywood.repair.offer.oak-34",
            "price" => "plywood.repair.price.stock-oak-34",
            _ => unreachable!(),
        };
        click(&mut actions, key);
        actions.push_back(Action::Capture("repair-editor"));
        if mode == "variant" {
            click(&mut actions, "catalog.variant.3.nominal");
            actions.push_back(Action::Capture("repair-target"));
        } else if mode == "price" {
            click(&mut actions, "price.stock-oak-34.unit");
            actions.push_back(Action::Capture("repair-target"));
        }
        actions.push_back(Action::Unchanged);
    }
    if pin.is_some() {
        actions.clear();
        app.cabinet_id = Some(selected_pin.clone());
        app.selected = selected_pin;
        click(&mut actions, "details.plywood.general.effective");
        actions.push_back(Action::Capture("pin-summary"));
        click(&mut actions, "details.plywood.customize");
        click(&mut actions, "details.plywood.parts");
        click(&mut actions, "details.plywood.back.effective");
        actions.push_back(Action::Capture("pin-current"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "details.plywood.back");
        actions.push_back(Action::Capture("pin-options"));
        click(&mut actions, "details.plywood.back.option.inherit");
        actions.push_back(Action::Capture("pin-reset-draft"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "details.plywood.cancel");
        actions.push_back(Action::Unchanged);
    }
    if mode == Some("mixed") {
        actions.clear();
        click(&mut actions, &format!("drawing.{root}"));
        click(&mut actions, "details.plywood.general.effective");
        actions.push_back(Action::Capture("mixed-summary"));
        click(&mut actions, "details.plywood.customize");
        click(&mut actions, "details.plywood.parts");
        click(&mut actions, "details.plywood.general");
        actions.push_back(Action::Capture("mixed-whole"));
        click(&mut actions, "details.plywood.general");
        click(&mut actions, "details.plywood.back.effective");
        actions.push_back(Action::Capture("mixed-roles"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "details.plywood.reset");
        actions.push_back(Action::Capture("mixed-reset"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "details.plywood.cancel");
        actions.push_back(Action::Unchanged);
    }
    if mode == Some("drawers") {
        actions.clear();
        let front = &accepted.cabinet("drawers").unwrap().2.sections[0].fronts[0].id;
        let rail = format!("front.{front}.rail_width");
        click(&mut actions, "drawing.drawers");
        actions.push_back(Action::Capture("drawer-basics"));
        click(&mut actions, "cabinet.drawer_sizes");
        actions.push_back(Action::Capture("drawer-disclosure"));
        click(&mut actions, &rail);
        click(&mut actions, &format!("{rail}.full"));
        actions.push_back(Action::CheckRails(true));
        actions.push_back(Action::Capture("drawer-full-rails"));
        click(&mut actions, &rail);
        actions.push_back(Action::Capture("drawer-reopened-rails"));
        click(&mut actions, &format!("{rail}.auto"));
        actions.push_back(Action::CheckRails(false));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "cabinet.drawer_sizes");
        click(&mut actions, "details.plywood.customize");
        actions.push_back(Action::Capture("drawer-materials"));
        click(&mut actions, "details.plywood.cancel");
        actions.push_back(Action::Unchanged);
    }
    eframe::run_native(
        "SawDraft cabinet materials audit",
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
                root,
            }))
        }),
    )
}
