//! Developer-operated native visual audit. See docs/SIMPLE_DESIGN_QA.md for invocation.
#[path = "../tests/support/layout_variations.rs"]
mod variations;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use sawdraft::{persistence, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf};
enum Step {
    Load(&'static str),
    SelectBookcase,
    SelectShelf,
    RecordHandoff,
    RecordRecovery,
    SaveScratch,
    ReopenScratch,
    Click(String),
    Edit(String, String),
    Shot(String),
    Drag(String, f32, bool),
    Scroll(f32),
}
struct Audit {
    app: DesignerApp,
    steps: VecDeque<Step>,
    pending: Vec<Event>,
    delay: u32,
    phase: u8,
    frames: u32,
    output: PathBuf,
    drag: Option<(Pos2, Pos2)>,
    modifiers: Modifiers,
}
fn click(key: &str) -> Step {
    Step::Click(key.into())
}
fn shot(key: &str) -> Step {
    Step::Shot(key.into())
}
fn crown_fixture() -> sawdraft::model::Project {
    use sawdraft::{bookcase, crown, defaults, measure::Length, model::*};
    let n = Length::whole;
    let mut p = defaults::empty_project();
    p.name = "Walnut crown styles".into();
    p.rooms[0].name = "Study".into();
    p.rooms[0].ceiling = n(108);
    p.rooms[0].width = n(240);
    p.rooms[0].depth = n(180);
    let mut r = Run::new("Shaker and bookcase wall", RunKind::Wall);
    r.id = "wall".into();
    r.length = n(180);
    r.fitting_allowance = Length::ZERO;
    r.external_top_thickness = n(1);
    for (id, name, offset) in [
        ("base", "Shaker base", 0),
        ("bookcase-base", "Office base", 60),
    ] {
        let mut c = Cabinet::preset(CabinetKind::Base, name);
        c.id = id.into();
        c.offset = n(offset);
        c.width = n(36);
        c.height = n(35);
        c.sections[0].fronts = vec![
            Front::new(FrontKind::Drawer),
            Front::new(FrontKind::DoorPair),
        ];
        c.sections[0].fronts[0].height = Some(n(6));
        r.cabinets.push(c);
    }
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Shaker upper");
    upper.id = "upper".into();
    upper.width = n(36);
    upper.height = n(54);
    upper.mount_height = n(54);
    r.cabinets.push(upper);
    p.rooms[0].runs = vec![r];
    let p = crown::configure(
        &p,
        "upper",
        Some(CrownSpec::planning(CrownStyle::SquareStepped)),
    )
    .unwrap();
    let (p, id) = bookcase::add(&p, "wall", 0, n(60), n(36), Some("bookcase-base")).unwrap();
    let p = crown::configure(&p, &id, Some(CrownSpec::planning(CrownStyle::AngledShaker))).unwrap();
    let (p, id) = bookcase::add(&p, "wall", 0, n(120), n(36), None).unwrap();
    crown::configure(&p, &id, Some(CrownSpec::planning(CrownStyle::SoftCove))).unwrap()
}
fn app(name: &str) -> DesignerApp {
    let mut project_path = None;
    let mut project = if matches!(name, "build-standard" | "build-legacy") {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = if name == "build-legacy" {
            defaults::legacy_project()
        } else {
            defaults::empty_project()
        };
        p.name = "Construction standard · example prices".into();
        let mut run = Run::new("Kitchen build", RunKind::Wall);
        run.id = "wall".into();
        run.length = Length::whole(90);
        run.fitting_allowance = Length::ZERO;
        let mut base = Cabinet::preset(CabinetKind::Base, "Drawer above doors");
        base.id = "build-base".into();
        base.sections[0].fronts = vec![
            Front::new(FrontKind::Drawer),
            Front::new(FrontKind::DoorPair),
        ];
        base.sections[0].fronts[0].id = "build-drawer".into();
        base.sections[0].fronts[0].height = Some(Length::whole(6));
        let mut upper = Cabinet::preset(CabinetKind::Upper, "Full-height upper");
        upper.id = "build-upper".into();
        upper.height = Length::whole(54);
        upper.sections[0].fronts[0].hinges_per_door = 3;
        upper.sections[0].shelves = vec![
            Shelf {
                id: "shelf-1".into(),
                kind: ShelfKind::Adjustable,
                elevation: Length::whole(17),
                depth: Length::whole(10),
            },
            Shelf {
                id: "shelf-2".into(),
                kind: ShelfKind::Adjustable,
                elevation: Length::whole(34),
                depth: Length::whole(10),
            },
        ];
        run.cabinets = vec![base, upper];
        p.rooms[0].runs = vec![run];
        for stock in &mut p.stocks {
            stock.price_cents = Some(if stock.price_unit == PriceUnit::BoardFoot {
                1500
            } else {
                10000
            });
            stock.source = "Synthetic QA price, not a quote".into();
        }
        p
    } else if name == "drawer-rails" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "Walnut drawer rail proportions".into();
        p.profiles[0].front_frame_width = Length::inch(9, 4);
        let mut run = Run::new("Drawer fronts", RunKind::Wall);
        run.id = "wall".into();
        run.length = Length::whole(90);
        run.fitting_allowance = Length::ZERO;
        for (index, height) in [6, 8, 10].into_iter().enumerate() {
            let mut c = Cabinet::preset(CabinetKind::Base, &format!("{}-inch drawer", height));
            c.id = format!("rails-{index}");
            c.width = Length::whole(30);
            c.offset = Length::whole(index as i64 * 30);
            let mut front = Front::new(FrontKind::Drawer);
            front.id = format!("rail-front-{index}");
            front.height = Some(Length::whole(height));
            c.sections[0].fronts = vec![front, Front::new(FrontKind::DoorPair)];
            run.cabinets.push(c);
        }
        p.rooms[0].runs = vec![run];
        p
    } else if name.starts_with("files-") {
        use sawdraft::{defaults, measure::Length, model::*, persistence};
        let mut p = defaults::empty_project();
        p.name = "Workshop cabinets".into();
        let mut run = Run::new("Sink wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = Length::whole(120);
        let mut c = Cabinet::preset(CabinetKind::Base, "Drawer cabinet");
        c.id = "file-base".into();
        run.cabinets.push(c);
        p.rooms[0].runs.push(run);
        let dir = std::env::temp_dir().join(new_id("sawdraft-files-audit"));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Workshop cabinets.cabinet.json");
        persistence::save_project(&p, &path).unwrap();
        if name == "files-recovery" {
            let mut recovered = p.clone();
            recovered.name = "Recovered workshop cabinets".into();
            recovered.cabinet_mut("file-base").unwrap().width = Length::whole(30);
            persistence::save_recovery(&recovered, &path).unwrap();
        } else if name == "files-corrupt" {
            std::fs::write(persistence::recovery_path(&path), b"{ interrupted recovery").unwrap();
        }
        project_path = Some(path);
        p
    } else if name == "rooms" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "House of cabinets".into();
        p.rooms[0].id = "kitchen".into();
        p.rooms[0].width = Length::whole(360);
        p.rooms[0].depth = Length::whole(300);
        for (id, name, kind, y) in [
            ("wall", "Sink wall", RunKind::Wall, 12),
            (
                "range-wall",
                "Range wall with a deliberately long descriptive name",
                RunKind::Wall,
                96,
            ),
            ("island", "Kitchen island", RunKind::Island, 180),
        ] {
            let mut r = Run::new(name, kind);
            r.id = id.into();
            r.length = Length::whole(120);
            r.y = Length::whole(y);
            for index in 0..3 {
                let mut c = Cabinet::preset(
                    CabinetKind::Base,
                    &format!("{} cabinet {}", name, index + 1),
                );
                c.width = Length::whole(30);
                c.offset = Length::whole(index * 30);
                r.cabinets.push(c);
            }
            p.rooms[0].runs.push(r);
        }
        let mut library = Room::new("Library");
        library.id = "library".into();
        p.rooms.push(library);
        p
    } else if name == "cleanup" {
        let mut p = sawdraft::defaults::empty_project();
        p.name = "My cabinets".into();
        let mut r = sawdraft::model::Run::new("Kitchen wall", sawdraft::model::RunKind::Wall);
        r.id = "wall".into();
        r.length = sawdraft::measure::Length::whole(120);
        p.rooms[0].runs = vec![r];
        p
    } else if name == "sink-verified" {
        use sawdraft::{defaults, measure::Length, model::*};
        let n = Length::whole;
        let mut p = defaults::empty_project();
        let mut run = Run::new("Checked sink wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = n(120);
        let mut c = Cabinet::preset(CabinetKind::Base, "Saved sink base");
        c.id = "base".into();
        c.width = n(36);
        c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        let mut sink = defaults::example_sink(n(16), n(24));
        sink.id = "checked-sink".into();
        sink.mount = SinkMount::DropIn;
        sink.center_x = n(18);
        sink.bowl_front_back = Some(n(8));
        sink.source = "Manufacturer instructions".into();
        sink.installation_verified = true;
        c.sinks.push(sink);
        run.cabinets.push(c);
        p.rooms[0].runs = vec![run];
        p
    } else if name == "sink-review" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        let mut run = Run::new("Existing sink study", RunKind::Wall);
        run.id = "wall".into();
        run.length = Length::whole(120);
        let mut cabinet = Cabinet::preset(CabinetKind::Base, "Saved sink base");
        cabinet.id = "sink-base".into();
        cabinet.width = Length::whole(36);
        cabinet.depth = Length::whole(24);
        let mut sink = defaults::example_sink(Length::whole(40), Length::whole(48));
        sink.center_x = Length::whole(18);
        sink.depth = Length::whole(32);
        sink.bowl_front_back = Some(Length::whole(30));
        cabinet.sinks.push(sink);
        run.cabinets.push(cabinet);
        p.rooms[0].runs = vec![run];
        p
    } else if name == "crown" {
        crown_fixture()
    } else if name == "bookcase" {
        use sawdraft::{bookcase, defaults, measure::Length, model::*};
        let n = |x: i64| Length::whole(x);
        let mut p = defaults::empty_project();
        p.name = "Bookcase study".into();
        p.rooms[0].name = "Study".into();
        p.rooms[0].ceiling = n(108);
        p.rooms[0].width = n(240);
        p.rooms[0].depth = n(180);
        let mut r = Run::new("Library wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = n(180);
        r.fitting_allowance = Length::ZERO;
        r.external_top_thickness = n(1);
        let mut base = Cabinet::preset(CabinetKind::Base, "Office base");
        base.id = "base".into();
        base.width = n(36);
        base.height = n(35);
        r.cabinets.push(base);
        p.rooms[0].runs = vec![r];
        let (p, _) = bookcase::add(&p, "wall", 0, n(0), n(36), Some("base")).unwrap();
        bookcase::add(&p, "wall", 0, n(60), n(36), None).unwrap().0
    } else if name.starts_with("shopping") || name.starts_with("plans") {
        if name == "shopping-empty" || name == "plans-empty" {
            sawdraft::defaults::empty_project()
        } else {
            let mut p = persistence::load_project(std::path::Path::new(
                "examples/planning-additions.cabinet.json",
            ))
            .unwrap();
            p.name = if name == "shopping-long" {
                "A whole house with descriptive cabinetry and material names for a narrow window"
            } else {
                "My house"
            }
            .into();
            for stock in &mut p.stocks {
                stock.price_cents = Some(7500);
            }
            for h in &mut p.hardware {
                h.price_cents = if h.kind == sawdraft::model::HardwareKind::Pull {
                    None
                } else {
                    Some(600)
                };
            }
            p.hardwood_purchasing
                .entry("poplar".into())
                .or_default()
                .price_per_board_foot_cents = Some(1200);
            if let Some(material) = p.materials.iter_mut().find(|m| m.id == "ply34") {
                material.name=if name=="shopping-long"{"3/4 walnut plywood with a deliberately long descriptive supplier finish and grade"}else{"3/4 walnut plywood"}.into();
            }
            p
        }
    } else {
        variations::fixture(name)
    };
    if name == "shopping-empty" || name == "plans-empty" {
        project.name = "New cabinet project".into();
    }
    let mut app = DesignerApp::new(
        project,
        Some(project_path.unwrap_or_else(|| {
            std::env::temp_dir().join(format!("native-layout-audit-{}.json", uuid::Uuid::new_v4()))
        })),
    );
    if !name.starts_with("files-") {
        app.session.path = None;
    }
    app.set_view_for_capture("elevation");
    if !(name.starts_with("shopping") || name.starts_with("plans")) {
        app.cabinet_id = None;
        app.selected = "wall".into();
    }
    app
}
impl Audit {
    fn advance(&mut self) {
        self.steps.pop_front();
        self.phase = 0;
        self.delay = 12;
        self.drag = None;
    }
    fn check(&self, label: &str) {
        let p = self.app.session.project();
        if label.starts_with("standard-upgrade-") {
            let c = p.cabinet("build-base").unwrap().2;
            assert_eq!(
                p.profile(c).unwrap().recipe,
                if label == "standard-upgrade-applied" {
                    sawdraft::model::ConstructionRecipe::Diy2026
                } else {
                    sawdraft::model::ConstructionRecipe::Legacy
                }
            );
        }
        if label == "standard-side-mount" {
            let o = self
                .app
                .session
                .design()
                .openings
                .iter()
                .find(|o| o.front_id == "build-drawer")
                .unwrap();
            assert_eq!(o.drawer_outside_width, Some("31 7/16".parse().unwrap()));
        }
        if label.starts_with("drawer-rails-") {
            use sawdraft::measure::Length;
            let front = &p.cabinet("rails-0").unwrap().2.sections[0].fronts[0];
            let rail = self
                .app
                .session
                .design()
                .parts
                .iter()
                .find(|p| p.id.contains(&front.id) && p.id.ends_with("rail-top"))
                .unwrap();
            let expected = if label == "drawer-rails-full" {
                Length::inch(9, 4)
            } else if label == "drawer-rails-taller" {
                Length::whole(2)
            } else {
                Length::inch(3, 2)
            };
            assert_eq!(rail.finished_width, expected);
        }
        if matches!(
            label,
            "architecture-sink-before" | "architecture-sink-edited" | "architecture-sink-rechecked"
        ) {
            let sink = &p.cabinet("base").unwrap().2.sinks[0];
            assert_eq!(
                sink.installation_verified,
                label != "architecture-sink-edited"
            );
            assert_eq!(
                sink.bowl_depth,
                Some(variations::n(if label == "architecture-sink-before" {
                    "9"
                } else {
                    "8"
                }))
            );
        }
        if label == "architecture-upper-crown" {
            assert_eq!(p.cabinet("upper").unwrap().2.height, variations::n("50"));
        }
        if label == "architecture-local-ceiling" {
            assert_eq!(p.cabinet("upper").unwrap().2.height, variations::n("38"));
            assert_eq!(
                p.rooms[0].runs[0].ceiling_override,
                Some(variations::n("96"))
            );
        }
        if label == "architecture-stale-preview" {
            assert!(p.workshop_handoff.is_some());
            assert_eq!(p.cabinet("sink-base").unwrap().2.width, variations::n("36"));
        }

        if label == "shopping-price-edited" || label == "shopping-invalid-price" {
            assert_eq!(
                p.hardware_item("blum-38n355b08-v18").unwrap().price_cents,
                Some(1875)
            );
        }
        if label == "shopping-price-unknown" {
            assert_eq!(
                p.hardware_item("blum-38n355b08-v18").unwrap().price_cents,
                None
            );
        }
        if label.starts_with("shopping") && label != "shopping-design-return" {
            assert!(!self.app.widget_rects.contains_key("details.viewport"));
        }
        if label == "double-vanity-three-added" {
            assert_eq!(
                p.cabinet("sink")
                    .unwrap()
                    .2
                    .sinks
                    .iter()
                    .map(|s| s.center_x)
                    .collect::<Vec<_>>(),
                [
                    variations::n("10"),
                    variations::n("30"),
                    variations::n("50")
                ]
            );
        }
        if label == "double-vanity-third-removed" {
            assert_eq!(
                p.cabinet("sink")
                    .unwrap()
                    .2
                    .sinks
                    .iter()
                    .map(|s| s.center_x)
                    .collect::<Vec<_>>(),
                [variations::n("15"), variations::n("45")]
            );
        }
        if label == "snapped" {
            assert_eq!(p.cabinet("drawers").unwrap().2.offset, variations::n("24"));
        }
        if label == "shift-free" {
            assert_eq!(
                p.cabinet("drawers").unwrap().2.offset,
                variations::n("26 1/2")
            );
        }
        if label == "custom-sink-center" {
            assert_eq!(
                p.cabinet("sink").unwrap().2.sinks[0].center_x,
                variations::n("14")
            );
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        // Keep input/scroll animation timing deterministic even on a fast virtual display.
        raw.time = Some(self.frames as f64 / 60.);
        raw.events.append(&mut self.pending);
        raw.modifiers = self.modifiers;
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frames += 1;
        assert!(self.frames < 15000, "Native audit timeout");
        self.app.show(ctx);
        ctx.request_repaint();
        if self.delay > 0 {
            self.delay -= 1;
            return;
        }
        let Some(step) = self.steps.front() else {
            std::process::exit(0);
        };
        match step {
            Step::SaveScratch => {
                self.app
                    .session
                    .save_as(&self.output.join("My first project.cabinet.json"))
                    .unwrap();
                self.advance();
            }
            Step::ReopenScratch => {
                let path = self.output.join("My first project.cabinet.json");
                self.app = DesignerApp::new(persistence::load_project(&path).unwrap(), Some(path));
                self.advance();
            }
            Step::RecordRecovery => {
                self.app.session.save_recovery().unwrap();
                self.advance();
            }
            Step::RecordHandoff => {
                self.app.session.record_handoff().unwrap();
                self.advance();
            }
            Step::Scroll(amount) => {
                let pos = self
                    .app
                    .widget_rects
                    .get("details.viewport")
                    .or_else(|| self.app.widget_rects.get("cutting.viewport"))
                    .or_else(|| self.app.widget_rects.get("workshop.viewport"))
                    .or_else(|| self.app.widget_rects.get("shopping.viewport"))
                    .unwrap()
                    .center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., *amount),
                        modifiers: Modifiers::NONE,
                    },
                ];
                self.advance();
            }
            Step::SelectBookcase => {
                let id = self.app.session.project().rooms[0].runs[0]
                    .cabinets
                    .iter()
                    .find(|c| {
                        c.bookcase
                            .as_ref()
                            .is_some_and(|b| b.base_cabinet_id.is_none())
                    })
                    .unwrap()
                    .id
                    .clone();
                self.steps.pop_front();
                self.steps.push_front(click(&format!("drawing.{id}")));
                self.phase = 0;
            }
            Step::SelectShelf => {
                let id = self.app.cabinet_id.as_deref().unwrap();
                let shelf = &sawdraft::bookcase::shelves(self.app.session.project(), id)[0].0;
                self.steps.pop_front();
                self.steps
                    .push_front(click(&format!("drawing.shelf.{shelf}")));
                self.phase = 0;
            }
            Step::Load(name) => {
                self.app = app(name);
                self.advance();
            }
            Step::Shot(label) => {
                if self.phase == 0 {
                    self.check(label);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    self.phase = 1;
                }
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
                    let path = self.output.join(format!("{label}.png"));
                    let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    image::save_buffer(
                        &path,
                        &bytes,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    persistence::save_project(
                        self.app.session.project(),
                        &self.output.join(format!("{label}.cabinet.json")),
                    )
                    .unwrap();
                    println!("CAPTURE {}", path.display());
                    self.advance();
                }
            }
            Step::Click(key) | Step::Edit(key, _) => {
                self.modifiers = Modifiers::NONE;
                let rect =
                    *self.app.widget_rects.get(key).unwrap_or_else(|| {
                        panic!("Missing {key}: {:?}", self.app.widget_rects.keys())
                    });
                let view_key = if key.starts_with("material.") || key.starts_with("setup.profile.")
                {
                    "setup.viewport"
                } else if key.starts_with("insert.choice.") {
                    "insert.choices_viewport"
                } else if key.starts_with("insert.")
                    && !matches!(
                        key.as_str(),
                        "insert.add" | "insert.cancel" | "insert.choice"
                    )
                {
                    "insert.viewport"
                } else if [
                    "cabinet.",
                    "drawer.",
                    "construction.",
                    "crown.",
                    "wall.",
                    "run.",
                    "room.area.",
                    "room.add_",
                    "room.name",
                    "room.width",
                    "room.depth",
                    "room.ceiling",
                    "front.",
                    "section.",
                    "sink.",
                    "layout.alignment.",
                ]
                .iter()
                .any(|prefix| key.starts_with(prefix))
                {
                    "details.viewport"
                } else if key.starts_with("cutting.material.") {
                    "cutting.material.viewport"
                } else {
                    "cutting.viewport"
                };
                if self.phase == 0
                    && !matches!(key.as_str(), "cabinet.delete" | "cabinet.duplicate")
                    && !key.starts_with("insert.category.")
                    // Popup options can intentionally extend outside the inspector.
                    && !key.contains(".rail_width.")
                    && !key.contains(".option.")
                    && !key.ends_with(".inherit")
                    && (key.starts_with("cabinet.")
                        || [
                            "crown.",
                            "drawer.",
                            "construction.",
                            "wall.",
                            "run.",
                            "room.area.",
                            "room.add_",
                            "room.name",
                            "room.width",
                            "room.depth",
                            "room.ceiling",
                            "front.",
                            "section.",
                            "sink.",
                            "layout.alignment.",
                        ]
                        .iter()
                        .any(|prefix| key.starts_with(prefix))
                        || key.starts_with("insert.")
                        || key.starts_with("material.")
                        || key.starts_with("setup.profile.")
                        || key.starts_with("shopping.details.")
                        || key.starts_with("shopping.price.")
                        || key.starts_with("blank.")
                        || key.starts_with("cutting.material.")
                        || key.starts_with("cutting.placement.")
                        || key.starts_with("cutting.legend."))
                    && let Some(view) = self
                        .app
                        .widget_rects
                        .get(view_key)
                        .or_else(|| self.app.widget_rects.get("shopping.prices.viewport"))
                        .or_else(|| self.app.widget_rects.get("shopping.viewport"))
                    && !view.shrink(3.).contains(rect.center())
                {
                    self.pending = vec![
                        Event::PointerMoved(egui::pos2(view.left() + 5., view.center().y)),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(
                                0.,
                                if rect.center().y > view.center().y {
                                    -140.
                                } else {
                                    140.
                                },
                            ),
                            modifiers: Modifiers::NONE,
                        },
                    ];
                    self.delay = 15;
                    return;
                }
                let pos = rect.center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: self.phase == 0,
                        modifiers: Modifiers::NONE,
                    },
                ];
                if self.phase == 0 {
                    self.phase = 1;
                } else {
                    if let Step::Edit(_, text) = step {
                        self.pending.extend([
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
                            if text.is_empty() {
                                Event::Key {
                                    key: Key::Backspace,
                                    physical_key: None,
                                    pressed: true,
                                    repeat: false,
                                    modifiers: Modifiers::NONE,
                                }
                            } else {
                                Event::Text(text.clone())
                            },
                            Event::Key {
                                key: Key::Enter,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers::NONE,
                            },
                        ]);
                    }
                    self.advance();
                }
            }
            Step::Drag(key, inches, shift) => {
                let (start, end) = *self.drag.get_or_insert_with(|| {
                    let rect = self.app.widget_rects[key];
                    let id = key.strip_prefix("drawing.").unwrap();
                    let width = self
                        .app
                        .session
                        .project()
                        .cabinet(id)
                        .unwrap()
                        .2
                        .width
                        .inches() as f32;
                    let start = rect.center();
                    (start, start + egui::vec2(inches * rect.width() / width, 0.))
                });
                let modifiers = Modifiers {
                    shift: *shift,
                    ..Modifiers::NONE
                };
                if self.phase == 0 {
                    self.pending = vec![
                        Event::PointerMoved(start),
                        Event::PointerButton {
                            pos: start,
                            button: PointerButton::Primary,
                            pressed: true,
                            modifiers,
                        },
                    ];
                } else if self.phase < 6 {
                    self.pending = vec![Event::PointerMoved(
                        start + (end - start) * (self.phase as f32 / 5.),
                    )];
                } else {
                    self.pending = vec![
                        Event::PointerMoved(end),
                        Event::PointerButton {
                            pos: end,
                            button: PointerButton::Primary,
                            pressed: false,
                            modifiers,
                        },
                    ];
                    self.advance();
                    return;
                }
                // egui carries held modifiers in RawInput, not only pointer button events.
                self.modifiers = modifiers;
                self.phase += 1;
            }
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("1600")
        .parse()
        .unwrap();
    let height: f32 = args
        .get(2)
        .map(String::as_str)
        .unwrap_or("1000")
        .parse()
        .unwrap();
    let output = PathBuf::from(
        args.get(3)
            .cloned()
            .unwrap_or_else(|| format!("output/ui/layout-audit/{width:.0}")),
    );
    std::fs::create_dir_all(&output).unwrap();
    let mut steps = VecDeque::new();
    for name in variations::NAMES {
        steps.push_back(Step::Load(name));
        if *name == "island-back" {
            steps.extend([
                click("layout.fit_details"),
                click("layout.row.1"),
                click("layout.fit_details"),
            ]);
        }
        steps.push_back(shot(name));
        if ["kitchen", "double-vanity", "triple-sinks"].contains(name) {
            steps.push_back(click("drawing.sink"));
            steps.push_back(shot(&format!("{name}-editor")));
        }
        if *name == "double-vanity" {
            steps.extend([
                click("cabinet.sink.add"),
                shot("double-vanity-three-added"),
                click("cabinet.sink.2.remove"),
                shot("double-vanity-third-removed"),
                click("cabinet.sink.0.details"),
                click("cabinet.sink.0.placement"),
                Step::Edit("cabinet.sink.0.center_x".into(), "14".into()),
                shot("custom-sink-center"),
            ]);
        }
    }
    steps.extend([
        Step::Load("snap-playground"),
        Step::Drag("drawing.drawers".into(), 2.5, false),
        shot("snapped"),
        click("drawing.zoom_in"),
        Step::Drag("drawing.drawers".into(), 2.5, true),
        shot("shift-free"),
    ]);
    if args.get(4).is_some_and(|s| s == "shopping") {
        steps = vec![
            Step::Load("shopping"),
            click("destination.Shopping"),
            shot("shopping-project"),
            click("scope.selector"),
            click("target.run.sink-wall"),
            shot("shopping-run"),
            Step::Scroll(-520.),
            shot("shopping-hardwood-hardware"),
            click("shopping.details.blum-38n355b08-v18"),
            shot("shopping-row-details"),
            Step::Edit(
                "shopping.price.hardware.blum-38n355b08-v18".into(),
                "18.75".into(),
            ),
            shot("shopping-price-edited"),
            Step::Edit(
                "shopping.price.hardware.blum-38n355b08-v18".into(),
                "-4".into(),
            ),
            shot("shopping-invalid-price"),
            Step::Edit(
                "shopping.price.hardware.blum-38n355b08-v18".into(),
                "".into(),
            ),
            shot("shopping-price-unknown"),
            click("undo"),
            click("project.catalog"),
            shot("shopping-price-dialog"),
            click("shopping.prices.close"),
            click("shopping.review"),
            shot("shopping-review"),
            click("shopping.review"),
            click("destination.Design"),
            shot("shopping-design-return"),
            Step::Load("shopping-long"),
            click("destination.Shopping"),
            Step::Scroll(10000.),
            shot("shopping-long-names"),
            Step::Load("shopping-empty"),
            click("destination.Shopping"),
            shot("shopping-empty"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "shopping-long") {
        steps = vec![
            Step::Load("shopping-long"),
            click("destination.Shopping"),
            shot("shopping-long-names"),
            Step::Load("shopping-empty"),
            click("destination.Shopping"),
            shot("shopping-empty"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "plans") {
        steps = vec![
            Step::Load("plans"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            shot("plans-box"),
            click("plans.section.0"),
            shot("plans-kick"),
            click("plans.section.2"),
            shot("plans-frame"),
            click("plans.section.3"),
            shot("plans-drawers"),
            click("plans.section.4"),
            shot("plans-fronts"),
            Step::Scroll(-430.),
            shot("plans-parts"),
            click("plans.section.5"),
            shot("plans-hardware"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.upper-left"),
            shot("plans-upper"),
            click("plans.section.1"),
            shot("plans-upper-box"),
            click("workshop.tab.cutting"),
            shot("plans-cuts"),
            click("workshop.tab.assembly"),
            click("plans.edit"),
            shot("plans-design-return"),
            Step::Load("plans-empty"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            shot("plans-empty"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "plans-upper") {
        steps = vec![
            Step::Load("plans"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.upper-left"),
            shot("plans-upper-box"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "cutting") {
        steps = vec![
            Step::Load("plans"),
            click("destination.Plans"),
            click("workshop.tab.cutting"),
            shot("cutting-sizes"),
            click("cutting.material"),
            click("cutting.material.poplar"),
            shot("cutting-hardwood"),
            click("cutting.tab.maps"),
            shot("cutting-bulk-no-maps"),
            click("cutting.material"),
            click("cutting.material.all"),
            click("cutting.tab.maps"),
            shot("cutting-maps"),
            Step::Scroll(-440.),
            shot("cutting-later-maps"),
            click("cutting.tab.unreleased"),
            shot("cutting-review"),
            click("cutting.tab.blanks"),
            click("scope.selector"),
            click("target.run.sink-wall"),
            shot("cutting-run"),
            click("destination.Design"),
            shot("cutting-design-return"),
            Step::Load("shopping-long"),
            click("destination.Plans"),
            click("workshop.tab.cutting"),
            shot("cutting-long-names"),
            Step::Load("plans-empty"),
            click("destination.Plans"),
            click("workshop.tab.cutting"),
            shot("cutting-empty"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "bookcase") {
        steps = vec![
            Step::Load("bookcase"),
            shot("bookcase-overview"),
            click("drawing.base"),
            shot("bookcase-base-selected"),
            Step::SelectBookcase,
            shot("bookcase-selected"),
            Step::SelectShelf,
            shot("bookcase-shelf-selected"),
            click("destination.Plans"),
            shot("bookcase-plans"),
            click("destination.Shopping"),
            shot("bookcase-shopping"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "crown") {
        steps = vec![
            Step::Load("crown"),
            shot("crown-overview"),
            click("drawing.upper"),
            shot("crown-upper"),
            click("crown.style"),
            shot("crown-picker"),
            click("crown.style.AngledShaker"),
            shot("crown-upper-changed"),
            click("undo"),
            click("drawing.preview"),
            shot("crown-preview"),
            click("drawing.preview"),
            Step::SelectBookcase,
            click("crown.style"),
            click("crown.style.SoftCove"),
            shot("crown-bookcase"),
            Step::Edit("crown.height".into(), "6".into()),
            shot("crown-height-edited"),
            click("undo"),
            click("destination.Plans"),
            shot("crown-plans"),
            click("destination.Shopping"),
            shot("crown-shopping"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "cleanup") {
        steps = vec![
            Step::Load("cleanup"),
            shot("cleanup-overview"),
            click("setup.room"),
            shot("cleanup-room-menu"),
            shot("cleanup-room"),
            click("details.close"),
            click("design.add"),
            shot("cleanup-add"),
            click("insert.choice"),
            shot("cleanup-cabinet-choices"),
            click("insert.category.1"),
            shot("cleanup-appliance-choices"),
            click("insert.category.2"),
            shot("cleanup-bookcase-choices"),
            click("insert.category.0"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            shot("cleanup-add-30"),
            click("insert.add"),
            shot("cleanup-cabinet"),
            click("cabinet.drawer_sizes"),
            shot("cleanup-drawers"),
            click("cabinet.drawer_sizes"),
            click("cabinet.more"),
            shot("cleanup-position"),
            click("cabinet.more"),
            click("cabinet.construction"),
            shot("cleanup-construction"),
            click("cabinet.construction"),
            click("setup.materials"),
            shot("cleanup-materials"),
            click("setup.tab.2"),
            shot("cleanup-material-assignments"),
            click("setup.tab.1"),
            shot("cleanup-hardware"),
            click("setup.close"),
            click("destination.Plans"),
            shot("cleanup-plans"),
            click("workshop.tab.cutting"),
            shot("cleanup-cuts"),
            click("cutting.tab.maps"),
            shot("cleanup-maps"),
            click("destination.Shopping"),
            shot("cleanup-shopping"),
            click("project.catalog"),
            shot("cleanup-prices"),
            click("shopping.prices.close"),
            Step::Load("plans"),
            click("destination.Shopping"),
            click("shopping.review"),
            shot("cleanup-review"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "cleanup-deep") {
        steps = vec![
            Step::Load("compact"),
            click("layout.fit_details"),
            shot("deep-wall-fit"),
            click("fit.settings"),
            shot("deep-wall-settings"),
            click("wall.heights"),
            click("run.ceiling_allowance"),
            Step::Scroll(-300.),
            shot("deep-wall-heights"),
            Step::Load("crown"),
            click("drawing.base"),
            click("cabinet.inspect"),
            shot("deep-inspection"),
            click("detail.back"),
            Step::Load("compact"),
            click("drawing.drawers"),
            click("cabinet.arrangement"),
            click("front.0.0.height"),
            shot("deep-custom-layout"),
            Step::Load("compact"),
            click("drawing.drawers"),
            click("cabinet.construction"),
            shot("deep-construction"),
            Step::Load("compact"),
            click("file.menu"),
            shot("deep-project-menu"),
            click("project.details"),
            shot("deep-project-details"),
            Step::Load("sink-review"),
            click("drawing.sink-base"),
            click("sink.propose"),
            shot("deep-sink-proposal"),
            click("preview.cancel"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "architecture") {
        steps = vec![
            Step::Load("sink-verified"),
            click("drawing.base"),
            click("cabinet.sink_installation"),
            click("sink.0.drop"),
            Step::Scroll(-200.),
            shot("architecture-sink-before"),
            Step::Edit("sink.0.drop".into(), "8".into()),
            Step::Scroll(-200.),
            shot("architecture-sink-edited"),
            click("sink.checked-sink.check.Installation"),
            Step::Scroll(-200.),
            shot("architecture-sink-rechecked"),
            Step::Load("sink-review"),
            click("drawing.sink-base"),
            click("sink.propose"),
            shot("architecture-sink-size-preview"),
            Step::RecordHandoff,
            shot("architecture-stale-preview"),
            click("preview.cancel"),
            shot("architecture-cancelled"),
            Step::Load("crown"),
            click("drawing.upper"),
            click("crown.style"),
            click("crown.style.AngledShaker"),
            shot("architecture-upper-crown"),
            Step::Edit("design.ceiling".into(), "96".into()),
            shot("architecture-local-ceiling"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "drawer-rails") {
        steps = vec![
            Step::Load("drawer-rails"),
            click("drawing.rails-0"),
            click("cabinet.drawer_sizes"),
            shot("drawer-rails-auto"),
            click("front.rail-front-0.rail_width"),
            shot("drawer-rails-options"),
            click("front.rail-front-0.rail_width.full"),
            shot("drawer-rails-full"),
            click("front.rail-front-0.rail_width"),
            click("front.rail-front-0.rail_width.auto"),
            Step::Edit("front.rail-front-0.height".into(), "8".into()),
            shot("drawer-rails-taller"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "files") {
        steps = vec![
            Step::Load("files-saved"),
            shot("files-opened"),
            click("save.menu"),
            shot("files-save-menu"),
            click("file.copy_path"),
            Step::Edit("design.run_length".into(), "108".into()),
            shot("files-edited"),
            click("save"),
            shot("files-saved"),
            click("destination.Plans"),
            shot("files-plans"),
            click("destination.Shopping"),
            shot("files-shopping"),
            click("destination.Design"),
            Step::Edit("design.run_length".into(), "114".into()),
            Step::RecordRecovery,
            click("file.menu"),
            click("new"),
            shot("files-unsaved-choice"),
            click("unsaved.cancel"),
            shot("files-kept-editing"),
            click("file.menu"),
            click("new"),
            click("unsaved.discard"),
            shot("files-new"),
            click("guide.run"),
            Step::Edit("design.run_length".into(), "96".into()),
            click("design.add"),
            click("insert.choice"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            click("insert.add"),
            shot("files-first-cabinet"),
            Step::SaveScratch,
            shot("files-first-project-saved"),
            Step::ReopenScratch,
            shot("files-first-project-reopened"),
            Step::Load("files-recovery"),
            shot("files-recovery-choice"),
            click("recovery.restore"),
            shot("files-restored"),
            click("save"),
            shot("files-recovery-saved"),
            Step::Load("files-corrupt"),
            shot("files-recovery-error"),
            click("recovery.error_dismiss"),
            shot("files-recovery-error-dismissed"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "rooms") {
        steps = vec![
            Step::Load("rooms"),
            shot("rooms-overview"),
            click("design.room"),
            shot("rooms-menu"),
            click("room.kitchen"),
            click("design.run"),
            shot("walls-menu"),
            click("run.island"),
            shot("island-view"),
            click("space.menu"),
            click("space.run_details"),
            shot("island-settings"),
            click("setup.room"),
            shot("room-organization"),
            click("room.area.range-wall"),
            shot("long-wall-name"),
            click("design.room"),
            click("room.library"),
            shot("empty-room"),
            click("setup.room"),
            shot("empty-room-organization"),
            click("room.add_wall"),
            shot("library-first-wall"),
            click("undo"),
            shot("library-wall-undo"),
            click("design.room"),
            click("room.kitchen"),
            click("destination.Shopping"),
            click("scope.selector"),
            shot("room-shopping-menu"),
            click("target.room.kitchen"),
            shot("room-shopping"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "construction") {
        steps = vec![
            Step::Load("build-standard"),
            click("drawing.build-base"),
            shot("standard-design"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            click("plans.section.1"),
            shot("standard-box"),
            click("plans.section.2"),
            shot("standard-frame"),
            click("plans.section.3"),
            shot("standard-drawers"),
            click("plans.section.4"),
            shot("standard-fronts"),
            Step::Scroll(-360.),
            shot("standard-spacer-parts"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.build-upper"),
            click("plans.section.1"),
            shot("standard-upper"),
            click("destination.Shopping"),
            shot("standard-shopping"),
            Step::Scroll(-320.),
            shot("standard-requirements"),
            Step::Load("build-standard"),
            click("drawing.build-base"),
            click("cabinet.drawer_sizes"),
            click("cabinet.drawer.build-drawer"),
            click("drawer.slide"),
            click("drawer.slide.option.accuride-3634ec-22"),
            shot("standard-side-mount"),
            Step::Load("build-legacy"),
            click("drawing.build-base"),
            click("cabinet.construction"),
            click("construction.upgrade"),
            shot("standard-upgrade-review"),
            click("preview.cancel"),
            shot("standard-upgrade-cancelled"),
            click("construction.upgrade"),
            click("preview.apply"),
            shot("standard-upgrade-applied"),
        ]
        .into();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "SawDraft · layout audit",
        options,
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app: app("compact"),
                steps,
                pending: vec![],
                delay: 15,
                phase: 0,
                frames: 0,
                output,
                drag: None,
                modifiers: Modifiers::NONE,
            }))
        }),
    )
}
