use crate::{engine, model::*};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};

pub fn parse_project(input: &str) -> Result<Project, String> {
    let mut value: Value = serde_json::from_str(input).map_err(|e| format!("JSON: {e}"))?;
    validate_document(&value, false)?;
    // Retired room placement is consumed only after original-version validation.
    // Coordinates still locate existing wall-owned openings; do not reset them.
    if let Some(rooms) = value.get_mut("rooms").and_then(Value::as_array_mut) {
        for room in rooms {
            if let Some(runs) = room.get_mut("runs").and_then(Value::as_array_mut) {
                for run in runs {
                    if let Some(run) = run.as_object_mut() {
                        run.remove("room_positioned");
                    }
                }
            }
        }
    }
    let mut project: Project =
        serde_json::from_value(value).map_err(|e| format!("Project: {e}"))?;
    if project.format_version == 1 {
        crate::layout::materialize_platforms(&mut project);
        project.format_version = 2;
    }
    if project.format_version == 2 {
        project.hardwood_purchasing = project
            .materials
            .iter()
            .filter(|m| m.kind == MaterialKind::Hardwood)
            .map(|m| {
                (
                    m.id.clone(),
                    HardwoodPurchasing {
                        mode: HardwoodMode::MeasuredBoards,
                        price_per_board_foot_cents: None,
                        supplier: String::new(),
                        source: String::new(),
                    },
                )
            })
            .collect();
        project.format_version = 3;
    }
    // Local ceilings are optional; migration inherits each saved room measurement.
    // No physical facts or accepted geometry change during this format upgrade.
    if project.format_version < 5 {
        for room in &mut project.rooms {
            let kitchen = room.name.to_lowercase().contains("kitchen");
            for sink in room
                .runs
                .iter_mut()
                .flat_map(|r| &mut r.cabinets)
                .flat_map(|c| &mut c.sinks)
            {
                sink.faucet_style = if kitchen {
                    FaucetStyle::Gooseneck
                } else {
                    FaucetStyle::Compact
                };
            }
        }
    }
    project.format_version = 24;
    crate::planning::ensure_glass_catalog(&mut project);
    crate::bookcase::normalize(&mut project, None)?;
    validate_references(&project)?;
    Ok(project)
}
pub fn parse_cabinet(input: &str) -> Result<CabinetDocument, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("JSON: {e}"))?;
    validate_document(&value, true)?;
    let mut doc: CabinetDocument =
        serde_json::from_value(value).map_err(|e| format!("Cabinet: {e}"))?;
    if doc.format_version < 3 {
        doc.hardwood_purchasing = doc
            .materials
            .iter()
            .filter(|m| m.kind == MaterialKind::Hardwood)
            .map(|m| {
                (
                    m.id.clone(),
                    HardwoodPurchasing {
                        mode: HardwoodMode::MeasuredBoards,
                        price_per_board_foot_cents: None,
                        supplier: String::new(),
                        source: String::new(),
                    },
                )
            })
            .collect();
    }
    for material in doc
        .materials
        .iter()
        .filter(|m| m.kind == MaterialKind::Hardwood)
    {
        doc.hardwood_purchasing
            .entry(material.id.clone())
            .or_default();
    }
    doc.format_version = 14;
    let mut wrapper = crate::defaults::empty_project();
    wrapper.profiles = doc.profiles.clone();
    wrapper.materials = doc.materials.clone();
    wrapper.plywood_families = doc.plywood_families.clone();
    wrapper.stocks = doc.stocks.clone();
    wrapper.hardware = doc.hardware.clone();
    wrapper.hardwood_purchasing = doc.hardwood_purchasing.clone();
    wrapper.operating_clearances = doc.operating_clearances.clone();
    wrapper.hardware_defaults = HardwareDefaults::default();
    let mut room = Room::new("Import validation");
    let mut run = Run::new("Import validation", RunKind::Wall);
    run.cabinets.push(doc.cabinet.clone());
    room.runs.push(run);
    wrapper.rooms = vec![room];
    crate::planning::ensure_glass_catalog(&mut wrapper);
    validate_references(&wrapper)?;
    doc.hardware = wrapper.hardware;
    Ok(doc)
}
fn validate_document(value: &Value, cabinet: bool) -> Result<(), String> {
    let version = value.get("format_version").and_then(Value::as_u64);
    if !matches!(
        version,
        Some(1)
            | Some(2)
            | Some(3)
            | Some(4)
            | Some(5)
            | Some(6)
            | Some(7)
            | Some(8)
            | Some(9)
            | Some(10)
            | Some(11)
            | Some(12)
            | Some(13)
            | Some(14)
            | Some(15)
            | Some(16)
            | Some(17)
            | Some(18)
            | Some(19)
            | Some(20)
            | Some(21)
            | Some(22)
            | Some(23)
            | Some(24)
    ) || (cabinet && version.is_some_and(|v| v > 14))
    {
        return Err("Unsupported format_version. This application reads project versions 1 through 24 and cabinet versions 1 through 14; keep the original file and use a compatible application.".into());
    }
    static V9_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V6_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V17_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V16_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V15_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V14_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V13_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V22_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V12_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V12_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V8_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V11_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V10_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V7_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V18_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V9_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V19_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V10_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V20_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V21_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V11_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V23_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V13_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V2_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V2_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V3_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V6_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V8_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V5_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V7_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V5_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V4_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V3_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V4_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static LEGACY_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static LEGACY_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    let (slot, schema) = match (cabinet, version) {
        (false, Some(1)) => (
            &LEGACY_PROJECT,
            include_str!("../schema/project-v1.schema.json"),
        ),
        (true, Some(1)) => (
            &LEGACY_CABINET,
            include_str!("../schema/cabinet-v1.schema.json"),
        ),
        (false, Some(2)) => (
            &V2_PROJECT,
            include_str!("../schema/project-v2.schema.json"),
        ),
        (true, Some(2)) => (
            &V2_CABINET,
            include_str!("../schema/cabinet-v2.schema.json"),
        ),
        (false, Some(3)) => (
            &V3_PROJECT,
            include_str!("../schema/project-v3.schema.json"),
        ),
        (false, Some(4)) => (
            &V4_PROJECT,
            include_str!("../schema/project-v4.schema.json"),
        ),
        (true, Some(3)) => (
            &V3_CABINET,
            include_str!("../schema/cabinet-v3.schema.json"),
        ),
        (true, Some(4)) => (
            &V4_CABINET,
            include_str!("../schema/cabinet-v4.schema.json"),
        ),
        (false, Some(5)) => (
            &V5_PROJECT,
            include_str!("../schema/project-v5.schema.json"),
        ),
        (false, Some(6)) => (
            &V6_PROJECT,
            include_str!("../schema/project-v6.schema.json"),
        ),
        (false, Some(7)) => (
            &V7_PROJECT,
            include_str!("../schema/project-v7.schema.json"),
        ),
        (false, Some(8)) => (
            &V8_PROJECT,
            include_str!("../schema/project-v8.schema.json"),
        ),
        (true, Some(5)) => (
            &V5_CABINET,
            include_str!("../schema/cabinet-v5.schema.json"),
        ),
        (false, Some(9)) => (
            &V9_PROJECT,
            include_str!("../schema/project-v9.schema.json"),
        ),
        (true, Some(6)) => (
            &V6_CABINET,
            include_str!("../schema/cabinet-v6.schema.json"),
        ),
        (false, Some(10)) => (
            &V10_PROJECT,
            include_str!("../schema/project-v10.schema.json"),
        ),
        (true, Some(7)) => (
            &V7_CABINET,
            include_str!("../schema/cabinet-v7.schema.json"),
        ),
        (false, Some(11)) => (
            &V11_PROJECT,
            include_str!("../schema/project-v11.schema.json"),
        ),
        (false, Some(17)) => (
            &V17_PROJECT,
            include_str!("../schema/project-v17.schema.json"),
        ),
        (false, Some(16)) => (
            &V16_PROJECT,
            include_str!("../schema/project-v16.schema.json"),
        ),
        (false, Some(15)) => (
            &V15_PROJECT,
            include_str!("../schema/project-v15.schema.json"),
        ),
        (false, Some(14)) => (
            &V14_PROJECT,
            include_str!("../schema/project-v14.schema.json"),
        ),
        (false, Some(13)) => (
            &V13_PROJECT,
            include_str!("../schema/project-v13.schema.json"),
        ),
        (false, Some(12)) => (
            &V12_PROJECT,
            include_str!("../schema/project-v12.schema.json"),
        ),
        (true, Some(8)) => (
            &V8_CABINET,
            include_str!("../schema/cabinet-v8.schema.json"),
        ),
        (false, Some(18)) => (
            &V18_PROJECT,
            include_str!("../schema/project-v18.schema.json"),
        ),
        (true, Some(9)) => (
            &V9_CABINET,
            include_str!("../schema/cabinet-v9.schema.json"),
        ),
        (false, Some(19)) => (
            &V19_PROJECT,
            include_str!("../schema/project-v19.schema.json"),
        ),
        (true, Some(10)) => (
            &V10_CABINET,
            include_str!("../schema/cabinet-v10.schema.json"),
        ),
        (false, Some(20)) => (
            &V20_PROJECT,
            include_str!("../schema/project-v20.schema.json"),
        ),
        (false, Some(21)) => (
            &V21_PROJECT,
            include_str!("../schema/project-v21.schema.json"),
        ),
        (true, Some(11)) => (
            &V11_CABINET,
            include_str!("../schema/cabinet-v11.schema.json"),
        ),
        (false, Some(22)) => (
            &V22_PROJECT,
            include_str!("../schema/project-v22.schema.json"),
        ),
        (true, Some(12)) => (
            &V12_CABINET,
            include_str!("../schema/cabinet-v12.schema.json"),
        ),
        (false, Some(23)) => (
            &V23_PROJECT,
            include_str!("../schema/project-v23.schema.json"),
        ),
        (true, Some(13)) => (
            &V13_CABINET,
            include_str!("../schema/cabinet-v13.schema.json"),
        ),
        (false, _) => (&PROJECT, include_str!("../schema/project.schema.json")),
        (true, _) => (&CABINET, include_str!("../schema/cabinet.schema.json")),
    };
    let validator = slot.get_or_init(|| {
        jsonschema::validator_for(&serde_json::from_str(schema).expect("bundled schema"))
            .expect("valid bundled schema")
    });
    let errors = validator
        .iter_errors(value)
        .take(12)
        .map(|e| format!("{}: {}", e.instance_path, e))
        .collect::<Vec<_>>();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
pub fn validate_references(p: &Project) -> Result<(), String> {
    validated_project_ids(p).map(|_| ())
}

/// The same global identity namespace enforced by project validation.
pub(crate) fn validated_project_ids(p: &Project) -> Result<BTreeSet<String>, String> {
    crate::upper_layout::validate_square_stacks(p)?;
    crate::bookcase::validate(p)?;
    crate::full_height::validate(p)?;
    crate::crown::validate(p)?;
    if let Some(finish) = &p.finish_panels {
        check_finish_material(p, &finish.material)?;
        check_finish_trim(finish.trim_allowance)?;
    }
    let mut ids = BTreeSet::new();
    let mut add = |id: &str| -> Result<(), String> {
        if id.trim().is_empty() {
            return Err("An entity has an empty id".into());
        }
        if !ids.insert(id.to_string()) {
            return Err(format!("Duplicate identity: {id}"));
        }
        Ok(())
    };
    add(&p.id)?;
    for m in &p.materials {
        add(&m.id)?;
        if m.thickness <= crate::measure::Length::ZERO
            || m.rough_thickness <= crate::measure::Length::ZERO
        {
            return Err(format!("{}: material thickness must be positive", m.id));
        }
        if !m.purchase_allowance_percent.is_finite()
            || !(0.0..=1000.0).contains(&m.purchase_allowance_percent)
        {
            return Err(format!("{}: invalid material purchase allowance", m.id));
        }
    }
    for defaults in p
        .plywood_defaults
        .iter()
        .chain(p.plywood_type_defaults.values())
    {
        if defaults
            .roles
            .contains_key(&crate::construction::MaterialRole::Frame)
        {
            return Err("Plywood defaults cannot select hardwood frame material".into());
        }
        if defaults
            .roles
            .contains_key(&crate::construction::MaterialRole::Finish)
        {
            return Err("Finish material must be selected through finish_panels".into());
        }
        for id in defaults.general.iter().chain(defaults.roles.values()) {
            if !p.plywood_families.iter().any(|f| &f.id == id) {
                return Err(format!("Unknown plywood family: {id}"));
            }
        }
    }
    for c in p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
    {
        if let Some(finish) = &c.finish_panels {
            if let Some(material) = &finish.material {
                check_finish_material(p, material)?;
            }
            if let Some(trim) = finish.trim_allowance {
                check_finish_trim(trim)?;
            }
        }
        if let Some(id) = &c.plywood_general_id {
            if p.construction(c)
                .is_some_and(|view| view.owner().root().id != c.id)
            {
                return Err(format!(
                    "{}: general plywood selection must be stored on the construction root",
                    c.id
                ));
            }
            if !p.plywood_families.iter().any(|f| &f.id == id) {
                return Err(format!("{}: unknown plywood family: {id}", c.id));
            }
        }
        for (role, choice) in &c.plywood_context {
            if *role == crate::construction::MaterialRole::Frame {
                return Err("Portable plywood context cannot select hardwood frames".into());
            }
            if *role == crate::construction::MaterialRole::Finish {
                return Err("Finish material must be selected through finish_panels".into());
            }
            let valid = match choice {
                PlywoodChoice::FamilyId(id) => p.plywood_families.iter().any(|f| &f.id == id),
                PlywoodChoice::MaterialId(id) => p.material(id).is_some(),
            };
            if !valid {
                return Err(format!("{}: unknown portable plywood reference", c.id));
            }
        }
    }
    for family in &p.plywood_families {
        add(&family.id)?;
        let mut nominal_keys = BTreeSet::new();
        for variant in &family.variants {
            if variant.nominal_thickness <= crate::measure::Length::ZERO {
                return Err(format!("{}: nominal thickness must be positive", family.id));
            }
            if !nominal_keys.insert(variant.nominal_thickness) {
                return Err(format!(
                    "{}: duplicate nominal thickness {}",
                    family.id, variant.nominal_thickness
                ));
            }
            if !p
                .material(&variant.material_id)
                .is_some_and(|m| m.kind == MaterialKind::Sheet)
            {
                return Err(format!(
                    "{}: plywood variant requires an existing sheet material: {}",
                    family.id, variant.material_id
                ));
            }
        }
    }
    for h in &p.hardware {
        add(&h.id)?;
        for a in &h.accessories {
            need_hardware(p, &a.hardware_id)?;
            if a.quantity == 0 || a.quantity > 128 {
                return Err(format!("{}: invalid accessory quantity", h.id));
            }
        }

        if h.package_quantity == 0
            || h.price_cents
                .is_some_and(|v| !(0..=1_000_000_000).contains(&v))
        {
            return Err(format!(
                "{}: package quantity must be positive and price between zero and 1000000000 cents",
                h.id
            ));
        }
    }
    validate_accessory_graph(p)?;
    for id in [
        &p.hardware_defaults.slide_id,
        &p.hardware_defaults.hinge_id,
        &p.hardware_defaults.pull_id,
        &p.hardware_defaults.shelf_pin_id,
    ]
    .into_iter()
    .flatten()
    {
        if !id.is_empty() {
            need_hardware(p, id)?;
        }
    }
    for stock in &p.stocks {
        add(&stock.id)?;
        need_material(p, &stock.material_id)?;
        if stock.package_quantity == 0
            || stock
                .price_cents
                .is_some_and(|v| !(0..=1_000_000_000).contains(&v))
        {
            return Err(format!("{}: invalid price/package quantity", stock.id));
        }
        if stock.width <= crate::measure::Length::ZERO
            || stock.length <= crate::measure::Length::ZERO
        {
            return Err(format!("{}: stock dimensions must be positive", stock.id));
        }
    }
    for profile in &p.profiles {
        add(&profile.id)?;
        check_profile(p, profile)?;
    }
    let mut prefixes = BTreeSet::new();
    for room in &p.rooms {
        add(&room.id)?;
        for obstacle in &room.obstacles {
            add(&obstacle.id)?;
            if let Some(face) = &obstacle.wall_face {
                let owner = room
                    .runs
                    .iter()
                    .find(|run| run.id == face.run_id)
                    .ok_or_else(|| {
                        format!(
                            "{}: site record wall must belong to the same room",
                            obstacle.id
                        )
                    })?;
                if face.row > 1 || face.row == 1 && owner.kind != RunKind::Island {
                    return Err(format!("{}: invalid site-record wall or face", obstacle.id));
                }
            }
            if obstacle.kind == ObstacleKind::PassThrough
                && obstacle.z != crate::measure::Length::ZERO
            {
                return Err("A pass-through doorway starts at the floor.".into());
            }
        }
        for run in &room.runs {
            add(&run.id)?;
            let mut grouped = BTreeSet::new();
            if run.cabinets.iter().any(|c| {
                c.above_appliance
                    .as_ref()
                    .is_some_and(|l| l.gap_above_opening < crate::measure::Length::ZERO)
            }) {
                return Err("Linked-appliance extra gap cannot be negative.".into());
            }
            for opening in &run.appliance_openings {
                add(&opening.id)?;
                if !opening.valid_plain_reservation() {
                    return Err(format!(
                        "{}: plain reserved space cannot contain appliance metadata, clearance zones or purchased enclosure panels",
                        opening.id
                    ));
                }
                let mut sides = BTreeSet::new();
                for panel in &opening.enclosure_panels {
                    add(&panel.id)?;
                    need_material(p, &panel.material_id)?;
                    if panel.side == Alignment::Center || !sides.insert(format!("{:?}", panel.side))
                    {
                        return Err(format!(
                            "{}: enclosure allows one left and one right panel",
                            opening.id
                        ));
                    }
                }
            }
            for group in &run.built_ins {
                add(&group.id)?;
                if group.columns.is_empty() {
                    return Err(format!("{}: built-in needs at least one column", group.id));
                }
                for column in &group.columns {
                    if column.modules.is_empty() {
                        return Err(format!(
                            "{}: built-in column needs cabinet modules",
                            group.id
                        ));
                    }
                    for id in &column.modules {
                        if !run.cabinets.iter().any(|c| &c.id == id) || !grouped.insert(id.clone())
                        {
                            return Err(format!(
                                "{}: missing or multiply grouped cabinet module {id}",
                                group.id
                            ));
                        }
                    }
                }
            }
            if let Some(spans) = &run.platform_spans {
                for span in spans {
                    add(&span.id)?;
                    if span.members.len() != 1
                        || span.part_prefix != span.members[0]
                        || !run
                            .cabinets
                            .iter()
                            .any(|c| c.id == span.members[0] && c.kind != CabinetKind::Upper)
                    {
                        return Err(format!(
                            "{}: independent kick plate must have one live floor-cabinet owner and its canonical part prefix",
                            span.id
                        ));
                    }
                    if span.part_prefix.is_empty() || !prefixes.insert(span.part_prefix.clone()) {
                        return Err(format!(
                            "{}: platform physical part prefix must be nonempty and unique",
                            span.id
                        ));
                    }
                    if let Some(profile) = &span.profile_override {
                        check_profile(p, profile)?;
                    } else if !p.profiles.iter().any(|v| v.id == span.profile_id) {
                        return Err(format!("{}: unknown platform profile", span.id));
                    }
                    if span.width <= crate::measure::Length::ZERO
                        || span.depth <= crate::measure::Length::ZERO
                    {
                        return Err(format!(
                            "{}: platform span dimensions must be positive",
                            span.id
                        ));
                    }
                }
            }
            for cabinet in &run.cabinets {
                if cabinet.square_top_doors
                    && (cabinet.kind != CabinetKind::Upper
                        || cabinet.stack_group.is_none()
                        || cabinet.stack_order == 0)
                {
                    return Err(
                        "Square top doors must belong to the top box of an upper stack.".into(),
                    );
                }
                if let Some(link) = &cabinet.above_appliance
                    && (cabinet.kind != CabinetKind::Upper
                        || !run
                            .appliance_openings
                            .iter()
                            .any(|o| o.id == link.opening_id && o.supports_linked_upper()))
                {
                    return Err(format!(
                        "{}: appliance-upper link must reference a refrigerator or upright freezer opening on this run",
                        cabinet.id
                    ));
                }
                add(&cabinet.id)?;
                if let Some(profile) = &cabinet.profile_override {
                    check_profile(p, profile)?;
                } else if p.profiles.iter().all(|v| v.id != cabinet.profile_id) {
                    return Err(format!(
                        "{}: unknown construction profile {}",
                        cabinet.id, cabinet.profile_id
                    ));
                }
                for id in [&cabinet.slide_id, &cabinet.hinge_id] {
                    if !id.is_empty() {
                        need_hardware(p, id)?;
                    }
                }
                for id in [&cabinet.pull_id, &cabinet.shelf_pin_id]
                    .into_iter()
                    .flatten()
                {
                    if !id.is_empty() {
                        need_hardware(p, id)?;
                    }
                }
                if let Some(id) = &cabinet.surfaces.panel_material {
                    need_material(p, id)?;
                }
                for section in &cabinet.sections {
                    add(&section.id)?;
                    for front in &section.fronts {
                        add(&front.id)?;
                        if front.infill == DoorInfill::Glass
                            && !matches!(front.kind, FrontKind::Door | FrontKind::DoorPair)
                        {
                            return Err("Glass infill is supported only on doors.".into());
                        }
                        if front.drawer_rail_width.is_some_and(|width| {
                            front.kind != FrontKind::Drawer
                                || width <= crate::measure::Length::ZERO
                                || p.profile(cabinet)
                                    .is_some_and(|profile| width > profile.front_frame_width)
                        }) {
                            return Err("Drawer rail width must be positive, apply to a drawer, and not exceed the standard front frame width.".into());
                        }
                        for id in [&front.slide_id, &front.hinge_id, &front.pull_id]
                            .into_iter()
                            .flatten()
                        {
                            if !id.is_empty() {
                                need_hardware(p, id)?;
                            }
                        }
                    }
                    for shelf in &section.shelves {
                        add(&shelf.id)?;
                    }
                }
                for sink in &cabinet.sinks {
                    add(&sink.id)?;
                    if !(1..=2).contains(&sink.faucet_count)
                        || sink.shape == SinkShape::Round && sink.width != sink.depth
                    {
                        return Err("Round sinks need equal width/depth, and faucet count must be one or two.".into());
                    }
                    if let Some(s) = &sink.support {
                        need_material(p, &s.material_id)?;
                    }
                }
            }
        }
    }
    for record in &p.material_records {
        add(&record.id)?;
    }
    for record in &p.operating_clearances {
        add(&record.id)?;
    }
    validate_project_facts(p)?;
    Ok(ids)
}
/// Structural historical facts survive incompatible design/catalog edits.
/// Compatibility with a *current* requirement is enforced by the recording operation.
pub fn validate_project_facts(p: &Project) -> Result<(), String> {
    let positive = |v: crate::measure::Length| v > crate::measure::Length::ZERO;
    let mut record_ids = BTreeSet::new();
    let mut bases = BTreeSet::new();
    for record in &p.material_records {
        if record.id.trim().is_empty()
            || !record_ids.insert(record.id.clone())
            || record.scope_id.trim().is_empty()
            || record.source.trim().is_empty()
            || record.recorded_revision > p.revision
        {
            return Err("Material confirmation needs a unique identity, scope, source and valid recorded revision".into());
        }
        let key = (
            record.scope_id.clone(),
            serde_json::to_string(&record.basis).map_err(|e| e.to_string())?,
        );
        if !bases.insert(key) {
            return Err("Only one authoritative material confirmation per scope and supply basis is allowed; update the existing record".into());
        }
        let discrete = !matches!(record.basis, SupplyBasis::BulkBoardFeet { .. });
        for quantity in [
            record.available_quantity,
            record.ordered_quantity,
            record.received_quantity,
        ] {
            if !quantity.is_finite()
                || !(0.0..=1_000_000_000.0).contains(&quantity)
                || (discrete && quantity.fract() != 0.)
            {
                return Err("Material quantities must be finite nonnegative values in the specified whole-piece or board-foot unit".into());
            }
        }
        if record.received_quantity > record.ordered_quantity {
            return Err("Received quantity cannot exceed ordered quantity; record prior available supply separately".into());
        }
        let valid = match &record.basis {
            SupplyBasis::BulkBoardFeet {
                material_id,
                rough_thickness,
            } => !material_id.trim().is_empty() && positive(*rough_thickness),
            SupplyBasis::Board {
                material_id,
                rough_thickness,
                width,
                length,
            } => {
                !material_id.trim().is_empty()
                    && positive(*rough_thickness)
                    && positive(*width)
                    && positive(*length)
            }
            SupplyBasis::Sheet {
                material_id,
                thickness,
                width,
                length,
            } => {
                !material_id.trim().is_empty()
                    && positive(*thickness)
                    && positive(*width)
                    && positive(*length)
            }
            SupplyBasis::Hardware {
                hardware_id,
                revision,
                package_quantity,
                ..
            } => !hardware_id.trim().is_empty() && *revision > 0 && *package_quantity > 0,
        };
        if !valid {
            return Err(
                "Invalid material confirmation identity, dimensions or product unit".into(),
            );
        }
    }
    let milled_thickness_valid = |part: &Part| {
        part.finished_thickness
            .is_none_or(|t| t > crate::measure::Length::ZERO && t <= part.thickness)
    };
    for (id, record) in &p.progress {
        if id.trim().is_empty() || record.fingerprint.trim().is_empty() {
            return Err("Progress needs a physical identity and fingerprint".into());
        }
        if let Some(original) = &record.original {
            if original.id != *id
                || original.quantity == 0
                || !positive(original.width)
                || !positive(original.length)
                || !positive(original.thickness)
                || !milled_thickness_valid(original)
                || crate::application::part_fingerprint(original) != record.fingerprint
            {
                return Err(format!(
                    "{id}: progress original does not match its physical fingerprint"
                ));
            }
            let (cut, assembled) = record.quantities(original.quantity);
            if assembled > cut || cut > original.quantity {
                return Err(format!(
                    "{id}: assembled quantity must be at most cut quantity, within the original part count"
                ));
            }
        } else if record.cut_quantity.is_some() || record.assembled_quantity.is_some() {
            return Err(format!(
                "{id}: quantity progress needs its original physical part snapshot"
            ));
        }
    }
    for change in &p.build_history {
        let cut = change
            .cut_quantity
            .unwrap_or(if change.state == BuildState::Planned {
                0
            } else {
                change.before.quantity
            });
        let assembled =
            change
                .assembled_quantity
                .unwrap_or(if change.state == BuildState::Assembled {
                    change.before.quantity
                } else {
                    0
                });
        if !milled_thickness_valid(&change.before)
            || change
                .after
                .as_ref()
                .is_some_and(|part| !milled_thickness_valid(part))
            || change.revision > p.revision
            || change.before.id != change.part_id
            || change
                .after
                .as_ref()
                .is_some_and(|part| part.id != change.part_id)
            || assembled > cut
            || cut > change.before.quantity
        {
            return Err(
                "Invalid historical physical work identity, revision or original quantities".into(),
            );
        }
    }
    if let Some(handoff) = &p.workshop_handoff {
        if handoff.recorded_revision > p.revision
            || handoff.source_basis.trim().is_empty()
            || handoff.requirement_basis.trim().is_empty()
        {
            return Err("Handoff needs a valid revision and source/requirement basis".into());
        }
        let mut parts = BTreeSet::new();
        for part in &handoff.parts {
            if part.id.trim().is_empty()
                || !parts.insert(&part.id)
                || part.quantity == 0
                || !positive(part.width)
                || !positive(part.length)
                || !positive(part.thickness)
                || !milled_thickness_valid(part)
            {
                return Err(
                    "Handoff contains an invalid or duplicate physical part snapshot".into(),
                );
            }
        }
    }
    let mut clearance_ids = BTreeSet::new();
    for c in &p.operating_clearances {
        let adjacent_valid = c.adjacent_object_id.as_ref().is_none_or(|id| {
            p.cabinet(&c.cabinet_id).is_some_and(|(room, run, _)| {
                run.cabinets
                    .iter()
                    .any(|cab| cab.id == *id && cab.id != c.cabinet_id)
                    || run.appliance_openings.iter().any(|o| o.id == *id)
                    || room.obstacles.iter().any(|o| o.id == *id)
            })
        });
        if !adjacent_valid
            || c.id.trim().is_empty()
            || !clearance_ids.insert(&c.id)
            || p.cabinet(&c.cabinet_id).is_none()
            || c.reserved_width < crate::measure::Length::ZERO
            || c.required_gap < crate::measure::Length::ZERO
            || c.pull_projection < crate::measure::Length::ZERO
            || c.opening_degrees.is_some_and(|n| n == 0 || n > 180)
            || c.verified_input_basis
                .as_ref()
                .is_some_and(|v| v.trim().is_empty())
        {
            return Err("Invalid operating clearance identity, cabinet, dimension, angle or verification basis".into());
        }
    }
    for (id, offer) in &p.hardwood_purchasing {
        if !p
            .material(id)
            .is_some_and(|m| m.kind == MaterialKind::Hardwood)
            || offer
                .price_per_board_foot_cents
                .is_some_and(|v| !(0..=1_000_000_000).contains(&v))
        {
            return Err(format!(
                "{id}: invalid hardwood purchasing material or price"
            ));
        }
    }
    Ok(())
}
fn validate_accessory_graph(p: &Project) -> Result<(), String> {
    use std::collections::BTreeMap;
    fn visit(
        p: &Project,
        id: &str,
        path: &mut BTreeSet<String>,
        memo: &mut BTreeMap<String, (u32, u64)>,
        depth: u32,
    ) -> Result<(u32, u64), String> {
        if let Some(value) = memo.get(id) {
            return Ok(*value);
        }
        if depth > 32 || !path.insert(id.to_owned()) {
            return Err(format!(
                "Cyclic or excessively deep hardware accessory reference: {id}"
            ));
        }
        let h = p
            .hardware_item(id)
            .ok_or_else(|| format!("Unknown hardware reference: {id}"))?;
        let mut height = 1;
        let mut units = 1u64;
        for a in &h.accessories {
            let (child_height, child_units) = visit(p, &a.hardware_id, path, memo, depth + 1)?;
            height = height.max(child_height + 1);
            units = units
                .checked_add(
                    child_units
                        .checked_mul(a.quantity as u64)
                        .ok_or("Accessory quantity overflow")?,
                )
                .ok_or("Accessory quantity overflow")?;
            if height > 32 || units > 10000 {
                return Err(format!(
                    "Hardware {id}: accessory expansion exceeds the supported depth/count (32 levels / 10000 units)"
                ));
            }
        }
        path.remove(id);
        memo.insert(id.to_owned(), (height, units));
        Ok((height, units))
    }
    for h in &p.hardware {
        if let Some(pull) = &h.pull {
            if !(1..=2).contains(&pull.fixing_count)
                || pull
                    .hole_spacing
                    .is_some_and(|v| v <= crate::measure::Length::ZERO)
            {
                return Err(
                    "Pull fixing count must be one or two; entered hole spacing must be positive."
                        .into(),
                );
            }
            need_hardware(p, &pull.bolt_hardware_id)?;
        }
        if let Some(slide) = &h.slide
            && slide.mount == SlideMount::SideMount
            && slide
                .outside_width_deduction
                .is_none_or(|v| v <= crate::measure::Length::ZERO)
        {
            return Err("Side mounts need a positive outside-box width deduction.".into());
        }
    }
    let mut memo = BTreeMap::new();
    for h in &p.hardware {
        visit(p, &h.id, &mut BTreeSet::new(), &mut memo, 0)?;
    }
    Ok(())
}

fn check_profile(p: &Project, v: &ConstructionProfile) -> Result<(), String> {
    for id in [
        &v.case_material,
        &v.back_material,
        &v.frame_material,
        &v.drawer_material,
        &v.drawer_bottom_material,
        &v.drawer_panel_material,
        &v.door_panel_material,
    ] {
        need_material(p, id)?;
    }
    if let Some(id) = &v.pull_bolt_id {
        need_hardware(p, id)?;
    }
    if let Some(id) = &v.edge_material {
        need_material(p, id)?;
    }
    Ok(())
}
fn check_finish_material(p: &Project, choice: &PlywoodChoice) -> Result<(), String> {
    let valid = match choice {
        PlywoodChoice::FamilyId(id) => p.plywood_families.iter().any(|f| &f.id == id),
        PlywoodChoice::MaterialId(id) => p
            .material(id)
            .is_some_and(|m| m.kind == MaterialKind::Sheet),
    };
    if valid {
        Ok(())
    } else {
        Err("Finish panels require an existing plywood family or sheet material".into())
    }
}
fn check_finish_trim(trim: crate::measure::Length) -> Result<(), String> {
    if trim < crate::measure::Length::ZERO {
        Err("Finish panel trim allowance must be nonnegative".into())
    } else {
        Ok(())
    }
}
fn need_material(p: &Project, id: &str) -> Result<(), String> {
    p.material(id)
        .map(|_| ())
        .ok_or_else(|| format!("Unknown material reference: {id}"))
}
fn need_hardware(p: &Project, id: &str) -> Result<(), String> {
    p.hardware_item(id)
        .map(|_| ())
        .ok_or_else(|| format!("Unknown hardware reference: {id}"))
}
pub fn load_project(path: &Path) -> Result<Project, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("Open {}: {e}", path.display()))?;
    if metadata.len() > 32 * 1024 * 1024 {
        return Err("Project exceeds the 32 MiB document limit".into());
    }
    parse_project(&fs::read_to_string(path).map_err(|e| format!("Read {}: {e}", path.display()))?)
        .map_err(|e| format!("{}: {e}", path.display()))
}
pub fn save_project(project: &Project, path: &Path) -> Result<(), String> {
    validate_references(project)?;
    let data = serde_json::to_string_pretty(project).map_err(|e| e.to_string())?;
    // Check the public contract before replacing any saved data.
    parse_project(&data)?;
    atomic_write(path, data.as_bytes(), true)
}
/// Legacy unsaved location retained so existing recovery files remain discoverable.
pub fn unsaved_project_path() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(std::env::temp_dir)
        .join("cabinet-designer/unsaved.cabinet.json")
}
/// App-local settings stay separate from projects, recoveries and recent history.
pub fn app_preferences_path() -> PathBuf {
    dirs::config_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("sawdraft/preferences.json")
}

/// Only successful creation updates this suggestion; merely browsing never does.
pub fn new_project_folder() -> PathBuf {
    fs::read(app_preferences_path())
        .ok()
        .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
        .and_then(|settings| settings.get("last_project_folder").cloned())
        .and_then(|folder| serde_json::from_value::<PathBuf>(folder).ok())
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| {
            dirs::document_dir()
                .or_else(dirs::home_dir)
                .unwrap_or_else(std::env::temp_dir)
                .join("SawDraft Projects")
        })
}

/// Read current settings at the point of update, preserving every unrelated key.
/// Invalid existing settings are left intact rather than silently replaced.
pub fn remember_project_folder(folder: &Path) -> Result<(), String> {
    let path = app_preferences_path();
    let mut settings = match fs::read(&path) {
        Ok(data) => serde_json::from_slice::<serde_json::Value>(&data)
            .map_err(|e| format!("Read preferences: {e}"))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(error) => return Err(format!("Read preferences: {error}")),
    };
    let object = settings
        .as_object_mut()
        .ok_or("Preferences must be a JSON object")?;
    object.insert(
        "last_project_folder".into(),
        serde_json::to_value(folder).map_err(|e| e.to_string())?,
    );
    fs::create_dir_all(path.parent().unwrap())
        .map_err(|e| format!("Create preferences folder: {e}"))?;
    atomic_write(
        &path,
        &serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?,
        false,
    )
}

pub fn recovery_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".recovery.json");
    PathBuf::from(name)
}
pub struct RecoveryFile {
    pub project: Project,
    pub needs_restore: bool,
}
/// Keep observation separate from prompting: an identical old copy is still owned.
pub fn inspect_recovery(path: &Path) -> Result<Option<RecoveryFile>, String> {
    let recovery = recovery_path(path);
    if !recovery
        .try_exists()
        .map_err(|e| format!("Check recovery {}: {e}", recovery.display()))?
    {
        return Ok(None);
    }
    let project = load_project(&recovery)?;
    let needs_restore = if path.exists() {
        let saved = load_project(path)?;
        if saved.id != project.id {
            return Err(format!(
                "Recovery at {} belongs to another project and was kept. Your saved file is unchanged.",
                recovery.display()
            ));
        }
        // Revision alone is bookkeeping, not recoverable design or workshop work.
        let mut comparison = project.clone();
        comparison.revision = saved.revision;
        saved != comparison
    } else {
        true
    };
    Ok(Some(RecoveryFile {
        project,
        needs_restore,
    }))
}
pub fn read_recovery(path: &Path) -> Result<Option<Project>, String> {
    Ok(inspect_recovery(path)?
        .filter(|r| r.needs_restore)
        .map(|r| r.project))
}
/// Remove only the exact checkpoint the caller inspected; never another writer's data.
pub fn remove_recovery(path: &Path, expected: &Project) -> Result<(), String> {
    let recovery = recovery_path(path);
    if !recovery
        .try_exists()
        .map_err(|e| format!("Check recovery: {e}"))?
    {
        return Ok(());
    }
    let _ownership = auxiliary_ownership(&recovery)?;
    let actual = load_project(&recovery)?;
    if actual != *expected {
        return Err(format!(
            "Recovery at {} changed and was kept. Save As can keep your current design separately.",
            recovery.display()
        ));
    }
    fs::remove_file(&recovery).map_err(|e| format!("Remove recovery {}: {e}", recovery.display()))
}
pub fn save_recovery(project: &Project, path: &Path) -> Result<PathBuf, String> {
    save_recovery_checked(project, path, |_| Ok(()))
}
/// Hold ownership across both the observed-checkpoint check and replacement.
pub(crate) fn save_recovery_checked(
    project: &Project,
    path: &Path,
    check: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let recovery = recovery_path(path);
    let ownership = auxiliary_ownership(&recovery)?;
    check(&ownership.target)?;
    let data = serde_json::to_vec_pretty(project).map_err(|e| e.to_string())?;
    atomic_write(&ownership.target, &data, false)?;
    Ok(recovery)
}
// Auxiliary project files can also be opened as documents. Use exactly the
// document lock namespace and physical-path resolution before mutating them.
fn auxiliary_ownership(path: &Path) -> Result<crate::application::ownership::Ownership, String> {
    use crate::application::ownership::{Ownership, physical_target};
    Ownership::acquire(physical_target(path)?)
}
/// Publish an independent output without borrowing an editable Session's ownership.
/// Even the calling window's own project is an unavailable output destination.
pub fn write_output(path: &Path, data: &[u8]) -> Result<(), String> {
    with_output_destination(path, |target| atomic_write(target, data, false))
}

/// Hold temporary physical ownership throughout a read/modify/write or removal.
pub(crate) fn with_output_destination<T>(
    path: &Path,
    operation: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    let ownership = auxiliary_ownership(path)?;
    operation(&ownership.target)
}

/// Shared GUI/CLI reusable-cabinet export operation.
pub fn export_cabinet(project: &Project, id: &str, destination: &Path) -> Result<(), String> {
    let document = cabinet_document(project, id)?;
    let data = serde_json::to_vec_pretty(&document).map_err(|e| e.to_string())?;
    write_output(destination, &data)
}

/// Ownership sidecars must keep their inode for the lifetime of every owner/waiter.
/// Reserve the suffix even when a caller bypasses the document lifecycle (exports,
/// recovery, or direct persistence users).
pub(crate) fn check_document_destination(path: &Path) -> Result<(), String> {
    let name = path.file_name().unwrap_or_default().as_encoded_bytes();
    #[cfg(windows)]
    let name = {
        let end = name
            .iter()
            .rposition(|b| !matches!(b, b'.' | b' '))
            .map_or(0, |i| i + 1);
        &name[..end]
    };
    const SUFFIX: &[u8] = b".sawdraft-lock";
    if name.len() >= SUFFIX.len() && name[name.len() - SUFFIX.len()..].eq_ignore_ascii_case(SUFFIX)
    {
        return Err(format!(
            "Choose another project file name: {} is reserved for SawDraft file protection.",
            path.display()
        ));
    }
    Ok(())
}
pub fn atomic_write(path: &Path, data: &[u8], backup: bool) -> Result<(), String> {
    check_document_destination(path)?;
    // Loading follows file links; saving must update that same physical document,
    // rather than replacing the link and leaving its target with older content.
    let resolved = if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        Some(
            fs::canonicalize(path)
                .map_err(|e| format!("Resolve saved-file link {}: {e}", path.display()))?,
        )
    } else {
        None
    };
    let path = resolved.as_deref().unwrap_or(path);
    check_document_destination(path)?;
    // Repeated Save/auto-save must not evict distinct history with identical copies.
    if fs::read(path).is_ok_and(|old| old == data) {
        return Ok(());
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return Err(format!(
            "Destination folder does not exist: {}",
            parent.display()
        ));
    }
    let temp = parent.join(format!(".cabinet-save-{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> Result<(), String> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| format!("Create save: {e}"))?;
        file.write_all(data)
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("Write save: {e}"))?;
        if backup && path.is_file() {
            // Acquire the entire rotation before changing any slot, including
            // absent destinations and physical targets of supported file links.
            let backups = (1..=5)
                .map(|i| auxiliary_ownership(&PathBuf::from(format!("{}.bak{i}", path.display()))))
                .collect::<Result<Vec<_>, _>>()?;
            // Backups are copies: a failed backup/rename leaves the deliberate save intact.
            for i in (1..5).rev() {
                let older = &backups[i - 1].target;
                let newer = &backups[i].target;
                if older.exists() {
                    fs::copy(older, newer).map_err(|e| format!("Backup: {e}"))?;
                }
            }
            fs::copy(path, &backups[0].target).map_err(|e| format!("Backup: {e}"))?;
        }
        fs::rename(&temp, path).map_err(|e| format!("Replace save: {e}"))?;
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
pub fn cabinet_document(p: &Project, id: &str) -> Result<CabinetDocument, String> {
    let (_, run, c) = p.cabinet(id).ok_or("Select a cabinet first")?;
    let source_platform = crate::placement::effective_platform(run, c)
        .cloned()
        .unwrap_or_else(|| {
            let mut base = run.platform.clone();
            base.enabled = false;
            base
        });
    let construction = p.construction(c).ok_or("Missing construction profile")?;
    let context = construction.portable_context();
    let owner = construction.owner().root();
    let mut c = c.clone();
    // Snapshot inherited context only on the portable clone. The source project
    // and destination defaults remain independent of this exported owner.
    // Physical face/base intent stays on this member; only missing material
    // and source settings inherit from the logical owner before the project.
    if let Some(settings) = &owner.finish_panels {
        let finish = c.finish_panels.get_or_insert_with(Default::default);
        finish.enabled = finish.enabled.or(settings.enabled);
        finish.trim_allowance = finish.trim_allowance.or(settings.trim_allowance);
        if finish.material.is_none() {
            finish.material = settings.material.clone();
        }
    }
    if let Some(settings) = &p.finish_panels {
        let finish = c.finish_panels.get_or_insert_with(Default::default);
        finish.enabled.get_or_insert(settings.enabled);
        finish.trim_allowance.get_or_insert(settings.trim_allowance);
        finish
            .material
            .get_or_insert_with(|| settings.material.clone());
    } else {
        // Absence means the source has not opted in. Pin that state so an
        // enabled destination cannot supply enablement on a later export.
        c.finish_panels
            .get_or_insert_with(Default::default)
            .enabled
            .get_or_insert(false);
    }
    if p.plywood_defaults.is_some()
        || !p.plywood_type_defaults.is_empty()
        || !c.plywood_context.is_empty()
        || !owner.plywood_context.is_empty()
        || owner.plywood_general_id.is_some()
    {
        c.plywood_context = context;
    }
    c.slide_id = p
        .effective_hardware_id(&c, HardwareKind::Slide)
        .unwrap_or("")
        .to_owned();
    c.hinge_id = p
        .effective_hardware_id(&c, HardwareKind::Hinge)
        .unwrap_or("")
        .to_owned();
    c.pull_id = Some(
        p.effective_hardware_id(&c, HardwareKind::Pull)
            .unwrap_or("")
            .to_owned(),
    );
    if c.above_appliance.take().is_some() {
        c.notes.push_str("\nStandalone export detached the appliance link; saved cabinet dimensions and mounting elevation are retained. Verify the target appliance opening before installation.");
    }
    if let Some(owner) = crate::crown::owner(p, id)
        && owner.group
        && owner.cabinet_id == id
    {
        c.crown = crate::crown::spec(p, &owner).cloned();
    }
    if crate::full_height::group(p, id).is_some() {
        c.notes.push_str("\nStandalone export is one physical box from a full-height unit; the other boxes and assembly settings remain in the project.");
    }
    c.stack_group = None;
    if c.bookcase.take().is_some() {
        c.notes.push_str("\nStandalone export detached this module from its bookcase group and base link; saved dimensions are retained.");
    }
    c.stack_order = 0;
    if c.square_top_doors {
        c.height_locked = false;
    }
    c.square_top_doors = false;
    c.top_box_height = None;
    c.shelf_pin_id = Some(
        p.effective_hardware_id(&c, HardwareKind::ShelfPin)
            .unwrap_or("")
            .to_owned(),
    );
    Ok(CabinetDocument {
        format: "cabinet-designer-cabinet".into(),
        format_version: 14,
        hardwood_purchasing: p.materials.iter().filter(|m|m.kind==MaterialKind::Hardwood).map(|m|{let offer=p.hardwood_purchasing.get(&m.id).or_else(||p.bulk_hardwood(&m.id)).cloned().unwrap_or(HardwoodPurchasing{mode:HardwoodMode::MeasuredBoards,..Default::default()});(m.id.clone(),offer)}).collect(),
        operating_clearances: p
            .operating_clearances
            .iter()
            .filter(|v| v.cabinet_id == c.id)
            .cloned()
            .map(|mut record|{record.verified_input_basis=None;if let Some(adjacent)=record.adjacent_object_id.take(){record.site_condition.push_str(&format!(" Original adjacent object {adjacent}; recheck in the destination installation."));}record})
            .collect(),
        cabinet: c,
        source_platform: Some(source_platform),
        profiles: p.profiles.clone(),
        materials: p.materials.clone(),
        plywood_families: p.plywood_families.clone(),
        stocks: p.stocks.clone(),
        hardware: p.hardware.clone(),
    })
}
pub fn design_issues(project: &Project) -> Vec<Issue> {
    engine::calculate(project).issues
}
