//! Native captures for project navigation, room sizing and microwave upper insertion.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
use sawdraft::{
    application::Session, defaults, export, measure::Length, model::*, planning, ui::DesignerApp,
};
use std::{collections::VecDeque, path::PathBuf};
enum Step {
    Click(String),
    Escape,
    Capture(&'static str),
}
struct Audit {
    app: DesignerApp,
    output: PathBuf,
    steps: VecDeque<Step>,
    events: Vec<Event>,
    frames: usize,
    requested: bool,
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.app.show(ctx);
        self.frames += 1;
        ctx.request_repaint_after(std::time::Duration::from_millis(20));
        if self.frames < 10 {
            return;
        }
        assert!(self.frames < 500, "native action did not complete");
        let Some(step) = self.steps.front() else {
            export::export_all(
                &self.app.session.report_source(),
                &self.output.join("print"),
            )
            .unwrap();
            println!("PASS: native project/menu/wall/microwave captures and PDF export");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        match step {
            Step::Click(key) => {
                let r = *self
                    .app
                    .widget_rects
                    .get(key)
                    .unwrap_or_else(|| panic!("missing {key}"));
                assert!(ctx.content_rect().contains_rect(r), "clipped {key}: {r:?}");
                self.events.push(Event::PointerMoved(r.center()));
                for pressed in [true, false] {
                    self.events.push(Event::PointerButton {
                        pos: r.center(),
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
            Step::Escape => {
                for pressed in [true, false] {
                    self.events.push(Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
            Step::Capture(name) => {
                let image = ctx.input(|i| {
                    i.events.iter().find_map(|e| {
                        if let Event::Screenshot { image, .. } = e {
                            Some(image.clone())
                        } else {
                            None
                        }
                    })
                });
                if let Some(image) = image {
                    image::RgbaImage::from_raw(
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image.pixels.iter().flat_map(|p| p.to_array()).collect(),
                    )
                    .unwrap()
                    .save(self.output.join(format!("{name}.png")))
                    .unwrap();
                } else {
                    if !self.requested {
                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::Screenshot(Default::default()),
                        );
                        self.requested = true;
                    }
                    return;
                }
            }
        }
        self.steps.pop_front();
        self.frames = 0;
        self.requested = false;
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let mut p = defaults::legacy_project();
    p.name = "Our house cabinets".into();
    p.rooms[0].width = Length::whole(144);
    p.rooms[0].depth = Length::whole(108);
    let mut run = Run::new("Kitchen east wall", RunKind::Wall);
    run.length = Length::whole(120);
    run.id = "wall".into();
    for (i, name) in ["Microwave cabinet", "Upper cabinet"].iter().enumerate() {
        let mut c = Cabinet::preset(CabinetKind::Upper, name);
        c.id = format!("upper-{i}");
        c.profile_id = p.profiles[0].id.clone();
        c.height = Length::whole(54);
        c.mount_height = Length::whole(54);
        c.width = Length::whole(30);
        c.offset = Length::whole(i as i64 * 30);
        if i == 0 {
            planning::microwave_upper(&mut c, p.profiles[0].frame_width);
        }
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    let folder = output
        .join("A long folder name for testing file navigation/House renovation/Kitchen cabinets");
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("Our house.cabinet");
    let mut saved = Session::new(p.clone());
    saved.save_as(&path).unwrap();
    drop(saved);
    let mut app = DesignerApp::new(p, Some(path));
    app.enable_recent_projects(output.join("recents.json"));
    let mut steps = VecDeque::new();
    steps.push_back(Step::Capture("elevation"));
    steps.push_back(Step::Click("file.menu".into()));
    steps.push_back(Step::Capture("project-menu"));
    steps.push_back(Step::Escape);
    steps.push_back(Step::Click("space.menu".into()));
    steps.push_back(Step::Click("space.run_details".into()));
    steps.push_back(Step::Capture("wall-settings"));
    steps.push_back(Step::Click("drawing.upper-0".into()));
    steps.push_back(Step::Capture("microwave-details"));
    steps.push_back(Step::Click("design.add".into()));
    steps.push_back(Step::Click("insert.band.upper".into()));
    steps.push_back(Step::Click("insert.choice.MicrowaveUpper".into()));
    steps.push_back(Step::Capture("add-microwave"));
    steps.push_back(Step::Click("insert.cancel".into()));
    eframe::run_native(
        "SawDraft usability audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                output,
                steps,
                events: vec![],
                frames: 0,
                requested: false,
            }))
        }),
    )
}
