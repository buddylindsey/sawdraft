//! Native named New walkthrough. Run with isolated XDG preferences.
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
                self.click(ctx, "new");
                self.advance();
            }
            7 => {
                if self.app.widget_rects.contains_key("new.create") {
                    assert_eq!(
                        persistence::load_project(&self.primary)
                            .unwrap()
                            .cabinet("base")
                            .unwrap()
                            .2
                            .width,
                        Length::whole(42)
                    );
                    self.click(ctx, "new.name");
                    self.advance();
                }
            }
            8 => {
                self.pending.push(Event::Text(
                    "Kitchen alternate with a long project name".into(),
                ));
                self.advance();
            }
            9 => {
                self.click(ctx, "new.browse");
                self.advance();
            }
            10 => {
                for key in [
                    "new.name",
                    "new.folder",
                    "new.browse",
                    "new.create",
                    "new.cancel",
                ] {
                    assert!(ctx.content_rect().contains_rect(self.app.widget_rects[key]));
                }
                if self.capture(ctx, "named-form") {
                    self.advance();
                }
            }
            11 => {
                self.click(ctx, "new.create");
                self.advance();
            }
            12 => {
                assert_eq!(
                    self.app.editor().unwrap().session.path.as_ref(),
                    Some(&self.primary)
                );
                if self.capture(ctx, "publication-error") {
                    self.advance();
                }
            }
            13 => {
                self.click(ctx, "new.create");
                self.advance();
            }
            14 => {
                let editor = self.app.editor().unwrap();
                assert_eq!(
                    editor.session.project().name,
                    "Kitchen alternate with a long project name"
                );
                assert!(!editor.session.can_undo());
                assert_eq!(
                    persistence::load_project(editor.session.path.as_ref().unwrap()).unwrap(),
                    *editor.session.project()
                );
                if self.capture(ctx, "created") {
                    println!(
                        "PASS native named New and publication retry at {:?}",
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
    let folder = output.clone();
    app.set_new_folder_picker(Box::new(move |_| Some(folder.clone())));
    let mut fail = true;
    app.set_new_project_publisher(Box::new(move |project, path| {
        if fail {
            fail = false;
            Err("Injected publication failure. Try Create project again.".into())
        } else {
            persistence::save_project(project, path)
        }
    }));
    eframe::run_native(
        "SawDraft · New audit",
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
