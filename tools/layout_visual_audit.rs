//! Developer-operated native visual audit. See docs/SIMPLE_DESIGN_QA.md for invocation.
#[path = "../tests/support/cut_accounting.rs"]
mod cut_accounting;
#[path = "../tests/support/island_variations.rs"]
mod island_variations;
#[path = "../tests/support/performance_house.rs"]
mod performance_house;
#[path = "../tests/support/upper_settings.rs"]
mod upper_variations;
#[path = "../tests/support/layout_variations.rs"]
mod variations;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use sawdraft::{persistence, ui::DesignerApp};
use std::{collections::VecDeque, path::PathBuf};
enum Step {
    RawClick(Pos2),
    CtrlClick(String),
    RawInput(Vec<Event>),
    Load(&'static str),
    SelectBookcase,
    SelectShelf,
    DragMirror,
    TweakFullHeightDrawer,
    DragFullHeight,
    SelectFullHeight,
    RecordHandoff,
    RecordRecovery,
    SaveScratch,
    ReopenScratch,
    EnableRecents,
    ExportScratch,
    QueueReportExport,
    WaitReports,
    OpenSibling(&'static str),
    Click(String),
    Edit(String, String),
    Shot(String),
    Drag(String, f32, bool),
    Scroll(f32),
    Reveal(String),
}
struct Audit {
    app: DesignerApp,
    screen: egui::Vec2,
    steps: VecDeque<Step>,
    pending: Vec<Event>,
    delay: u32,
    phase: u8,
    frames: u32,
    output: PathBuf,
    drag: Option<(Pos2, Pos2)>,
    modifiers: Modifiers,
    exploratory: bool,
    command_id: u64,
    report_audit: bool,
    report_started: Option<std::time::Instant>,
    report_busy_frames: u64,
    report_stage: &'static str,
    report_export_expected: Option<(sawdraft::application::ReportKey, String, String)>,
}
fn click(key: &str) -> Step {
    Step::Click(key.into())
}
fn save_shortcut() -> Step {
    Step::RawInput(vec![Event::Key {
        key: Key::S,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }])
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
    let mut project = if name == "diy-house" {
        persistence::load_project(std::path::Path::new(
            "output/pdf/density-house-source/house.cabinet.json",
        ))
        .unwrap()
    } else if name == "responsive" {
        let mut p = performance_house::house();
        p.name = "Large design responsiveness".into();
        p
    } else if matches!(name, "island-setup" | "island-misaligned") {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "Matching island rows".into();
        let mut r = Run::new("Kitchen island", RunKind::Island);
        r.id = "island".into();
        r.length = Length::whole(90);
        r.fitting_allowance = "1/2".parse().unwrap();
        for (row, prefix) in [(0, "front"), (1, "back")] {
            if row == 1 && name == "island-setup" {
                continue;
            }
            for (i, (x, w)) in [("0", "15"), ("15", "30"), ("45", "44 1/2")]
                .into_iter()
                .enumerate()
            {
                let mut c = Cabinet::preset(CabinetKind::Base, "Island drawers");
                c.id = format!("{prefix}-{i}");
                c.row = row;
                c.offset = x.parse().unwrap();
                c.width = w.parse().unwrap();
                r.cabinets.push(c);
            }
        }
        p.rooms[0].runs = vec![r];
        p
    } else if name == "laundry" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "Laundry planning".into();
        p.rooms[0].name = "Laundry".into();
        let mut r = Run::new("Laundry wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(90);
        p.rooms[0].runs = vec![r];
        p
    } else if name == "full-height" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "Build a full-height cabinet".into();
        p.rooms[0].name = "Study".into();
        let mut r = Run::new("Built-in wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(120);
        p.rooms[0].runs = vec![r];
        p
    } else if name == "mirrors" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "Bathroom mirrors".into();
        p.rooms[0].name = "Bathroom".into();
        let mut r = Run::new("Double vanity", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(96);
        let mut c = Cabinet::preset(CabinetKind::Sink, "Double sink vanity");
        c.id = "vanity".into();
        c.width = Length::whole(72);
        c.max_width = c.width;
        c.height = Length::whole(35);
        for center in [18, 54] {
            let mut sink = defaults::example_sink(Length::whole(20), Length::whole(24));
            sink.center_x = Length::whole(center);
            c.sinks.push(sink);
        }
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        p
    } else if name == "vanity-add" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::empty_project();
        p.name = "Bathroom vanity insertion".into();
        p.rooms[0].name = "Bathroom".into();
        let mut r = Run::new("Vanity wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(60);
        p.rooms[0].runs = vec![r];
        p
    } else if name == "misc-elements" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "Living room elements".into();
        p.rooms[0].name = "Living room".into();
        p.rooms[0].width = Length::whole(180);
        p.rooms[0].depth = Length::whole(144);
        let mut r = Run::new("Media wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(180);
        r.fitting_allowance = Length::ZERO;
        for (id, offset, kind) in [
            ("sink", 0, CabinetKind::Sink),
            ("base", 132, CabinetKind::Base),
        ] {
            let mut c = Cabinet::preset(kind, id);
            c.id = id.into();
            c.width = Length::whole(36);
            c.height = Length::whole(35);
            c.offset = Length::whole(offset);
            if kind == CabinetKind::Sink {
                c.sections[0].fronts[0].id = "sink-front".into();
                c.sections[0].fronts[0].height = Some(Length::whole(8));
            }
            r.cabinets.push(c);
        }
        p.rooms[0].runs = vec![r];
        p
    } else if name == "freezer-upper" {
        use sawdraft::{appliances, defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "Upright freezer upper".into();
        let mut r = Run::new("Freezer wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(96);
        r.fitting_allowance = Length::ZERO;
        let mut o = appliances::preset(ApplianceKind::Freezer, &r, 0, Length::whole(24));
        o.id = "freezer".into();
        r.appliance_openings.push(o);
        p.rooms[0].runs = vec![r];
        p
    } else if let Some(name) = name.strip_prefix("island-qa-") {
        island_variations::fixture(name)
    } else if name == "upper-settings" {
        upper_variations::fixture()
    } else if name == "fridge-settings" {
        upper_variations::fridge_fixture()
    } else if matches!(name, "second-wall" | "second-wall-legacy") {
        use sawdraft::{appliances, defaults, measure::Length, model::*};
        let n = Length::whole;
        let mut p = defaults::legacy_project();
        p.name = "Independent kitchen walls".into();
        let mut r = Run::new("First kitchen wall", RunKind::Wall);
        r.id = "first".into();
        r.x = n(0);
        r.length = n(144);
        let mut c = Cabinet::preset(CabinetKind::Base, "First wall cabinet");
        c.offset = n(90);
        c.width = n(30);
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        if name == "second-wall-legacy" {
            let mut r = Run::new("Positioned second wall", RunKind::Wall);
            r.id = "second".into();
            r.x = n(0);
            let mut c = Cabinet::preset(CabinetKind::Base, "Second wall base");
            c.width = n(30);
            r.cabinets.push(c);
            for x in [30, 60] {
                r.appliance_openings
                    .push(appliances::preset(ApplianceKind::Range, &r, 0, n(x)));
            }
            p.rooms[0].runs.push(r);
        }
        p
    } else if matches!(
        name,
        "wall-ownership" | "wall-legacy-shared" | "wall-room-clearance"
    ) {
        use sawdraft::{defaults, layout, measure::Length, model::*};
        let n = Length::whole;
        let mut p = defaults::legacy_project();
        p.name = "Windows stay on their walls".into();
        let mut run = Run::new("Window wall", RunKind::Wall);
        run.id = "wall".into();
        run.x = n(0);
        run.length = n(120);
        p.rooms[0].runs = vec![run.clone()];
        p = layout::add_wall_opening(
            &p,
            "wall",
            0,
            ObstacleKind::Window,
            "Original window",
            n(30),
            n(36),
            n(30),
            n(42),
        )
        .unwrap();
        p.rooms[0].obstacles[0].id = "window-a".into();
        if matches!(name, "wall-legacy-shared" | "wall-room-clearance") {
            if name == "wall-legacy-shared" {
                p.rooms[0].obstacles[0].wall_face = None;
            } else {
                p.rooms[0].obstacles[0].depth = n(2);
            }
            run.id = "other-wall".into();
            run.name = "Other wall".into();
            p.rooms[0].runs.push(run);
            if name == "wall-legacy-shared" {
                p.rooms[0].obstacles.push(Obstacle {
                    wall_face: None,
                    id: "legacy-pipe".into(),
                    name: "Pipe chase".into(),
                    kind: ObstacleKind::Plumbing,
                    x: n(80),
                    y: n(12),
                    z: n(0),
                    width: n(10),
                    depth: n(4),
                    height: n(80),
                    clearance: n(1),
                });
            }
        }
        p
    } else if matches!(name, "selection" | "selection-full" | "replacement") {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "Cabinet selection".into();
        p.rooms[0].width = Length::whole(180);
        let mut run = Run::new("Kitchen cabinets", RunKind::Wall);
        run.id = "wall".into();
        run.x = Length::ZERO;
        run.length = Length::whole(if name == "selection-full" { 90 } else { 120 });
        run.fitting_allowance = Length::ZERO;
        for (id, x, label) in [
            ("select-a", 0, "Left drawer cabinet"),
            ("select-b", 30, "Right drawer cabinet"),
        ] {
            let mut c = Cabinet::preset(CabinetKind::Base, label);
            c.id = id.into();
            c.offset = Length::whole(x);
            c.width = Length::whole(30);
            if name == "replacement" && id == "select-a" {
                c.name = "Beside the sink".into();
                c.width = "29 1/2".parse().unwrap();
                c.height = Length::whole(35);
                c.depth = "24 1/4".parse().unwrap();
                c.offset = "6 3/4".parse().unwrap();
                sawdraft::planning::BaseFrontLayout::TwoDrawers.apply(&mut c);
            }
            run.cabinets.push(c);
        }
        p.rooms[0].runs = vec![run];
        p
    } else if matches!(name, "appliance-fixes" | "stacked-fixes") {
        use sawdraft::{appliances, defaults, measure::Length, model::*};
        let n = Length::whole;
        let mut p = defaults::legacy_project();
        p.name = "Appliance and crown checks".into();
        let mut run = Run::new("Kitchen wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = n(120);
        run.fitting_allowance = Length::ZERO;
        let mut o = appliances::preset(ApplianceKind::Dishwasher, &run, 0, n(0));
        o.id = "dishwasher".into();
        run.appliance_openings.push(o);
        for (id, x) in [("left", 0), ("middle", 30), ("right", 60)] {
            let mut c = Cabinet::preset(CabinetKind::Upper, id);
            c.id = id.into();
            c.offset = n(x);
            c.width = n(30);
            c.height = n(54);
            c.mount_height = n(54);
            run.cabinets.push(c);
        }
        p.rooms[0].runs = vec![run];
        if name == "stacked-fixes" {
            for id in ["left", "middle", "right"] {
                p = sawdraft::planning::stack_upper(&p, id, DoorInfill::Glass).unwrap();
                let owner = sawdraft::crown::owner(&p, id).unwrap();
                p.cabinet_mut(&owner.id).unwrap().id = format!("top-{id}");
            }
        }
        p
    } else if name == "catalog" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "House cabinets".into();
        p.rooms[0].name = "Kitchen and breakfast room".into();
        let mut run = Run::new("Kitchen sink and dishwasher wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = Length::whole(120);
        let mut c = Cabinet::preset(CabinetKind::Base, "Three drawer cabinet");
        c.id = "base".into();
        c.width = Length::whole(30);
        run.cabinets.push(c);
        p.rooms[0].runs = vec![run];
        let mut spare = p
            .hardware
            .iter()
            .find(|h| h.kind == HardwareKind::ShelfPin)
            .unwrap()
            .clone();
        spare.id = "catalog-spare".into();
        spare.name = "Spare shelf support for garage".into();
        spare.sku = "SPARE-08".into();
        p.hardware.push(spare);
        let mut stock = p.stocks[0].clone();
        stock.id = "catalog-offer".into();
        stock.name = "Spare small supplier sample".into();
        stock.width = Length::whole(1);
        stock.length = Length::whole(1);
        p.stocks.push(stock);
        p
    } else if matches!(name, "build-standard" | "build-legacy") {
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
    } else if name == "files-replace" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        p.name = "Outgoing saved design".into();
        p.revision = 132;
        let mut r = Run::new("Saved wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(120);
        let mut c = Cabinet::preset(CabinetKind::Base, "Original cabinet");
        c.id = "original".into();
        c.width = Length::whole(30);
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
        let folder =
            std::env::temp_dir().join(format!("sawdraft-open-native-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&folder).unwrap();
        let first = folder.join("First.cabinet.json");
        persistence::save_project(&p, &first).unwrap();
        let mut incoming = p.clone();
        incoming.name = "Incoming saved design".into();
        let mut c = Cabinet::preset(CabinetKind::Base, "Incoming cabinet");
        c.id = "incoming".into();
        c.offset = Length::whole(36);
        c.width = Length::whole(30);
        incoming.rooms[0].runs[0].cabinets.push(c);
        persistence::save_project(&incoming, &folder.join("Second.cabinet.json")).unwrap();
        project_path = Some(first);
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
    } else if name == "novice" {
        sawdraft::defaults::empty_project()
    } else if name == "repeat-shelves" {
        use sawdraft::{defaults, measure::Length, model::*};
        let mut p = defaults::legacy_project();
        let mut r = Run::new("Shelf test wall", RunKind::Wall);
        r.id = "wall".into();
        r.length = Length::whole(120);
        let mut c = Cabinet::preset(CabinetKind::Upper, "Upper cabinet");
        c.id = "upper".into();
        c.width = Length::whole(30);
        c.height = Length::whole(54);
        c.mount_height = Length::whole(54);
        c.sections[0].shelves.push(Shelf {
            id: "old-shelf".into(),
            kind: ShelfKind::Adjustable,
            elevation: Length::whole(18),
            depth: Length::whole(10),
        });
        r.cabinets.push(c);
        p.rooms[0].runs = vec![r];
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
    if !(name.starts_with("shopping") || name.starts_with("plans") || name == "novice") {
        app.cabinet_id = None;
        app.selected = if name.starts_with("island-qa-") {
            "island"
        } else {
            "wall"
        }
        .into();
    }
    app
}
impl Audit {
    /// Coordinate-only control for exploratory audits: actions are chosen from screenshots.
    fn exploratory_action(&mut self) {
        let path = self.output.join("action.json");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return;
        };
        let id = v["id"].as_u64().unwrap_or(0);
        if id <= self.command_id {
            return;
        }
        self.command_id = id;
        if v["quit"].as_bool() == Some(true) {
            std::process::exit(0);
        }
        let pos = |key: &str| {
            egui::pos2(
                v[key][0].as_f64().unwrap() as f32,
                v[key][1].as_f64().unwrap() as f32,
            )
        };
        self.modifiers = Modifiers::NONE;
        if v.get("click").is_some() {
            self.steps.push_back(Step::RawClick(pos("click")));
        } else {
            let mut events = vec![];
            for (key, pressed) in [("down", true), ("up", false)] {
                if v.get(key).is_some() {
                    let p = pos(key);
                    events.extend([
                        Event::PointerMoved(p),
                        Event::PointerButton {
                            pos: p,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ]);
                }
            }
            if v.get("move").is_some() {
                events.push(Event::PointerMoved(pos("move")));
            }
            if let Some(text) = v["text"].as_str() {
                if v["replace"].as_bool() == Some(true) {
                    events.push(Event::Key {
                        key: Key::A,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers {
                            ctrl: true,
                            command: true,
                            ..Modifiers::NONE
                        },
                    });
                }
                events.push(Event::Text(text.into()));
                if v["enter"].as_bool() == Some(true) {
                    events.push(Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
            if let Some(key) = v["key"].as_str() {
                let key = match key {
                    "Escape" => Key::Escape,
                    "Enter" => Key::Enter,
                    "Delete" => Key::Delete,
                    "Backspace" => Key::Backspace,
                    "Z" => Key::Z,
                    "S" => Key::S,
                    _ => panic!("Unsupported exploratory key"),
                };
                self.modifiers = Modifiers {
                    ctrl: v["ctrl"].as_bool() == Some(true),
                    command: v["ctrl"].as_bool() == Some(true),
                    ..Modifiers::NONE
                };
                events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: self.modifiers,
                });
            }
            if let Some(amount) = v["scroll"].as_f64() {
                events.extend([
                    Event::PointerMoved(pos("at")),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., amount as f32),
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
            self.steps.push_back(Step::RawInput(events));
        }
        self.steps.push_back(shot(&format!("explore-{id:03}")));
    }
    fn advance(&mut self) {
        // Input traces record attempted actions; accepted-state assertions/snapshots
        // supply outcome evidence. Never log imported JSON or user-entered text.
        match self.steps.front() {
            Some(Step::Click(key)) => println!("INPUT\tclick\t{key}"),
            Some(Step::Edit(key, _)) => println!("INPUT\tedit\t{key}"),
            Some(Step::CtrlClick(key)) => println!("INPUT\tmodified-click\t{key}"),
            Some(Step::Drag(key, _, _)) => println!("INPUT\tdrag\t{key}"),
            _ => {}
        }
        self.steps.pop_front();
        self.phase = 0;
        self.delay = 12;
        self.drag = None;
    }
    fn check(&self, label: &str) {
        let p = self.app.session.project();
        if label.starts_with("fabrication-") && label != "fabrication-before" {
            let before =
                persistence::load_project(&self.output.join("fabrication-before.cabinet.json"))
                    .unwrap();
            assert_eq!(
                *p, before,
                "Changing fabrication display units must not resize or edit the project"
            );
        }
        if label.starts_with("typed-upper-") {
            let cabinets = &p.rooms[0].runs[0].cabinets;
            let split = label != "typed-upper-resized";
            assert_eq!(cabinets.len(), if split { 2 } else { 1 });
            assert_eq!(
                cabinets[0].height,
                sawdraft::measure::Length::whole(if split { 27 } else { 54 })
            );
            if split {
                assert_eq!(
                    cabinets[1].mount_height,
                    sawdraft::measure::Length::whole(81)
                );
                assert_eq!(cabinets[0].stack_group, cabinets[1].stack_group);
            }
        }
        if label == "typed-fitting-return" {
            assert_eq!(
                p.rooms[0].runs[0].fitting_allowance,
                sawdraft::measure::Length::whole(1)
            );
            assert!(self.app.widget_rects.contains_key("run.allowance"));
        }
        if label.starts_with("files-") {
            use sawdraft::measure::Length;
            match label {
                "files-edited" | "files-saved" | "files-plans" | "files-shopping" => {
                    assert_eq!(p.rooms[0].runs[0].length, Length::whole(108));
                    assert_eq!(self.app.session.dirty, label == "files-edited");
                }
                "files-kept-editing" => {
                    assert_eq!(p.rooms[0].runs[0].length, Length::whole(114));
                    assert!(self.app.session.dirty);
                }
                "files-new" => assert!(p.rooms.iter().all(|r| r.runs.is_empty())),
                "files-first-project-saved" | "files-first-project-reopened" => {
                    assert_eq!(p.rooms[0].runs[0].cabinets.len(), 1);
                    assert_eq!(p.rooms[0].runs[0].cabinets[0].width, Length::whole(30));
                    assert_eq!(
                        *p,
                        persistence::load_project(self.app.session.path.as_ref().unwrap()).unwrap()
                    );
                    assert!(!self.app.session.dirty);
                }
                "files-primary-with-recovery" | "files-primary-with-corrupt-sidecar" => {
                    assert_eq!(p.name, "Workshop cabinets");
                    assert!(!self.app.session.dirty);
                    let path = self.app.session.path.as_ref().unwrap();
                    assert_eq!(*p, persistence::load_project(path).unwrap());
                    assert!(persistence::recovery_path(path).exists());
                    assert!(
                        !self
                            .app
                            .widget_rects
                            .keys()
                            .any(|key| key.starts_with("recovery."))
                    );
                }
                _ => {}
            }
        }
        if label == "alpha-cuts" {
            assert!(
                self.app
                    .widget_rects
                    .keys()
                    .any(|key| key.starts_with("blank.labels.")),
                "Cut batches must be rendered"
            );
        }
        if label.starts_with("alpha-") && label != "alpha-empty" {
            use sawdraft::{measure::Length, model::Severity};
            let run = &p.rooms[0].runs[0];
            assert_eq!(run.length, Length::whole(96));
            let count = if matches!(
                label,
                "alpha-first" | "alpha-edited" | "alpha-undo" | "alpha-redo"
            ) {
                1
            } else {
                2
            };
            assert_eq!(run.cabinets.len(), count);
            let first_width = if matches!(label, "alpha-first" | "alpha-undo") {
                30
            } else {
                24
            };
            assert_eq!(run.cabinets[0].width, Length::whole(first_width));
            assert!(
                !self
                    .app
                    .session
                    .design()
                    .issues
                    .iter()
                    .any(|i| i.severity == Severity::Error),
                "Unexpected blocking design error: {:?}",
                self.app.session.design().issues
            );
            if count == 2 {
                assert_eq!(run.cabinets[1].width, Length::whole(36));
            }
            if matches!(
                label,
                "alpha-reopened"
                    | "alpha-shopping"
                    | "alpha-plans"
                    | "alpha-cuts"
                    | "alpha-exported"
            ) {
                let saved =
                    persistence::load_project(&self.output.join("My first project.cabinet.json"))
                        .unwrap();
                assert_eq!(*p, saved, "Browsing/output changed the saved design");
                assert!(!self.app.session.dirty);
            }
        }
        if label.starts_with("settings-") {
            assert!(
                egui::Rect::from_min_size(Pos2::ZERO, self.screen)
                    .contains_rect(self.app.widget_rects["setup.close"]),
                "Done must remain visible in {label}"
            );
            assert_eq!(p.revision, 1, "Browsing settings must not edit the project");
        }
        if label.starts_with("disclosure-") {
            let field = match label {
                "disclosure-drawers" => Some(format!(
                    "front.{}.height",
                    p.cabinet("drawers").unwrap().2.sections[0].fronts[0].id
                )),
                "disclosure-position" => Some("cabinet.offset".into()),
                "disclosure-fitting" => Some("cabinet.scribe_left".into()),
                "disclosure-construction" => Some("construction.upgrade".into()),
                _ => None,
            };
            if let Some(field) = field {
                assert!(
                    self.app.widget_rects["details.viewport"]
                        .contains(self.app.widget_rects[&field].center()),
                    "Expanded field is hidden: {field}"
                );
            }
            if label == "disclosure-stacked" {
                assert!(!self.app.widget_rects.contains_key("cabinet.add_above"));
            }
            if label == "disclosure-new-plans" {
                assert!(!self.app.widget_rects.contains_key("plans.recorded_work"));
            }
            if label == "disclosure-add-layouts" {
                assert!(self.app.widget_rects.contains_key("preset.vanity"));
                assert!(!self.app.widget_rects.contains_key("insert.more_layouts"));
            }
        }
        if matches!(
            label,
            "assembly-stack-modal" | "assembly-stack-edited" | "assembly-bookcase-modal"
        ) {
            assert_eq!(
                self.app.insertion_preparation_count(),
                if label == "assembly-stack-modal" {
                    1
                } else {
                    2
                }
            );
            let previews = self
                .app
                .widget_rects
                .keys()
                .filter(|key| key.starts_with("insert.preview."))
                .count();
            if label == "assembly-bookcase-modal" {
                assert!(
                    self.app
                        .widget_rects
                        .contains_key("bookcase.insert.preview")
                );
                assert!(previews > 0);
            } else {
                assert_eq!(previews, 2);
            }
            assert!(self.app.widget_rects.contains_key("insert.destination"));
        }
        if matches!(label, "assembly-stack-added" | "assembly-stack-reopened") {
            use sawdraft::{measure::Length, model::*};
            let uppers: Vec<_> = p.rooms[0].runs[0]
                .cabinets
                .iter()
                .filter(|c| c.kind == CabinetKind::Upper)
                .collect();
            assert_eq!(uppers.len(), 2);
            assert!(uppers.iter().all(|c| c.width == Length::whole(27)));
            assert_eq!(uppers[0].stack_group, uppers[1].stack_group);
            assert_eq!(
                uppers.iter().find(|c| c.square_top_doors).unwrap().sections[0].fronts[0].infill,
                DoorInfill::Glass
            );
        }
        if matches!(
            label,
            "assembly-bookcase-added" | "assembly-bookcase-reopened"
        ) {
            let root = p.rooms[0].runs[0]
                .cabinets
                .iter()
                .find(|c| c.bookcase.is_some())
                .unwrap();
            assert_eq!(root.width, sawdraft::measure::Length::whole(24));
            assert_eq!(root.offset, sawdraft::measure::Length::whole(150));
        }
        if label.starts_with("island-matched") || label == "island-aligned-existing" {
            let r = &p.rooms[0].runs[0];
            assert_eq!(r.cabinets.len(), 6);
            assert!(sawdraft::layout::island_back_matches(r));
            assert_eq!(r.fitting_allowance, sawdraft::measure::Length::ZERO);
        }
        if label == "responsive-modal" || label == "responsive-edited" {
            assert_eq!(
                self.app.insertion_preparation_count(),
                if label == "responsive-modal" { 1 } else { 2 }
            );
        }
        if label == "responsive-added" {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 6);
            assert_eq!(
                p.cabinet(&self.app.selected).unwrap().2.width,
                sawdraft::measure::Length::whole(27)
            );
        }
        if label == "laundry-added" || label == "laundry-reopened" {
            use sawdraft::model::*;
            let r = &p.rooms[0].runs[0];
            assert_eq!(r.appliance_openings.len(), 2);
            assert_eq!(r.appliance_openings[0].kind, ApplianceKind::Washer);
            assert_eq!(r.appliance_openings[1].kind, ApplianceKind::Dryer);
            assert_eq!(
                r.appliance_openings[1].offset,
                sawdraft::measure::Length::whole(32)
            );
        }
        if label.starts_with("full-height-")
            && label != "full-height-dialog"
            && label != "full-height-deleted"
        {
            use sawdraft::{measure::Length, model::*};
            let r = &p.rooms[0].runs[0];
            let g = &r.built_ins[0];
            let root = p.cabinet(&g.columns[0].modules[0]).unwrap().2;
            assert!(g.full_height.is_some());
            assert_eq!(root.sections[0].fronts.len(), 4);
            assert_eq!(g.columns[0].modules.len(), 3);
            assert!(
                root.sections[0]
                    .fronts
                    .iter()
                    .all(|f| f.kind == FrontKind::Drawer)
            );
            assert_eq!(
                root.height,
                Length::whole(31)
                    + Length::inch(1, 2)
                    + if label == "full-height-added" {
                        Length::ZERO
                    } else {
                        Length::whole(4)
                    }
            );
            if label == "full-height-dragged" {
                assert_eq!(g.offset, Length::whole(6));
            }
            assert_eq!(
                r.platform_spans
                    .as_ref()
                    .unwrap()
                    .iter()
                    .filter(|s| s.platform.enabled)
                    .count(),
                r.built_ins.len()
            );
            assert!(!self.app.widget_rects.contains_key("preview.apply"));
        }
        if label == "full-height-deleted" {
            assert!(p.rooms[0].runs[0].cabinets.is_empty());
        }
        if label.starts_with("mirror-") {
            use sawdraft::{measure::Length, model::*};
            let mirrors: Vec<_> = p.rooms[0].runs[0]
                .appliance_openings
                .iter()
                .filter(|o| o.kind == ApplianceKind::Mirror)
                .collect();
            assert_eq!(
                mirrors.len(),
                if matches!(label, "mirror-pair" | "mirror-preview" | "mirror-reopened") {
                    2
                } else {
                    1
                }
            );
            assert_eq!(
                (
                    mirrors[0].width,
                    mirrors[0].height,
                    mirrors[0].depth,
                    mirrors[0].mount_height
                ),
                (
                    Length::whole(24),
                    Length::whole(36),
                    Length::whole(1),
                    Length::whole(42)
                )
            );
            assert_eq!(
                mirrors[0].offset,
                Length::whole(if label == "mirror-dragged" { 18 } else { 6 })
            );
            if mirrors.len() == 2 {
                assert_eq!(mirrors[1].offset, Length::whole(42));
            }
            assert!(!self.app.widget_rects.contains_key("preview.apply"));
        }
        if label.starts_with("vanity-added") || label == "vanity-reopened" {
            use sawdraft::{measure::Length, model::*};
            let c = &p.rooms[0].runs[0].cabinets;
            assert_eq!(c.len(), 3);
            assert_eq!(c[0].kind, CabinetKind::Sink);
            assert_eq!(c[1].kind, CabinetKind::Base);
            assert_eq!(c[2].kind, CabinetKind::Sink);
            for (index, cabinet) in c.iter().enumerate() {
                assert_eq!(cabinet.width, Length::whole(36));
                assert_eq!(cabinet.offset, Length::whole(index as i64 * 36));
            }
            assert_eq!(self.app.workspace, sawdraft::ui::Workspace::Elevation);
            assert!(!self.app.widget_rects.contains_key("preview.apply"));
            assert!(!self.app.widget_rects.contains_key("insert.cancel"));
        }
        if label == "vanity-too-small" || label == "vanity-too-small-again" {
            assert!(p.rooms[0].runs[0].cabinets.is_empty());
            assert!(self.app.widget_rects.contains_key("insert.feedback"));
            assert!(!self.app.widget_rects.contains_key("preview.apply"));
        }
        if label == "vanity-undone" {
            assert!(p.rooms[0].runs[0].cabinets.is_empty());
        }
        if label == "misc-sink-existing" || label == "misc-sink-standard" {
            assert_eq!(
                p.rooms[0].runs[0].cabinets[0].sections[0].fronts[0].height,
                Some(sawdraft::measure::Length::whole(
                    if label == "misc-sink-existing" { 8 } else { 6 }
                ))
            );
        }
        if label.starts_with("misc-accepted") || label == "misc-reopened" {
            use sawdraft::{measure::Length, model::*};
            let r = &p.rooms[0].runs[0];
            assert_eq!(
                r.cabinets[0].sections[0].fronts[0].height,
                Some(Length::whole(6))
            );
            assert!(r.appliance_openings.iter().any(
                |o| o.kind == ApplianceKind::Television && o.mount_height == Length::whole(48)
            ));
            if label != "misc-accepted-tv" {
                assert!(
                    r.appliance_openings
                        .iter()
                        .any(|o| o.kind == ApplianceKind::Fireplace
                            && o.mount_height == Length::ZERO)
                );
            }
            assert!(
                !self
                    .app
                    .session
                    .design()
                    .issues
                    .iter()
                    .any(|i| i.field == "appliance")
            );
        }
        if label == "misc-room-width" || label == "misc-room-depth" {
            assert_eq!(p.rooms[0].runs.len(), 2);
            assert_eq!(
                p.rooms[0].runs[1].length,
                sawdraft::measure::Length::whole(if label == "misc-room-width" {
                    180
                } else {
                    144
                })
            );
            assert_eq!(
                p.rooms[0].runs[0].length,
                sawdraft::measure::Length::whole(180)
            );
        }
        if matches!(
            label,
            "freezer-upper-added"
                | "freezer-upper-undo"
                | "freezer-upper-readded"
                | "freezer-upper-reopened"
                | "freezer-upper-gap"
        ) {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 1);
            let c = &p.rooms[0].runs[0].cabinets[0];
            assert_eq!(c.above_appliance.as_ref().unwrap().opening_id, "freezer");
            assert_eq!(c.width, sawdraft::measure::Length::whole(30));
            let gap = label == "freezer-upper-gap";
            assert_eq!(
                (c.mount_height, c.height),
                (
                    sawdraft::measure::Length::whole(if gap { 78 } else { 72 }),
                    sawdraft::measure::Length::whole(if gap { 30 } else { 36 })
                )
            );
            assert!(
                !self
                    .app
                    .widget_rects
                    .contains_key("drawing.fridge-upper:freezer")
            );
        }
        if label == "freezer-upper-deleted" {
            assert!(p.rooms[0].runs[0].cabinets.is_empty());
            assert!(
                self.app
                    .widget_rects
                    .contains_key("drawing.fridge-upper:freezer")
            );
        }

        if label.starts_with("open-incoming-") || label.starts_with("open-saved-") {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 2);
            assert_eq!(p.name, "Incoming saved design");
            assert_eq!(p.revision, 132);
            assert!(!self.app.session.dirty);
            assert!(!self.app.widget_rects.contains_key("preview.cancel"));
        }
        if label.starts_with("automatic-open-missing") || label == "automatic-open-invalid" {
            assert_eq!(
                p.cabinet("original").unwrap().2.width,
                sawdraft::measure::Length::whole(42)
            );
            assert!(self.app.session.can_undo());
            assert!(!self.app.widget_rects.contains_key("unsaved.cancel"));
            assert_eq!(
                persistence::load_project(self.app.session.path.as_ref().unwrap()).unwrap(),
                *p
            );
            if label == "automatic-open-invalid" {
                assert!(self.app.widget_rects.contains_key("transition.fix_input"));
            } else {
                assert!(self.app.report_status().contains("Could not open"));
            }
        }
        if label.starts_with("open-original-") {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 1);
            assert_eq!(p.name, "Outgoing saved design");
            assert!(!self.app.session.dirty);
        }
        if label == "open-clean-new" {
            assert!(
                p.rooms
                    .iter()
                    .flat_map(|r| &r.runs)
                    .all(|r| r.cabinets.is_empty())
            );
            assert!(!self.app.session.dirty);
            assert!(!self.app.widget_rects.contains_key("preview.cancel"));
        }

        if label == "island-back-copy" {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 5);
            assert_eq!(p.cabinet(&self.app.selected).unwrap().2.row, 1);
        }
        if label == "island-back-copy-deleted" {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 4);
        }
        if label == "appliance-only-top" {
            let r = &p.rooms[0].runs[0];
            assert_eq!(
                sawdraft::placement::body_origin(p, r, &r.cabinets[0])[1],
                sawdraft::measure::Length::whole(33)
            );
        }
        if let Some(count) = label
            .strip_prefix("wall-created-")
            .and_then(|v| v.parse::<usize>().ok())
        {
            assert_eq!(p.rooms[0].runs.len(), count);
            assert_eq!(self.app.run_id, p.rooms[0].runs[count - 1].id);
        }
        if label.starts_with("wall-menu-") {
            let footer = self.app.widget_rects["space.add_run"];
            assert!(
                footer.top() > self.app.widget_rects["design.run"].bottom()
                    && footer.bottom() < 700.
            );
        }
        if let Some(count) = label
            .strip_prefix("shelf-created-")
            .and_then(|v| v.parse::<usize>().ok())
        {
            let shelves = &p.cabinet("upper").unwrap().2.sections[0].shelves;
            assert_eq!(shelves.len(), count);
            assert_eq!(shelves[0].id, "old-shelf");
            assert_eq!(shelves[0].elevation, sawdraft::measure::Length::whole(18));
            let mut z = shelves.iter().map(|s| s.elevation).collect::<Vec<_>>();
            z.sort();
            assert!(z.windows(2).all(|w| w[1] - w[0] >= "3/4".parse().unwrap()));
        }
        if let Some(count) = label
            .strip_prefix("room-created-")
            .and_then(|s| s.parse::<usize>().ok())
        {
            assert_eq!(
                p.rooms.len(),
                count,
                "Room creation must be accepted, not just captured"
            );
            assert_eq!(self.app.room_id, p.rooms.last().unwrap().id);
        }
        if label.starts_with("room-menu-") || label.starts_with("many-rooms-") {
            let footer = self.app.widget_rects["space.add_room"];
            assert!(footer.top() > self.app.widget_rects["design.room"].bottom());
            assert!(footer.bottom() < 700.);
        }
        if matches!(
            label,
            "upper-room-height" | "upper-project-height" | "upper-width-retained"
        ) {
            for id in ["kitchen-a", "kitchen-b", "kitchen-other-wall"] {
                assert_eq!(upper_variations::height(p, id), upper_variations::n(16));
            }
            if label != "upper-room-height" {
                assert_eq!(
                    upper_variations::height(p, "laundry-a"),
                    upper_variations::n(16)
                );
            }
        }
        if label == "fridge-extra-gap" {
            let c = p.cabinet("fridge-upper").unwrap().2;
            assert_eq!(
                (c.mount_height, c.height),
                (upper_variations::n(76), upper_variations::n(32))
            );
        }
        if label == "fridge-manual-height" {
            let c = p.cabinet("fridge-upper").unwrap().2;
            assert_eq!(c.height, upper_variations::n(20));
            assert!(!c.above_appliance.as_ref().unwrap().auto_height);
        }
        if label == "second-wall-filled" || label == "legacy-wall-fixed" {
            let r = &p.rooms[0].runs[1];
            assert_eq!((r.cabinets.len(), r.appliance_openings.len()), (2, 2));
        }
        if label == "legacy-add-ready" {
            assert!(self.app.widget_rects.contains_key("insert.width"));
            assert_eq!(p.rooms[0].runs[1].cabinets.len(), 1);
        }
        if label.starts_with("wall-window-") {
            let original = p.rooms[0]
                .obstacles
                .iter()
                .find(|o| o.id == "window-a")
                .unwrap();
            assert_eq!(
                original.width,
                sawdraft::measure::Length::whole(if label == "wall-window-edited" {
                    42
                } else {
                    36
                })
            );
            assert_eq!(original.wall_face.as_ref().unwrap().run_id, "wall");
            if matches!(label, "wall-window-new-empty" | "wall-window-new-deleted") {
                assert!(!self.app.widget_rects.contains_key("drawing.window-a"));
                assert_eq!(p.rooms[0].obstacles.len(), 1);
            }
            if label == "wall-window-new-own" {
                assert_eq!(p.rooms[0].obstacles.len(), 2);
                assert!(!self.app.widget_rects.contains_key("drawing.window-a"));
            }
        }
        if label.starts_with("replace-") {
            let c = p.cabinet("select-a").unwrap().2;
            assert_eq!(
                (c.width, c.height, c.depth, c.offset),
                (
                    "29 1/2".parse().unwrap(),
                    "35".parse().unwrap(),
                    "24 1/4".parse().unwrap(),
                    "6 3/4".parse().unwrap()
                )
            );
            assert_eq!(
                c.sections[0].fronts.len(),
                if label == "replace-after" { 3 } else { 2 }
            );
        }
        if label == "appliance-copied" {
            assert_eq!(p.rooms[0].runs[0].appliance_openings.len(), 2);
        }
        if label == "crowns-all" {
            assert_eq!(
                p.rooms[0].runs[0]
                    .cabinets
                    .iter()
                    .filter(|c| c.crown.is_some())
                    .count(),
                3
            );
        }
        if label == "hood-added" {
            assert!(
                p.rooms[0].runs[0]
                    .appliance_openings
                    .iter()
                    .any(|o| o.kind == sawdraft::model::ApplianceKind::RangeHood)
            );
        }
        if label == "selection-copied" {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 4);
        }
        if label == "selection-deleted" {
            assert!(p.rooms[0].runs[0].cabinets.is_empty());
        }
        if matches!(
            label,
            "selection-two"
                | "selection-undo"
                | "selection-cleared"
                | "selection-no-room"
                | "selection-single-again"
        ) {
            assert_eq!(p.rooms[0].runs[0].cabinets.len(), 2);
        }
        if label == "catalog-removed" {
            assert!(p.hardware_item("catalog-spare").is_none());
        }
        if matches!(label, "catalog-restored" | "catalog-protected") {
            assert!(p.hardware_item("catalog-spare").is_some());
        }
        if label == "catalog-protected" {
            assert!(p.hardware_item("blum-563h5330b-v15").is_some());
        }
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
        assert!(
            self.exploratory || self.frames < 15000,
            "Native audit timeout"
        );
        let started = std::time::Instant::now();
        self.app.show(ctx);
        if self.app.session.project().name == "Large design responsiveness"
            || self.output.to_string_lossy().contains("diy-house")
        {
            println!(
                "FRAME_MS {:.3} preparations={}",
                started.elapsed().as_secs_f64() * 1000.,
                self.app.insertion_preparation_count()
            );
        }
        if self.report_audit {
            let busy = self.app.report_work_pending();
            if busy {
                self.report_started.get_or_insert(started);
                self.report_busy_frames += 1;
            } else if let Some(begin) = self.report_started.take() {
                println!(
                    "REPORT_JOB_MS stage={} elapsed={:.3} frames={} status={}",
                    self.report_stage,
                    begin.elapsed().as_secs_f64() * 1000.,
                    self.report_busy_frames,
                    self.app.report_status()
                );
                self.report_busy_frames = 0;
            }
            println!(
                "REPORT_FRAME_MS stage={} busy={} elapsed={:.3}",
                self.report_stage,
                busy,
                started.elapsed().as_secs_f64() * 1000.
            );
        }
        for key in &self.app.activated_controls {
            println!("RECEIVED\t{key}");
        }

        ctx.request_repaint();
        if self.delay > 0 {
            self.delay -= 1;
            return;
        }
        if self.steps.is_empty() && self.exploratory {
            self.exploratory_action();
        }
        let Some(step) = self.steps.front() else {
            if self.exploratory {
                return;
            }
            std::process::exit(0);
        };
        match step {
            Step::RawInput(events) => {
                self.pending = events.clone();
                self.advance();
            }
            Step::CtrlClick(key) => {
                self.modifiers = Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                };
                let pos = self.app.widget_rects[key].center();
                self.pending = vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: self.phase == 0,
                        modifiers: self.modifiers,
                    },
                ];
                if self.phase == 0 {
                    self.phase = 1;
                } else {
                    self.advance();
                }
            }
            Step::RawClick(pos) => {
                self.pending = vec![
                    Event::PointerMoved(*pos),
                    Event::PointerButton {
                        pos: *pos,
                        button: PointerButton::Primary,
                        pressed: self.phase == 0,
                        modifiers: Modifiers::NONE,
                    },
                ];
                if self.phase == 0 {
                    self.phase = 1;
                } else {
                    self.advance();
                }
            }
            Step::EnableRecents => {
                self.app
                    .enable_recent_projects(self.output.join("recent-projects.json"));
                self.advance();
            }
            Step::SaveScratch => {
                self.app
                    .session
                    .save_as(&self.output.join("My first project.cabinet.json"))
                    .unwrap();
                self.advance();
            }
            Step::OpenSibling(name) => {
                let path = self
                    .app
                    .session
                    .path
                    .as_ref()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join(name);
                self.app.queue_open_project(path);
                self.advance();
            }
            Step::ReopenScratch => {
                let path = self.output.join("My first project.cabinet.json");
                self.app = DesignerApp::new(persistence::load_project(&path).unwrap(), Some(path));
                self.advance();
            }
            Step::WaitReports => {
                if !self.app.report_work_pending() {
                    if self.report_stage == "export" {
                        let (expected_key, project_name, scope_name) =
                            self.report_export_expected.as_ref().unwrap();
                        let (key, message, succeeded) = self.app.report_export_feedback().expect(
                            "export must deliver terminal feedback before audit completion",
                        );
                        assert!(succeeded, "native export failed: {message}");
                        assert_eq!(
                            key, expected_key,
                            "export feedback must name the captured source and scope"
                        );
                        assert!(
                            message.contains(project_name) && message.contains(scope_name),
                            "captured context missing from terminal feedback: {message}"
                        );
                        if let Some(rect) = self.app.widget_rects.get("report.export_feedback") {
                            assert!(
                                egui::Rect::from_min_size(Pos2::ZERO, self.screen)
                                    .contains_rect(*rect),
                                "terminal export feedback must fit in the native window"
                            );
                            println!("REPORT_EXPORT_DELIVERED_VISIBLE {message}");
                        } else {
                            self.phase += 1;
                            assert!(
                                self.phase < 3,
                                "terminal export feedback was delivered but never rendered"
                            );
                            return;
                        }
                    }
                    self.advance();
                }
            }
            Step::QueueReportExport => {
                self.report_stage = "export";
                let started = std::time::Instant::now();
                let (key, scope_name) = self
                    .app
                    .request_export_to(&self.output.join("background-packet"))
                    .unwrap();
                self.report_export_expected =
                    Some((key, self.app.session.project().name.clone(), scope_name));
                self.report_started = Some(started);
                self.advance();
            }
            Step::ExportScratch => {
                let p = self.app.session.project();
                let d = self.app.session.design();
                let cuts = sawdraft::cutting::optimize(p, d);
                cut_accounting::reconcile(p, d, &cuts).unwrap();
                let source = self
                    .app
                    .session
                    .report_source()
                    .with_scope(
                        "project",
                        &p.id,
                        &p.name,
                        sawdraft::application::PurchaseBasis::IndependentScope,
                    )
                    .unwrap();
                let files = sawdraft::export::export_project_scope(
                    &source,
                    &self.output.join("packet"),
                    false,
                )
                .unwrap();
                assert!(
                    files
                        .iter()
                        .any(|f| f.extension().is_some_and(|s| s == "pdf"))
                );
                assert!(
                    files
                        .iter()
                        .all(|f| std::fs::metadata(f).unwrap().len() > 0)
                );
                println!(
                    "EXPORT\t{} files; {} source part rows",
                    files.len(),
                    d.parts.len()
                );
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
            Step::Reveal(key) => {
                let rect = self.app.widget_rects[key];
                let view = self.app.widget_rects["workshop.viewport"];
                let target_y = view.top() + 16.;
                if (rect.top() - target_y).abs() < 16. || view.shrink(4.).contains_rect(rect) {
                    self.advance();
                } else {
                    self.pending = vec![
                        Event::PointerMoved(view.center()),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0., (target_y - rect.top()).clamp(-650., 650.)),
                            modifiers: Modifiers::NONE,
                        },
                    ];
                    self.delay = 8;
                }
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
            Step::TweakFullHeightDrawer => {
                let g = &self.app.session.project().rooms[0].runs[0].built_ins[0];
                let root = self
                    .app
                    .session
                    .project()
                    .cabinet(&g.columns[0].modules[0])
                    .unwrap()
                    .2;
                let key = format!("full.drawer.{}", root.sections[0].fronts[0].id);
                self.steps.pop_front();
                self.steps.push_front(Step::Edit(key, "10".into()));
                self.phase = 0;
            }
            Step::SelectFullHeight => {
                let root =
                    &self.app.session.project().rooms[0].runs[0].built_ins[0].columns[0].modules[0];
                let key = format!("drawing.{root}");
                self.steps.pop_front();
                self.steps.push_front(click(&key));
                self.phase = 0;
            }
            Step::DragFullHeight => {
                let root =
                    &self.app.session.project().rooms[0].runs[0].built_ins[0].columns[0].modules[0];
                let key = format!("drawing.{root}");
                self.steps.pop_front();
                self.steps.push_front(Step::Drag(key, 6., true));
                self.phase = 0;
            }
            Step::DragMirror => {
                let mirror = self.app.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .iter()
                    .find(|o| o.kind == sawdraft::model::ApplianceKind::Mirror)
                    .unwrap();
                let key = format!("drawing.{}", mirror.id);
                self.steps.pop_front();
                self.steps.push_front(Step::Drag(key, 12., true));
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
                // Fixtures are independent launches: do not carry popup/disclosure state.
                ctx.memory_mut(|memory| *memory = Default::default());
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
                let view_key = if key.starts_with("setup.profile.") && key.split('.').count() > 4 {
                    "settings.material.options"
                } else if key.starts_with("material.select.") {
                    "settings.material.details.options"
                } else if key.starts_with("settings.profile.") {
                    "settings.profile.options"
                } else if key.starts_with("catalog.hardware.") && key.ends_with(".open") {
                    "catalog.hardware.list"
                } else if key.starts_with("catalog.stock.") && key.ends_with(".open") {
                    "catalog.stock.list"
                } else if key.starts_with("material.")
                    || key.starts_with("setup.profile.")
                    || key.starts_with("catalog.")
                    || key.starts_with("stock.")
                    || key.starts_with("price.")
                {
                    "setup.viewport"
                } else if key.starts_with("insert.choice.") {
                    "insert.choices_viewport"
                } else if (key.starts_with("insert.")
                    || key.starts_with("full.insert.")
                    || key.starts_with("bookcase.insert.")
                    || key == "preset.vanity")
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
                    "profile.",
                    "bookcase.",
                    "full.",
                    "upper.",
                    "site.",
                    "fridge.",
                    "clearance.",
                    "layout.opening.",
                    "crown.",
                    "wall.",
                    "run.",
                    "room.record.",
                    "room.area.",
                    "room.add_",
                    "room.name",
                    "room.width",
                    "room.depth",
                    "room.ceiling",
                    "front.",
                    "section.",
                    "shelf.",
                    "sink.",
                    "layout.alignment.",
                ]
                .iter()
                .any(|prefix| key.starts_with(prefix))
                {
                    "details.viewport"
                } else if key.starts_with("plans.part-select.")
                    || key == "plans.inspect-part"
                    || key == "plans.method"
                {
                    "workshop.viewport"
                } else if key.starts_with("cutting.material.") {
                    "cutting.material.viewport"
                } else {
                    "cutting.viewport"
                };
                let floating_control = key.starts_with("wall.")
                    && self.app.widget_rects.contains_key("wall.add")
                    || egui::Popup::is_any_open(ctx) && key.starts_with("run.");
                if self.phase == 0
                    && !floating_control
                    && !matches!(key.as_str(), "run.opposing" | "cabinet.delete" | "cabinet.duplicate" | "layout.opening.duplicate" | "layout.opening.delete")
                    && !matches!(key.as_str(), "insert.separate_elevation" | "insert.room_position")
                    && !key.starts_with("crown.style.")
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
                    "profile.",
                    "bookcase.", "full.",
                    "upper.", "site.", "fridge.", "clearance.",
                    "layout.opening.",
                            "wall.",
                            "run.",
                            "room.record.",
                    "room.area.",
                            "room.add_",
                            "room.name",
                            "room.width",
                            "room.depth",
                            "room.ceiling",
                            "front.",
                            "section.",
                    "shelf.",
                            "sink.",
                            "layout.alignment.",
                        ]
                        .iter()
                        .any(|prefix| key.starts_with(prefix))
                        || key.starts_with("insert.")
                        || key == "preset.vanity"
                        || key.starts_with("material.")
                        || key.starts_with("setup.profile.")
                        || key.starts_with("catalog.")
                        || key.starts_with("stock.")
                        || key.starts_with("price.")
                        || key=="shopping.advanced"
                        || key.starts_with("shopping.details.")
                        || key.starts_with("shopping.price.")
                        || key.starts_with("plans.part-select.")
                        || key == "plans.inspect-part" || key == "plans.method"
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
                        Event::PointerMoved(view.center()),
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
                    let p = self.app.session.project();
                    let width = p
                        .cabinet(id)
                        .map(|(_, _, c)| c.width)
                        .or_else(|| sawdraft::layout::appliance(p, id).map(|(_, _, o)| o.width))
                        .expect("draggable cabinet or element")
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
    if args.get(4).is_some_and(|s| s == "diy-recents") {
        steps = vec![
            Step::Load("plans"),
            Step::SaveScratch,
            Step::EnableRecents,
            click("file.menu"),
            shot("recent-saved"),
            click("new"),
            shot("new-project"),
            click("file.menu"),
            shot("recent-from-new"),
            click("file.recent.0"),
            shot("recent-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "diy-house") {
        steps = vec![
            Step::Load("diy-house"),
            click("destination.Plans"),
            click("workshop.tab.cutting"),
            shot("house-batches"),
            Step::Scroll(-400.),
            shot("house-scroll"),
            click("cutting.page.next"),
            shot("house-next-batches"),
            click("cutting.tab.maps"),
            shot("house-sheet"),
            click("cutting.map.next"),
            shot("house-next-sheet"),
            click("workshop.tab.assembly"),
            shot("house-plans"),
            Step::Scroll(-400.),
            shot("house-plans-scroll"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "diy-cleanup") {
        steps = vec![
            Step::Load("plans"),
            shot("navigation"),
            click("file.menu"),
            shot("project-menu"),
            click("settings.project"),
            shot("project-settings"),
            click("setup.tab.0"),
            shot("materials-settings"),
            click("setup.close"),
            click("space.add_options"),
            shot("add-wall-island"),
            Step::RawInput(vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]),
            click("destination.Shopping"),
            shot("shopping"),
            click("shopping.advanced"),
            shot("existing-supplies"),
            click("shopping.back"),
            shot("shopping-return"),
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
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.0"),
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
    if args.get(4).is_some_and(|s| s == "disclosures") {
        steps = vec![
            Step::Load("compact"),
            click("drawing.drawers"),
            click("cabinet.drawer_sizes"),
            shot("disclosure-drawers"),
            click("cabinet.drawer_sizes"),
            click("cabinet.more"),
            shot("disclosure-position"),
            click("cabinet.fitting"),
            shot("disclosure-fitting"),
            click("cabinet.fitting"),
            click("cabinet.more"),
            click("cabinet.construction"),
            shot("disclosure-construction"),
            Step::Load("stacked-fixes"),
            click("drawing.left"),
            shot("disclosure-stacked"),
            Step::Load("build-standard"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            Step::Scroll(-700.),
            shot("disclosure-new-plans"),
            Step::Load("cleanup"),
            click("design.add"),
            click("insert.category.2"),
            shot("disclosure-add-layouts"),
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
            click("settings.project"),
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
    if args.get(4).is_some_and(|s| s == "early-release") {
        steps = vec![
            Step::Load("novice"),
            shot("alpha-empty"),
            click("space.add_wall_direct"),
            Step::Edit("design.run_length".into(), "96".into()),
            click("design.add"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            click("insert.add"),
            shot("alpha-first"),
            Step::Edit("cabinet.width".into(), "24".into()),
            shot("alpha-edited"),
            click("undo"),
            shot("alpha-undo"),
            click("redo"),
            shot("alpha-redo"),
            click("design.add"),
            click("insert.choice.DrawerDoors"),
            Step::Edit("insert.width".into(), "36".into()),
            click("insert.add"),
            shot("alpha-design"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("alpha-reopened"),
            click("destination.Shopping"),
            shot("alpha-shopping"),
            Step::Scroll(-420.),
            shot("alpha-shopping-scrolled"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            shot("alpha-plans"),
            click("plans.section.1"),
            shot("alpha-box-guide"),
            click("workshop.tab.cutting"),
            shot("alpha-cuts"),
            Step::ExportScratch,
            shot("alpha-exported"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "files") {
        steps = vec![
            Step::Load("files-saved"),
            shot("files-opened"),
            click("file.menu"),
            shot("files-project-menu"),
            click("file.copy_path"),
            Step::Edit("design.run_length".into(), "108".into()),
            shot("files-edited"),
            save_shortcut(),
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
            click("space.add_wall_direct"),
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
            shot("files-primary-with-recovery"),
            Step::Load("files-corrupt"),
            shot("files-primary-with-corrupt-sidecar"),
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
    if args.get(4).is_some_and(|s| s == "plans-simple") {
        steps = vec![
            Step::Load("build-standard"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            shot("simple-base-cuts"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.build-upper"),
            shot("simple-upper-cuts"),
            Step::Reveal("plans.inspect-part".into()),
            shot("simple-upper-machining"),
            Step::Reveal("plans.joint.build-upper/case-left.groove".into()),
            shot("simple-upper-groove"),
            click("plans.part-select.build-upper/case-bottom"),
            Step::Reveal("plans.inspect-part".into()),
            shot("simple-upper-bottom"),
            Step::Reveal("plans.assembly.Carcass.Front".into()),
            shot("simple-upper-fit"),
            click("plans.inspect-part"),
            shot("simple-part-inspection"),
            click("detail.back"),
            click("plans.section.2"),
            shot("simple-frame-cuts"),
            Step::Reveal("plans.inspect-part".into()),
            shot("simple-frame-machining"),
            click("plans.section.4"),
            shot("simple-door-cuts"),
            Step::Reveal("plans.inspect-part".into()),
            shot("simple-door-machining"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.build-base"),
            click("plans.section.3"),
            shot("simple-drawer-cuts"),
            Step::Reveal("plans.inspect-part".into()),
            shot("simple-drawer-machining"),
            click("plans.section.0"),
            shot("simple-kick-cuts"),
            Step::Reveal("plans.assembly.Kick plate.Front".into()),
            shot("simple-kick-fit"),
            click("plans.section.5"),
            shot("simple-hardware"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "upper-instructions") {
        steps = vec![
            Step::Load("build-standard"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            click("plans.cabinet.chooser"),
            click("plans.cabinet.build-upper"),
            click("plans.section.1"),
            shot("upper-box-overview"),
            Step::Scroll(-540.),
            shot("upper-box-parts-and-steps"),
            click("plans.section.2"),
            Step::Scroll(-540.),
            shot("upper-face-frame-steps"),
            click("plans.section.4"),
            Step::Scroll(-620.),
            shot("upper-door-steps"),
            click("plans.section.5"),
            shot("upper-hardware"),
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
    if args.get(4).is_some_and(|s| s == "controls") {
        steps = vec![
            Step::Load("compact"),
            click("drawing.dw"),
            click("opening.advanced"),
            Step::Edit("layout.opening.model".into(), "Measured dishwasher".into()),
            shot("controls-appliance"),
            click("drawing.drawers"),
            click("cabinet.more"),
            click("cabinet.clearances"),
            click("clearance.Left.add"),
            click("clearance.Left.remove"),
            shot("controls-clearance-removed"),
            Step::Load("kitchen"),
            click("drawing.upper-a"),
            click("cabinet.manual_height"),
            Step::Edit("cabinet.height".into(), "42".into()),
            shot("controls-manual-upper"),
            click("cabinet.auto_height"),
            shot("controls-auto-upper"),
            Step::Load("sink-review"),
            click("drawing.sink-base"),
            click("cabinet.sink_installation"),
            click("sink.0.plumbing"),
            click("sink.0.zone.0.open"),
            click("sink.0.zone.0.Height"),
            shot("controls-plumbing"),
            click("sink.0.zone.0.remove"),
            Step::Load("bookcase"),
            Step::SelectBookcase,
            click("bookcase.verification"),
            Step::Edit("bookcase.source".into(), "Measured shop reference".into()),
            shot("controls-bookcase-source"),
            click("bookcase.split"),
            shot("controls-bookcase-split"),
            Step::Load("compact"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.0"),
            click("setup.tab.1"),
            click("project.hardware"),
            shot("controls-product-catalog"),
            click("setup.tab.3"),
            shot("controls-saw"),
            click("project.stocks"),
            click("stock.add"),
            shot("controls-stock-added"),
            click("setup.close"),
            click("file.menu"),
            click("tools.advanced"),
            click("source"),
            shot("controls-source-json"),
            Step::Load("compact"),
            click("file.menu"),
            click("tools.advanced"),
            click("import"),
            Step::Edit("import.text".into(), "{ invalid".into()),
            click("import.preview"),
            shot("controls-invalid-import"),
            Step::Load("compact"),
            click("file.menu"),
            click("tools.advanced"),
            click("management.open"),
            shot("controls-progress"),
            click("progress.materials"),
            shot("controls-record-supply"),
            Step::Load("compact"),
            click("space.menu"),
            click("design.countertop"),
            shot("controls-countertop"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "controls-json") {
        steps = vec![
            Step::Load("compact"),
            click("file.menu"),
            click("tools.advanced"),
            click("source"),
            shot("controls-source-json"),
            Step::Load("compact"),
            click("file.menu"),
            click("tools.advanced"),
            click("import"),
            Step::Edit("import.text".into(), "{ invalid".into()),
            click("import.preview"),
            shot("controls-invalid-import"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "settings-simple") {
        steps = vec![
            Step::Load("build-standard"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.0"),
            shot("settings-material-choices"),
            click("project.materials"),
            shot("settings-material-details"),
            click("material.select"),
            click("material.select.walnut34"),
            shot("settings-hardwood"),
            click("setup.tab.1"),
            shot("settings-hardware-choices"),
            click("project.hardware"),
            Step::Edit("catalog.hardware.search".into(), "Blum".into()),
            click("catalog.hardware.blum-563f5330b-v15.open"),
            shot("settings-product-details"),
            click("setup.tab.2"),
            shot("settings-construction"),
            click("setup.tab.3"),
            shot("settings-saw"),
            click("project.stocks"),
            Step::Edit("catalog.stock.search".into(), "plywood".into()),
            click("catalog.stock.stock-diy-ply34.open"),
            shot("settings-stock"),
            click("setup.close"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "catalog") {
        steps = vec![
            Step::Load("catalog"),
            click("drawing.base"),
            shot("catalog-long-names"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.0"),
            click("setup.tab.1"),
            click("project.hardware"),
            shot("catalog-compact"),
            Step::Edit("catalog.hardware.search".into(), "spare 08".into()),
            shot("catalog-filtered"),
            click("catalog.hardware.catalog-spare.open"),
            click("catalog.hardware.catalog-spare.remove"),
            shot("catalog-removal-review"),
            click("preview.cancel"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.1"),
            click("catalog.hardware.catalog-spare.remove"),
            click("preview.apply"),
            shot("catalog-removed"),
            click("undo"),
            shot("catalog-restored"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.1"),
            Step::Edit("catalog.hardware.search".into(), "563h".into()),
            click("catalog.hardware.blum-563h5330b-v15.open"),
            click("catalog.hardware.blum-563h5330b-v15.remove"),
            shot("catalog-protected"),
            click("setup.close"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.0"),
            click("setup.tab.3"),
            click("project.stocks"),
            Step::Edit("catalog.stock.search".into(), "sample".into()),
            click("catalog.stock.catalog-offer.open"),
            shot("catalog-stock"),
            click("catalog.stock.catalog-offer.remove"),
            shot("catalog-stock-review"),
            click("preview.apply"),
            click("undo"),
            click("file.menu"),
            click("settings.project"),
            click("setup.tab.3"),
            click("stock.add"),
            shot("catalog-new-stock"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "selection") {
        steps = vec![
            Step::Load("selection"),
            click("drawing.select-a"),
            shot("selection-single"),
            Step::CtrlClick("drawing.select-b".into()),
            shot("selection-two"),
            click("selection.duplicate"),
            shot("selection-copied"),
            click("undo"),
            shot("selection-undo"),
            click("drawing.select-a"),
            Step::CtrlClick("drawing.select-b".into()),
            click("selection.delete"),
            shot("selection-deleted"),
            click("undo"),
            click("drawing.select-a"),
            Step::CtrlClick("drawing.select-b".into()),
            click("selection.clear"),
            shot("selection-cleared"),
            Step::Load("selection-full"),
            click("drawing.select-a"),
            Step::CtrlClick("drawing.select-b".into()),
            click("selection.duplicate"),
            shot("selection-no-room"),
            click("drawing.select-a"),
            shot("selection-single-again"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "appliance-fixes") {
        steps = vec![
            Step::Load("appliance-fixes"),
            click("drawing.dishwasher"),
            shot("appliance-actions"),
            click("layout.opening.duplicate"),
            shot("appliance-copied"),
            click("undo"),
            click("design.add"),
            click("insert.category.1"),
            shot("appliances-lower"),
            click("insert.cancel"),
            click("drawing.right"),
            click("crown.style"),
            click("crown.style.SquareStepped"),
            shot("crown-right"),
            click("drawing.middle"),
            click("crown.style"),
            click("crown.style.AngledShaker"),
            shot("crown-middle"),
            click("drawing.left"),
            click("crown.style"),
            click("crown.style.SoftCove"),
            shot("crowns-all"),
            click("design.add"),
            click("insert.category.1"),
            shot("appliances-upper"),
            click("insert.choice.RangeHood"),
            shot("hood-draft"),
            click("insert.add"),
            shot("hood-added"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "stacked-fixes") {
        steps = vec![
            Step::Load("stacked-fixes"),
            shot("stacks-start"),
            click("drawing.right"),
            click("crown.style"),
            click("crown.style.SquareStepped"),
            shot("stack-right-crown"),
            click("drawing.top-middle"),
            click("crown.style"),
            click("crown.style.SquareStepped"),
            shot("stack-middle-crown"),
            click("drawing.left"),
            click("crown.style"),
            click("crown.style.SquareStepped"),
            shot("crowns-all"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "replacement") {
        steps = vec![
            Step::Load("replacement"),
            click("drawing.select-a"),
            shot("replace-before"),
            click("cabinet.fronts"),
            shot("replace-choices"),
            click("cabinet.fronts.0"),
            shot("replace-after"),
            click("undo"),
            shot("replace-undo"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "wall-ownership") {
        steps = vec![
            Step::Load("wall-ownership"),
            click("drawing.window-a"),
            shot("wall-window-original"),
            click("space.add_wall_direct"),
            shot("wall-window-new-empty"),
            click("opening.menu"),
            click("opening.add.window"),
            Step::Edit("wall.name".into(), "New wall window".into()),
            Step::Edit("wall.offset".into(), "60".into()),
            Step::Edit("wall.width".into(), "30".into()),
            click("wall.add"),
            shot("wall-window-new-own"),
            click("wall.delete"),
            shot("wall-window-new-deleted"),
            click("design.run"),
            click("run.wall"),
            click("drawing.window-a"),
            shot("wall-window-original-return"),
            Step::Edit("wall.width".into(), "42".into()),
            shot("wall-window-edited"),
            click("undo"),
            shot("wall-window-undo"),
            Step::Load("wall-legacy-shared"),
            click("setup.room"),
            click("room.record.window-a"),
            shot("legacy-window-shared"),
            click("wall.assign"),
            shot("legacy-window-assigned"),
            click("design.run"),
            click("run.other-wall"),
            shot("legacy-window-other-empty"),
            click("setup.room"),
            click("room.record.legacy-pipe"),
            shot("legacy-site-unassigned"),
            click("site.assign"),
            shot("legacy-site-assigned"),
            Step::Load("wall-room-clearance"),
            click("design.run"),
            click("run.other-wall"),
            shot("window-room-clearance"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "upper-settings") {
        steps = vec![
            Step::Load("upper-settings"),
            click("drawing.kitchen-a"),
            shot("upper-before"),
            Step::Edit("upper.top_height".into(), "16".into()),
            shot("upper-local-height"),
            click("upper.apply_room"),
            shot("upper-room-height"),
            click("upper.apply_project"),
            shot("upper-project-height"),
            click("drawing.kitchen-b"),
            Step::Edit("cabinet.width".into(), "48".into()),
            shot("upper-width-retained"),
            click("design.room"),
            click("room.laundry-room"),
            click("drawing.laundry-a"),
            shot("upper-eight-foot-room"),
            Step::Load("fridge-settings"),
            click("drawing.fridge-upper"),
            shot("fridge-before"),
            Step::Edit("fridge.gap".into(), "2".into()),
            shot("fridge-extra-gap"),
            Step::Edit("cabinet.height".into(), "20".into()),
            shot("fridge-manual-height"),
            click("fridge.auto_height"),
            shot("fridge-auto-height"),
            Step::Load("second-wall"),
            click("space.add_wall_direct"),
            shot("second-wall-empty"),
            click("design.add"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            click("insert.add"),
            click("design.add"),
            click("insert.category.1"),
            click("insert.choice.Range"),
            click("insert.add"),
            click("design.add"),
            click("insert.category.1"),
            click("insert.choice.Range"),
            click("insert.add"),
            click("design.add"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            click("insert.add"),
            shot("second-wall-filled"),
            Step::Load("second-wall-legacy"),
            click("design.run"),
            click("run.second"),
            click("design.add"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "30".into()),
            shot("legacy-add-ready"),
            click("insert.add"),
            shot("legacy-wall-fixed"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "room-creation") {
        steps = vec![Step::Load("rooms")].into();
        for count in 3..=10 {
            steps.push_back(click("design.room"));
            if [3, 4, 10].contains(&count) {
                steps.push_back(shot(&format!("room-menu-{count}")));
            }
            steps.push_back(click("space.add_room"));
            if [3, 4, 10].contains(&count) {
                steps.push_back(shot(&format!("room-created-{count}")));
            }
            steps.push_back(Step::Edit("room.name".into(), format!("Room {count}")));
            steps.push_back(click("room.add_wall"));
        }
        steps.extend([
            click("design.room"),
            shot("many-rooms-menu"),
            Step::RawInput(vec![
                Event::PointerMoved(egui::pos2(150., 190.)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -500.),
                    modifiers: Modifiers::NONE,
                },
            ]),
            shot("many-rooms-scrolled"),
            click("space.add_room"),
            shot("room-created-11"),
        ]);
    }
    if args.get(4).is_some_and(|s| s == "repeat-controls") {
        steps = vec![Step::Load("cleanup")].into();
        for count in 2..=10 {
            steps.push_back(click("design.run"));
            if [2, 4, 10].contains(&count) {
                steps.push_back(shot(&format!("wall-menu-{count}")));
            }
            steps.push_back(click(if count % 2 == 0 {
                "space.add_run"
            } else {
                "space.add_island"
            }));
            steps.push_back(shot(&format!("wall-created-{count}")));
        }
        steps.extend([
            Step::Load("repeat-shelves"),
            click("drawing.upper"),
            click("cabinet.arrangement"),
        ]);
        for count in 2..=4 {
            steps.push_back(click("section.0.shelf"));
            steps.push_back(Step::Scroll(-900.));
            steps.push_back(shot(&format!("shelf-created-{count}")));
        }
        steps.extend([
            click("destination.Plans"),
            shot("repeat-plans"),
            click("workshop.tab.cutting"),
            shot("repeat-cuts"),
            click("destination.Shopping"),
            shot("repeat-shopping"),
        ]);
    }
    if args.get(4).is_some_and(|s| s == "islands") {
        steps = vec![
            Step::Load("island-qa-standard"),
            shot("island-front"),
            click("layout.row.1"),
            shot("island-back"),
            click("island.view.top"),
            shot("island-top"),
            click("drawing.back-a"),
            shot("island-selected-back"),
            click("cabinet.duplicate"),
            shot("island-back-copy"),
            click("cabinet.delete"),
            shot("island-back-copy-deleted"),
            click("undo"),
            shot("island-copy-undo"),
            click("redo"),
            click("island.view.left"),
            shot("island-left"),
            click("island.view.right"),
            shot("island-right"),
            click("island.view.top"),
            click("drawing.preview"),
            shot("island-top-preview"),
            click("drawing.preview"),
            click("destination.Plans"),
            shot("island-plans"),
            click("destination.Shopping"),
            shot("island-shopping"),
            click("destination.Design"),
            click("design.run"),
            click("run.wall"),
            shot("island-return-wall"),
        ]
        .into();
        for name in [
            "island-qa-appliance-only",
            "island-qa-empty",
            "island-qa-panels",
            "island-qa-overhead",
            "island-qa-sinks",
        ] {
            steps.push_back(Step::Load(name));
            steps.push_back(click("island.view.top"));
            steps.push_back(shot(&format!(
                "{}-top",
                name.trim_start_matches("island-qa-")
            )));
            steps.push_back(click("island.view.left"));
            steps.push_back(shot(&format!(
                "{}-left",
                name.trim_start_matches("island-qa-")
            )));
            steps.push_back(click("island.view.right"));
            steps.push_back(shot(&format!(
                "{}-right",
                name.trim_start_matches("island-qa-")
            )));
            if name == "island-qa-overhead" {
                steps.push_back(click("island.view.top"));
                steps.push_back(click("fit.band.true"));
                steps.push_back(shot("island-overhead-top"));
            }
        }
    }
    if args.get(4).is_some_and(|s| s == "open-replace") {
        steps = vec![Step::Load("files-replace"), shot("open-original-start")].into();
        for index in 0..3 {
            steps.extend([
                Step::OpenSibling("Second.cabinet.json"),
                shot(&format!("open-incoming-{index}")),
                save_shortcut(),
                shot(&format!("open-saved-{index}")),
                Step::OpenSibling("First.cabinet.json"),
                shot(&format!("open-original-{index}")),
            ]);
        }
        // Issue #33: inspect submitted input, repeated failures and resolution
        // through the same native renderer as successful equal-identity opens.
        steps.extend([
            click("drawing.original"),
            click("cabinet.inspect"),
            Step::Edit("cabinet.width".into(), "42".into()),
            Step::OpenSibling("Missing.cabinet.json"),
            shot("automatic-open-missing-first"),
            Step::OpenSibling("Missing.cabinet.json"),
            shot("automatic-open-missing-repeat"),
            Step::Edit("cabinet.width".into(), "1/".into()),
            Step::OpenSibling("Second.cabinet.json"),
            shot("automatic-open-invalid"),
            click("transition.keep_previous"),
            shot("open-incoming-resolved"),
            Step::OpenSibling("First.cabinet.json"),
            shot("open-original-flushed"),
            click("file.menu"),
            click("new"),
            shot("open-clean-new"),
        ]);
    }
    if args.get(4).is_some_and(|s| s == "freezer-upper") {
        steps = vec![
            Step::Load("freezer-upper"),
            shot("freezer-upper-target"),
            click("drawing.preview"),
            shot("freezer-upper-preview"),
            click("drawing.preview"),
            click("drawing.fridge-upper:freezer"),
            shot("freezer-upper-added"),
            Step::Edit("fridge.gap".into(), "6".into()),
            shot("freezer-upper-gap"),
            click("undo"),
            shot("freezer-upper-undo"),
            click("redo"),
            click("cabinet.delete"),
            shot("freezer-upper-deleted"),
            click("drawing.freezer"),
            shot("freezer-upper-action"),
            click("layout.opening.add_fridge_upper"),
            shot("freezer-upper-readded"),
            Step::SaveScratch,
            Step::ReopenScratch,
            click("drawing.freezer"),
            click("layout.opening.inspect_fridge_upper"),
            shot("freezer-upper-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "misc-elements") {
        steps = vec![
            Step::Load("misc-elements"),
            click("drawing.sink"),
            shot("misc-sink-existing"),
            click("cabinet.sink_front.sink-front.standard"),
            shot("misc-sink-standard"),
            shot("misc-start"),
            click("opening.menu"),
            click("opening.misc"),
            shot("misc-menu"),
            click("opening.add.Television"),
            shot("misc-tv-dialog"),
            Step::Edit("appliance.offset".into(), "60".into()),
            click("appliance.add"),
            shot("misc-accepted-tv"),
            click("opening.menu"),
            click("opening.misc"),
            click("opening.add.Fireplace"),
            Step::Edit("appliance.offset".into(), "60".into()),
            click("appliance.add"),
            shot("misc-accepted-fireplace"),
            click("opening.menu"),
            click("opening.misc"),
            click("opening.add.CustomElement"),
            Step::Edit("appliance.width".into(), "18".into()),
            Step::Edit("appliance.height".into(), "20".into()),
            Step::Edit("appliance.offset".into(), "108".into()),
            Step::Edit("appliance.bottom".into(), "40".into()),
            click("appliance.add"),
            shot("misc-accepted-custom"),
            click("layout.opening.duplicate"),
            shot("misc-duplicated"),
            click("layout.opening.delete"),
            click("undo"),
            click("redo"),
            click("drawing.preview"),
            shot("misc-preview"),
            click("drawing.preview"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("misc-reopened"),
            click("space.add_wall_direct"),
            shot("misc-room-width"),
            click("run.use_room_depth"),
            shot("misc-room-depth"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "vanity-add") {
        steps = vec![
            Step::Load("vanity-add"),
            click("design.add"),
            click("insert.category.2"),
            click("preset.vanity"),
            shot("vanity-too-small"),
            click("preset.vanity"),
            shot("vanity-too-small-again"),
            click("insert.cancel"),
            Step::Edit("design.run_length".into(), "120".into()),
            click("design.add"),
            click("insert.category.2"),
            click("preset.vanity"),
            shot("vanity-added"),
            click("undo"),
            shot("vanity-undone"),
            click("redo"),
            shot("vanity-added-redone"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("vanity-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "mirrors") {
        steps = vec![
            Step::Load("mirrors"),
            click("opening.menu"),
            click("opening.misc"),
            click("opening.add.Mirror"),
            Step::Edit("appliance.offset".into(), "6".into()),
            Step::Edit("appliance.bottom".into(), "42".into()),
            click("appliance.add"),
            shot("mirror-added"),
            Step::DragMirror,
            shot("mirror-dragged"),
            click("undo"),
            shot("mirror-undone"),
            click("layout.opening.duplicate"),
            Step::Edit("layout.opening.offset".into(), "42".into()),
            shot("mirror-pair"),
            click("layout.opening.delete"),
            shot("mirror-deleted"),
            click("undo"),
            click("drawing.preview"),
            shot("mirror-preview"),
            click("drawing.preview"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("mirror-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "full-height") {
        steps = vec![
            Step::Load("full-height"),
            click("design.add"),
            click("insert.choice.FullHeight"),
            click("full.insert.drawers.increase"),
            Step::Edit("full.insert.drawer_height".into(), "6".into()),
            shot("full-height-dialog"),
            click("insert.add"),
            shot("full-height-added"),
            click("full.individual"),
            Step::TweakFullHeightDrawer,
            shot("full-height-configured"),
            Step::DragFullHeight,
            shot("full-height-dragged"),
            click("cabinet.duplicate"),
            shot("full-height-duplicated"),
            click("undo"),
            Step::SelectFullHeight,
            click("cabinet.delete"),
            shot("full-height-deleted"),
            click("undo"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("full-height-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "responsive") {
        steps = vec![
            Step::Load("responsive"),
            shot("responsive-baseline"),
            click("design.add"),
            click("insert.choice.ThreeDrawers"),
            shot("responsive-modal"),
            Step::Edit("insert.width".into(), "27".into()),
            shot("responsive-edited"),
            click("insert.add"),
            shot("responsive-added"),
            click("undo"),
            shot("responsive-undone"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "assembly-previews") {
        steps = vec![
            Step::Load("responsive"),
            click("design.add"),
            click("insert.band.upper"),
            click("insert.choice.StackedUpperGlass"),
            shot("assembly-stack-modal"),
            Step::Edit("insert.width".into(), "27".into()),
            shot("assembly-stack-edited"),
            click("insert.add"),
            shot("assembly-stack-added"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("assembly-stack-reopened"),
            Step::Load("responsive"),
            click("design.add"),
            click("insert.category.2"),
            click("insert.choice.Bookcase"),
            Step::Edit("bookcase.insert.width".into(), "36".into()),
            shot("assembly-bookcase-too-wide"),
            Step::Edit("bookcase.insert.width".into(), "24".into()),
            shot("assembly-bookcase-modal"),
            click("insert.add"),
            shot("assembly-bookcase-added"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("assembly-bookcase-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "island-setup") {
        steps = vec![
            Step::Load("island-setup"),
            shot("island-copy-ready"),
            click("run.opposing"),
            shot("island-matched"),
            click("island.view.top"),
            shot("island-matched-top"),
            click("undo"),
            click("run.opposing"),
            Step::SaveScratch,
            Step::ReopenScratch,
            click("island.view.top"),
            shot("island-matched-reopened"),
            Step::Load("island-misaligned"),
            shot("island-alignment-ready"),
            click("run.opposing"),
            click("island.view.top"),
            shot("island-aligned-existing"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "laundry") {
        steps = vec![
            Step::Load("laundry"),
            click("opening.menu"),
            click("opening.add.appliance"),
            click("appliance.kind"),
            click("appliance.kind.Washer"),
            shot("laundry-washer-dialog"),
            click("appliance.add"),
            click("opening.menu"),
            click("opening.add.appliance"),
            click("appliance.kind"),
            click("appliance.kind.Dryer"),
            Step::Edit("appliance.offset".into(), "32".into()),
            click("appliance.add"),
            shot("laundry-added"),
            click("drawing.preview"),
            shot("laundry-preview"),
            click("drawing.preview"),
            Step::SaveScratch,
            Step::ReopenScratch,
            shot("laundry-reopened"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "typed-actions") {
        steps = vec![
            Step::Load("repeat-shelves"),
            click("space.menu"),
            click("space.run_details"),
            click("wall.heights"),
            click("run.upper_auto"),
            click("run.upper_auto"),
            shot("typed-upper-resized"),
            click("wall.upper_construction"),
            click("run.upper_stack"),
            shot("typed-upper-split"),
            click("run.upper_stack"),
            shot("typed-upper-repeated"),
            click("undo"),
            click("redo"),
            shot("typed-upper-redone"),
            Step::Load("cleanup"),
            Step::Edit("design.run_length".into(), "120".into()),
            click("design.add"),
            click("insert.fitting"),
            click("insert.edit_fitting"),
            Step::Edit("run.allowance".into(), "1".into()),
            shot("typed-fitting-return"),
        ]
        .into();
    }
    if args.get(4).is_some_and(|s| s == "fabrication-units") {
        steps = vec![
            Step::Load("plans"),
            click("destination.Plans"),
            click("workshop.tab.assembly"),
            shot("fabrication-before"),
            click("plans.section.3"),
            shot("fabrication-drawers-inches"),
            click("workshop.tab.cutting"),
            Step::WaitReports,
            shot("fabrication-cuts-inches"),
            click("file.menu"),
            click("settings.project"),
            click("units.Millimeters"),
            click("setup.close"),
            shot("fabrication-cuts-mm"),
            click("cutting.tab.maps"),
            shot("fabrication-map-mm"),
            click("workshop.tab.assembly"),
            click("plans.section.3"),
            shot("fabrication-drawers-mm"),
            Step::Scroll(-450.),
            shot("fabrication-drawer-parts-mm"),
            click("plans.section.1"),
            shot("fabrication-case-mm"),
        ]
        .into();
    }
    let exploratory = args.get(4).is_some_and(|s| s == "explore");
    let house_file = args.get(4).is_some_and(|s| s == "house-file");
    let report_audit = args.get(4).is_some_and(|s| s == "report-jobs");
    let initial_app = if report_audit {
        let project = if let Some(path) = args.get(5) {
            persistence::load_project(&PathBuf::from(path)).unwrap()
        } else {
            performance_house::house()
        };
        let mut app = DesignerApp::new(project, None);
        app.set_view_for_capture("costs");
        steps = vec![
            shot("reports-cold-busy"),
            click("destination.Design"),
            shot("reports-cold-navigation"),
            click("destination.Shopping"),
            Step::WaitReports,
            shot("reports-shopping-warm"),
            click("destination.Plans"),
            click("workshop.tab.cutting"),
            Step::WaitReports,
            shot("reports-cut-list-warm"),
            Step::QueueReportExport,
            click("destination.Design"),
            shot("reports-export-navigation"),
            click("destination.Shopping"),
            Step::WaitReports,
            shot("reports-export-complete"),
        ]
        .into();
        app
    } else if house_file {
        // Work on an in-memory copy. Never save over or recover the supplied source.
        let project = persistence::load_project(&PathBuf::from(
            args.get(5).expect("house-file needs a project path"),
        ))
        .unwrap();
        let room = project
            .rooms
            .iter()
            .find(|r| r.runs.iter().any(|r| r.name == "West Wall"))
            .unwrap();
        let west = room
            .runs
            .iter()
            .find(|r| r.name == "West Wall")
            .unwrap()
            .id
            .clone();
        let south = room.runs.iter().find(|r| r.name == "South Wall").unwrap();
        let fridge = south
            .cabinets
            .iter()
            .find(|c| c.above_appliance.is_some())
            .unwrap()
            .id
            .clone();
        let south_id = south.id.clone();
        steps = vec![
            shot("house-south-before"),
            click(&format!("drawing.{fridge}")),
            Step::Edit("cabinet.height".into(), "30".into()),
            Step::Edit("cabinet.mount".into(), "78".into()),
            shot("house-fridge-moved"),
            click("design.run"),
            click(&format!("run.{west}")),
            shot("house-west-before"),
            click("design.add"),
            click("insert.band.lower"),
            click("insert.choice.ThreeDrawers"),
            Step::Edit("insert.width".into(), "36".into()),
            shot("house-west-add-ready"),
            click("insert.add"),
            shot("house-west-filled"),
            click("undo"),
            shot("house-west-restored"),
            click("design.run"),
            click(&format!("run.{south_id}")),
            click(&format!("drawing.{fridge}")),
            Step::Edit("fridge.gap".into(), "6".into()),
            click("fridge.auto_height"),
            shot("house-fridge-final"),
        ]
        .into();
        let mut app = DesignerApp::new(
            project,
            Some(std::env::temp_dir().join(format!("house-audit-{}.json", uuid::Uuid::new_v4()))),
        );
        app.session.path = None;
        app.set_view_for_capture("elevation");
        app.cabinet_id = None;
        app
    } else if exploratory {
        if let Some(path) = args.get(5) {
            // Treat a captured project as scratch, never as the user's active saved file.
            DesignerApp::new(
                persistence::load_project(&PathBuf::from(path)).unwrap(),
                None,
            )
        } else {
            app("novice")
        }
    } else {
        app("compact")
    };
    if exploratory {
        steps = vec![shot("explore-000")].into();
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
                app: initial_app,
                steps,
                pending: vec![],
                delay: 15,
                phase: 0,
                frames: 0,
                output,
                drag: None,
                modifiers: Modifiers::NONE,
                exploratory,
                command_id: 0,
                report_audit,
                report_started: None,
                report_busy_frames: 0,
                report_stage: "cold-calculation",
                report_export_expected: None,
                screen: egui::vec2(width, height),
            }))
        }),
    )
}
