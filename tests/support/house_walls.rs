//! Reduced regression fixture matching the reported v12 South/West wall geometry.
//! No personal project or supplier information is embedded.
use sawdraft::{appliances, defaults, measure::Length, model::*, persistence};
fn n(v: i64) -> Length {
    Length::whole(v)
}
pub fn fixture() -> Project {
    let mut p = defaults::empty_project();
    // Physical appearance did not exist in the v12 source document.
    for material in &mut p.materials {
        material.appearance = None;
    }
    p.name = "Two kitchen walls".into();
    p.rooms[0].name = "Kitchen".into();
    p.rooms[0].width = n(240);
    p.rooms[0].depth = n(180);
    p.rooms[0].ceiling = n(108);
    let mut south = Run::new("South Wall", RunKind::Wall);
    south.id = "south".into();
    south.x = n(0);
    south.y = n(12);
    south.length = n(180);
    south.external_top_thickness = n(1);
    let mut fridge = appliances::preset(ApplianceKind::Refrigerator, &south, 0, n(0));
    fridge.id = "fridge".into();
    fridge.height = n(72);
    south.appliance_openings.push(fridge);
    for (id, offset, width) in [
        ("south-trash", "38 1/2", "9"),
        ("south-base", "71 1/2", "48"),
        ("south-drawers", "143 1/2", "36"),
    ] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        c.width = width.parse().unwrap();
        c.offset = offset.parse().unwrap();
        c.height = n(35);
        south.cabinets.push(c);
    }
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Above refrigerator");
    upper.id = "fridge-upper".into();
    upper.width = n(39);
    upper.height = n(36);
    upper.mount_height = n(72);
    upper.above_appliance = Some(FridgeLink {
        opening_id: "fridge".into(),
        alignment: Alignment::Left,
        auto_height: true,
        top_height: None,
        ceiling_allowance: n(0),
        gap_above_opening: n(0),
    });
    south.cabinets.push(upper);
    let mut west = Run::new("West Wall", RunKind::Wall);
    west.id = "west".into();
    west.x = n(0);
    west.y = n(12);
    west.length = n(168);
    west.external_top_thickness = n(1);
    let mut base = Cabinet::preset(CabinetKind::Base, "Drawer above doors");
    base.id = "west-base".into();
    base.width = n(36);
    base.height = n(35);
    west.cabinets.push(base);
    for offset in [36, 66] {
        west.appliance_openings.push(appliances::preset(
            ApplianceKind::Range,
            &west,
            0,
            n(offset),
        ));
    }
    p.rooms[0].runs = vec![south, west];
    // A v12 file had neither placement intent nor an extra refrigerator gap.
    let mut value = serde_json::to_value(p).unwrap();
    value["format_version"] = 12.into();
    persistence::parse_project(&serde_json::to_string(&value).unwrap()).unwrap()
}
