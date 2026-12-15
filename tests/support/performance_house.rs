use sawdraft::{defaults, measure::Length, model::*};
pub fn house() -> Project {
    let mut p = defaults::legacy_project();
    p.rooms[0].runs.clear();
    for i in 0..6 {
        let mut r = Run::new(&format!("Wall {i}"), RunKind::Wall);
        r.id = format!("wall-{i}");
        r.length = Length::whole(180);
        r.fitting_allowance = Length::ZERO;
        for j in 0..5 {
            let mut c = Cabinet::preset(CabinetKind::Base, "Drawer cabinet");
            c.width = Length::whole(30);
            c.offset = Length::whole(j * 30);
            r.cabinets.push(c);
        }
        p.rooms[0].runs.push(r);
    }
    p
}
