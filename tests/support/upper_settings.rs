//! Shared measured upper fixtures for operation, input and native checks.
#![allow(dead_code)]
use sawdraft::{defaults, measure::Length, model::*, planning, upper_layout};
pub fn n(v: i64) -> Length {
    Length::whole(v)
}
pub fn add(p: &Project, room: usize, id: &str, width: i64, infill: DoorInfill) -> Project {
    let mut next = p.clone();
    let ceiling = next.rooms[room].ceiling;
    let r = &mut next.rooms[room].runs[0];
    let mut c = Cabinet::preset(CabinetKind::Upper, id);
    c.id = id.into();
    c.width = n(width);
    c.height = r.upper_height(ceiling);
    c.mount_height = n(54);
    c.profile_id = next.profiles[0].id.clone();
    c.offset = if id == "future" {
        n(96)
    } else if id.ends_with('b') {
        n(48)
    } else {
        n(0)
    };
    next.rooms[room].runs[0].cabinets.push(c);
    planning::stack_upper(&next, id, infill).unwrap()
}
pub fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].id = "kitchen-room".into();
    let mut r = Run::new("Kitchen wall", RunKind::Wall);
    r.id = "wall-a".into();
    p.rooms[0].runs = vec![r];
    let mut room = Room::new("Laundry");
    room.ceiling = n(96);
    room.id = "laundry-room".into();
    let mut r = Run::new("Laundry wall", RunKind::Wall);
    r.id = "wall-b".into();
    room.runs.push(r);
    p.rooms.push(room);
    let p = add(&p, 0, "kitchen-a", 30, DoorInfill::Wood);
    let p = add(&p, 0, "kitchen-b", 42, DoorInfill::Glass);
    let mut p = add(&p, 1, "laundry-a", 36, DoorInfill::Glass);
    let mut r = Run::new("Other kitchen wall", RunKind::Wall);
    r.id = "wall-c".into();
    r.y = n(72);
    let mut c = Cabinet::preset(CabinetKind::Upper, "Other wall upper");
    c.id = "kitchen-other-wall".into();
    c.width = n(36);
    c.height = n(54);
    c.mount_height = n(54);
    c.profile_id = p.profiles[0].id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    planning::stack_upper(&p, "kitchen-other-wall", DoorInfill::Wood).unwrap()
}
pub fn height(p: &Project, id: &str) -> Length {
    upper_layout::small_top(p, id).unwrap().height
}

pub fn fridge_fixture() -> Project {
    let mut p = defaults::legacy_project();
    let mut r = Run::new("Refrigerator wall", RunKind::Wall);
    r.id = "fridge-wall".into();
    r.length = n(120);
    let mut o = sawdraft::appliances::preset(ApplianceKind::Refrigerator, &r, 0, n(0));
    o.id = "fridge".into();
    o.height = n(74);
    o.body_height = Some(n(72));
    o.clearance_top = Some(n(2));
    r.appliance_openings.push(o);
    p.rooms[0].runs = vec![r];
    let mut p = sawdraft::layout::add_fridge_upper(&p, "fridge").unwrap();
    p.rooms[0].runs[0].cabinets[0].id = "fridge-upper".into();
    p
}
