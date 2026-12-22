//! Native recent-picker captures. Use isolated XDG_STATE_HOME and XDG_CONFIG_HOME.
//! Usage: <output directory> <width> <height> <empty|welcome|menu|menu-empty>.
#[cfg(feature = "gui")]
fn main() -> eframe::Result {
    use eframe::egui::{self, Event, Modifiers, PointerButton};
    use sawdraft::{
        application::Session,
        defaults, persistence,
        ui::{DesignerApp, DesktopApp},
    };
    use std::{path::PathBuf, time::Duration};
    struct Audit {
        desktop: DesktopApp,
        menu: Option<DesignerApp>,
        output: PathBuf,
        frames: usize,
        pending: Vec<Event>,
        captures: usize,
        empty: bool,
    }
    impl eframe::App for Audit {
        fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
            input.events.append(&mut self.pending);
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            self.frames += 1;
            assert!(self.frames < 200, "native screenshot timed out");
            let is_menu = self.menu.is_some();
            let rects = if let Some(menu) = &mut self.menu {
                menu.show(ctx);
                &menu.widget_rects
            } else {
                self.desktop.show(ctx);
                &self.desktop.widget_rects
            };
            if is_menu && (self.frames == 5 || self.frames == 6) {
                let pos = rects["file.menu"].center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: self.frames == 5,
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
            if self.frames == 20 || (!self.empty && self.frames == 80) {
                for key in if is_menu {
                    ["new", "open"]
                } else {
                    ["welcome.new", "welcome.open"]
                } {
                    assert!(ctx.content_rect().contains_rect(rects[key]));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            if !self.empty && (30..65).contains(&self.frames) {
                let prefix = if is_menu { "file" } else { "welcome" };
                let first = rects[&format!("{prefix}.recent.0")];
                // Keep the pointer inside the list viewport after rows scroll away.
                let y = 430.;
                self.pending = vec![
                    Event::PointerMoved(egui::pos2(first.center().x, y)),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., -100.),
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                let name = if self.captures == 0 { "top" } else { "bottom" };
                image::save_buffer(
                    self.output.join(format!("{name}.png")),
                    &bytes,
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                self.captures += 1;
                if self.empty || self.captures == 2 {
                    println!("PASS native captures and accessible New/Open controls");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(20));
        }
    }
    let args: Vec<_> = std::env::args().collect();
    let output = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&output).unwrap();
    let output = output.canonicalize().unwrap();
    let width: f32 = args[2].parse().unwrap();
    let height: f32 = args[3].parse().unwrap();
    let empty = args[4].contains("empty");
    let history = persistence::unsaved_project_path().with_file_name("recent-projects.json");
    std::fs::create_dir_all(history.parent().unwrap()).unwrap();
    let mut rows = Vec::new();
    if !empty {
        for i in 0..12 {
            let folder = output.join(format!("house-{i:02}-with-a-long-distinguishing-folder-name/nested-renovation-documents-and-cabinet-designs-{i:02}"));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("Kitchen.cabinet.json");
            let mut project = defaults::empty_project();
            project.name =
                format!("Project-{i:02} Kitchen renovation with a long descriptive project name");
            let name = project.name.clone();
            Session::new(project).save_as(&path).unwrap();
            rows.push(serde_json::json!({"path":path,"name":name,"opened":1735732800_u64-i*86400}));
        }
    }
    std::fs::write(&history, serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
    let menu = if args[4].starts_with("menu") {
        let mut app = DesignerApp::new(defaults::empty_project(), None);
        app.enable_recent_projects(history);
        Some(app)
    } else {
        None
    };
    eframe::run_native(
        "Recent projects audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                desktop: DesktopApp::new(),
                menu,
                output,
                frames: 0,
                pending: vec![],
                captures: 0,
                empty,
            }))
        }),
    )
}
#[cfg(not(feature = "gui"))]
fn main() {}
