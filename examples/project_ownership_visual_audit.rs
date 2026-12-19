//! Native ownership-flow audit. Run with GUI enabled: <output-dir> <width> <height>.
//! Write command.json with {"id":1,"action":"open"}, "click" plus "key",
//! "capture" plus "name", or "close". State and control rectangles go to state.json.
//! The copy button opens the real native file picker; operate it on the same display.
#[cfg(feature = "gui")]
mod native {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use sawdraft::{application::Session, defaults, persistence, ui::DesignerApp};
    use std::path::PathBuf;
    struct Audit {
        app: DesignerApp,
        owner: Session,
        source: PathBuf,
        original: Vec<u8>,
        output: PathBuf,
        command: u64,
        pending: Vec<Event>,
        capture: Option<PathBuf>,
    }
    impl eframe::App for Audit {
        fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
            input.events.append(&mut self.pending);
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            self.app.show(ctx);
            assert_eq!(std::fs::read(&self.source).unwrap(), self.original);
            assert!(
                Session::new(defaults::empty_project())
                    .open(&self.source)
                    .is_err()
            );
            assert_ne!(
                self.owner.project().name,
                persistence::load_project(&self.source).unwrap().name
            );
            let state = serde_json::json!({
                "command": self.command,
                "name": self.app.session.project().name,
                "path": self.app.session.path,
                "controls": self.app.widget_rects.iter().map(|(key, rect)| (key.clone(),
                    serde_json::json!([rect.center().x, rect.center().y]))).collect::<serde_json::Map<_,_>>()
            });
            std::fs::write(
                self.output.join("state.json"),
                serde_json::to_vec_pretty(&state).unwrap(),
            )
            .unwrap();
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    self.capture.take().unwrap(),
                    &bytes,
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
            }
            if let Ok(data) = std::fs::read(self.output.join("command.json")) {
                let cmd: serde_json::Value = serde_json::from_slice(&data).unwrap();
                let id = cmd["id"].as_u64().unwrap();
                if id > self.command {
                    self.command = id;
                    match cmd["action"].as_str().unwrap() {
                        "export" => {
                            let id = self
                                .app
                                .session
                                .project()
                                .rooms
                                .iter()
                                .flat_map(|r| &r.runs)
                                .flat_map(|r| &r.cabinets)
                                .next()
                                .unwrap()
                                .id
                                .clone();
                            let destination = self.output.join(cmd["name"].as_str().unwrap());
                            self.app.export_cabinet(&id, &destination);
                        }
                        "open" => self.app.queue_open_project(self.source.clone()),
                        "click" => {
                            let pos = self.app.widget_rects[cmd["key"].as_str().unwrap()].center();
                            self.pending = vec![
                                Event::PointerMoved(pos),
                                Event::PointerButton {
                                    pos,
                                    button: PointerButton::Primary,
                                    pressed: true,
                                    modifiers: Modifiers::NONE,
                                },
                                Event::PointerButton {
                                    pos,
                                    button: PointerButton::Primary,
                                    pressed: false,
                                    modifiers: Modifiers::NONE,
                                },
                            ];
                        }
                        "capture" => {
                            self.capture = Some(
                                self.output
                                    .join(format!("{}.png", cmd["name"].as_str().unwrap())),
                            );
                            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                                Default::default(),
                            ));
                        }
                        "close" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        _ => panic!("Unknown command"),
                    }
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    pub fn run() -> eframe::Result {
        let args: Vec<_> = std::env::args().collect();
        let output = PathBuf::from(&args[1]).canonicalize().unwrap();
        let width: f32 = args[2].parse().unwrap();
        let height: f32 = args[3].parse().unwrap();
        let source = output.join("Original.cabinet.json");
        let mut project = defaults::empty_project();
        project.name = "Original saved workshop".into();
        let mut owner = Session::new(project.clone());
        owner.save_as(&source).unwrap();
        let original = std::fs::read(&source).unwrap();
        project.name = "Unflushed edits in owning window".into();
        owner.apply(owner.preview_project(project)).unwrap();
        let export_mode = args.get(4).is_some_and(|a| a == "export");
        let mut current = if export_mode {
            defaults::demo_project()
        } else {
            defaults::empty_project()
        };
        current.name = "Current independent project".into();
        let mut app = DesignerApp::new(current, None);
        app.session
            .save_as(&output.join("Current.cabinet.json"))
            .unwrap();
        Session::new(defaults::demo_project())
            .save_as(&output.join("Existing.cabinet.json"))
            .unwrap();
        if !export_mode {
            app.queue_open_project(source.clone());
        }
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        };
        eframe::run_native(
            "SawDraft ownership audit",
            options,
            Box::new(move |_| {
                Ok(Box::new(Audit {
                    app,
                    owner,
                    source,
                    original,
                    output,
                    command: 0,
                    pending: vec![],
                    capture: None,
                }))
            }),
        )
    }
}
#[cfg(feature = "gui")]
fn main() -> eframe::Result {
    native::run()
}
#[cfg(not(feature = "gui"))]
fn main() {
    panic!("This audit requires --features gui");
}
