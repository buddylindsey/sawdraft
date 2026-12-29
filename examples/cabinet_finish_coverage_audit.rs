//! Native Glow actual-input coverage walkthrough for issue 91.
#[path = "../tests/support/type_plywood.rs"]
mod logical;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{
    application::Session, defaults, layout, measure::Length, model::*, persistence, ui::DesignerApp,
};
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
    let material = p.materials.iter_mut().find(|m| m.id == "ply14").unwrap();
    material.nominal = "1/4".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    let mut run = Run::new("Coverage input wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("240");
    run.fitting_allowance = Length::ZERO;
    run.auto_upper_height = false;
    run.platform.enabled = false;
    for (id, x) in [("a", "12"), ("b", "42")] {
        let mut c = Cabinet::preset(
            CabinetKind::Upper,
            &format!(
                "{id} library cabinet with a deliberately long supplier description and physical owner label"
            ),
        );
        c.id = id.into();
        c.offset = n(x);
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.surfaces.back = Surface::Unfinished;
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: n("1/8"),
    });
    p
}
#[derive(Debug)]
enum Action {
    Click(String),
    Reveal(String),
    Capture(String),
    Text(String),
    Tab,
    Checkpoint,
    Unchanged,
    Skin(String, String, bool, bool),
    Base(bool),
    Load(String),
    Started,
    Undo,
    Redo,
    Reopen,
}
struct Audit {
    app: DesignerApp,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    output: PathBuf,
    path: PathBuf,
    frames: usize,
    screenshot: bool,
    accepted: Project,
    bytes: Vec<u8>,
    clock: Arc<AtomicU64>,
    ticks: usize,
}
impl Audit {
    fn reveal(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let Some(&r) = self.app.widget_rects.get(key) else {
            return false;
        };
        if key.starts_with("details.") || key.starts_with("cabinet.") {
            let v = self.app.widget_rects["details.viewport"];
            if !(if r.height() < v.height() - 8. {
                v.expand(1.).contains_rect(r)
            } else {
                v.contains(r.center())
            }) {
                self.events.extend([
                    Event::PointerMoved(v.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., if r.center().y < v.top() { 140. } else { -140. }),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                self.frames = 0;
                return false;
            }
            assert!(
                r.left() >= v.left() - 1. && r.right() <= v.right() + 1.,
                "clipped {key}: {r:?} in {v:?}"
            );
        }
        assert!(ctx.content_rect().contains(r.center()), "offscreen {key}");
        true
    }
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        if !self.reveal(ctx, key) {
            return false;
        }
        let pos = self.app.widget_rects[key].center();
        self.events.push(Event::PointerMoved(pos));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }
    fn capture(&mut self, ctx: &egui::Context, name: &str) -> bool {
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
    fn load(&mut self, kind: &str) {
        let mut p = fixture();
        if kind != "touching" {
            p.cabinet_mut("b").unwrap().offset = n("90");
        }
        let mut selected = "a".to_owned();
        if ["base", "disabled", "missing"].contains(&kind) {
            p.cabinet_mut("a").unwrap().kind = CabinetKind::Base;
            p.rooms[0].runs[0].platform.enabled = true;
            layout::materialize_platforms(&mut p);
            if kind == "disabled" {
                p.rooms[0].runs[0].platform_spans.as_mut().unwrap()[0]
                    .platform
                    .enabled = false;
            }
            if kind == "missing" {
                p.rooms[0].runs[0].platform_spans = Some(vec![]);
            }
        }
        if kind == "spare" {
            p.rooms[0].runs[0].cabinets.retain(|c| c.id == "a");
            p.rooms[0].runs[0].length = n("42 1/8");
            p.cabinet_mut("a").unwrap().finish_panels = Some(CabinetFinishPanels {
                faces: FinishPanelFaces {
                    right: FinishFaceMode::LeaveUncovered,
                    ..Default::default()
                },
                ..Default::default()
            });
        }
        if kind == "member" {
            let f = logical::fixture();
            let enabled = p.finish_panels;
            p = f.project;
            p.finish_panels = enabled;
            selected = logical::modules(&p, &f.floor)
                .into_iter()
                .find(|id| *id != f.floor)
                .unwrap();
            for c in p
                .rooms
                .iter_mut()
                .flat_map(|r| &mut r.runs)
                .flat_map(|r| &mut r.cabinets)
            {
                c.finish_panels = Some(CabinetFinishPanels {
                    faces: FinishPanelFaces {
                        left: FinishFaceMode::LeaveUncovered,
                        right: FinishFaceMode::LeaveUncovered,
                        back: FinishFaceMode::LeaveUncovered,
                    },
                    base_faces: FinishBaseFaces {
                        front: FinishFaceMode::LeaveUncovered,
                        left: FinishFaceMode::LeaveUncovered,
                        right: FinishFaceMode::LeaveUncovered,
                        back: FinishFaceMode::LeaveUncovered,
                    },
                    ..Default::default()
                });
            }
        }
        self.app = DesignerApp::new(p, None);
        self.app.session.save_as(&self.path).unwrap();
        let clock = self.clock.clone();
        self.app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(clock.load(Ordering::SeqCst))
        }));
        self.app.set_view_for_capture("elevation");
        // Physical module selection follows the established material-audit seam.
        self.app.cabinet_id = Some(selected.clone());
        self.app.selected = selected;
        self.accepted = self.app.session.project().clone();
        self.bytes = std::fs::read(&self.path).unwrap();
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
        input.modifiers = input
            .events
            .iter()
            .find_map(|e| {
                if let Event::Key { modifiers, .. } = e {
                    Some(*modifiers)
                } else {
                    None
                }
            })
            .unwrap_or_default();
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        self.ticks += 1;
        assert!(self.ticks < 45000, "native walkthrough stalled");
        if self.frames < 12 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native finish coverage: inputs, accepted-state assertions, persistence and screenshots {:?}",
                ctx.content_rect().size()
            );
            std::process::exit(0);
        };
        eprintln!("Native action: {action:?}");
        let done = match &action {
            Action::Click(key) => self.click(ctx, key),
            Action::Reveal(key) => self.reveal(ctx, key),
            Action::Capture(name) => self.capture(ctx, name),
            Action::Text(value) => {
                self.events.extend([
                    Event::Key {
                        key: Key::A,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers {
                            ctrl: true,
                            command: true,
                            ..Modifiers::NONE
                        },
                    },
                    Event::Text(value.clone()),
                ]);
                true
            }
            Action::Tab => {
                self.events.push(Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
                true
            }
            Action::Checkpoint => {
                self.clock.fetch_add(2000, Ordering::SeqCst);
                if persistence::load_project(&self.path).unwrap() != *self.app.session.project() {
                    false
                } else {
                    self.accepted = self.app.session.project().clone();
                    self.bytes = std::fs::read(&self.path).unwrap();
                    true
                }
            }
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.accepted);
                assert_eq!(std::fs::read(&self.path).unwrap(), self.bytes);
                true
            }
            Action::Skin(owner, face, base, present) => {
                let id = if *base {
                    format!("{owner}/platform/{owner}/finish-{face}")
                } else {
                    format!("{owner}/finish-{face}")
                };
                assert_eq!(
                    self.app
                        .session
                        .design()
                        .parts
                        .iter()
                        .filter(|p| p.id == id)
                        .count(),
                    usize::from(*present),
                    "{id}"
                );
                true
            }
            Action::Base(expected) => {
                assert_eq!(
                    self.app
                        .widget_rects
                        .contains_key("details.finish.base.front.cover"),
                    *expected
                );
                true
            }
            Action::Load(kind) => {
                self.load(kind);
                true
            }
            Action::Started => {
                self.app
                    .session
                    .record_part_quantities("a/finish-left", 1, 0)
                    .unwrap();
                self.app.session.save_as(&self.path).unwrap();
                self.accepted = self.app.session.project().clone();
                self.bytes = std::fs::read(&self.path).unwrap();
                true
            }
            Action::Undo => {
                assert!(self.app.session.undo());
                true
            }
            Action::Redo => {
                assert!(self.app.session.redo());
                true
            }
            Action::Reopen => {
                let p = persistence::load_project(&self.path).unwrap();
                assert_eq!(&p, self.app.session.project());
                let session = Session::open_copy_owned(
                    &self.path,
                    &self
                        .output
                        .join(format!("reopened-{}.json", uuid::Uuid::new_v4())),
                    false,
                )
                .unwrap();
                assert_eq!(session.design().parts, self.app.session.design().parts);
                self.app.session = session;
                true
            }
        };
        if done {
            self.frames = 0;
        } else {
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, k: &str| a.push_back(Action::Click(k.into()));
    let capture = |a: &mut VecDeque<Action>, k: &str| a.push_back(Action::Capture(k.into()));
    let reveal = |a: &mut VecDeque<Action>, k: &str| a.push_back(Action::Reveal(k.into()));
    let skin = |a: &mut VecDeque<Action>, f: &str, base: bool, present: bool| {
        a.push_back(Action::Skin("a".into(), f.into(), base, present))
    };
    actions.push_back(Action::Load("touching".into()));
    click(&mut actions, "drawing.a");
    click(&mut actions, "details.finish.edit");
    actions.push_back(Action::Base(false));
    reveal(&mut actions, "details.finish.cabinet.left.cover");
    capture(&mut actions, "upper-auto");
    click(&mut actions, "details.finish.cabinet.right.cover");
    reveal(&mut actions, "details.finish.errors");
    capture(&mut actions, "contact-fit-error");
    reveal(&mut actions, "details.finish.apply");
    capture(&mut actions, "contact-fit-actions");
    click(&mut actions, "details.finish.apply");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "details.finish.cancel");
    // Move through actual Position text input.
    click(&mut actions, "drawing.b");
    click(&mut actions, "cabinet.more");
    click(&mut actions, "cabinet.offset");
    actions.push_back(Action::Text("60".into()));
    actions.push_back(Action::Tab);
    click(&mut actions, "drawing.a");
    click(&mut actions, "details.finish.edit");
    click(&mut actions, "details.finish.cabinet.right.cover");
    click(&mut actions, "details.finish.cabinet.left.uncovered");
    click(&mut actions, "details.finish.apply");
    skin(&mut actions, "right", false, true);
    skin(&mut actions, "left", false, false);
    actions.push_back(Action::Checkpoint);
    click(&mut actions, "drawing.b");
    click(&mut actions, "cabinet.offset");
    actions.push_back(Action::Text("84".into()));
    actions.push_back(Action::Tab);
    click(&mut actions, "drawing.a");
    click(&mut actions, "details.finish.edit");
    reveal(&mut actions, "details.finish.cabinet.left.effective");
    capture(&mut actions, "explicit-after-move");
    click(&mut actions, "details.finish.cabinet.right.auto");
    click(&mut actions, "details.finish.cabinet.left.auto");
    click(&mut actions, "details.finish.apply");
    click(&mut actions, "drawing.b");
    click(&mut actions, "cabinet.offset");
    actions.push_back(Action::Text("42".into()));
    actions.push_back(Action::Tab);
    skin(&mut actions, "right", false, false);
    skin(&mut actions, "left", false, true);
    actions.push_back(Action::Load("base".into()));
    click(&mut actions, "details.finish.edit");
    actions.push_back(Action::Base(true));
    for target in ["cabinet", "base"] {
        for face in if target == "cabinet" {
            vec!["back"]
        } else {
            vec!["front", "left", "right", "back"]
        } {
            let key = format!("details.finish.{target}.{face}.uncovered");
            click(&mut actions, &key);
            reveal(
                &mut actions,
                &format!("details.finish.{target}.{face}.effective"),
            );
            capture(&mut actions, &format!("{target}-{face}"));
        }
    }
    reveal(&mut actions, "details.finish.apply");
    capture(&mut actions, "base-actions");
    click(&mut actions, "details.finish.apply");
    for face in ["front", "left", "right", "back"] {
        click(&mut actions, "details.finish.edit");
        click(&mut actions, &format!("details.finish.base.{face}.cover"));
        click(&mut actions, "details.finish.apply");
        skin(&mut actions, face, true, true);
        click(&mut actions, "details.finish.edit");
        click(
            &mut actions,
            &format!("details.finish.base.{face}.uncovered"),
        );
        click(&mut actions, "details.finish.apply");
        skin(&mut actions, face, true, false);
    }
    actions.push_back(Action::Checkpoint);
    actions.push_back(Action::Reopen);
    for _ in 0..2 {
        click(&mut actions, "details.finish.edit");
        reveal(&mut actions, "details.finish.base.back.effective");
        click(&mut actions, "details.finish.cancel");
    }
    // A reopened session has its own save destination, so snapshot it for browsing checks.
    actions.push_back(Action::Load("disabled".into()));
    click(&mut actions, "details.finish.edit");
    actions.push_back(Action::Base(false));
    capture(&mut actions, "disabled-base");
    click(&mut actions, "details.finish.cancel");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Load("missing".into()));
    click(&mut actions, "details.finish.edit");
    actions.push_back(Action::Base(false));
    capture(&mut actions, "absent-span");
    click(&mut actions, "details.finish.cancel");
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Load("member".into()));
    click(&mut actions, "details.finish.edit");
    click(&mut actions, "details.finish.cabinet.back.cover");
    reveal(&mut actions, "details.finish.cabinet.back.effective");
    capture(&mut actions, "physical-member");
    click(&mut actions, "details.finish.apply");
    actions.push_back(Action::Checkpoint);
    actions.push_back(Action::Load("spare".into()));
    click(&mut actions, "details.finish.edit");
    click(&mut actions, "details.finish.cabinet.right.cover");
    reveal(&mut actions, "details.finish.errors");
    capture(&mut actions, "wall-spare-error");
    reveal(&mut actions, "details.finish.apply");
    capture(&mut actions, "wall-spare-actions");
    click(&mut actions, "details.finish.apply");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "details.finish.cancel");
    actions.push_back(Action::Started);
    click(&mut actions, "details.finish.edit");
    click(&mut actions, "details.finish.cabinet.left.uncovered");
    click(&mut actions, "details.finish.apply");
    capture(&mut actions, "started-work-review");
    click(&mut actions, "preview.cancel");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "details.finish.edit");
    click(&mut actions, "details.finish.cabinet.left.uncovered");
    click(&mut actions, "details.finish.apply");
    click(&mut actions, "preview.apply");
    skin(&mut actions, "left", false, false);
    actions.push_back(Action::Undo);
    skin(&mut actions, "left", false, true);
    actions.push_back(Action::Redo);
    skin(&mut actions, "left", false, false);
    actions.push_back(Action::Checkpoint);
    click(&mut actions, "destination.Plans");
    capture(&mut actions, "plans");
    click(&mut actions, "destination.Shopping");
    capture(&mut actions, "shopping");
    actions.push_back(Action::Unchanged);
    let app = DesignerApp::new(fixture(), None);
    let accepted = app.session.project().clone();
    eframe::run_native(
        "SawDraft finish coverage audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                actions,
                events: vec![],
                path: output.join("accepted.json"),
                output,
                frames: 0,
                screenshot: false,
                accepted,
                bytes: vec![],
                clock: Arc::new(AtomicU64::new(0)),
                ticks: 0,
            }))
        }),
    )
}
