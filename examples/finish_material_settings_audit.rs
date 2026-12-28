//! Native finish materials walkthrough; real pointer/keyboard input and Glow screenshots.
#[path = "../tests/support/finish_material_ui.rs"]
mod fixture;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{model::*, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf, time::Duration};
#[derive(Debug)]
enum Action {
    Click(String),
    Capture(&'static str),
    Unchanged,
    Accept,
    Warm,
    EditOffer(&'static str, &'static str),
    Type(&'static str),
    CheckOffer,
    CheckZero,
    Tab,
}
struct Audit {
    app: DesignerApp,
    accepted: Project,
    submissions: Option<u64>,
    output: PathBuf,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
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
        } else if (key.starts_with("details.plywood.") || key.starts_with("plywood.project."))
            && key.contains(".option.")
        {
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
                            | "stock.apply"
                            | "stock.cancel"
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
                "PASS native finish materials {:?}: all scripted inputs, captures and state assertions completed",
                ctx.content_rect().size()
            );
            std::process::exit(0);
        };
        if self.frames == 24 {
            eprintln!("Native action: {action:?}");
        }
        let done = match &action {
            Action::Click(key) => self.click(ctx, key),
            Action::EditOffer(field, value) => {
                let id = self
                    .app
                    .widget_rects
                    .keys()
                    .filter_map(|k| k.strip_prefix("catalog.stock.")?.strip_suffix(".name"))
                    .find(|id| !self.accepted.stocks.iter().any(|s| s.id == *id))
                    .expect("new offer")
                    .to_owned();
                if self.click(ctx, &format!("stock.{id}.{field}")) {
                    self.actions.push_front(Action::Type(value));
                    true
                } else {
                    false
                }
            }
            Action::Type(value) => {
                self.events.push(Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers {
                        ctrl: true,
                        command: true,
                        ..Default::default()
                    },
                });
                self.events.push(Event::Text((*value).into()));
                self.actions.push_front(Action::Tab);
                true
            }
            Action::CheckZero => {
                assert_eq!(
                    self.app
                        .session
                        .project()
                        .stocks
                        .iter()
                        .find(|s| s.id == "offer-walnut-14")
                        .unwrap()
                        .price_cents,
                    Some(0)
                );
                true
            }
            Action::CheckOffer => {
                let added: Vec<_> = self
                    .app
                    .session
                    .project()
                    .stocks
                    .iter()
                    .filter(|s| !self.accepted.stocks.iter().any(|old| old.id == s.id))
                    .collect();
                assert_eq!(added.len(), 1);
                assert_eq!(added[0].material_id, "walnut-14");
                assert_eq!(
                    (added[0].width, added[0].length, added[0].price_cents),
                    (l("48"), l("96"), None)
                );
                true
            }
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
            Action::Warm => {
                if self.app.report_work_pending() {
                    false
                } else {
                    self.submissions = Some(self.app.report_job_submissions());
                    true
                }
            }
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.accepted);
                if let Some(submissions) = self.submissions {
                    assert_eq!(
                        self.app.report_job_submissions(),
                        submissions,
                        "Native browsing scheduled report work"
                    );
                }
                true
            }
            Action::Accept => {
                self.accepted = self.app.session.project().clone();
                self.submissions = None;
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
    let mut project = fixture::configured();
    let mode = args.get(4).map(String::as_str).unwrap_or("normal");
    if mode == "variant" {
        project
            .plywood_families
            .iter_mut()
            .find(|f| f.id == "walnut")
            .unwrap()
            .variants
            .clear();
    } else if mode == "offer" {
        project.stocks.retain(|s| s.material_id != "walnut-14");
    } else if mode == "price" {
        project
            .stocks
            .iter_mut()
            .find(|s| s.material_id == "walnut-14")
            .unwrap()
            .price_cents = None;
    }
    let accepted = project.clone();
    let mut app = DesignerApp::new(project, None);
    app.set_view_for_capture("elevation");
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, k: &str| a.push_back(Action::Click(k.into()));
    for key in [
        "file.menu",
        "settings.project",
        "setup.tab.0",
        "settings.material.choices",
        "plywood.project.finish",
    ] {
        click(&mut actions, key);
    }
    actions.push_back(Action::Warm);
    actions.push_back(Action::Capture("project-options"));
    click(&mut actions, "plywood.project.finish.option.maple");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("project-draft"));
    actions.push_back(Action::Tab);
    click(&mut actions, "plywood.cancel");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "setup.close");
    click(&mut actions, "drawing.b");
    click(&mut actions, "details.plywood.customize");
    click(&mut actions, "details.plywood.finish");
    actions.push_back(Action::Capture("details-options"));
    click(&mut actions, "details.plywood.finish.option.maple");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Capture("details-draft"));
    click(&mut actions, "details.plywood.apply");
    actions.push_back(Action::Accept);
    click(&mut actions, "details.plywood.finish.effective");
    actions.push_back(Action::Capture("details-accepted"));
    for key in [
        "details.plywood.customize",
        "details.plywood.finish.reset",
        "details.plywood.cancel",
        "details.plywood.customize",
        "details.plywood.finish.reset",
        "details.plywood.apply",
    ] {
        click(&mut actions, key);
    }
    actions.push_back(Action::Accept);
    click(&mut actions, "details.plywood.finish.effective");
    actions.push_back(Action::Capture("details-default"));
    if mode == "normal" {
        click(&mut actions, "cabinet.more");
        click(&mut actions, "cabinet.inspect");
        actions.push_back(Action::Capture("inspection-top"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "detail.back");
        actions.push_back(Action::Unchanged);
    }
    if mode != "normal" {
        let repair = match mode {
            "variant" => "plywood.repair.variant.walnut.finish",
            "offer" => "plywood.repair.offer.walnut-14",
            "price" => "plywood.repair.price.offer-walnut-14",
            _ => panic!("unknown mode"),
        };
        click(&mut actions, repair);
        actions.push_back(Action::Unchanged);
        if mode == "variant" {
            click(&mut actions, "catalog.variant.0.material");
            actions.push_back(Action::Capture("repair-options"));
            click(&mut actions, "catalog.variant.0.material.walnut-14");
            actions.push_back(Action::Capture("repair-variant"));
            click(&mut actions, "catalog.family.apply");
        } else if mode == "offer" {
            click(&mut actions, "stock.add");
            actions.push_back(Action::EditOffer("width", "48"));
            actions.push_back(Action::EditOffer("length", "96"));
            actions.push_back(Action::Unchanged);
            actions.push_back(Action::Capture("repair-offer"));
            click(&mut actions, "stock.apply");
            actions.push_back(Action::CheckOffer);
        } else {
            actions.push_back(Action::Capture("repair-price"));
            click(&mut actions, "price.offer-walnut-14.known");
            actions.push_back(Action::Unchanged);
            click(&mut actions, "price.offer-walnut-14.amount");
            actions.push_back(Action::Capture("repair-price-known-zero"));
            click(&mut actions, "stock.apply");
            actions.push_back(Action::CheckZero);
        }
        actions.push_back(Action::Accept);
    }
    eframe::run_native(
        "SawDraft finish materials audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                accepted,
                submissions: None,
                output,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
            }))
        }),
    )
}
