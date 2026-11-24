//! Developer-operated native visual audit. See docs/SIMPLE_DESIGN_QA.md for invocation.
#[path = "../tests/support/layout_variations.rs"]
mod variations;
use cabinet_designer::{persistence, ui::DesignerApp};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use std::{collections::VecDeque, path::PathBuf};
enum Step {
    Load(&'static str),
    Click(String),
    Edit(String, String),
    Shot(String),
    Drag(String, f32, bool),
}
struct Audit {
    app: DesignerApp,
    steps: VecDeque<Step>,
    pending: Vec<Event>,
    delay: u32,
    phase: u8,
    frames: u32,
    output: PathBuf,
    drag: Option<(Pos2, Pos2)>,
    modifiers: Modifiers,
}
fn click(key: &str) -> Step {
    Step::Click(key.into())
}
fn shot(key: &str) -> Step {
    Step::Shot(key.into())
}
fn app(name: &str) -> DesignerApp {
    let mut app = DesignerApp::new(
        variations::fixture(name),
        Some(
            std::env::temp_dir().join(format!("native-layout-audit-{}.json", uuid::Uuid::new_v4())),
        ),
    );
    app.session.path = None;
    app.set_view_for_capture("elevation");
    app.cabinet_id = None;
    app.selected = "wall".into();
    app
}
impl Audit {
    fn advance(&mut self) {
        self.steps.pop_front();
        self.phase = 0;
        self.delay = 12;
        self.drag = None;
    }
    fn check(&self, label: &str) {
        let p = &self.app.session.project;
        if label == "double-vanity-three-added" {
            assert_eq!(
                p.cabinet("sink")
                    .unwrap()
                    .2
                    .sinks
                    .iter()
                    .map(|s| s.center_x)
                    .collect::<Vec<_>>(),
                [
                    variations::n("10"),
                    variations::n("30"),
                    variations::n("50")
                ]
            );
        }
        if label == "double-vanity-third-removed" {
            assert_eq!(
                p.cabinet("sink")
                    .unwrap()
                    .2
                    .sinks
                    .iter()
                    .map(|s| s.center_x)
                    .collect::<Vec<_>>(),
                [variations::n("15"), variations::n("45")]
            );
        }
        if label == "snapped" {
            assert_eq!(p.cabinet("drawers").unwrap().2.offset, variations::n("24"));
        }
        if label == "shift-free" {
            assert_eq!(
                p.cabinet("drawers").unwrap().2.offset,
                variations::n("26 1/2")
            );
        }
        if label == "custom-sink-center" {
            assert_eq!(
                p.cabinet("sink").unwrap().2.sinks[0].center_x,
                variations::n("14")
            );
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        raw.events.append(&mut self.pending);
        raw.modifiers = self.modifiers;
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frames += 1;
        assert!(self.frames < 15000, "Native audit timeout");
        self.app.show(ctx);
        ctx.request_repaint();
        if self.delay > 0 {
            self.delay -= 1;
            return;
        }
        let Some(step) = self.steps.front() else {
            std::process::exit(0);
        };
        match step {
            Step::Load(name) => {
                self.app = app(name);
                self.advance();
            }
            Step::Shot(label) => {
                if self.phase == 0 {
                    self.check(label);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    self.phase = 1;
                }
                let image = ctx.input(|i| {
                    i.events.iter().find_map(|e| {
                        if let Event::Screenshot { image, .. } = e {
                            Some(image.clone())
                        } else {
                            None
                        }
                    })
                });
                if let Some(image) = image {
                    let path = self.output.join(format!("{label}.png"));
                    let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    image::save_buffer(
                        &path,
                        &bytes,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    persistence::save_project(
                        &self.app.session.project,
                        &self.output.join(format!("{label}.cabinet.json")),
                    )
                    .unwrap();
                    println!("CAPTURE {}", path.display());
                    self.advance();
                }
            }
            Step::Click(key) | Step::Edit(key, _) => {
                self.modifiers = Modifiers::NONE;
                let rect =
                    *self.app.widget_rects.get(key).unwrap_or_else(|| {
                        panic!("Missing {key}: {:?}", self.app.widget_rects.keys())
                    });
                if self.phase == 0
                    && key.starts_with("cabinet.")
                    && let Some(view) = self.app.widget_rects.get("details.viewport")
                    && !view.shrink(3.).contains_rect(rect)
                {
                    self.pending = vec![
                        Event::PointerMoved(view.center()),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(
                                0.,
                                if rect.center().y > view.center().y {
                                    -140.
                                } else {
                                    140.
                                },
                            ),
                            modifiers: Modifiers::NONE,
                        },
                    ];
                    self.delay = 15;
                    return;
                }
                let pos = rect.center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: self.phase == 0,
                        modifiers: Modifiers::NONE,
                    },
                ];
                if self.phase == 0 {
                    self.phase = 1;
                } else {
                    if let Step::Edit(_, text) = step {
                        self.pending.extend([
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
                            Event::Text(text.clone()),
                            Event::Key {
                                key: Key::Enter,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers::NONE,
                            },
                        ]);
                    }
                    self.advance();
                }
            }
            Step::Drag(key, inches, shift) => {
                let (start, end) = *self.drag.get_or_insert_with(|| {
                    let rect = self.app.widget_rects[key];
                    let id = key.strip_prefix("drawing.").unwrap();
                    let width = self
                        .app
                        .session
                        .project
                        .cabinet(id)
                        .unwrap()
                        .2
                        .width
                        .inches() as f32;
                    let start = rect.center();
                    (start, start + egui::vec2(inches * rect.width() / width, 0.))
                });
                let modifiers = Modifiers {
                    shift: *shift,
                    ..Modifiers::NONE
                };
                if self.phase == 0 {
                    self.pending = vec![
                        Event::PointerMoved(start),
                        Event::PointerButton {
                            pos: start,
                            button: PointerButton::Primary,
                            pressed: true,
                            modifiers,
                        },
                    ];
                } else if self.phase < 6 {
                    self.pending = vec![Event::PointerMoved(
                        start + (end - start) * (self.phase as f32 / 5.),
                    )];
                } else {
                    self.pending = vec![
                        Event::PointerMoved(end),
                        Event::PointerButton {
                            pos: end,
                            button: PointerButton::Primary,
                            pressed: false,
                            modifiers,
                        },
                    ];
                    self.advance();
                    return;
                }
                // egui carries held modifiers in RawInput, not only pointer button events.
                self.modifiers = modifiers;
                self.phase += 1;
            }
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("1600")
        .parse()
        .unwrap();
    let height: f32 = args
        .get(2)
        .map(String::as_str)
        .unwrap_or("1000")
        .parse()
        .unwrap();
    let output = PathBuf::from(
        args.get(3)
            .cloned()
            .unwrap_or_else(|| format!("output/ui/layout-audit/{width:.0}")),
    );
    std::fs::create_dir_all(&output).unwrap();
    let mut steps = VecDeque::new();
    for name in variations::NAMES {
        steps.push_back(Step::Load(name));
        if *name == "island-back" {
            steps.extend([
                click("layout.fit_details"),
                click("layout.row.1"),
                click("layout.fit_details"),
            ]);
        }
        steps.push_back(shot(name));
        if ["kitchen", "double-vanity", "triple-sinks"].contains(name) {
            steps.push_back(click("drawing.sink"));
            steps.push_back(shot(&format!("{name}-editor")));
        }
        if *name == "double-vanity" {
            steps.extend([
                click("cabinet.sink.add"),
                shot("double-vanity-three-added"),
                click("cabinet.sink.2.remove"),
                shot("double-vanity-third-removed"),
                click("cabinet.sink.0.details"),
                click("cabinet.sink.0.placement"),
                Step::Edit("cabinet.sink.0.center_x".into(), "14".into()),
                shot("custom-sink-center"),
            ]);
        }
    }
    steps.extend([
        Step::Load("snap-playground"),
        Step::Drag("drawing.drawers".into(), 2.5, false),
        shot("snapped"),
        click("drawing.zoom_in"),
        Step::Drag("drawing.drawers".into(), 2.5, true),
        shot("shift-free"),
    ]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Cabinet Designer · layout audit",
        options,
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app: app("compact"),
                steps,
                pending: vec![],
                delay: 15,
                phase: 0,
                frames: 0,
                output,
                drag: None,
                modifiers: Modifiers::NONE,
            }))
        }),
    )
}
