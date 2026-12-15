//! Stable native island scenarios; physical dimensions are independently checked in island_layout.
use sawdraft::{appliances, defaults, measure::Length, model::*};
pub fn n(s: &str) -> Length {
    s.parse().unwrap()
}
pub fn fixture(name: &str) -> Project {
    let mut p = defaults::legacy_project();
    p.name = "Island design study".into();
    let mut r = Run::new("Kitchen island", RunKind::Island);
    r.id = "island".into();
    r.length = n("96");
    r.fitting_allowance = Length::ZERO;
    r.row_gap = n("3");
    if name != "empty" {
        for (id, label, row, x, w, d) in [
            ("front-a", "Drawer cabinet", 0, "0", "30", "24"),
            ("front-b", "Door cabinet", 0, "30", "30", "24"),
            ("back-a", "Back drawers", 1, "0", "36", "18"),
            ("back-b", "Back doors", 1, "36", "24", "18"),
        ] {
            let mut c = Cabinet::preset(CabinetKind::Base, label);
            c.id = id.into();
            c.row = row;
            c.offset = n(x);
            c.width = n(w);
            c.depth = n(d);
            if id.ends_with('b') {
                c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
            }
            r.cabinets.push(c);
        }
        let mut o = appliances::preset(ApplianceKind::Dishwasher, &r, 0, n("60"));
        o.id = "dishwasher".into();
        r.appliance_openings.push(o);
    }
    match name {
        "sinks" => {
            r.cabinets.retain(|c| c.id != "front-b");
            let c = r.cabinets.iter_mut().find(|c| c.id == "front-a").unwrap();
            c.name = "Double sink base".into();
            c.width = n("60");
            for _ in 0..2 {
                let mut sink = defaults::example_sink(n("18"), n("24"));
                sink.center_y = n("12");
                sawdraft::planning::add_sink(c, sink);
            }
            let c = r.cabinets.iter_mut().find(|c| c.id == "back-a").unwrap();
            let mut sink = defaults::example_sink(n("14"), n("18"));
            sink.shape = SinkShape::Round;
            sink.depth = n("14");
            sink.bowl_front_back = sink.bowl_width;
            sink.center_y = n("9");
            sawdraft::planning::add_sink(c, sink);
        }
        "appliance-only" => {
            r.cabinets.retain(|c| c.row == 1);
            r.appliance_openings[0].offset = Length::ZERO;
            r.appliance_openings[0].depth = n("30");
        }
        "panels" => {
            for c in &mut r.cabinets {
                c.offset = c.offset + n("1");
                c.width = c.width - n("2");
                c.surfaces.left = Surface::PlainPanel;
                c.surfaces.right = Surface::PlainPanel;
                c.surfaces.back = Surface::DecorativePanel;
            }
        }
        "overhead" => {
            let mut c = Cabinet::preset(CabinetKind::Upper, "Island overhead");
            c.id = "upper".into();
            c.width = n("30");
            c.height = n("30");
            c.depth = n("12");
            c.mount_height = n("54");
            r.cabinets.push(c);
        }
        _ => {}
    }
    let mut wall = Run::new("Separate wall", RunKind::Wall);
    wall.id = "wall".into();
    wall.length = n("120");
    p.rooms[0].runs = vec![r, wall];
    p
}
