//! Native pointer/scroll evidence for issue #90. No test mutation hooks.
#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Modifiers, PointerButton, Vec2};
use sawdraft::{defaults, measure::Length, model::*, ui::DesignerApp};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("300");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    let mut material = p.material("ply14").unwrap().clone();
    material.id = "walnut-ply14".into();
    material.name = "Quarter inch walnut finish sheet".into();
    material.nominal = "1/4".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    p.materials.push(material);
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    stock.id = "walnut-offer".into();
    stock.material_id = "walnut-ply14".into();
    stock.existing = false;
    stock.available = None;
    stock.price_cents = Some(5000);
    p.stocks.push(stock);
    let mut run = Run::new("Finish review wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("240");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    for (id, offset) in [("a", "12"), ("b", "72")] {
        let mut c = Cabinet::preset(
            CabinetKind::Upper,
            &format!(
                "{id} walnut library cabinet with a deliberately long physical owner name and supplier description"
            ),
        );
        c.id = id.into();
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.offset = n(offset);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.surfaces.back = Surface::FinishedCarcass;
        c.finish_panels = None;
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = None; // A pre-feature project, not an already enabled draft.
    p
}

#[derive(Debug)]
enum Action {
    Click(String),
    Reveal(String),
    Capture(String),
    Unchanged,
    Accepted,
}
struct Audit {
    app: DesignerApp,
    before: Project,
    output: PathBuf,
    scenario: &'static str,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
    size: Vec2,
    clock: Arc<AtomicU64>,
    path: PathBuf,
}
impl Audit {
    fn scroll(&mut self, delta: f32) {
        let r = self.app.widget_rects["finish.review.viewport"];
        self.events.extend([
            Event::PointerMoved(r.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., delta),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    fn reveal(&mut self, key: &str) -> bool {
        // Let native smooth scrolling settle before measuring or sending another wheel event.
        if !self.frames.is_multiple_of(12) {
            return false;
        }
        let Some(&r) = self.app.widget_rects.get(key) else {
            return false;
        };
        let v = self.app.widget_rects["finish.review.viewport"]
            .intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size));
        // Keep the whole compact started-work summary in the capture. For a
        // larger region (e.g. all validation issues), reveal its center and let
        // the user scroll through the rest, as in the actual-input tests.
        let visible = if key == "finish.review.impacts" && r.height() < v.height() - 2. {
            r.top() >= v.top() - 1. && r.bottom() <= v.bottom() + 1.
        } else {
            v.contains(r.center())
        };
        if visible {
            true
        } else {
            self.scroll((v.center().y - r.center().y).clamp(-120., 120.));
            false
        }
    }
    fn click(&mut self, key: &str) -> bool {
        if key.starts_with("finish.review.replace.") && !self.reveal(key) {
            return false;
        }
        let Some(&r) = self.app.widget_rects.get(key) else {
            return false;
        };
        self.events.push(Event::PointerMoved(r.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: r.center(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }
    fn capture(&mut self, ctx: &egui::Context, name: &str) -> bool {
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            image::RgbaImage::from_raw(
                image.size[0] as u32,
                image.size[1] as u32,
                image.pixels.iter().flat_map(|p| p.to_array()).collect(),
            )
            .unwrap()
            .save(self.output.join(self.scenario).join(format!("{name}.png")))
            .unwrap();
            self.screenshot = false;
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
    fn raw_input_hook(&mut self, _: &egui::Context, i: &mut egui::RawInput) {
        i.events.append(&mut self.events);
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.clock.fetch_add(2000, Ordering::SeqCst);
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if self.frames < 12 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native finish review {} {}x{}",
                self.scenario, self.size.x, self.size.y
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let done = match &action {
            Action::Click(key) => self.click(key),
            Action::Reveal(key) => self.reveal(key),
            Action::Capture(name) => self.capture(ctx, name),
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.before);
                assert_eq!(
                    sawdraft::persistence::load_project(&self.path).unwrap(),
                    self.before
                );
                true
            }
            Action::Accepted => {
                let p = self.app.session.project();
                assert!(p.finish_panels.as_ref().unwrap().enabled);
                assert_eq!(p.revision, self.before.revision + 1);
                for id in ["a", "b"] {
                    let c = p.cabinet(id).unwrap().2;
                    let old = self.before.cabinet(id).unwrap().2;
                    assert_eq!(
                        (c.width, c.offset, c.depth, c.height),
                        (old.width, old.offset, old.depth, old.height)
                    );
                    for face in ["left", "right"] {
                        assert_eq!(
                            self.app
                                .session
                                .design()
                                .parts
                                .iter()
                                .filter(|part| part.id == format!("{id}/finish-{face}"))
                                .count(),
                            1
                        );
                    }
                }
                // Autosave writes on a worker. Continue polling real frames until
                // it publishes this revision; a fixed frame delay races that worker.
                // The action's bounded stall guard still fails if saving never finishes.
                &sawdraft::persistence::load_project(&self.path).unwrap() == p
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 900, "stalled {action:?}");
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let w: f32 = args[1].parse().unwrap();
    let h: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    let scenario = match args.get(4).map(String::as_str).unwrap_or("legacy") {
        "legacy" => "legacy",
        "long" => "long",
        "blocked" => "blocked",
        _ => panic!("unknown scenario"),
    };
    std::fs::create_dir_all(output.join(scenario)).unwrap();
    let mut p = fixture();
    if scenario == "legacy" {
        p.cabinet_mut("a").unwrap().surfaces.left = Surface::DecorativePanel;
        p.cabinet_mut("a").unwrap().surfaces.panel_material = Some("ply14".into());
    }
    if scenario == "blocked" {
        p.rooms[0].runs[0].length = n("102 1/8");
    }
    if scenario == "long" {
        let template = p.cabinet("b").unwrap().2.clone();
        p.rooms[0].width = n("1200");
        p.rooms[0].runs[0].length = n("1200");
        for i in 2..14 {
            let mut c = template.clone();
            c.id = format!("owner-{i}");
            c.name = format!(
                "Physical cabinet {i} with a long supplier description for the walnut library installation"
            );
            c.offset = n("12") + n("60") * i;
            c.sections = Cabinet::preset(CabinetKind::Upper, "Open bay").sections;
            c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
            p.rooms[0].runs[0].cabinets.push(c);
        }
    }
    let path = output.join(scenario).join("project.json");
    // Always start from the named fixture, even when refreshing an existing audit.
    let mut app = DesignerApp::new(p, None);
    if scenario == "legacy" {
        for id in ["a/end-left", "a/end-left/trim-top", "a/frame-left"] {
            app.session.record_part_quantities(id, 1, 0).unwrap();
        }
    } else if scenario == "blocked" {
        app.session
            .record_part_quantities("b/frame-right", 1, 0)
            .unwrap();
    }
    app.session.save_as(&path).unwrap();
    let before = app.session.project().clone();
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.set_autosave_clock(Box::new(move || {
        Duration::from_millis(now.load(Ordering::SeqCst))
    }));
    let mut actions = VecDeque::from([
        Action::Click("finish.review.open".into()),
        Action::Capture("initial".into()),
    ]);
    match scenario {
        "legacy" => actions.extend([
            Action::Reveal("finish.review.replace.a.left".into()),
            Action::Capture("existing-treatment".into()),
            Action::Click("finish.review.replace.a.left".into()),
            Action::Reveal("finish.review.impacts".into()),
            Action::Capture("replacement-impacts".into()),
            Action::Unchanged,
            Action::Click("preview.cancel".into()),
            Action::Unchanged,
            Action::Click("finish.review.open".into()),
            Action::Reveal("finish.review.replace.a.left".into()),
            Action::Click("finish.review.replace.a.left".into()),
            Action::Click("preview.apply".into()),
            Action::Accepted,
            Action::Capture("accepted".into()),
            Action::Click("finish.review.open".into()),
            Action::Reveal("finish.review.row.a.cabinet.left".into()),
            Action::Capture("reopened".into()),
            Action::Click("preview.cancel".into()),
            Action::Accepted,
        ]),
        "blocked" => actions.extend([
            Action::Reveal("finish.review.errors".into()),
            Action::Capture("wall-fit".into()),
            Action::Reveal("finish.review.impacts".into()),
            Action::Capture("started-work".into()),
            Action::Click("preview.apply".into()),
            Action::Unchanged,
            Action::Click("preview.cancel".into()),
            Action::Unchanged,
        ]),
        "long" => actions.extend([
            Action::Reveal("finish.review.row.owner-13.cabinet.left".into()),
            Action::Capture("last-owner".into()),
            Action::Unchanged,
            Action::Click("preview.cancel".into()),
            Action::Unchanged,
            Action::Click("finish.review.open".into()),
            Action::Capture("reopened-draft".into()),
            Action::Click("preview.apply".into()),
            Action::Accepted,
            Action::Capture("accepted".into()),
            Action::Click("finish.review.open".into()),
            Action::Reveal("finish.review.row.owner-13.cabinet.left".into()),
            Action::Capture("reopened-accepted".into()),
            Action::Click("preview.cancel".into()),
            Action::Accepted,
        ]),
        _ => unreachable!(),
    }
    eframe::run_native(
        "SawDraft finish review audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([w, h]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                before,
                output,
                scenario,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
                size: Vec2::new(w, h),
                clock,
                path,
            }))
        }),
    )
}
