//! Native scale walkthrough using the same deterministic physical project as #93.
#![cfg(feature = "gui")]
#[path = "../tests/support/finish_scale.rs"]
mod scale;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{model::Project, ui::DesignerApp};
use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug)]
enum Action {
    Click(String),
    Wheel(String, f32),
    Capture(String),
    Wait,
    Mark,
    Reused,
    Refreshed,
    Unchanged,
    FaceAccepted,
    Text(String),
    Moved,
    Export(String),
}
struct Audit {
    app: DesignerApp,
    before: Project,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
    output: PathBuf,
    size: Vec2,
    jobs: u64,
    log: Vec<String>,
    exported: bool,
    last_progress: Instant,
}
impl Audit {
    fn wheel(&mut self, key: &str, delta: f32) {
        let r = self.app.widget_rects[key];
        let pos = if key == "scope.selector" {
            egui::pos2(r.center().x, r.bottom() + 30.)
        } else {
            r.center()
        };
        self.events.extend([
            Event::PointerMoved(pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., delta),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    fn click(&mut self, key: &str) -> bool {
        let Some(&r) = self.app.widget_rects.get(key) else {
            return false;
        };
        let view = if key.starts_with("details.finish.") || key.starts_with("cabinet.") {
            self.app.widget_rects.get("details.viewport")
        } else if key == "scope.selector" {
            self.app.widget_rects.get("shopping.viewport")
        } else {
            None
        }
        .copied();
        if let Some(v) = view
            && !v.contains(r.center())
        {
            let key = if key == "scope.selector" {
                "shopping.viewport"
            } else {
                "details.viewport"
            };
            self.wheel(key, if r.center().y < v.top() { 180. } else { -180. });
            return false;
        }
        assert!(
            egui::Rect::from_min_size(egui::Pos2::ZERO, self.size).contains(r.center()),
            "offscreen {key}: {r:?}"
        );
        self.events.push(Event::PointerMoved(r.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: r.center(),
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
    fn raw_input_hook(&mut self, _: &egui::Context, i: &mut egui::RawInput) {
        i.events.append(&mut self.events);
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if !self.screenshot && (self.frames < 12 || !self.frames.is_multiple_of(6)) {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            std::fs::write(self.output.join("observations.txt"), self.log.join("\n")).unwrap();
            println!("PASS native scale {}x{}", self.size.x, self.size.y);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let done = match &action {
            Action::Click(key) => self.click(key),
            Action::Wheel(key, delta) => {
                self.wheel(key, *delta);
                true
            }
            Action::Capture(name) => self.capture(ctx, name),
            Action::Wait => !self.app.report_work_pending(),
            Action::Mark => {
                self.jobs = self.app.report_job_submissions();
                true
            }
            Action::Reused => {
                assert_eq!(
                    self.jobs,
                    self.app.report_job_submissions(),
                    "warm basis resubmitted"
                );
                self.log.push(format!(
                    "Warm browsing delta=0, total submissions={}",
                    self.jobs
                ));
                true
            }
            Action::Refreshed => {
                assert_eq!(self.app.report_job_submissions(), self.jobs + 2);
                self.log.push(
                    "Accepted native layout move refreshed two distinct bases once each: whole-project Details materials and independent project Shopping".into(),
                );
                true
            }
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.before);
                true
            }
            Action::FaceAccepted => {
                assert_eq!(
                    self.app.session.project().revision,
                    self.before.revision + 1
                );
                assert_eq!(self.app.session.project().progress, self.before.progress);
                self.before = self.app.session.project().clone();
                true
            }
            Action::Text(value) => {
                let modifiers = Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                };
                for pressed in [true, false] {
                    self.events.push(Event::Key {
                        key: Key::A,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers,
                    });
                }
                self.events.push(Event::Text(value.clone()));
                for pressed in [true, false] {
                    self.events.push(Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
                true
            }
            Action::Moved => {
                let p = self.app.session.project();
                assert_eq!(
                    p.cabinet("scale-0-1").unwrap().2.offset,
                    "48".parse().unwrap()
                );
                assert_eq!(p.revision, self.before.revision + 1);
                assert_eq!(p.progress, self.before.progress);
                for id in [
                    "scale-0-0/finish-right",
                    "scale-0-1/finish-left",
                    "scale-0-0/platform/scale-0-0/finish-right",
                    "scale-0-1/platform/scale-0-1/finish-left",
                ] {
                    let part = self
                        .app
                        .session
                        .design()
                        .parts
                        .iter()
                        .find(|p| p.id == id)
                        .unwrap();
                    assert_eq!(part.quantity, 1);
                    assert_eq!(part.thickness, "1/4".parse().unwrap());
                    assert_eq!(part.width - part.finished_width, "1/4".parse().unwrap());
                    assert_eq!(part.length - part.finished_length, "1/4".parse().unwrap());
                }
                self.before = p.clone();
                self.log.push("Layout control accepted offset 48: one revision; four new quarter-inch skins with quarter-inch raw allowances; started work preserved".into());
                true
            }
            Action::Export(name) => {
                if !self.exported {
                    self.app.request_export_to(&self.output.join(name)).unwrap();
                    self.exported = true;
                    false
                } else if !self.app.report_work_pending() {
                    assert!(self.app.report_export_feedback().unwrap().2);
                    self.log
                        .push(self.app.report_export_feedback().unwrap().1.into());
                    self.exported = false;
                    true
                } else {
                    false
                }
            }
        };
        if done {
            self.log.push(format!(
                "{action:?} ({:.2}s)",
                self.last_progress.elapsed().as_secs_f32()
            ));
            std::fs::write(self.output.join("actions.txt"), self.log.join("\n")).unwrap();
            self.frames = 0;
            self.last_progress = Instant::now();
        } else {
            assert!(
                self.last_progress.elapsed() < Duration::from_secs(120),
                "stalled {action:?}; keys={:?}",
                self.app.widget_rects.keys()
            );
            self.actions.push_front(action);
        }
    }
}
fn click(key: &str) -> Action {
    Action::Click(key.into())
}
fn capture(key: &str) -> Action {
    Action::Capture(key.into())
}
fn scope(actions: &mut VecDeque<Action>, target: &str) {
    actions.extend([
        Action::Wheel("shopping.viewport".into(), 10000.),
        click("scope.selector"),
        // Actual wheel in the long scope popup, at its first row.
        Action::Wheel("scope.selector".into(), 10000.),
        click(target),
        Action::Wait,
    ]);
}
fn materials(actions: &mut VecDeque<Action>) {
    actions.extend([
        click("file.menu"),
        click("settings.project"),
        click("setup.tab.0"),
        click("settings.material.choices"),
        Action::Wait,
        click("setup.close"),
    ]);
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let w: f32 = args[1].parse().unwrap();
    let h: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let mut app = DesignerApp::new(scale::fixture(), None);
    app.session.save_as(&output.join("project.json")).unwrap();
    let before = app.session.project().clone();
    let mut actions = VecDeque::new();
    materials(&mut actions);
    actions.extend([
        click("destination.Shopping"),
        Action::Wait,
        capture("shopping-project"),
    ]);
    scope(&mut actions, "target.cabinet.scale-0-0");
    actions.extend([
        Action::Export("before-pdf".into()),
        click("report.dismiss_export"),
    ]);
    scope(&mut actions, "target.project");
    actions.push_back(Action::Mark);
    for _ in 0..2 {
        materials(&mut actions);
        actions.extend([
            click("destination.Design"),
            click("drawing.scale-0-0"),
            click("details.finish.edit"),
            capture("details-faces"),
            click("details.finish.cancel"),
            click("destination.Plans"),
            capture("plans-before"),
            click("destination.Shopping"),
            Action::Wait,
            Action::Wheel("shopping.viewport".into(), -900.),
            capture("shopping-scrolled"),
        ]);
        scope(&mut actions, "target.cabinet.scale-0-0");
        scope(&mut actions, "target.project");
        actions.extend([Action::Reused, Action::Unchanged]);
    }
    actions.push_back(click("destination.Design"));
    for _ in 0..2 {
        actions.extend([
            click("finish.review.open"),
            Action::Wheel("finish.review.viewport".into(), -10000.),
            capture("review-scrolled"),
            click("preview.cancel"),
            Action::Unchanged,
        ]);
    }
    actions.extend([
        click("drawing.scale-0-0"),
        click("details.finish.edit"),
        click("details.finish.cabinet.left.cover"),
        click("details.finish.apply"),
        Action::FaceAccepted,
        click("destination.Shopping"),
        Action::Wait,
        click("destination.Design"),
        Action::Mark,
        click("drawing.scale-0-1"),
        click("cabinet.more"),
        click("cabinet.offset"),
        Action::Text("48".into()),
        Action::Moved,
        capture("moved-design"),
        click("destination.Shopping"),
        Action::Wait,
        Action::Refreshed,
        capture("shopping-after"),
    ]);
    scope(&mut actions, "target.cabinet.scale-0-0");
    actions.extend([
        Action::Export("after-pdf".into()),
        click("report.dismiss_export"),
        click("destination.Plans"),
        capture("plans-after"),
        click("destination.Shopping"),
        Action::Wait,
    ]);
    scope(&mut actions, "target.project");
    actions.push_back(Action::Mark);
    scope(&mut actions, "target.cabinet.scale-0-0");
    scope(&mut actions, "target.project");
    actions.extend([Action::Reused, Action::Unchanged]);
    eframe::run_native(
        "SawDraft scale audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([w, h]),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                before,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
                output,
                size: Vec2::new(w, h),
                jobs: 0,
                log: vec![],
                exported: false,
                last_progress: Instant::now(),
            }))
        }),
    )
}
