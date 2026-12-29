//! Reproducible #88 finish buying evidence. Native input + Glow captures, not headless screenshots.
//! Run: issue88_finish_buying_audit WIDTH HEIGHT OUTPUT [--export-only | SCENARIO]
//! Fixture geometry mirrors the locked finish_buying_requirements tests; no test files are modified.
#![cfg(feature = "gui")]
use eframe::egui::{self, Event, Modifiers, PointerButton, Vec2};
use sawdraft::{
    application::{PurchaseBasis, ReportSource, Session},
    defaults, export,
    measure::Length,
    model::*,
    persistence, project_work,
    ui::DesignerApp,
};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    time::Duration,
};

fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn faces(on: bool, kick: bool) -> CabinetFinishPanels {
    let mode = if on {
        FinishFaceMode::Cover
    } else {
        FinishFaceMode::LeaveUncovered
    };
    CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: mode,
            right: mode,
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: if kick {
                FinishFaceMode::Cover
            } else {
                FinishFaceMode::LeaveUncovered
            },
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    }
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.id = "finish-buying".into();
    p.name = "Finish buying fixture".into();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    let mut run = Run::new("Finish wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    for (id, offset) in [("a", "12"), ("b", "60")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.finish_panels = Some(faces(false, false));
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    p.cutting.kerf = Length::ZERO;
    p.cutting.trim = Length::ZERO;
    p.cutting.use_offcuts = false;
    let mut m = p.material("ply14").unwrap().clone();
    m.id = "finish-stock".into();
    m.name = "Walnut finish stock".into();
    m.nominal = "1/4".into();
    m.thickness = n("1/4");
    m.rough_thickness = n("1/4");
    m.purchase_allowance_percent = 0.;
    m.grain = Grain::AlongLength;
    p.materials.push(m);
    let mut offer = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    offer.id = "finish-offer".into();
    offer.material_id = "finish-stock".into();
    offer.width = n("48");
    offer.length = n("96");
    offer.price_cents = Some(5000);
    offer.price_unit = PriceUnit::Each;
    offer.package_quantity = 1;
    offer.available = None;
    offer.existing = false;
    p.stocks.push(offer);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("finish-stock".into()),
        trim_allowance: n("1/8"),
    });
    p
}
fn enable(p: Project, kick: bool) -> (Session, ReportSource) {
    let mut s = Session::new(p);
    let before = s.report_source();
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().enabled = true;
    for id in ["a", "b"] {
        let old = next.cabinet(id).unwrap().2.finish_panels.clone().unwrap();
        let mut selected = faces(true, kick);
        selected.material = old.material;
        next.cabinet_mut(id).unwrap().finish_panels = Some(selected);
    }
    let preview = s.preview_project(next);
    assert_eq!(
        s.project(),
        before.project(),
        "preview must not edit accepted state"
    );
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
    (s, before)
}

fn scenario(name: &str) -> Session {
    let mut p = fixture();
    p.currency = "CAD".into();
    p.name = format!("Finish buying – {name}");
    p.materials
        .iter_mut()
        .find(|m| m.id == "finish-stock")
        .unwrap()
        .name =
        "Walnut finish plywood — long supplier name for wrapping and alignment inspection".into();
    // Supplemental allocation capture: make unrelated groups known-zero so the
    // existing all-or-unknown allocation UI can display the $50 finish share.
    if name == "allocation" {
        for stock in &mut p.stocks {
            if stock.id != "finish-offer" {
                stock.price_cents = Some(0);
            }
        }
        for hardware in &mut p.hardware {
            hardware.price_cents = Some(0);
        }
        for buying in p.hardwood_purchasing.values_mut() {
            buying.price_per_board_foot_cents = Some(0);
        }
    }
    let kick = name == "mixed";
    if kick {
        p.profiles[0].back_material = "finish-stock".into();
        p.rooms[0].runs[0].platform.enabled = true;
        p.rooms[0].runs[0].platform.height = n("4");
        for c in &mut p.rooms[0].runs[0].cabinets {
            c.kind = CabinetKind::Base;
            c.height = n("34");
            c.mount_height = Length::ZERO;
        }
        p.materials
            .iter_mut()
            .find(|m| m.id == "poplar")
            .unwrap()
            .purchase_allowance_percent = 0.;
        p.hardwood_purchasing
            .get_mut("poplar")
            .unwrap()
            .price_per_board_foot_cents = Some(500);
    }
    if name == "measured" {
        let mut m = p.material("finish-stock").unwrap().clone();
        m.id = "measured-finish".into();
        m.thickness = n("3/16");
        m.rough_thickness = n("3/16");
        p.materials.push(m);
        let mut offer = p
            .stocks
            .iter()
            .find(|s| s.id == "finish-offer")
            .unwrap()
            .clone();
        offer.id = "measured-offer".into();
        offer.material_id = "measured-finish".into();
        p.stocks.push(offer);
        p.cabinet_mut("b")
            .unwrap()
            .finish_panels
            .as_mut()
            .unwrap()
            .material = Some(PlywoodChoice::MaterialId("measured-finish".into()));
    }
    if matches!(name, "zero" | "unknown") {
        p.stocks
            .iter_mut()
            .find(|s| s.id == "finish-offer")
            .unwrap()
            .price_cents = if name == "zero" { Some(0) } else { None };
    }
    if matches!(name, "variant" | "offer") {
        p.cabinet_mut("b")
            .unwrap()
            .finish_panels
            .as_mut()
            .unwrap()
            .material = Some(PlywoodChoice::MaterialId("finish-stock".into()));
        if name == "variant" {
            p.plywood_families.push(PlywoodFamily {
                id: "unresolved".into(),
                name: "Unresolved finish family".into(),
                variants: vec![],
                appearance: None,
            });
            p.finish_panels.as_mut().unwrap().material =
                PlywoodChoice::FamilyId("unresolved".into());
        } else {
            let mut m = p.material("finish-stock").unwrap().clone();
            m.id = "no-offer".into();
            m.name = "Finish plywood without compatible offer".into();
            p.materials.push(m);
            p.finish_panels.as_mut().unwrap().material =
                PlywoodChoice::MaterialId("no-offer".into());
        }
    }
    let (s, before) = enable(p, kick);
    let r = s.report_source();
    let c = r.calculations().unwrap();
    let b = project_work::procurement(
        r.project(),
        r.design(),
        &c.cuts,
        &c.estimate,
        &r.project().id,
    );
    let row = b.rows.iter().find(|r| matches!(&r.basis, SupplyBasis::Sheet { material_id, .. } if material_id == "finish-stock")).unwrap();
    let count = if matches!(name, "measured" | "variant" | "offer") {
        1.
    } else {
        2.
    };
    assert_eq!(row.required, count);
    assert_eq!(
        row.net_cost_cents,
        match name {
            "zero" => Some(0),
            "unknown" => None,
            _ => Some((count * 5000.) as i64),
        }
    );
    if kick {
        assert_eq!(
            r.design()
                .parts
                .iter()
                .filter(|p| p.material_id == "finish-stock")
                .count(),
            8
        );
        let bf = |r: &ReportSource| {
            r.calculations()
                .unwrap()
                .estimate
                .materials
                .iter()
                .find(|m| m.material_id == "poplar")
                .unwrap()
                .finished_board_feet
        };
        assert!((bf(&r) - bf(&before) - 4. * 0.25 * 30. * 0.75 / 144.).abs() < 1e-8);
    }
    s
}

fn export_fixture(s: &mut Session, out: &Path, scopes: bool) {
    std::fs::create_dir_all(out).unwrap();
    let source = s.report_source();
    let key = source.key().clone();
    let parts = source.design().parts.clone();
    let project = s.project().clone();
    s.save_as(&out.join("accepted.cabinet.json")).unwrap();
    export::export_all(&source, &out.join("print")).unwrap();
    if scopes {
        for (kind, id, title) in [("run", "wall", "Finish wall"), ("cabinet", "a", "a")] {
            let allocation = source
                .with_scope(kind, id, title, PurchaseBasis::CombinedAllocation)
                .unwrap();
            export::export_allocation(&allocation, &out.join(format!("allocation-{kind}")))
                .unwrap();
            let independent = source
                .with_scope(kind, id, title, PurchaseBasis::IndependentScope)
                .unwrap();
            export::export_scoped_plan(
                &independent,
                &out.join(format!("standalone-{kind}")),
                false,
            )
            .unwrap();
        }
    }
    assert_eq!(s.project(), &project);
    assert_eq!(s.report_source().key(), &key);
    assert_eq!(s.report_source().design().parts, parts);
    assert_eq!(
        persistence::load_project(&out.join("accepted.cabinet.json")).unwrap(),
        project
    );
}

#[derive(Debug)]
enum Action {
    Load(&'static str),
    Click(String),
    Capture(String),
    Row(&'static str),
    Scroll(f32),
    Unchanged,
    Warm,
    ExpandCheck,
    PurchasingNotes,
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
}
impl Audit {
    fn scroll(&mut self, delta: f32) {
        let view = self.app.widget_rects["shopping.viewport"];
        self.events.extend([
            Event::PointerMoved(view.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0., delta),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    fn reveal(&mut self, rect: egui::Rect) -> bool {
        if let Some(view) = self.app.widget_rects.get("shopping.viewport")
            && !view.contains(rect.center())
        {
            self.scroll(if rect.center().y < view.top() {
                160.
            } else {
                -160.
            });
            return false;
        }
        true
    }
    fn click(&mut self, key: &str) -> bool {
        let Some(&rect) = self.app.widget_rects.get(key) else {
            return false;
        };
        // Scope options and top-level navigation live outside the list viewport.
        if key.starts_with("shopping.") && !self.reveal(rect) {
            return false;
        }
        self.events.push(Event::PointerMoved(rect.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: rect.center(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }
    fn row_key(&self, material: &str, prefix: &str) -> String {
        let c = self.source.calculations().unwrap();
        let b = project_work::procurement(
            self.source.project(),
            self.source.design(),
            &c.cuts,
            &c.estimate,
            &self.source.project().id,
        );
        let row = b
            .rows
            .iter()
            .find(|r| match &r.basis {
                SupplyBasis::Sheet { material_id, .. }
                | SupplyBasis::BulkBoardFeet { material_id, .. } => material_id == material,
                _ => false,
            })
            .unwrap();
        format!("shopping.{prefix}.{}", row.id)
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
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if self.frames < 10 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS finish buying native {:?}: screenshots, scopes, state and exports",
                ctx.content_rect().size()
            );
            std::process::exit(0);
        };
        if self.frames == 10 {
            eprintln!("{}: {action:?}", self.scenario);
        }
        let done = match &action {
            Action::Load(name) => {
                // Each fixture is a fresh document. Do not carry egui's menu,
                // disclosure or scroll memory into another fixture's inputs.
                ctx.memory_mut(|memory| *memory = egui::Memory::default());
                let s = scenario(name);
                self.app = DesignerApp::new(s.project().clone(), None);
                self.app.session = s;
                self.source = self.app.session.report_source();
                self.scenario = name;
                true
            }
            Action::Warm => self.frames >= 30 && !self.app.report_work_pending(),
            Action::ExpandCheck => {
                let rect = self
                    .app
                    .widget_rects
                    .get("shopping.review.cabinet.a")
                    .copied();
                if let Some(rect) = rect {
                    if rect.left() < 100. || rect.left() > 250. {
                        // An open group's repair button follows its full message
                        // body (or wraps onto the next row at the narrow size).
                        true
                    } else if !self.reveal(rect) {
                        false
                    } else {
                        let pos = egui::pos2(rect.left() - 60., rect.center().y);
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
                } else {
                    false
                }
            }
            Action::Click(key) => {
                let key = if key == "finish-details" {
                    self.row_key("finish-stock", "details")
                } else {
                    key.clone()
                };
                self.click(&key)
            }
            Action::Row(material) => {
                let key = self.row_key(material, "row");
                if let Some(&rect) = self.app.widget_rects.get(&key) {
                    self.reveal(rect)
                } else {
                    false
                }
            }
            Action::PurchasingNotes => {
                if let Some(&rect) = self.app.widget_rects.get("shopping.review.cabinet.b") {
                    let target = egui::Rect::from_center_size(
                        egui::pos2(80., rect.bottom() + 22.),
                        Vec2::new(100., 20.),
                    );
                    if !self.reveal(target) {
                        false
                    } else {
                        let pos = target.center();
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
                } else {
                    false
                }
            }
            Action::Scroll(delta) => {
                self.scroll(*delta);
                true
            }
            Action::Capture(name) => self.capture(ctx, name),
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), self.source.project());
                assert_eq!(self.app.session.report_source().key(), self.source.key());
                assert_eq!(
                    self.app.session.report_source().design().parts,
                    self.source.design().parts
                );
                true
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 900, "stalled native action {action:?}");
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    let names = [
        "raw",
        "mixed",
        "measured",
        "zero",
        "unknown",
        "offer",
        "variant",
        "allocation",
    ];
    let names: Vec<_> = names
        .into_iter()
        .filter(|name| {
            args.get(4)
                .is_none_or(|selected| selected == "--export-only" || selected == name)
        })
        .collect();
    assert!(!names.is_empty(), "unknown scenario");
    for &name in &names {
        export_fixture(
            &mut scenario(name),
            &output.join(name),
            matches!(name, "raw" | "allocation"),
        );
    }
    if args.get(4).is_some_and(|v| v == "--export-only") {
        return Ok(());
    }
    let mut actions = VecDeque::new();
    for name in names {
        actions.push_back(Action::Load(name));
        actions.push_back(Action::Click("destination.Shopping".into()));
        actions.push_back(Action::Warm);
        actions.push_back(Action::Capture("summary".into()));
        if matches!(name, "offer" | "variant") {
            actions.push_back(Action::Click("shopping.review".into()));
            actions.push_back(Action::ExpandCheck);
            actions.push_back(Action::Capture("review".into()));
            actions.push_back(Action::PurchasingNotes);
            actions.push_back(Action::Capture("purchasing-notes".into()));
            actions.push_back(Action::Click("shopping.review.cabinet.a".into()));
            actions.push_back(Action::Capture("repair-entry".into()));
            actions.push_back(Action::Click("destination.Shopping".into()));
            actions.push_back(Action::Warm);
        }
        actions.push_back(Action::Row("finish-stock"));
        actions.push_back(Action::Capture("finish-row".into()));
        actions.push_back(Action::Click("finish-details".into()));
        actions.push_back(Action::Capture("finish-details".into()));
        // Collapse by clicking the row's chevron again; then inspect other stock.
        actions.push_back(Action::Click("finish-details".into()));
        if name == "mixed" {
            actions.push_back(Action::Row("poplar"));
            actions.push_back(Action::Capture("hardwood".into()));
        }
        if name == "measured" {
            actions.push_back(Action::Row("measured-finish"));
            actions.push_back(Action::Capture("measured-row".into()));
        }
        if matches!(name, "raw" | "allocation") {
            for (target, image) in [("target.run.wall", "wall"), ("target.cabinet.a", "cabinet")] {
                actions.push_back(Action::Scroll(10000.));
                actions.push_back(Action::Click("scope.selector".into()));
                actions.push_back(Action::Click(target.into()));
                actions.push_back(Action::Warm);
                actions.push_back(Action::Capture(format!("{image}-scope")));
                actions.push_back(Action::Row("finish-stock"));
                actions.push_back(Action::Capture(format!("{image}-row")));
            }
        }
        if matches!(name, "raw" | "allocation") {
            // Drawing selection must not change the explicit cabinet buying scope.
            for key in ["destination.Design", "drawing.b", "destination.Shopping"] {
                actions.push_back(Action::Click(key.into()));
            }
            actions.push_back(Action::Warm);
            actions.push_back(Action::Capture("selection-keeps-scope".into()));
            for key in [
                "file.menu",
                "tools.advanced",
                "shopping.records",
                "shopping.basis.options",
                "shopping.basis.allocation",
            ] {
                actions.push_back(Action::Click(key.into()));
            }
            actions.push_back(Action::Warm);
            actions.push_back(Action::Capture("combined-allocation".into()));
        }
        actions.push_back(Action::Unchanged);
        actions.push_back(Action::Click("destination.Design".into()));
        actions.push_back(Action::Unchanged);
    }
    let s = scenario("raw");
    let source = s.report_source();
    let mut app = DesignerApp::new(s.project().clone(), None);
    app.session = s;
    eframe::run_native(
        "SawDraft finish buying audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                source,
                output,
                scenario: "raw",
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
            }))
        }),
    )
}
