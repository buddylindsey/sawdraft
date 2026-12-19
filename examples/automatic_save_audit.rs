//! Native autosave audit: cargo run --example automatic_save_audit -- WIDTH HEIGHT OUTPUT
//! Uses real pointer input and the actual OS Save As chooser. Complete that chooser
//! with OUTPUT/rescued.json; the audit verifies the saved bytes and original file.
#[cfg(feature = "gui")]
fn main() -> eframe::Result {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use sawdraft::{defaults, persistence, ui::DesignerApp};
    use std::{
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
        time::Duration,
    };
    struct Audit {
        app: DesignerApp,
        clock: Arc<AtomicU64>,
        output: PathBuf,
        original: Vec<u8>,
        phase: u8,
        pending: Vec<Event>,
        shot: Option<String>,
        frames: u64,
    }
    impl eframe::App for Audit {
        fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
            raw.events.append(&mut self.pending);
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            self.frames += 1;
            assert!(self.frames < 100_000, "native audit timeout");
            self.app.show(ctx);
            for key in &self.app.activated_controls {
                println!("ACTIVATED {key}");
            }
            ctx.request_repaint_after(Duration::from_millis(20));
            if let Some(label) = self.shot.clone() {
                let image = ctx.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        Event::Screenshot { image, .. } => Some(image.clone()),
                        _ => None,
                    })
                });
                if let Some(image) = image {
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
                    self.capture(ctx, "pending");
                }
                1 => {
                    self.clock.store(1, Ordering::SeqCst);
                    self.phase += 1;
                }
                2 if self.app.widget_rects.contains_key("autosave.retry") => {
                    self.capture(ctx, "failure")
                }
                3 => {
                    self.click("autosave.retry", true);
                    self.phase += 1;
                }
                4 => {
                    self.click("autosave.retry", false);
                    self.phase += 1;
                }
                5 if self.app.widget_rects.contains_key("autosave.save_copy") => {
                    self.capture(ctx, "retry-failure");
                }
                6 => {
                    self.click("autosave.save_copy", true);
                    self.phase += 1;
                }
                7 => {
                    self.click("autosave.save_copy", false);
                    self.phase += 1;
                }
                8 if self.app.session.path.as_ref() == Some(&self.output.join("rescued.json")) => {
                    assert!(!self.app.session.dirty);
                    assert_eq!(
                        persistence::load_project(&self.output.join("rescued.json")).unwrap(),
                        *self.app.session.project()
                    );
                    assert_eq!(
                        std::fs::read(self.output.join("original.json")).unwrap(),
                        self.original
                    );
                    self.capture(ctx, "saved-copy");
                }
                9 => {
                    println!(
                        "PASS native retry, Save a copy activation, chooser and disk verification"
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
    let mut app = DesignerApp::new(defaults::demo_project(), None);
    app.session.save_as(&output.join("original.json")).unwrap();
    let original = std::fs::read(output.join("original.json")).unwrap();
    let mut project = app.session.project().clone();
    project.name = "Automatic save audit with a long project name".into();
    app.session
        .apply(app.session.preview_project(project))
        .unwrap();
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.set_autosave_clock(Box::new(move || {
        Duration::from_secs(now.load(Ordering::SeqCst))
    }));
    app.set_autosave_writer(Box::new(|_, _| {
        Err("Deliberately unavailable audit storage".into())
    }));
    eframe::run_native(
        "SawDraft autosave audit",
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
                original,
                phase: 0,
                pending: vec![],
                shot: None,
                frames: 0,
            }))
        }),
    )
}
#[cfg(not(feature = "gui"))]
fn main() {}
