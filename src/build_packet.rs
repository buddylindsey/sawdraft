//! Deterministic, derived workshop labels and cabinet build sheets.
//!
//! This module is presentation-only: all dimensions, openings, machining and assembly
//! steps are read from the calculated project/design supplied by the caller.
mod illustrations;
use crate::{
    drawing::{self, View},
    measure::Length,
    model::*,
};
pub use illustrations::{
    CutDisposition, CutIndex, assembly_preview_scene, blank_scene, blank_scene_in_units,
    cut_instances, format_cut_measurement, labelled_assembly_scene,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeasurementKind {
    Ordinary,
    MetricCritical,
}

/// A shop-readable view of an exact rational dimension. Ordinary inch values use
/// familiar fractions only where the exact denominator divides 64. Other values use
/// exact terminating metric decimals where possible; non-terminating conversions are
/// marked approximate and point to the exact machine-readable source values.
pub fn format_measurement(value: Length, kind: MeasurementKind) -> String {
    match kind {
        MeasurementKind::Ordinary if *value.0.denom() <= 64 && 64 % *value.0.denom() == 0 => {
            value.to_string()
        }
        MeasurementKind::Ordinary | MeasurementKind::MetricCritical => format_metric(value),
    }
}

/// Shared UI fabrication display with explicit ordinary-versus-critical context.
/// Ordinary values follow the selected display units; critical hardware dimensions
/// remain metric so manufacturer instructions cannot be mistaken for inch values.
pub fn format_fabrication_measurement(
    value: Length,
    units: crate::measure::DisplayUnits,
    kind: MeasurementKind,
) -> String {
    match kind {
        MeasurementKind::MetricCritical => format_measurement(value, kind),
        MeasurementKind::Ordinary => match units {
            crate::measure::DisplayUnits::Inches => format_measurement(value, kind),
            crate::measure::DisplayUnits::Millimeters => format_metric(value),
        },
    }
}

fn format_metric(value: Length) -> String {
    let mut numerator = *value.0.numer() * 127;
    let mut denominator = *value.0.denom() * 5;
    let mut a = numerator.abs();
    let mut b = denominator.abs();
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    if a > 1 {
        numerator /= a;
        denominator /= a;
    }
    let mut reduced_denominator = denominator;
    let mut twos = 0usize;
    let mut fives = 0usize;
    while reduced_denominator % 2 == 0 {
        reduced_denominator /= 2;
        twos += 1;
    }
    while reduced_denominator % 5 == 0 {
        reduced_denominator /= 5;
        fives += 1;
    }
    if reduced_denominator == 1 {
        let places = twos.max(fives);
        if places <= 6 {
            let scale = 10_i128.pow(places as u32);
            let scaled = numerator * scale / denominator;
            let sign = if scaled < 0 { "-" } else { "" };
            let absolute = scaled.abs();
            let whole = absolute / scale;
            if places == 0 {
                return format!("{sign}{whole} mm");
            }
            let mut fraction = format!("{:0width$}", absolute % scale, width = places);
            while fraction.ends_with('0') {
                fraction.pop();
            }
            if fraction.is_empty() {
                format!("{sign}{whole} mm")
            } else {
                format!("{sign}{whole}.{fraction} mm")
            }
        } else {
            format!("~{:.4} mm", value.millimeters())
        }
    } else {
        format!("~{:.4} mm", value.millimeters())
    }
}

mod aliases;

#[derive(Clone, Debug, Default)]
pub struct AliasMap {
    cabinets: BTreeMap<String, String>,
    parts: BTreeMap<(String, u32), String>,
    part_names: BTreeMap<String, String>,
}
impl AliasMap {
    /// Assigns aliases against the unfiltered project. Call before deriving any scoped view.
    pub fn new(project: &Project, design: &Design) -> Self {
        let mut result = Self::default();
        let mut kind_counts = [0u32; 3];
        for room in &project.rooms {
            for run in &room.runs {
                for cabinet in &run.cabinets {
                    let idx = match cabinet.kind {
                        CabinetKind::Base | CabinetKind::Sink => 0,
                        CabinetKind::Upper => 1,
                        CabinetKind::Tall => 2,
                    };
                    kind_counts[idx] += 1;
                    let prefix = ["B", "U", "T"][idx];
                    result.cabinets.insert(
                        cabinet.id.clone(),
                        format!("{prefix}{:02}", kind_counts[idx]),
                    );
                }
            }
        }
        let codes = aliases::part_codes(project, design);
        let mut part_counts: BTreeMap<String, u32> = BTreeMap::new();
        for part in &design.parts {
            let cabinet = result
                .cabinets
                .get(&part.cabinet_id)
                .cloned()
                .unwrap_or_else(|| "X00".into());
            let next = part_counts.entry(cabinet.clone()).or_default();
            for instance in 1..=part.quantity {
                *next += 1;
                result.parts.insert(
                    (part.id.clone(), instance),
                    codes
                        .get(&part.id)
                        .map(|code| {
                            if part.quantity > 1 {
                                format!("{cabinet}-{code}-I{instance}")
                            } else {
                                format!("{cabinet}-{code}")
                            }
                        })
                        .unwrap_or_else(|| format!("{cabinet}-P{:02}", *next)),
                );
                result.part_names.insert(part.id.clone(), part.name.clone());
            }
        }
        result
    }
    pub fn cabinet(&self, id: &str) -> Option<&str> {
        self.cabinets.get(id).map(String::as_str)
    }
    pub fn part(&self, id: &str, instance: u32) -> Option<&str> {
        self.parts
            .get(&(id.to_owned(), instance))
            .map(String::as_str)
    }
    pub fn part_label(&self, id: &str, instance: u32) -> Option<String> {
        let alias = self.part(id, instance)?;
        let name = self
            .part_names
            .get(id)
            .map(String::as_str)
            .unwrap_or("Part");
        Some(format!("{alias} - {name}"))
    }
    pub fn cabinet_rows(&self) -> impl Iterator<Item = (&str, &str)> {
        self.cabinets
            .iter()
            .map(|(id, a)| (id.as_str(), a.as_str()))
    }
    pub fn part_rows(&self) -> impl Iterator<Item = (&str, u32, &str)> {
        self.parts
            .iter()
            .map(|((id, n), a)| (id.as_str(), *n, a.as_str()))
    }
}

#[derive(Clone, Debug)]
pub struct BuildPart<'a> {
    pub part: &'a Part,
    pub alias: String,
    pub aliases: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct BuildChunk<'a> {
    pub title: &'static str,
    pub parts: Vec<BuildPart<'a>>,
}
/// Compatible fabrication patterns within a construction chunk. Every source and physical alias is retained.
#[derive(Clone, Debug)]
pub struct GroupedBuildPart<'a> {
    pub part: &'a Part,
    pub sources: Vec<&'a Part>,
    pub aliases: Vec<String>,
    pub names: Vec<String>,
}
impl GroupedBuildPart<'_> {
    /// Short role name only for matching physical members; aliases retain every piece.
    pub fn label(&self) -> String {
        let mut names = self.names.clone();
        names.sort();
        names.dedup();
        if names.len() > 1 {
            let role = match self.part.role.as_str() {
                "case-side" => Some("Cabinet sides"),
                "drawer-side" => Some("Drawer sides"),
                "front-stile" => Some("Front stiles"),
                "front-rail" => Some("Front rails"),
                "mounting-rail" => Some("Rear mounting rails"),
                _ => None,
            };
            if let Some(name) = role {
                return name.into();
            }
        }
        names.join(" / ")
    }
}
impl<'a> BuildChunk<'a> {
    pub fn grouped_parts(&self) -> Vec<GroupedBuildPart<'a>> {
        let mut groups: Vec<GroupedBuildPart<'a>> = vec![];
        for item in &self.parts {
            let part = item.part;
            let matching = groups.iter_mut().find(|g| {
                let a = g.part;
                a.material_id == part.material_id
                    && a.role == part.role
                    && a.width == part.width
                    && a.length == part.length
                    && a.finished_width == part.finished_width
                    && a.finished_length == part.finished_length
                    && a.thickness == part.thickness
                    && a.assembled_thickness() == part.assembled_thickness()
                    && a.grain == part.grain
                    && a.allow_rotation == part.allow_rotation
                    && a.axes == part.axes
                    && a.machining == part.machining
                    && a.ready == part.ready
            });
            if let Some(group) = matching {
                group.sources.push(part);
                group.aliases.extend(item.aliases.clone());
                group.names.push(part.name.clone());
            } else {
                groups.push(GroupedBuildPart {
                    part,
                    sources: vec![part],
                    aliases: item.aliases.clone(),
                    names: vec![part.name.clone()],
                });
            }
        }
        groups
    }
}
#[derive(Clone, Debug)]
pub struct CabinetBuildSheet<'a> {
    pub room: &'a Room,
    pub run: &'a Run,
    pub cabinet: &'a Cabinet,
    pub assembly: Option<&'a Assembly>,
    pub openings: Vec<&'a Opening>,
    pub chunks: Vec<BuildChunk<'a>>,
    pub hardware: Vec<&'a HardwareUse>,
    pub local_checks: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct BuildPacket<'a> {
    pub cabinet_sheets: Vec<CabinetBuildSheet<'a>>,
}
impl<'a> BuildPacket<'a> {
    pub fn new(project: &'a Project, design: &'a Design, aliases: &AliasMap) -> Self {
        Self::selected(project, design, aliases, None)
    }

    /// Same packet rules, preparing only the selected cabinet for interactive guides.
    pub fn for_cabinet(
        project: &'a Project,
        design: &'a Design,
        aliases: &AliasMap,
        id: &str,
    ) -> Option<CabinetBuildSheet<'a>> {
        Self::selected(project, design, aliases, Some(id))
            .cabinet_sheets
            .pop()
    }

    fn selected(
        project: &'a Project,
        design: &'a Design,
        aliases: &AliasMap,
        selected: Option<&str>,
    ) -> Self {
        let mut cabinet_sheets = Vec::new();
        // Design checks retain the whole project's obstruction/evidence context before scope filtering.
        // Rechecking a filtered Project would falsely stale evidence and invent exposed ends.
        for room in &project.rooms {
            for run in &room.runs {
                for cabinet in &run.cabinets {
                    if selected.is_some_and(|id| id != cabinet.id) {
                        continue;
                    }
                    let mut parts = design
                        .parts
                        .iter()
                        .filter(|part| {
                            part.cabinet_id == cabinet.id || part.shared_with.contains(&cabinet.id)
                        })
                        .collect::<Vec<_>>();
                    parts.sort_by(|a, b| {
                        a.assembly_step
                            .cmp(&b.assembly_step)
                            .then(a.name.cmp(&b.name))
                            .then(a.id.cmp(&b.id))
                    });
                    let mut groups: [Vec<BuildPart<'a>>; 6] = std::array::from_fn(|_| Vec::new());
                    for part in parts {
                        let role = part.role.to_ascii_lowercase();
                        let name = part.name.to_ascii_lowercase();
                        let group = if role.contains("kick")
                            || name.contains("kick")
                            || name.contains("toe")
                        {
                            0
                        } else if role.contains("brace")
                            || role.starts_with("case-")
                            || role == "mounting-rail"
                        {
                            1
                        } else if role.starts_with("front-") {
                            4
                        } else if role.contains("frame")
                            || name.contains("stile")
                            || name.contains("rail")
                        {
                            2
                        } else if role.contains("drawer") || name.contains("drawer") {
                            3
                        } else if role.contains("front")
                            || role.contains("door")
                            || name.contains("front")
                            || name.contains("door")
                        {
                            4
                        } else {
                            1
                        };
                        let aliases_for_instances = (1..=part.quantity)
                            .map(|instance| {
                                aliases
                                    .part(&part.id, instance)
                                    .unwrap_or("unlabeled")
                                    .to_owned()
                            })
                            .collect::<Vec<_>>();
                        groups[group].push(BuildPart {
                            part,
                            alias: aliases_for_instances
                                .first()
                                .cloned()
                                .unwrap_or_else(|| "unlabeled".into()),
                            aliases: aliases_for_instances,
                        });
                    }
                    let titles = [
                        "Kick plate",
                        "Carcass",
                        "Face frame",
                        "Drawers",
                        "Doors and fronts",
                        "Hardware",
                    ];
                    let chunks = groups
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, parts)| {
                            (!parts.is_empty()).then_some(BuildChunk {
                                title: titles[i],
                                parts,
                            })
                        })
                        .collect();
                    let openings = design
                        .openings
                        .iter()
                        .filter(|opening| opening.cabinet_id == cabinet.id)
                        .collect();
                    let hardware = design
                        .hardware
                        .iter()
                        .filter(|usage| usage.cabinet_id == cabinet.id)
                        .collect();
                    let assembly = design
                        .assemblies
                        .iter()
                        .find(|a| a.cabinet_id == cabinet.id);
                    let mut local_checks: Vec<String> = design
                        .issues
                        .iter()
                        .filter(|issue| {
                            issue.entity_id == cabinet.id
                                || cabinet.sections.iter().any(|section| {
                                    section
                                        .fronts
                                        .iter()
                                        .any(|front| front.id == issue.entity_id)
                                })
                                || design.parts.iter().any(|p| {
                                    p.id == issue.entity_id
                                        && (p.cabinet_id == cabinet.id
                                            || p.shared_with.contains(&cabinet.id))
                                })
                        })
                        .map(|issue| format!("{:?}: {}", issue.severity, issue.message))
                        .collect();
                    let applicable_parts: Vec<_> = design
                        .parts
                        .iter()
                        .filter(|p| {
                            p.cabinet_id == cabinet.id || p.shared_with.contains(&cabinet.id)
                        })
                        .collect();
                    local_checks.extend(
                        design
                            .crowns
                            .iter()
                            .filter(|c| c.cabinet_id == cabinet.id)
                            .map(crate::crown::note),
                    );
                    local_checks.push(if !applicable_parts.is_empty()&&applicable_parts.iter().all(|p|p.ready){"Parts dimensioned; installation and operating evidence are separate checks.".into()}else{"Parts provisional: resolve the listed construction checks before cutting affected work.".into()});
                    let closed_errors = design
                        .issues
                        .iter()
                        .filter(|i| {
                            i.severity == Severity::Error
                                && (i.entity_id == cabinet.id
                                    || i.entity_id == run.id
                                    || i.entity_id == room.id)
                                && matches!(
                                    i.field.as_str(),
                                    "layout" | "placement" | "obstacles" | "fit" | "dimensions"
                                )
                        })
                        .count();
                    local_checks.push(if closed_errors == 0 {
                        "Closed fit checked against current room/run envelopes.".into()
                    } else {
                        format!("Closed fit: {closed_errors} unresolved geometry conflict(s).")
                    });
                    for record in project
                        .operating_clearances
                        .iter()
                        .filter(|r| r.cabinet_id == cabinet.id)
                    {
                        local_checks.push(format!("{:?} operating reserve {}: required gap {} + pull {}; opening {} degrees. Source: {}. Applies: {}. Site: {}.",record.side,format_measurement(record.reserved_width,MeasurementKind::Ordinary),format_measurement(record.required_gap,MeasurementKind::Ordinary),format_measurement(record.pull_projection,MeasurementKind::Ordinary),record.opening_degrees.map(|n|n.to_string()).unwrap_or_else(||"unknown".into()),record.source,record.applicability,record.site_condition));
                    }
                    local_checks.sort();
                    local_checks.dedup();
                    cabinet_sheets.push(CabinetBuildSheet {
                        room,
                        run,
                        cabinet,
                        assembly,
                        openings,
                        chunks,
                        hardware,
                        local_checks,
                    });
                }
            }
        }
        Self { cabinet_sheets }
    }
}

pub fn front_scene(project: &Project, design: &Design, cabinet_id: &str) -> drawing::Scene {
    drawing::cabinet_scene(project, design, cabinet_id, View::Front, None, false)
}

/// Dimensioned drawing scene without the native physical ID in its visible title.
pub fn part_scene(
    project: &Project,
    design: &Design,
    part_id: &str,
    dimensions: bool,
) -> drawing::Scene {
    let mut scene = drawing::part_scene(project, design, part_id, dimensions);
    scene.shapes.retain(|shape| match shape {
        drawing::Shape::Text { text, .. } => !text.contains(part_id),
        _ => true,
    });
    scene
}

/// Face operations can be located in the part's width/length coordinates.
/// Edge/end recipes (e.g. a tongue on both ends) are described separately, not
/// misrepresented as a rectangular cut through the broad face.
pub fn machining_has_face_footprint(op: &Machining) -> bool {
    matches!(
        op.face.as_str(),
        "inside" | "outside" | "underside" | "top" | "rear" | "front"
    ) && matches!(
        op.kind.as_str(),
        "groove" | "rabbet" | "notch" | "bore" | "shelf_pin" | "hinge_cup" | "pull_hole"
    )
}

/// Compact machining drawing on the finished part, after trimming blank allowances.
/// Jig/template operations have no freehand geometry; they remain in the operation list.
pub fn machining_scene(part: &Part) -> drawing::Scene {
    let mut scene = drawing::Scene::new(120., 84.);
    let width = part.finished_width.inches();
    let length = part.finished_length.inches();
    let scale = (82. / width.max(1.)).min(52. / length.max(1.));
    let x = 16.;
    let y = 8.;
    let bottom = y + length * scale;
    scene.rect(
        x,
        y,
        width * scale,
        length * scale,
        part.name.clone(),
        Some(part.id.clone()),
        "#e2d1b4",
    );
    for (index, op) in part.machining.iter().enumerate() {
        if !machining_has_face_footprint(op) {
            continue;
        }
        let px = x + op.x.inches() * scale;
        let py = bottom - op.y.inches() * scale;
        if op.kind == "shelf_pin"
            || op.kind.contains("bore")
            || op.kind.contains("hole")
            || op.kind.contains("cup")
        {
            scene.shapes.push(drawing::Shape::Circle {
                x: px,
                y: py,
                r: op.width.inches() * scale / 2.,
                fill: "#9abb91".into(),
                stroke: "#344435".into(),
            });
        } else {
            scene.rect(
                px,
                py - op.length.inches() * scale,
                op.width.inches() * scale,
                op.length.inches() * scale,
                format!("Operation {}: {} / {}", index + 1, op.kind, op.face),
                None,
                "#9abb91",
            );
        }
    }
    scene.line(x, bottom + 5., x + width * scale, bottom + 5.);
    scene.measurement(
        x,
        bottom + 6.,
        vec![part.finished_width],
        vec!["Width ", ""],
        3.4,
    );
    scene.measurement(
        x + width * scale + 3.,
        y + 8.,
        vec![part.finished_length],
        vec!["Length\n", ""],
        3.4,
    );
    scene.text(x, bottom + 13., "0 · left / bottom", 3.0);
    scene.text(x, 1., "Part face", 3.);
    scene
}

/// Local section of a supported rabbet or back groove, drawn only from its stored
/// machining operation and actual stock thickness. Unsupported operations are named
/// without inventing a shape.
pub fn joint_scene(part: &Part, m: &Machining) -> drawing::Scene {
    let mut scene = drawing::Scene::new(600., 170.);
    let rabbet = m.kind == "rabbet";
    if part.role != "case-side" || (!rabbet && m.kind != "groove") {
        scene.text(
            20.,
            30.,
            "Use the listed machining operation; no supported case section applies.",
            12.,
        );
        return scene;
    }
    let (offset, cut_width, axis, title) = if rabbet {
        (
            m.y,
            m.length,
            part.finished_length,
            "Bottom rabbet · section from bottom edge",
        )
    } else {
        (
            m.x,
            m.width,
            part.finished_width,
            "Back groove · section from rear edge",
        )
    };
    let span = (offset + cut_width + part.thickness * 2)
        .min(axis)
        .max(offset + cut_width);
    let t = part.thickness.inches().max(0.01);
    let scale = (180. / span.inches().max(0.01)).min(72. / t);
    let x = 20.;
    let y = 45.;
    scene.rect(
        x,
        y,
        span.inches() * scale,
        t * scale,
        "Case side section".into(),
        None,
        "#d5d9d8",
    );
    scene.rect(
        x + offset.inches() * scale,
        y,
        cut_width.inches() * scale,
        m.depth.inches() * scale,
        "Removal from inside face".into(),
        None,
        "#ffffff",
    );
    scene.line(x, y - 8., x + offset.inches() * scale, y - 8.);
    scene.text(20., 18., title, 12.);
    scene.text(
        20.,
        140.,
        "Local section; wood continues beyond the shown cut.",
        9.,
    );
    for (index, label) in [
        format!(
            "Actual case thickness: {}",
            format_measurement(part.thickness, MeasurementKind::Ordinary)
        ),
        format!(
            "Inside face · cut depth: {}",
            format_measurement(m.depth, MeasurementKind::Ordinary)
        ),
        format!(
            "From {} edge: {}",
            if rabbet { "bottom" } else { "rear" },
            format_measurement(offset, MeasurementKind::Ordinary)
        ),
        format!(
            "Cut {}: {}",
            if rabbet { "height" } else { "width" },
            format_measurement(cut_width, MeasurementKind::Ordinary)
        ),
        format!(
            "Runs {} along part",
            format_measurement(
                if rabbet { m.width } else { m.length },
                MeasurementKind::Ordinary
            )
        ),
    ]
    .iter()
    .enumerate()
    {
        scene.text(235., 45. + index as f64 * 20., label, 11.);
    }
    scene
}

/// Pocket-joint operations defer bore depth to the thickness-set jig; zero is not a drilling instruction.
pub fn format_machining(part: &Part, m: &Machining) -> String {
    format_machining_in_units(part, m, crate::measure::DisplayUnits::Inches)
}

pub fn format_machining_in_units(
    part: &Part,
    m: &Machining,
    units: crate::measure::DisplayUnits,
) -> String {
    let face = m.face.replace('_', " ");
    let kind = m.kind.replace('_', " ");
    if matches!(m.kind.as_str(), "pocket_holes" | "pocket_joint") && m.depth == Length::ZERO {
        format!(
            "Pocket jig / {}; set for {} stock. Bore depth follows the jig/recipe.",
            face,
            format_fabrication_measurement(part.thickness, units, MeasurementKind::Ordinary)
        )
    } else if m.kind == "template"
        && m.width == Length::ZERO
        && m.length == Length::ZERO
        && m.depth == Length::ZERO
    {
        format!("Maker template / {}; see product.", face)
    } else {
        format!(
            "{} / {}: {}, {}; {} x {} x {}",
            kind,
            face,
            format_fabrication_measurement(m.x, units, MeasurementKind::Ordinary),
            format_fabrication_measurement(m.y, units, MeasurementKind::Ordinary),
            format_fabrication_measurement(m.width, units, MeasurementKind::Ordinary),
            format_fabrication_measurement(m.length, units, MeasurementKind::Ordinary),
            format_fabrication_measurement(m.depth, units, MeasurementKind::Ordinary)
        )
    }
}

/// Recorded drawer-side bottom groove, shared by the paper packet and native guide.
/// End members use a different reference axis and must use their own part drawings.
pub fn drawer_joint_scene(part: &Part) -> drawing::Scene {
    let mut scene = drawing::Scene::new(220., 130.);
    if part.role != "drawer-side" {
        return scene;
    }
    if let Some(groove) = part.machining.iter().find(|m| m.kind == "groove") {
        let span = groove.x + groove.width + part.thickness * 2;
        let scale = (180. / span.inches().max(0.01)).min(72. / part.thickness.inches().max(0.01));
        scene.rect(
            20.,
            45.,
            span.inches() * scale,
            part.thickness.inches() * scale,
            "Drawer side section".into(),
            None,
            "#d5d9d8",
        );
        scene.rect(
            20. + groove.x.inches() * scale,
            45.,
            groove.width.inches() * scale,
            groove.depth.inches() * scale,
            "Recorded bottom groove".into(),
            None,
            "#ffffff",
        );
    }
    scene
}
