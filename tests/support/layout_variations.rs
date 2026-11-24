//! Shared worked layouts for repeatable numerical checks and native visual captures.
use cabinet_designer::{appliances, defaults, layout, measure::Length, model::*, planning};
pub fn n(s: &str) -> Length {
    s.parse().unwrap()
}
pub const NAMES: &[&str] = &[
    "compact",
    "fractional",
    "narrow-appliances",
    "kitchen",
    "double-vanity",
    "triple-sinks",
    "fridge-8ft",
    "room-openings",
    "stacked-uppers",
    "island-front",
    "island-back",
];
fn cab(id: &str, kind: CabinetKind, offset: &str, width: &str) -> Cabinet {
    let mut c = Cabinet::preset(kind, id);
    c.id = id.into();
    c.offset = n(offset);
    c.width = n(width);
    c.max_width = n("120");
    if kind == CabinetKind::Upper {
        c.mount_height = n("54");
        c.height = n("54");
        c.depth = n("12");
    }
    c
}
fn sink(c: &mut Cabinet, count: usize, width: &str, round: bool) {
    for _ in 0..count {
        let mut s = defaults::example_sink(n(width), n("24"));
        if round {
            s.shape = SinkShape::Round;
            s.depth = s.width;
            s.bowl_front_back = s.bowl_width;
        }
        planning::add_sink(c, s);
    }
    c.sections[0].fronts = vec![
        Front {
            height: Some(n("6")),
            ..Front::new(FrontKind::FalseFront)
        },
        Front::new(FrontKind::DoorPair),
    ];
}
pub fn fixture(name: &str) -> Project {
    let mut p = defaults::empty_project();
    p.name = format!("Layout audit · {name}");
    p.rooms[0].name = if name.contains("vanity") || name == "triple-sinks" {
        "Bathroom"
    } else {
        "Kitchen"
    }
    .into();
    let mut r = Run::new(name, RunKind::Wall);
    r.id = "wall".into();
    r.fitting_allowance = Length::ZERO;
    match name {
        "compact" | "snap-playground" => {
            r.length = n(if name == "compact" { "60" } else { "96" });
            r.cabinets
                .push(cab("drawers", CabinetKind::Base, "24", "36"));
            let mut o = appliances::preset(ApplianceKind::Dishwasher, &r, 0, Length::ZERO);
            o.id = "dw".into();
            r.appliance_openings.push(o);
        }
        "fractional" => {
            r.length = n("120 1/2");
            for (id, x, w) in [
                ("a", "0", "18 1/4"),
                ("b", "18 1/4", "30 1/8"),
                ("c", "48 3/8", "21 1/8"),
                ("d", "93 1/2", "27"),
            ] {
                r.cabinets.push(cab(id, CabinetKind::Base, x, w));
            }
            let mut o = appliances::preset(ApplianceKind::Dishwasher, &r, 0, n("69 1/2"));
            o.id = "dw".into();
            r.appliance_openings.push(o);
        }
        "narrow-appliances" => {
            r.length = n("120");
            for (id, x, w, kind) in [
                ("ice", "0", "15", ApplianceKind::IceMachine),
                ("wine", "15", "21", ApplianceKind::WineCooler),
            ] {
                let mut o = appliances::preset(kind, &r, 0, n(x));
                o.id = id.into();
                o.width = n(w);
                r.appliance_openings.push(o);
            }
            r.cabinets.push(cab("a", CabinetKind::Base, "36", "30"));
            r.cabinets.push(cab("b", CabinetKind::Base, "66", "54"));
        }
        "kitchen" => {
            r.length = n("144");
            r.cabinets.push(cab("a", CabinetKind::Base, "0", "30"));
            let mut c = cab("sink", CabinetKind::Sink, "30", "48");
            sink(&mut c, 1, "45", false);
            c.sinks[0].faucet_style = FaucetStyle::Gooseneck;
            r.cabinets.push(c);
            r.cabinets.push(cab("b", CabinetKind::Base, "102", "42"));
            r.cabinets
                .push(cab("upper-a", CabinetKind::Upper, "0", "30"));
            r.cabinets
                .push(cab("upper-b", CabinetKind::Upper, "102", "42"));
            let mut o = appliances::preset(ApplianceKind::Dishwasher, &r, 0, n("78"));
            o.id = "dw".into();
            r.appliance_openings.push(o);
        }
        "double-vanity" | "triple-sinks" => {
            let triple = name == "triple-sinks";
            r.length = n(if triple { "96" } else { "60" });
            let mut c = cab(
                "sink",
                CabinetKind::Sink,
                "0",
                if triple { "96" } else { "60" },
            );
            sink(&mut c, if triple { 3 } else { 2 }, "18", true);
            if triple {
                c.sinks[1].shape = SinkShape::Rectangular;
                c.sinks[1].width = n("20");
                c.sinks[1].faucet_count = 2;
            }
            r.cabinets.push(c);
        }
        "fridge-8ft" => {
            r.length = n("120");
            r.ceiling_override = Some(n("96"));
            r.ceiling_allowance = n("2");
            let mut o = appliances::preset(ApplianceKind::Refrigerator, &r, 0, Length::ZERO);
            o.id = "fridge".into();
            o.height = n("72");
            r.appliance_openings.push(o);
            for (id, x, w) in [("a", "36", "30"), ("b", "66", "54")] {
                r.cabinets.push(cab(id, CabinetKind::Base, x, w));
                let mut c = cab(&format!("upper-{id}"), CabinetKind::Upper, x, w);
                c.height = n("40");
                r.cabinets.push(c);
            }
        }
        "room-openings" => {
            r.length = n("180");
            r.cabinets.push(cab("a", CabinetKind::Base, "0", "30"));
            let mut upper = cab("upper", CabinetKind::Upper, "0", "30");
            upper.mount_height = n("84");
            upper.height = n("22");
            r.cabinets.push(upper);
            let mut tall = cab("pantry", CabinetKind::Tall, "126", "36");
            tall.height = n("90");
            r.cabinets.push(tall);
        }
        "stacked-uppers" => {
            r.length = n("90");
            for (id, x) in [("a", "0"), ("b", "30"), ("c", "60")] {
                r.cabinets.push(cab(id, CabinetKind::Base, x, "30"));
                r.cabinets
                    .push(cab(&format!("upper-{id}"), CabinetKind::Upper, x, "30"));
            }
        }
        "island-front" | "island-back" => {
            r.kind = RunKind::Island;
            r.length = n("96");
            r.row_gap = n("2");
            for row in [0, 1] {
                for (id, x) in [("left", "0"), ("right", "64")] {
                    let mut c = cab(&format!("{row}-{id}"), CabinetKind::Base, x, "32");
                    c.row = row;
                    r.cabinets.push(c);
                }
                if row == 0 {
                    let mut o = appliances::preset(ApplianceKind::Dishwasher, &r, 0, n("32"));
                    o.id = "dw".into();
                    o.width = n("32");
                    r.appliance_openings.push(o);
                } else {
                    let mut c = cab("back-middle", CabinetKind::Base, "32", "32");
                    c.row = 1;
                    c.sections[0].fronts = planning::drawer_fronts(2);
                    r.cabinets.push(c);
                }
            }
        }
        _ => panic!("Unknown layout {name}"),
    }
    p.rooms[0].runs = vec![r];
    if name == "kitchen" {
        p = layout::add_wall_opening(
            &p,
            "wall",
            0,
            ObstacleKind::Window,
            "Kitchen window",
            n("30"),
            n("48"),
            n("42"),
            n("42"),
        )
        .unwrap();
    }
    if name == "room-openings" {
        for (kind, label, x, w, h, z) in [
            (ObstacleKind::Window, "Window", "0", "30", "36", "44"),
            (
                ObstacleKind::PassThrough,
                "Pantry passage",
                "42",
                "36",
                "84",
                "0",
            ),
            (ObstacleKind::Door, "Room door", "84", "30", "80", "0"),
        ] {
            p = layout::add_wall_opening(&p, "wall", 0, kind, label, n(x), n(w), n(h), n(z))
                .unwrap();
        }
    }
    if name == "fridge-8ft" {
        p = layout::add_fridge_upper(&p, "fridge").unwrap();
    }
    if name == "stacked-uppers" {
        p = planning::stack_upper(&p, "upper-a", DoorInfill::Wood).unwrap();
        p = planning::stack_upper(&p, "upper-c", DoorInfill::Glass).unwrap();
    }
    layout::materialize_platforms(&mut p);
    p
}
