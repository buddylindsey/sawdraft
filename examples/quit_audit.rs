//! Native quit audit; tools/run_quit_audit.py delivers WM_DELETE_WINDOW to this window.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{
    application::Session,
    defaults,
    measure::Length,
    model::*,
    persistence,
    ui::{DesignerApp, DesktopApp},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

enum Host {
    Desktop(Box<DesktopApp>),
    Direct(Box<DesignerApp>),
}
struct Audit {
    host: Host,
    output: PathBuf,
    copy: PathBuf,
    mode: String,
    events: Vec<Event>,
    step: usize,
    frames: usize,
    closes: usize,
    release: Arc<AtomicBool>,
    screenshot: bool,
}
impl Audit {
    fn editor(&mut self) -> Option<&mut DesignerApp> {
        match &mut self.host {
            Host::Desktop(a) => a.editor_mut(),
            Host::Direct(a) => Some(a),
        }
    }
    fn click(&mut self, ctx: &egui::Context, key: &str) {
        let rect = match &self.host {
            Host::Desktop(a) => a.widget_rects[key],
            Host::Direct(a) => a.widget_rects[key],
        };
        assert!(ctx.content_rect().contains(rect.center()), "clipped {key}");
        self.events.push(Event::PointerMoved(rect.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: rect.center(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
    }
    fn next(&mut self) {
        self.step += 1;
        self.frames = 0;
        self.screenshot = false;
    }
    fn close(&self) {
        std::fs::write(
            self.output.join("close-request"),
            (self.closes + 1).to_string(),
        )
        .unwrap();
    }
    fn capture(&mut self, ctx: &egui::Context, name: &str) -> bool {
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            let bytes = image.pixels.iter().flat_map(|p| p.to_array()).collect();
            image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
                .unwrap()
                .save(self.output.join(format!("{name}.png")))
                .unwrap();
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
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            self.closes += 1;
            println!("Native close {}", self.closes);
        }
        match &mut self.host {
            Host::Desktop(a) => a.update(ctx, frame),
            Host::Direct(a) => a.update(ctx, frame),
        }
        self.frames += 1;
        assert!(self.frames < 3000, "stalled at {}", self.step);
        ctx.request_repaint_after(Duration::from_millis(16));
        if self.frames < 8 {
            return;
        }
        match self.step {
            0 => {
                if self.editor().is_none() {
                    self.click(ctx, "welcome.open");
                    self.next();
                } else {
                    self.next();
                    self.next();
                }
            }
            1 => {
                let mode = self.mode.clone();
                let copy = self.copy.clone();
                let release = self.release.clone();
                configure(self.editor().unwrap(), &mode, copy, release);
                self.next();
            }
            2 => {
                self.click(ctx, "drawing.base");
                self.next();
            }
            3 => {
                if !self
                    .editor()
                    .unwrap()
                    .widget_rects
                    .contains_key("cabinet.width")
                {
                    self.click(ctx, "cabinet.inspect");
                }
                self.next();
            }
            4 => {
                self.click(ctx, "cabinet.width");
                self.next();
            }
            5 => {
                assert!(ctx.wants_keyboard_input());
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
                self.events.push(Event::Text(
                    if self.mode == "invalid" { "1/" } else { "42" }.into(),
                ));
                self.next();
            }
            6 => {
                if !self.capture(ctx, "typed") {
                    return;
                }
                self.close();
                self.next();
            }
            7 => {
                if self.closes == 0 {
                    return;
                }
                assert!(
                    !self
                        .editor()
                        .unwrap()
                        .widget_rects
                        .contains_key("unsaved.cancel")
                );
                match self.mode.as_str() {
                    "normal" => {} // Exit is dispatched by production code.
                    "held" => {
                        assert!(self.editor().unwrap().pending_transition().is_some());
                        if self.capture(ctx, "waiting") {
                            self.close();
                            self.next();
                        }
                    }
                    "invalid" => {
                        assert!(
                            self.editor()
                                .unwrap()
                                .widget_rects
                                .contains_key("transition.keep_previous")
                        );
                        if self.capture(ctx, "invalid") {
                            self.click(ctx, "transition.keep_previous");
                            self.next();
                        }
                    }
                    "retry" | "rescue" => {
                        if !self
                            .editor()
                            .unwrap()
                            .widget_rects
                            .contains_key("autosave.retry")
                        {
                            return;
                        }
                        if self.capture(ctx, "failed") {
                            self.click(
                                ctx,
                                if self.mode == "retry" {
                                    "autosave.retry"
                                } else {
                                    "autosave.save_copy"
                                },
                            );
                            self.next();
                        }
                    }
                    "untitled" => {
                        assert!(self.editor().unwrap().pending_transition().is_none());
                        assert!(self.editor().unwrap().session.path.is_none());
                        if self.capture(ctx, "naming-cancelled") {
                            self.close();
                            self.next();
                        }
                    }
                    _ => unreachable!(),
                }
            }
            8 => {
                if self.mode == "held" && self.closes >= 2 {
                    assert!(self.editor().unwrap().pending_transition().is_some());
                    self.release.store(true, Ordering::SeqCst);
                    self.next();
                } else if self.mode == "rescue" {
                    let copy = self.copy.clone();
                    let editor = self.editor().unwrap();
                    assert_eq!(editor.session.path.as_ref(), Some(&copy));
                    assert!(editor.pending_transition().is_none());
                    if self.capture(ctx, "rescued") {
                        self.close();
                        self.next();
                    }
                }
            }
            _ => {}
        }
    }
}
fn configure(app: &mut DesignerApp, mode: &str, copy: PathBuf, release: Arc<AtomicBool>) {
    if mode == "untitled" {
        *app = DesignerApp::new(app.session.project().clone(), None);
    }
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    let cancel = mode == "untitled";
    let mut choices = 0;
    app.set_save_picker(Box::new(move || {
        choices += 1;
        if cancel && choices == 1 {
            None
        } else {
            Some(copy.clone())
        }
    }));
    let held = mode == "held";
    let fail = matches!(mode, "retry" | "rescue");
    let calls = AtomicUsize::new(0);
    app.set_autosave_writer(Box::new(move |project, path| {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        if fail && call == 0 {
            return Err("Native audit: unavailable storage".into());
        }
        while held && !release.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(10));
        }
        persistence::save_project(project, path)
    }));
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = std::fs::canonicalize(&args[3]).unwrap();
    let mode = args[4].clone();
    let direct = args[5] == "direct";
    let primary = output.join("primary.json");
    let copy = output.join("copy.json");
    let mut project = defaults::legacy_project();
    project.name = "Native Quit audit".into();
    let mut run = Run::new("North wall", RunKind::Wall);
    run.length = Length::whole(120);
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Base");
    cabinet.id = "base".into();
    cabinet.width = Length::whole(36);
    run.cabinets.push(cabinet);
    project.rooms[0].runs = vec![run];
    let mut session = Session::new(project);
    session.save_as(&primary).unwrap();
    drop(session);
    let release = Arc::new(AtomicBool::new(false));
    let host = if direct {
        let mut app = DesignerApp::new(
            persistence::load_project(&primary).unwrap(),
            Some(primary.clone()),
        );
        configure(&mut app, &mode, copy.clone(), release.clone());
        Host::Direct(Box::new(app))
    } else {
        let mut app = DesktopApp::new();
        let path = primary.clone();
        app.set_open_picker(Box::new(move || Some(path.clone())));
        Host::Desktop(Box::new(app))
    };
    let destination = if matches!(mode.as_str(), "rescue" | "untitled") {
        copy.clone()
    } else {
        primary.clone()
    };
    let expected = if mode == "invalid" { 36 } else { 42 };
    eframe::run_native(
        "SawDraft Quit audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                host,
                output,
                copy,
                mode,
                events: vec![],
                step: 0,
                frames: 0,
                closes: 0,
                release,
                screenshot: false,
            }))
        }),
    )?;
    assert_eq!(
        persistence::load_project(&destination)
            .unwrap()
            .cabinet("base")
            .unwrap()
            .2
            .width,
        Length::whole(expected)
    );
    assert!(Session::open_owned(&destination).is_ok());
    println!("PASS: native exit; persisted width {expected}; ownership released");
    Ok(())
}
