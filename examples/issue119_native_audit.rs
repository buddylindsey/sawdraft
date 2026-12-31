//! Native eframe/Glow audit using the deterministic scale fixture and production DesktopApp.
//! Widget events, clock and writer are controlled; no OS chooser is exercised.
#[path = "../tests/support/finish_scale.rs"]
mod scale;
#[path = "../tests/support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{
    application::Session, measure::Length, model::Project, persistence, ui::DesktopApp,
};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

enum Action {
    Click(&'static str),
    Text(&'static str),
    First,
    Mark,
    Measure,
    Capture,
    Check,
    Transition,
    Release,
    Second,
    Done,
}
struct Audit {
    app: DesktopApp,
    gate: support::StorageGate,
    clock: Arc<AtomicU64>,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    shot: bool,
    quit: bool,
    output: PathBuf,
    mode: String,
    baseline: bool,
    original: Project,
    started: Instant,
    wall: Option<Instant>,
    updates: Vec<f64>,
    log: Vec<String>,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let r = self.app.widget_rects[key];
        if key.starts_with("cabinet.")
            && let Some(v) = self.app.widget_rects.get("details.viewport")
            && !v.contains(r.center())
        {
            self.events.extend([
                Event::PointerMoved(v.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(
                        0.,
                        if r.center().y > v.bottom() {
                            -160.
                        } else {
                            160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            return false;
        }
        assert!(ctx.content_rect().contains_rect(r), "clipped {key}: {r:?}");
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
    fn capture(&mut self, ctx: &egui::Context) -> bool {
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
            image::RgbaImage::from_raw(
                image.size[0] as u32,
                image.size[1] as u32,
                image.pixels.iter().flat_map(|p| p.to_array()).collect(),
            )
            .unwrap()
            .save(self.output.join("held.png"))
            .unwrap();
            self.shot = false;
            true
        } else {
            if !self.shot {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.shot = true;
            }
            false
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
        if self.quit {
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .events
                .push(egui::ViewportEvent::Close);
            self.quit = false;
        }
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let t = Instant::now();
        self.app.update(ctx, frame);
        if self.wall.is_some() {
            self.updates.push(t.elapsed().as_secs_f64() * 1000.);
        }
        assert!(
            self.started.elapsed() < Duration::from_secs(40),
            "audit stalled"
        );
        ctx.request_repaint_after(Duration::from_millis(16));
        std::fs::write(self.output.join("observations.txt"), self.log.join("\n")).unwrap();
        self.frames += 1;
        if self.frames < 12 || (!self.shot && !self.frames.is_multiple_of(3)) {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            return;
        };
        let done = match &action {
            Action::Click(key) => {
                if *key == "cabinet.inspect" && self.app.widget_rects.contains_key("cabinet.width")
                {
                    true
                } else {
                    self.click(ctx, key)
                }
            }
            Action::Text(value) => {
                for pressed in [true, false] {
                    self.events.push(Event::Key {
                        key: Key::A,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers {
                            ctrl: true,
                            command: true,
                            ..Modifiers::NONE
                        },
                    });
                }
                self.events.push(Event::Text((*value).into()));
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
            Action::First => {
                self.clock.store(1000, Ordering::SeqCst);
                if self.gate.count() == 0 {
                    false
                } else {
                    if self.baseline {
                        self.gate.finish(Ok(()));
                    }
                    true
                }
            }
            Action::Mark => {
                if self.baseline && self.app.editor().unwrap().session.dirty {
                    false
                } else {
                    self.clock.store(1000, Ordering::SeqCst);
                    self.wall = Some(Instant::now());
                    self.updates.clear();
                    true
                }
            }
            Action::Measure => {
                let e = self.app.editor().unwrap();
                assert_eq!(
                    e.session.project().cabinet("scale-0-0").unwrap().2.width,
                    "28 1/2".parse().unwrap()
                );
                assert!(e.session.dirty);
                let wall = self.wall.take().unwrap().elapsed().as_secs_f64() * 1000.;
                self.log.push(format!("equivalent width edit + Plans/Design: wall_ms={wall:.3}, update_count={}, update_total_ms={:.3}, update_max_ms={:.3}",self.updates.len(), self.updates.iter().sum::<f64>(),self.updates.iter().copied().fold(0.,f64::max)));
                true
            }
            Action::Capture => self.capture(ctx),
            Action::Check => {
                if !self.baseline {
                    self.clock.store(3000, Ordering::SeqCst);
                    assert_eq!(self.gate.count(), 1);
                    assert_eq!(
                        persistence::load_project(&self.output.join("source.cabinet")).unwrap(),
                        self.original
                    );
                }
                assert!(self.app.editor().unwrap().session.dirty);
                true
            }
            Action::Transition => {
                match self.mode.as_str() {
                    "open" => {
                        let p = self.output.join("target.cabinet");
                        self.app
                            .editor_mut()
                            .unwrap()
                            .set_open_picker(Box::new(move || Some(p.clone())));
                        self.actions.push_front(Action::Click("open"));
                        self.click(ctx, "file.menu");
                    }
                    "close" => {
                        self.actions.push_front(Action::Click("close"));
                        self.click(ctx, "file.menu");
                    }
                    "quit" => {
                        self.quit = true;
                    }
                    _ => unreachable!(),
                }
                true
            }
            Action::Release => {
                if !self.baseline {
                    assert_eq!(self.gate.count(), 1);
                    self.gate.finish(Ok(()));
                }
                true
            }
            Action::Second => {
                if self.gate.count() < 2 {
                    false
                } else {
                    assert!(self.app.editor().unwrap().session.dirty);
                    self.gate.finish(Ok(()));
                    true
                }
            }
            Action::Done => {
                let settled = match self.mode.as_str() {
                    "close" => self.app.editor().is_none(),
                    "open" => self.app.editor().is_some_and(|e| {
                        e.session.path.as_ref() == Some(&self.output.join("target.cabinet"))
                            && !e.session.dirty
                    }),
                    "quit" => self.app.editor().is_some_and(|e| !e.session.dirty),
                    _ => false,
                };
                if !settled {
                    false
                } else {
                    assert_eq!(self.gate.count(), 2);
                    self.log.push(format!(
                        "PASS {} baseline={} dimensions={:?}; two serialized writes",
                        self.mode,
                        self.baseline,
                        ctx.content_rect().size()
                    ));
                    std::fs::write(self.output.join("observations.txt"), self.log.join("\n"))
                        .unwrap();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    true
                }
            }
        };
        if !done {
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let w: f32 = args[1].parse().unwrap();
    let h: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    let mode = args[4].clone();
    let baseline = args[5] == "baseline";
    std::fs::create_dir_all(&output).unwrap();
    let original = scale::fixture();
    let primary = output.join("source.cabinet");
    persistence::save_project(&original, &primary).unwrap();
    let mut target = original.clone();
    target.name = "Different project matching portable identity".into();
    target.cabinet_mut("scale-0-0").unwrap().width = "27".parse().unwrap();
    persistence::save_project(&target, &output.join("target.cabinet")).unwrap();
    let mut app = DesktopApp::with_startup_path(Some(primary.clone()));
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.editor_mut()
        .unwrap()
        .set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
    let gate = support::StorageGate::install(app.editor_mut().unwrap());
    use Action::*;
    let actions = VecDeque::from([
        Click("drawing.scale-0-0"),
        Click("cabinet.inspect"),
        Click("cabinet.width"),
        Text("29"),
        First,
        Mark,
        Click("cabinet.width"),
        Text("28 1/2"),
        Click("destination.Plans"),
        Click("destination.Design"),
        Measure,
        Capture,
        Check,
        Transition,
        Release,
        Second,
        Done,
    ]);
    // Real atomic serialization/publication timing, excluding the deliberate hold and scheduler wait.
    let mut timings = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        persistence::save_project(&original, &output.join("timing.cabinet")).unwrap();
        timings.push(t.elapsed().as_secs_f64() * 1000.);
    }
    let log = vec![format!(
        "96-cabinet save_project publication samples_ms={timings:?}"
    )];
    let evidence = output.clone();
    let expected_progress = original.progress.clone();
    eframe::run_native(
        "SawDraft issue119 audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([w, h]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                gate,
                clock,
                actions,
                events: vec![],
                frames: 0,
                shot: false,
                quit: false,
                output,
                mode,
                baseline,
                original,
                started: Instant::now(),
                wall: None,
                updates: vec![],
                log,
            }))
        }),
    )?;
    let reopened = Session::open_owned(&primary).unwrap();
    let p = reopened.project();
    assert_eq!(
        p.cabinet("scale-0-0").unwrap().2.width,
        "28 1/2".parse().unwrap()
    );
    assert_eq!(p.progress, expected_progress);
    assert_eq!(
        p.rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .count(),
        96
    );
    let sides: Vec<_> = reopened
        .design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == "scale-0-0" && p.role == "case-side")
        .collect();
    assert_eq!(sides.len(), 2);
    for side in sides {
        assert_eq!(side.quantity, 1);
        assert_eq!(side.width, Length::whole(24));
        assert_eq!(side.length, Length::whole(30));
    }
    std::fs::write(evidence.join("reopened.txt"),"PASS 96 cabinets; width 57/2 inches; two quantity-one sides 24 x 30 inches; physical progress unchanged\n").unwrap();
    Ok(())
}
