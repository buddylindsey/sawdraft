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
    let value: Value = serde_json::from_str(input).map_err(|e| format!("JSON: {e}"))?;
    validate_document(&value, false)?;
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
    doc.format_version = 3;
    let mut wrapper = crate::defaults::empty_project();
    wrapper.profiles = doc.profiles.clone();
    wrapper.materials = doc.materials.clone();
    wrapper.stocks = doc.stocks.clone();
    wrapper.hardware = doc.hardware.clone();
    wrapper.hardwood_purchasing = doc.hardwood_purchasing.clone();
    wrapper.hardware_defaults = HardwareDefaults::default();
    let mut room = Room::new("Import validation");
    let mut run = Run::new("Import validation", RunKind::Wall);
    run.cabinets.push(doc.cabinet.clone());
    room.runs.push(run);
    wrapper.rooms = vec![room];
    validate_references(&wrapper)?;
    Ok(doc)
}
fn validate_document(value: &Value, cabinet: bool) -> Result<(), String> {
    let version = value.get("format_version").and_then(Value::as_u64);
    if !matches!(version, Some(1) | Some(2) | Some(3)) {
        return Err("Unsupported format_version. This application reads versions 1, 2 and 3; keep the original file and use a compatible application.".into());
    }
    static PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V2_PROJECT: OnceLock<jsonschema::Validator> = OnceLock::new();
    static V2_CABINET: OnceLock<jsonschema::Validator> = OnceLock::new();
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
        }
        for run in &room.runs {
            add(&run.id)?;
            let mut grouped = BTreeSet::new();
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
                if let Some(link) = &cabinet.above_appliance
                    && (cabinet.kind != CabinetKind::Upper
                        || !run.appliance_openings.iter().any(|o| {
                            o.id == link.opening_id && o.kind == ApplianceKind::Refrigerator
                        }))
                {
                    return Err(format!(
                        "{}: refrigerator-upper link must reference a refrigerator opening on this run",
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
                    if let Some(s) = &sink.support {
                        need_material(p, &s.material_id)?;
                    }
                }
            }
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
    if let Some(id) = &v.edge_material {
        need_material(p, id)?;
    }
    Ok(())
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
}
pub fn save_project(project: &Project, path: &Path) -> Result<(), String> {
    validate_references(project)?;
    let data = serde_json::to_string_pretty(project).map_err(|e| e.to_string())?;
    // Check the public contract before replacing any saved data.
    parse_project(&data)?;
    atomic_write(path, data.as_bytes(), true)
}
pub fn recovery_path(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.recovery.json", path.display()))
}
pub fn read_recovery(path: &Path) -> Result<Option<Project>, String> {
    let recovery = recovery_path(path);
    if !recovery.exists() {
        return Ok(None);
    }
    let recovered = load_project(&recovery)?;
    if path.exists() {
        let saved = load_project(path)?;
        if saved.id != recovered.id || saved.revision >= recovered.revision {
            return Ok(None);
        }
    }
    Ok(Some(recovered))
}
pub fn save_recovery(project: &Project, path: &Path) -> Result<PathBuf, String> {
    let recovery = recovery_path(path);
    let data = serde_json::to_vec_pretty(project).map_err(|e| e.to_string())?;
    atomic_write(&recovery, &data, false)?;
    Ok(recovery)
}
pub fn atomic_write(path: &Path, data: &[u8], backup: bool) -> Result<(), String> {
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
            // Backups are copies: a failed backup/rename leaves the deliberate save intact.
            for i in (1..5).rev() {
                let older = PathBuf::from(format!("{}.bak{}", path.display(), i));
                let newer = PathBuf::from(format!("{}.bak{}", path.display(), i + 1));
                if older.exists() {
                    fs::copy(&older, &newer).map_err(|e| format!("Backup: {e}"))?;
                }
            }
            fs::copy(path, format!("{}.bak1", path.display()))
                .map_err(|e| format!("Backup: {e}"))?;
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
    let mut c = c.clone();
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
        c.notes.push_str("\nStandalone export detached the refrigerator link; saved cabinet dimensions and mounting elevation are retained. Verify the target appliance opening before installation.");
    }
    c.stack_group = None;
    c.stack_order = 0;
    c.shelf_pin_id = Some(
        p.effective_hardware_id(&c, HardwareKind::ShelfPin)
            .unwrap_or("")
            .to_owned(),
    );
    Ok(CabinetDocument {
        format: "cabinet-designer-cabinet".into(),
        format_version: 3,
        hardwood_purchasing: p.hardwood_purchasing.clone(),
        cabinet: c,
        source_platform: Some(source_platform),
        profiles: p.profiles.clone(),
        materials: p.materials.clone(),
        stocks: p.stocks.clone(),
        hardware: p.hardware.clone(),
    })
}
pub fn design_issues(project: &Project) -> Vec<Issue> {
    engine::calculate(project).issues
}
