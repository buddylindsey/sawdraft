//! Issue #117 native direct-launch failure/retry/rescue audit.
//! Controlled writer and picker; actual eframe/Glow window and framebuffer captures.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{
    application::Session,
    defaults,
    measure::Length,
    model::*,
    persistence,
    ui::{DesignerApp, DesktopApp},
};
use std::{path::PathBuf, time::Duration};

enum Host {
    Desktop(Box<DesktopApp>),
}
struct Audit {
    host: Host,
    output: PathBuf,
    copy: PathBuf,
    events: Vec<Event>,
    step: usize,
    frames: usize,
    screenshot: bool,
}
impl Audit {
    fn editor(&mut self) -> Option<&mut DesignerApp> {
        match &mut self.host {
            Host::Desktop(a) => a.editor_mut(),
        }
    }
    fn click(&mut self, ctx: &egui::Context, key: &str) {
        let rect = match &self.host {
            Host::Desktop(a) => a.widget_rects[key],
        };
        assert!(
            ctx.content_rect().contains_rect(rect),
            "clipped {key}: {rect:?}"
        );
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
        match &mut self.host {
            Host::Desktop(a) => a.update(ctx, frame),
        }
        self.frames += 1;
        assert!(self.frames < 600, "stalled at {}", self.step);
        ctx.request_repaint_after(Duration::from_millis(16));
        if self.frames < 12 {
            return;
        }
        match self.step {
            0 => {
                if self.editor().is_none() {
                    self.click(ctx, "welcome.open");
                }
                self.next();
            }
            1 => {
                let copy = self.copy.clone();
                let editor = self.editor().unwrap();
                editor.set_autosave_clock(Box::new(|| Duration::ZERO));
                editor.set_autosave_writer(Box::new(|_, _| {
                    Err("Controlled publication failure".into())
                }));
                editor.set_save_picker(Box::new(move || Some(copy.clone())));
                self.click(ctx, "drawing.base");
                self.next();
            }
            2 => {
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
            3 => {
                self.click(ctx, "cabinet.width");
                self.next();
            }
            4 => {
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
                self.events.push(Event::Text("42".into()));
                self.next();
            }
            5 => {
                self.click(ctx, "file.menu");
                self.next();
            }
            6 => {
                self.click(ctx, "close");
                self.next();
            }
            7 => {
                assert!(self.editor().unwrap().session.dirty);
                for key in ["autosave.retry", "autosave.save_copy"] {
                    let rect = self.editor().unwrap().widget_rects[key];
                    assert!(ctx.content_rect().contains_rect(rect), "clipped {key}");
                }
                if self.capture(ctx, "failure") {
                    self.next();
                }
            }
            8 => {
                self.click(ctx, "autosave.retry");
                self.next();
            }
            9 => {
                assert!(self.editor().unwrap().session.dirty);
                if self.capture(ctx, "retry-failure") {
                    self.next();
                }
            }
            10 => {
                self.click(ctx, "autosave.save_copy");
                self.next();
            }
            11 => {
                let copy = self.copy.clone();
                let editor = self.editor().unwrap();
                assert_eq!(editor.session.path.as_ref(), Some(&copy));
                assert!(editor.pending_transition().is_none());
                assert!(!editor.session.dirty);
                assert!(Session::open_owned(&copy).is_err());
                assert!(Session::open_owned(&self.output.join("Kitchen original.json")).is_ok());
                if self.capture(ctx, "rescued") {
                    self.next();
                }
            }
            12 => {
                self.click(ctx, "file.menu");
                self.next();
            }
            13 => {
                if self.capture(ctx, "active-file") {
                    println!(
                        "PASS direct launch, failed Close, failed retry, owned rescue, cleared transition {:?}",
                        ctx.content_rect().size()
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            _ => unreachable!(),
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let primary = output.join("Kitchen original.json");
    let folder = output.join("Renovation plans with a long folder name - north wall alternatives");
    std::fs::create_dir_all(&folder).unwrap();
    let copy = folder.join("Kitchen alternate - wider cabinet for the north wall.json");

    let mut project = defaults::legacy_project();
    project.name = "Kitchen".into();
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
    let host = Host::Desktop(Box::new(DesktopApp::with_startup_path(Some(
        primary.clone(),
    ))));
    let original_bytes = std::fs::read(&primary).unwrap();
    let saved_copy = copy.clone();
    eframe::run_native(
        "SawDraft issue117 audit",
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
                events: vec![],
                step: 0,
                frames: 0,
                screenshot: false,
            }))
        }),
    )?;
    assert_eq!(std::fs::read(&primary).unwrap(), original_bytes);
    for (path, width) in [(primary, 36), (saved_copy, 42)] {
        assert_eq!(
            persistence::load_project(&path)
                .unwrap()
                .cabinet("base")
                .unwrap()
                .2
                .width,
            Length::whole(width)
        );
    }
    Ok(())
}
