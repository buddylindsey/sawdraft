//! Actual native fitted-finish evidence using the locked test's accepted fixture.
#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Modifiers, PointerButton, Vec2};
use sawdraft::{
    application::{ReportSource, Session},
    defaults, export,
    measure::Length,
    model::*,
    ui::DesignerApp,
};
use std::{collections::VecDeque, path::PathBuf, time::Duration};
fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn fixture(inset: &str) -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = n(inset);
    p.profiles[0].case_inset_right = n(inset);
    // Diagnostic colors distinguish accepted hardwood from case and finish stock.
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .appearance = Some(PlywoodAppearance {
        color: "#C04030".into(),
    });
    let mut material = p.material("ply14").unwrap().clone();
    material.id = "finish-stock".into();
    material.name =
        "Walnut finish plywood with a deliberately long supplier and product description".into();
    material.thickness = n("1/4");
    material.rough_thickness = n("1/4");
    material.nominal = "1/4".into();
    material.appearance = Some(PlywoodAppearance {
        color: "#3050C0".into(),
    });
    p.materials.push(material);
    let mut stock = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    stock.id = "finish-offer".into();
    stock.material_id = "finish-stock".into();
    stock.available = None;
    stock.existing = false;
    p.stocks.push(stock);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("finish-stock".into()),
        trim_allowance: n("1/8"),
    });
    let mut run = Run::new("Mixed materials and independent bases", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = true;
    run.platform.height = n("4");
    run.platform.setback = n("4");
    for (id, kind, offset) in [
        ("a", CabinetKind::Upper, "12"),
        ("b", CabinetKind::Base, "60"),
        ("c", CabinetKind::Base, "102"),
    ] {
        let mut c = Cabinet::preset(kind, &format!("{id} long named fitted walnut cabinet"));
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = if kind == CabinetKind::Upper {
            n("30")
        } else {
            n("34")
        };
        c.depth = n("24 3/4"); // 24 inch side + actual 3/4 face frame
        c.mount_height = if kind == CabinetKind::Upper {
            n("54")
        } else {
            Length::ZERO
        };
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p
}

fn accepted(inset: &str) -> ReportSource {
    let mut session = Session::new(fixture(inset));
    let before = session.project().clone();
    let mut next = before.clone();
    next.finish_panels.as_mut().unwrap().enabled = true;
    for id in ["a", "b", "c"] {
        let kick = if id == "a" {
            FinishFaceMode::LeaveUncovered
        } else {
            FinishFaceMode::Cover
        };
        next.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::Cover,
                back: FinishFaceMode::Cover,
            },
            base_faces: FinishBaseFaces {
                front: kick,
                left: kick,
                right: kick,
                back: kick,
            },
            ..Default::default()
        });
    }
    let preview = session.preview_project(next);
    assert_eq!(session.project(), &before);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    session.apply(preview).unwrap();
    session.report_source()
}

#[derive(Debug)]
enum Action {
    Click(String),
    Capture(String),
    Reveal(String),
    Scroll(f32),
    Check,
}
struct Audit {
    app: DesignerApp,
    source: ReportSource,
    output: PathBuf,
    scenario: &'static str,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
    size: Vec2,
}
impl Audit {
    fn scroll(&mut self, delta: f32) {
        let r = self.app.widget_rects["workshop.viewport"];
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
        let v = self.app.widget_rects["workshop.viewport"]
            .intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size));
        if v.shrink(3.).contains_rect(r) {
            true
        } else {
            self.scroll((v.center().y - r.center().y).clamp(-120., 120.));
            false
        }
    }
    fn click(&mut self, key: &str) -> bool {
        if key.starts_with("plans.part-select") && !self.reveal(key) {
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
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if self.frames < 12 {
            return;
        }
        let Some(a) = self.actions.pop_front() else {
            println!("PASS native fitted finish");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let done = match &a {
            Action::Click(k) => self.click(k),
            Action::Reveal(k) => self.reveal(k),
            Action::Scroll(d) => {
                self.scroll(*d);
                true
            }
            Action::Capture(n) => self.capture(ctx, n),
            Action::Check => {
                assert_eq!(self.app.session.project(), self.source.project());
                assert_eq!(self.app.session.report_source().key(), self.source.key());
                assert_eq!(self.app.session.design().parts, self.source.design().parts);
                true
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 900, "stalled {a:?}");
            self.actions.push_front(a);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let w: f32 = args[1].parse().unwrap();
    let h: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    let inset = args.get(4).map(String::as_str).unwrap_or("0");
    std::fs::create_dir_all(output.join("fixture")).unwrap();
    let source = accepted(inset);
    export::export_all(&source, &output.join("print")).unwrap();
    let mut app = DesignerApp::new(source.project().clone(), None);
    let source = app.session.report_source();
    let mut actions = VecDeque::new();
    for a in [
        Action::Capture("design".into()),
        Action::Click("drawing.a".into()),
        Action::Capture("selected".into()),
        Action::Click("drawing.preview".into()),
        Action::Capture("preview".into()),
        Action::Click("drawing.preview".into()),
        Action::Click("destination.Plans".into()),
        Action::Click("plans.part-select.a/finish-left".into()),
        Action::Capture("finish-row".into()),
        Action::Reveal("plans.assembly.Carcass.Top".into()),
        Action::Capture("finish-placement".into()),
    ] {
        actions.push_back(a);
    }
    for owner in ["b", "c"] {
        for a in [
            Action::Click("plans.cabinet.chooser".into()),
            Action::Click(format!("plans.cabinet.{owner}")),
            Action::Click("plans.section.0".into()),
            Action::Capture(format!("{owner}-kick-rows")),
            Action::Click(format!(
                "plans.part-select.{owner}/platform/{owner}/finish-back"
            )),
            Action::Capture(format!("{owner}-selected-caps")),
            Action::Reveal("plans.assembly.Kick plate.Top".into()),
            Action::Capture(format!("{owner}-kick-placement")),
        ] {
            actions.push_back(a);
        }
    }
    actions.push_back(Action::Scroll(10000.));
    actions.push_back(Action::Check);
    app.cabinet_id = Some("a".into());
    eframe::run_native(
        "SawDraft fitted finish audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([w, h]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                source,
                output,
                scenario: "fixture",
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
                size: Vec2::new(w, h),
            }))
        }),
    )
}
