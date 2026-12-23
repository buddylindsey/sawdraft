//! Native Close/reopen walkthrough. Run with isolated XDG preferences.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{
    application::Session, defaults, measure::Length, model::*, persistence, ui::DesktopApp,
};
use std::path::PathBuf;

struct Audit {
    app: DesktopApp,
    output: PathBuf,
    primary: PathBuf,
    pending: Vec<Event>,
    step: usize,
    frames: usize,
    capture_requested: bool,
    cycle: usize,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) {
        let rect = self.app.widget_rects[key];
        assert!(ctx.content_rect().contains_rect(rect), "clipped {key}");
        let pos = rect.center();
        self.pending.push(Event::PointerMoved(pos));
        for pressed in [true, false] {
            self.pending.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
    }
    fn advance(&mut self) {
        self.step += 1;
        self.frames = 0;
        self.capture_requested = false;
    }
    fn capture(&mut self, ctx: &egui::Context, label: &str) -> bool {
        let image = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let Event::Screenshot { image, .. } = event {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = image {
            let bytes = image.pixels.iter().flat_map(|p| p.to_array()).collect();
            image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
                .unwrap()
                .save(self.output.join(format!("{}-{label}.png", self.cycle)))
                .unwrap();
            true
        } else {
            if !self.capture_requested {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.capture_requested = true;
            }
            false
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.pending);
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        self.frames += 1;
        assert!(self.frames < 600, "native audit stalled at {}", self.step);
        ctx.request_repaint();
        if self.frames < 8 {
            return;
        }
        let width = if self.cycle == 0 { 42 } else { 44 };
        match self.step {
            0 => {
                self.click(ctx, "welcome.open");
                self.advance();
            }
            1 => {
                self.click(ctx, "drawing.base");
                self.advance();
            }
            2 => {
                if !self.app.widget_rects.contains_key("cabinet.width") {
                    self.click(ctx, "cabinet.inspect");
                }
                self.advance();
            }
            3 => {
                self.click(ctx, "cabinet.width");
                self.advance();
            }
            4 => {
                assert!(ctx.wants_keyboard_input());
                let modifiers = Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                };
                for pressed in [true, false] {
                    self.pending.push(Event::Key {
                        key: Key::A,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers,
                    });
                }
                self.pending.push(Event::Text(width.to_string()));
                self.advance();
            }
            5 => {
                self.click(ctx, "file.menu");
                self.advance();
            }
            6 => {
                assert!(self.app.widget_rects.contains_key("close"));
                if self.capture(ctx, "project-menu") {
                    self.advance();
                }
            }
            7 => {
                self.click(ctx, "close");
                self.advance();
            }
            8 => {
                if self.app.editor().is_none() {
                    assert_eq!(
                        persistence::load_project(&self.primary)
                            .unwrap()
                            .cabinet("base")
                            .unwrap()
                            .2
                            .width,
                        Length::whole(width)
                    );
                    assert!(Session::open_owned(&self.primary).is_ok());
                    assert!(!persistence::unsaved_project_path().exists());
                    if self.capture(ctx, "welcome") {
                        self.advance();
                    }
                }
            }
            9 => {
                let key = self
                    .app
                    .widget_rects
                    .keys()
                    .find(|k| k.starts_with("welcome.recent.") && !k.contains("remove"))
                    .unwrap()
                    .clone();
                self.click(ctx, &key);
                self.advance();
            }
            10 => {
                let editor = self.app.editor().unwrap();
                assert_eq!(
                    editor.session.project().cabinet("base").unwrap().2.width,
                    Length::whole(width)
                );
                assert!(!editor.session.can_undo());
                if self.capture(ctx, "reopened") {
                    if self.cycle == 0 {
                        self.cycle = 1;
                        self.step = 1;
                        self.frames = 0;
                        self.capture_requested = false;
                    } else {
                        println!(
                            "Native Close/recent reopen passed twice at {:?}",
                            ctx.content_rect().size()
                        );
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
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
    let primary = output.join("Close.cabinet.json");
    let mut project = defaults::legacy_project();
    project.name = "Kitchen with a long project name for Close and recent reopening".into();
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
    let mut app = DesktopApp::new();
    let choice = primary.clone();
    app.set_open_picker(Box::new(move || Some(choice.clone())));
    eframe::run_native(
        "SawDraft · Close audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                output,
                primary,
                pending: vec![],
                step: 0,
                frames: 0,
                capture_requested: false,
                cycle: 0,
            }))
        }),
    )
}
