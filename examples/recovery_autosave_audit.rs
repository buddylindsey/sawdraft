//! Native recovery prompt, real pointer activation and idle autosave audit.
#[cfg(feature = "gui")]
fn main() -> eframe::Result {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use sawdraft::{defaults, model::Project, persistence, ui::DesignerApp};
    use std::{
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
        time::{Duration, Instant},
    };
    struct Audit {
        app: DesignerApp,
        clock: Arc<AtomicU64>,
        output: PathBuf,
        saved: Project,
        recovered: Project,
        phase: u8,
        pending: Vec<Event>,
        shot: Option<String>,
        frames: u64,
        started: Instant,
    }
    impl eframe::App for Audit {
        fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
            raw.events.append(&mut self.pending);
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            assert!(self.started.elapsed() < Duration::from_secs(30));
            self.frames += 1;
            self.app.show(ctx);
            for key in &self.app.activated_controls {
                println!("ACTIVATED {key}");
            }
            ctx.request_repaint_after(Duration::from_millis(20));
            if let Some(label) = self.shot.clone() {
                if let Some(image) = ctx.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        Event::Screenshot { image, .. } => Some(image.clone()),
                        _ => None,
                    })
                }) {
                    let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    image::save_buffer(
                        self.output.join(format!("{label}.png")),
                        &bytes,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    println!("CAPTURE {label}");
                    self.shot = None;
                    self.phase += 1;
                }
                return;
            }
            match self.phase {
                0 if self.frames > 5 => {
                    for key in ["recovery.restore", "recovery.ignore", "recovery.later"] {
                        assert!(ctx.content_rect().contains_rect(self.app.widget_rects[key]));
                    }
                    self.capture(ctx, "recovery-prompt");
                }
                1 => {
                    self.click("recovery.restore", true);
                    self.phase += 1;
                }
                2 => {
                    self.click("recovery.restore", false);
                    self.phase += 1;
                }
                3 if *self.app.session.project() == self.recovered => {
                    assert_eq!(
                        persistence::load_project(&self.output.join("original.json")).unwrap(),
                        self.saved
                    );
                    self.capture(ctx, "restored-pending");
                }
                4 => {
                    self.clock.store(1, Ordering::SeqCst);
                    self.phase += 1;
                }
                5 if !self.app.session.dirty => {
                    assert_eq!(
                        persistence::load_project(&self.output.join("original.json")).unwrap(),
                        self.recovered
                    );
                    assert_eq!(
                        persistence::load_project(
                            &self.output.join("retained-before-restore.json")
                        )
                        .unwrap(),
                        self.saved
                    );
                    assert!(
                        !persistence::recovery_path(&self.output.join("original.json")).exists()
                    );
                    self.capture(ctx, "restored-saved");
                }
                6 => {
                    println!(
                        "PASS recovery activation, idle autosave, exact primary and retained original"
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                _ => {}
            }
        }
    }
    impl Audit {
        fn capture(&mut self, ctx: &egui::Context, name: &str) {
            self.shot = Some(name.into());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        fn click(&mut self, key: &str, pressed: bool) {
            let pos = self.app.widget_rects[key].center();
            self.pending = vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ];
        }
    }
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]).canonicalize().unwrap();
    let mut saved = defaults::demo_project();
    saved.name = "Saved kitchen".into();
    let mut recovered = saved.clone();
    recovered.name = "Recovered kitchen alternative".into();
    let primary = output.join("original.json");
    persistence::save_project(&saved, &primary).unwrap();
    persistence::save_recovery(&recovered, &primary).unwrap();
    // Follow the prompt's safe alternative BEFORE opening recovery.
    std::fs::copy(&primary, output.join("retained-before-restore.json")).unwrap();
    let mut app = DesignerApp::new(saved.clone(), Some(primary));
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.set_autosave_clock(Box::new(move || {
        Duration::from_secs(now.load(Ordering::SeqCst))
    }));
    eframe::run_native(
        "SawDraft recovery autosave audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                clock,
                output,
                saved,
                recovered,
                phase: 0,
                pending: vec![],
                shot: None,
                frames: 0,
                started: Instant::now(),
            }))
        }),
    )
}
#[cfg(not(feature = "gui"))]
fn main() {}
