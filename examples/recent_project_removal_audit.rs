//! Native removal/error captures. Use isolated XDG_STATE_HOME and XDG_CONFIG_HOME.
//! Usage: <output directory> <width> <height> <welcome|menu> <list|missing|malformed|unreadable>.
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
        failure: bool,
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
            if self.failure && (self.frames == 10 || self.frames == 11) {
                let key = if is_menu {
                    "file.recent.0"
                } else {
                    "welcome.recent.0"
                };
                let pos = rects[key].center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: self.frames == 10,
                        modifiers: Modifiers::NONE,
                    },
                ];
            }
            if self.frames == 25 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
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
                if self.captures == 1 {
                    println!("PASS native state capture");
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
    let kind = &args[5];
    let history = persistence::unsaved_project_path().with_file_name("recent-projects.json");
    std::fs::create_dir_all(history.parent().unwrap()).unwrap();
    let path = output.join("Kitchen.cabinet.json");
    if kind != "missing" {
        let mut project = defaults::empty_project();
        project.name = "Kitchen".into();
        Session::new(project).save_as(&path).unwrap();
        if kind == "malformed" {
            std::fs::write(&path, b"{broken JSON").unwrap();
        }
        #[cfg(unix)]
        if kind == "unreadable" {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o0)).unwrap();
        }
    }
    let rows = vec![serde_json::json!({"path":path,"name":"Kitchen","opened":1735732800_u64})];
    std::fs::write(&history, serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
    let failure = kind != "list";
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
                failure,
            }))
        }),
    )
}
#[cfg(not(feature = "gui"))]
fn main() {}
