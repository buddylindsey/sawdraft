use crate::measure::Length;
use crate::model::*;
use std::collections::BTreeMap;
pub fn empty_project() -> Project {
    crate::construction::new_project()
}

pub fn legacy_project() -> Project {
    let materials = vec![
        material(
            "ply34",
            "3/4 plywood",
            MaterialKind::Sheet,
            "3/4",
            Grain::AlongLength,
        ),
        material(
            "ply14",
            "1/4 plywood",
            MaterialKind::Sheet,
            "1/4",
            Grain::AlongLength,
        ),
        material(
            "drawer58",
            "5/8 drawer plywood",
            MaterialKind::Sheet,
            "5/8",
            Grain::AlongLength,
        ),
        material(
            "mdf12",
            "1/2 MDF front panels",
            MaterialKind::Sheet,
            "1/2",
            Grain::Any,
        ),
        material(
            "mdf14",
            "1/4 MDF door panels",
            MaterialKind::Sheet,
            "1/4",
            Grain::Any,
        ),
        material(
            "poplar",
            "Poplar, surfaced 3/4 from 4/4 stock",
            MaterialKind::Hardwood,
            "3/4",
            Grain::AlongLength,
        ),
        material(
            "edging",
            "Optional hardwood edging",
            MaterialKind::Edging,
            "1/32",
            Grain::AlongLength,
        ),
    ];
    let stocks = materials
        .iter()
        .map(|m| Stock {
            id: format!("stock-{}", m.id),
            name: if m.kind == MaterialKind::Sheet {
                format!("{} 4 x 8 sheet", m.name)
            } else {
                format!("{} 6 x 96 board", m.name)
            },
            material_id: m.id.clone(),
            kind: if m.kind == MaterialKind::Sheet {
                StockKind::Sheet
            } else {
                StockKind::Board
            },
            width: Length::whole(if m.kind == MaterialKind::Sheet { 48 } else { 6 }),
            length: Length::whole(96),
            available: None,
            price_cents: None,
            price_unit: if m.kind == MaterialKind::Hardwood {
                PriceUnit::BoardFoot
            } else {
                PriceUnit::Each
            },
            package_quantity: 1,
            existing: false,
            supplier: String::new(),
            source: String::new(),
        })
        .collect();
    let mut hardware = vec![
        hardware(
            "blum-563h5330b-v15",
            "Blum TANDEM 563H5330B runners (pair)",
            "563H5330B",
            HardwareKind::Slide,
            PriceUnit::Pair,
        ),
        hardware(
            "blum-38n355b08-v18",
            "Blum COMPACT BLUMOTION 1/2 overlay hinge",
            "38N355B.08",
            HardwareKind::Hinge,
            PriceUnit::Each,
        ),
        hardware(
            "pull",
            "Drawer/door pull (enter your product)",
            "",
            HardwareKind::Pull,
            PriceUnit::Each,
        ),
        hardware(
            "knob",
            "Door knob (enter your product)",
            "",
            HardwareKind::Knob,
            PriceUnit::Each,
        ),
        hardware(
            "shelf-pin",
            "Shelf support pin",
            "",
            HardwareKind::ShelfPin,
            PriceUnit::Each,
        ),
        hardware(
            "slide-lock-left",
            "Blum left locking device",
            "T51.1901 L",
            HardwareKind::Mounting,
            PriceUnit::Each,
        ),
        hardware(
            "slide-lock-right",
            "Blum right locking device",
            "T51.1901 R",
            HardwareKind::Mounting,
            PriceUnit::Each,
        ),
        hardware(
            "slide-bracket",
            "Blum rear mounting bracket",
            "295.3750.03",
            HardwareKind::Mounting,
            PriceUnit::Each,
        ),
        hardware(
            "slide-screw",
            "Slide/bracket installation screw (verify substrate)",
            "",
            HardwareKind::Mounting,
            PriceUnit::Each,
        ),
        hardware(
            "mounting-screw",
            "Cabinet mounting fastener (site-specific)",
            "",
            HardwareKind::Mounting,
            PriceUnit::Each,
        ),
    ];
    hardware[0].accessories = vec![
        AccessoryRequirement {
            hardware_id: "slide-lock-left".into(),
            quantity: 1,
        },
        AccessoryRequirement {
            hardware_id: "slide-lock-right".into(),
            quantity: 1,
        },
        AccessoryRequirement {
            hardware_id: "slide-bracket".into(),
            quantity: 2,
        },
        AccessoryRequirement {
            hardware_id: "slide-screw".into(),
            quantity: 6,
        },
    ];
    hardware[0].revision = 15;
    hardware[0].verified = true;
    hardware[0].source="https://d2.blum.com/services/BEC003/tdmbmn_ep_dok_bus_$sen-us_$aof_$v15.pdf pp14-15 (2025); https://d2.blum.com/services/BEC003/tdm563h_ma_dok_bus_$sen-us_$aof_$v4.pdf template details".into();
    hardware[0].slide=Some(SlideRules{mount:SlideMount::Undermount,outside_width_deduction:None,front_setback:None,
        inside_width_deduction:Length::mm(42,1),drawer_length:Length::mm(533,1),
        minimum_depth:Length::mm(557,1),maximum_depth:Some(Length::mm(599,1)),
        min_side_thickness:l("1/2"),max_side_thickness:Length::mm(16,1),
        top_clearance:Length::mm(7,1),bottom_clearance:Length::mm(14,1),bottom_recess:Length::mm(13,1),
        minimum_inside_width:Length::mm(170,1),notch_width:Length::mm(35,1),notch_height:Length::mm(13,1),
        hook_diameter:Length::mm(6,1),hook_depth:Length::mm(10,1),
        template:"T65.1600.01: use maker's template for locking-device angle and hook locations; do not freehand from a rounded drawing".into(),
    });
    hardware[1].revision = 18;
    hardware[1].verified = true;
    hardware[1].source="https://d2.blum.com/services/BEC003/concealedhinges_ep_dok_bus_$sen-us_$aof_$v18.pdf pp69,90 (2025)".into();
    hardware[1].hinge = Some(HingeRules {
        overlay: l("1/2"),
        cup_diameter: Length::mm(35, 1),
        cup_depth: Length::mm(11, 1),
        cup_center_from_edge: Length::mm(41, 2),
        screw_spacing: Length::mm(45, 1),
        screw_offset: Length::mm(19, 2),
        max_door_thickness: l("3/4"),
        opening_degrees: 105,
        require_spacing_wider_than_door: true,
    });
    for item in hardware.iter_mut().skip(5).take(3) {
        item.verified = true;
        item.source =
            "Blum 2025 TANDEM brochure, required accessories for selected 563H5330B".into();
    }
    let hardwood_purchasing = materials
        .iter()
        .filter(|m| m.kind == MaterialKind::Hardwood)
        .map(|m| {
            (
                m.id.clone(),
                HardwoodPurchasing {
                    mode: HardwoodMode::BulkBoardFeet,
                    price_per_board_foot_cents: None,
                    supplier: String::new(),
                    source: String::new(),
                },
            )
        })
        .collect();
    Project{finish_panels:None,plywood_type_defaults:Default::default(),plywood_defaults:None,plywood_families:vec![],top_box_height:None,hardwood_purchasing,material_records:vec![],workshop_handoff:None,operating_clearances:vec![],format:"cabinet-designer".into(),format_version:24,id:new_id("project"),name:"My cabinet project".into(),revision:1,currency:"USD".into(),
        rooms:vec![Room::new("Kitchen")],profiles:vec![ConstructionProfile{
            id:"house-face-frame-v1".into(),name:"Face frame / self-built Shaker fronts".into(),revision:2,
            source:"Standard Cabinet Plans (local reference), clarified with Blum 2025 hardware; Ana White wall-carcass and Woodshop Diaries pantry construction. See docs/CONSTRUCTION.md; no structural load certification.".into(),
            verified:true,case_material:"ply34".into(),back_material:"ply14".into(),frame_material:"poplar".into(),
            drawer_material:"drawer58".into(),drawer_bottom_material:"ply14".into(),drawer_panel_material:"mdf12".into(),door_panel_material:"mdf14".into(),
            case_inset_left:Length::ZERO,case_inset_right:Length::ZERO,
            frame_width:l("1 1/2"),front_frame_width:l("2 5/8"),drawer_rail_default:DrawerRailDefault::HeightAware,recipe:ConstructionRecipe::Legacy,panel_fit_clearance:Length::ZERO,pull_bolt_id:None,overlay:l("1/2"),door_gap:l("1/8"),
            back_setback:l("3/4"),case_rabbet_depth:l("1/2"),back_groove_depth:l("1/4"),
            drawer_bottom_recess:Length::mm(13,1),drawer_groove_depth:l("1/4"),front_tenon:l("3/4"),
            shelf_pin_pitch:l("1 1/4"),edge_allowance:Length::ZERO,edge_material:None,
        }],materials,stocks,hardware,
        hardware_defaults:HardwareDefaults{slide_id:Some("blum-563h5330b-v15".into()),hinge_id:Some("blum-38n355b08-v18".into()),pull_id:Some("pull".into()),shelf_pin_id:Some("shelf-pin".into())},
        cutting:CuttingSettings{kerf:l("1/8"),trim:l("1/4"),max_panel_width:Length::whole(48),max_panel_length:Length::whole(96),prefer_low_cost:false,use_offcuts:true,lumber_trim:l("1/2")},
        progress:BTreeMap::new(),build_history:vec![]}
}
fn material(id: &str, name: &str, kind: MaterialKind, thickness: &str, grain: Grain) -> Material {
    Material {
        appearance: None,
        id: id.into(),
        name: name.into(),
        kind,
        nominal: format!("{thickness} in"),
        thickness: l(thickness),
        rough_thickness: if kind == MaterialKind::Hardwood {
            Length::whole(1)
        } else {
            l(thickness)
        },
        grain,
        purchase_allowance_percent: if kind == MaterialKind::Hardwood {
            20.0
        } else {
            0.0
        },
    }
}
fn hardware(
    id: &str,
    name: &str,
    sku: &str,
    kind: HardwareKind,
    price_unit: PriceUnit,
) -> Hardware {
    Hardware {
        id: id.into(),
        name: name.into(),
        sku: sku.into(),
        kind,
        revision: 1,
        source: String::new(),
        verified: false,
        price_cents: None,
        price_unit,
        package_quantity: 1,
        supplier: String::new(),
        slide: None,
        pull: None,
        hinge: None,
        accessories: vec![],
        pin: None,
    }
}
pub fn example_sink(width: Length, minimum: Length) -> Sink {
    Sink {
        id: new_id("sink"),
        name: "Planning sink - enter actual model/specification".into(),
        mount: SinkMount::Undermount,
        shape: SinkShape::Rectangular,
        faucet_count: 1,
        faucet_style: FaucetStyle::Compact,
        width,
        depth: Length::whole(20),
        bowl_width: Some(width - Length::whole(2)),
        bowl_front_back: Some(Length::whole(16)),
        bowl_depth: Some(Length::whole(9)),
        minimum_cabinet: Some(minimum),
        center_x: minimum / 2,
        center_y: Length::whole(12),
        clearance: l("1/2"),
        source: String::new(),
        installation_verified: false,
        support: None,
        plumbing: vec![],
        apron: None,
    }
}
pub fn demo_project() -> Project {
    demo_with_project(empty_project())
}
/// Compatibility fixture for the preceding embedded recipe and catalogs.
pub fn legacy_demo_project() -> Project {
    demo_with_project(legacy_project())
}
fn demo_with_project(mut p: Project) -> Project {
    p.name = "House cabinet study - sample dimensions and prices".into();
    p.rooms.clear();
    let mut kitchen = Room::new("Kitchen");
    let mut run = Run::new("Main sink run", RunKind::Wall);
    run.length = Length::whole(144);
    let mut sink = Cabinet::preset(CabinetKind::Sink, "45-inch sink base");
    sink.width = Length::whole(48);
    sink.max_width = Length::whole(72);
    sink.sinks
        .push(example_sink(Length::whole(45), Length::whole(48)));
    if let Some(f) = sink.sections[0].fronts.first_mut() {
        f.height = Some(Length::whole(6));
    }
    let mut drawers = Cabinet::preset(CabinetKind::Base, "Three equal drawers");
    drawers.offset = Length::whole(48);
    drawers.width_locked = false;
    let mut doors = Cabinet::preset(CabinetKind::Base, "Drawer above paired doors");
    doors.offset = Length::whole(84);
    doors.width_locked = false;
    doors.sections[0].fronts = vec![
        Front {
            height: Some(Length::whole(8)),
            ..Front::new(FrontKind::Drawer)
        },
        Front::new(FrontKind::DoorPair),
    ];
    run.cabinets = vec![sink, drawers, doors];
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Full-height upper to 9-foot ceiling");
    upper.height = run.upper_height(kitchen.ceiling);
    upper.width = Length::whole(36);
    upper.offset = Length::whole(48);
    upper.mount_height = Length::whole(54);
    upper.sections[0].shelves = vec![
        Shelf {
            id: new_id("shelf"),
            kind: ShelfKind::Adjustable,
            elevation: Length::whole(16),
            depth: l("10 3/4"),
        },
        Shelf {
            id: new_id("shelf"),
            kind: ShelfKind::Adjustable,
            elevation: Length::whole(32),
            depth: l("10 3/4"),
        },
    ];
    run.cabinets.push(upper);
    kitchen.runs.push(run);
    let mut island = Run::new("Island - both faces", RunKind::Island);
    island.x = Length::whole(48);
    island.y = Length::whole(84);
    island.length = Length::whole(74);
    for row in 0..2 {
        for i in 0..2 {
            let mut c = Cabinet::preset(
                CabinetKind::Base,
                &format!("Island row {} drawers {}", row + 1, i + 1),
            );
            c.row = row;
            c.offset = Length::whole(i * 36);
            c.surfaces.left = if i == 0 {
                Surface::FinishedCarcass
            } else {
                Surface::Unfinished
            };
            c.surfaces.right = if i == 1 {
                Surface::FinishedCarcass
            } else {
                Surface::Unfinished
            };
            island.cabinets.push(c);
        }
    }
    kitchen.runs.push(island);
    p.rooms.push(kitchen);
    for name in ["Main bathroom", "Guest bathroom"] {
        let mut room = Room::new(name);
        let mut run = Run::new("Double vanity", RunKind::Wall);
        run.length = Length::whole(74);
        for i in 0..3 {
            let mut c = Cabinet::preset(
                if i == 1 {
                    CabinetKind::Base
                } else {
                    CabinetKind::Sink
                },
                if i == 1 {
                    "Center drawers"
                } else {
                    "Vanity sink"
                },
            );
            c.width = Length::whole(24);
            c.offset = Length::whole(i * 24);
            if i != 1 {
                c.sinks
                    .push(example_sink(Length::whole(20), Length::whole(24)));
                c.sections[0].fronts[0].height = Some(Length::whole(6));
            }
            run.cabinets.push(c);
        }
        room.runs.push(run);
        p.rooms.push(room);
    }
    for name in ["Laundry", "Mudroom", "Workshop", "Utility"] {
        let mut room = Room::new(name);
        let mut run = Run::new("Single sink run", RunKind::Wall);
        run.length = Length::whole(62);
        let mut c = Cabinet::preset(CabinetKind::Sink, "Single sink base");
        c.sinks
            .push(example_sink(Length::whole(30), Length::whole(36)));
        c.sections[0].fronts[0].height = Some(Length::whole(8));
        let mut d = Cabinet::preset(CabinetKind::Base, "Storage drawers");
        d.width = Length::whole(24);
        d.offset = Length::whole(36);
        run.cabinets = vec![c, d];
        room.runs.push(run);
        p.rooms.push(room);
    }
    // Deliberately labeled example prices, not live quotes or the user's actual supplier prices.
    for s in &mut p.stocks {
        s.source = "Example price only; replace with your supplier quote".into();
        s.price_cents = Some(match s.material_id.as_str() {
            "ply34" => 7800,
            "ply14" => 3500,
            "drawer58" => 6900,
            "mdf12" => 4500,
            "mdf14" => 2800,
            "poplar" => 450,
            _ => 1800,
        });
    }
    for h in &mut p.hardware {
        h.price_cents = Some(match h.kind {
            HardwareKind::Slide => 4500,
            HardwareKind::Hinge => 600,
            HardwareKind::Pull | HardwareKind::Knob => 400,
            HardwareKind::ShelfPin => 20,
            HardwareKind::Mounting => 150,
            HardwareKind::GlassInsert => 0,
        });
        h.supplier = "Example price - replace".into();
    }
    p
}
