//! Native welcome/Open inspection for issue #32; use isolated XDG preferences.
use eframe::egui::{self, Event, Modifiers, PointerButton};
use sawdraft::{
    application::Session, defaults, measure::Length, model::*, persistence, ui::DesktopApp,
};
use std::path::PathBuf;

struct Audit {
    app: DesktopApp,
    output: PathBuf,
    primary: PathBuf,
    bytes: Vec<u8>,
    recovery: Vec<u8>,
    pending: Vec<Event>,
    frames: usize,
    captured_welcome: bool,
    requested: bool,
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.pending);
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.app.show(ctx);
        self.frames += 1;
        assert!(
            !self
                .app
                .widget_rects
                .keys()
                .any(|key| key.starts_with("recovery."))
        );
        if let Some(editor) = self.app.editor() {
            assert_eq!(
                editor.session.project().cabinet("base").unwrap().2.width,
                Length::whole(36)
            );
            assert!(!editor.session.dirty);
        }
        let capture = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let Event::Screenshot { image, .. } = event {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = capture {
            let label = if self.captured_welcome {
                "editor"
            } else {
                "welcome"
            };
            let bytes = image.pixels.iter().flat_map(|p| p.to_array()).collect();
            image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
                .unwrap()
                .save(self.output.join(format!("{label}.png")))
                .unwrap();
            assert_eq!(std::fs::read(&self.primary).unwrap(), self.bytes);
            assert_eq!(
                std::fs::read(persistence::recovery_path(&self.primary)).unwrap(),
                self.recovery
            );
            if self.captured_welcome {
                assert!(self.app.editor().is_some());
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.captured_welcome = true;
                self.frames = 0;
                self.requested = false;
                let pos = self.app.widget_rects["welcome.open"].center();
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
        } else if self.frames > 15 && !self.requested {
            assert!(!self.captured_welcome || self.app.editor().is_some());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            self.requested = true;
        }
        assert!(self.frames < 300, "Native capture timed out");
        ctx.request_repaint();
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let primary = output.join("Primary.cabinet.json");
    let mut project = defaults::legacy_project();
    project.name = "Primary kitchen".into();
    let mut run = Run::new("North wall", RunKind::Wall);
    run.length = Length::whole(120);
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Base");
    cabinet.id = "base".into();
    cabinet.width = Length::whole(36);
    run.cabinets.push(cabinet);
    project.rooms[0].runs = vec![run];
    let mut session = Session::new(project);
    session.save_as(&primary).unwrap();
    let mut recovery = session.project().clone();
    drop(session);
    recovery.cabinet_mut("base").unwrap().width = Length::whole(42);
    persistence::save_recovery(&recovery, &primary).unwrap();
    let bytes = std::fs::read(&primary).unwrap();
    let recovery = std::fs::read(persistence::recovery_path(&primary)).unwrap();
    let mut app = DesktopApp::new();
    let choice = primary.clone();
    app.set_open_picker(Box::new(move || Some(choice.clone())));
    eframe::run_native(
        "SawDraft · routine Open audit",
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
                bytes,
                recovery,
                pending: vec![],
                frames: 0,
                captured_welcome: false,
                requested: false,
            }))
        }),
    )
}
