//! Presentation of captured material facts only: no selection or purchasing rules.
use super::*;

pub(super) struct MaterialDescription {
    pub compact: String,
    pub full: String,
    pub actual: String,
    pub finished: String,
    pub requirements: String,
    pub legend_thickness: String,
}

/// Prepared once for a captured export scope. Looking up a part never scans Design.
pub(super) struct MaterialDescriptions {
    pub descriptions: std::collections::BTreeMap<String, MaterialDescription>,
}
impl MaterialDescriptions {
    pub fn new(p: &Project, d: &Design) -> Self {
        let labels = scoped_nominal_labels(p, d);
        Self {
            descriptions: d
                .parts
                .iter()
                .map(|part| {
                    (
                        part.id.clone(),
                        MaterialDescription::new(p, d, part, &labels),
                    )
                })
                .collect(),
        }
    }
    pub fn get(&self, part: &Part) -> &MaterialDescription {
        &self.descriptions[&part.id]
    }
}

fn scoped_nominal_labels(p: &Project, d: &Design) -> std::collections::BTreeMap<String, String> {
    let ids: std::collections::BTreeSet<_> = d.parts.iter().map(|part| &part.material_id).collect();
    let mut groups = std::collections::BTreeMap::<String, Vec<String>>::new();
    for id in ids {
        if let Some(material) = p.material(id) {
            groups
                .entry(nominal_label(material))
                .or_default()
                .push(id.clone());
        }
    }
    let mut labels = std::collections::BTreeMap::new();
    for (label, ids) in groups {
        let duplicate = ids.len() > 1;
        for (i, id) in ids.into_iter().enumerate() {
            labels.insert(
                id,
                if duplicate {
                    format!("{label} ({})", i + 1)
                } else {
                    label.clone()
                },
            );
        }
    }
    labels
}

impl MaterialDescription {
    fn new(
        p: &Project,
        d: &Design,
        part: &Part,
        labels: &std::collections::BTreeMap<String, String>,
    ) -> Self {
        let captured = d
            .unresolved_plywood
            .get(&part.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let describe = |r: &UnresolvedPlywoodRequirement| {
            let family = p
                .plywood_families
                .iter()
                .find(|f| f.id == r.family_id)
                .map(|f| f.name.as_str())
                .unwrap_or(&r.family_id);
            format!(
                "{} / {:?} / {} nominal required",
                family,
                r.role,
                r.nominal_thickness
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "unresolved".into())
            )
        };
        let requirements = captured.iter().map(describe).collect::<Vec<_>>().join("; ");
        if let Some(m) = p.material(&part.material_id) {
            let stock = &labels[&m.id];
            Self {
                compact: format!("{} {}", stock, super::bounded_heading(&m.name, 10., 135.))
                    .trim()
                    .into(),
                full: m.name.clone(),
                legend_thickness: if m.kind == MaterialKind::Hardwood {
                    format!(
                        "{} rough / {} finished",
                        m.rough_thickness,
                        part.assembled_thickness()
                    )
                } else {
                    part.thickness.to_string()
                },
                actual: part.thickness.to_string(),
                finished: part.assembled_thickness().to_string(),
                requirements,
            }
        } else {
            // Part role identifies which captured fact describes this blank;
            // the other captured facts remain machining dependencies below.
            let own_role = crate::engine::own_stock_role(&part.role, &part.id);
            let mut own = captured
                .iter()
                .filter(|r| r.family_id == part.material_id && r.role == own_role);
            let full = match (own.next(), own.next()) {
                (Some(requirement), None) => describe(requirement),
                _ => format!("Unresolved stock {}", part.material_id),
            };
            Self {
                compact: super::bounded_heading(&full, 10., 270.),
                full,
                legend_thickness: "Unresolved".into(),
                actual: "Unresolved".into(),
                finished: "Unresolved".into(),
                requirements,
            }
        }
    }
    pub fn hold_reason(&self, reason: &str) -> String {
        if self.requirements.is_empty() {
            reason.into()
        } else {
            format!("{reason}; unresolved plywood: {}", self.requirements)
        }
    }
}

// Stock-kind wording retains the existing export vocabulary. Catalog text is
// displayed as supplied; no species or material variant is inferred from it.
fn nominal_label(m: &Material) -> String {
    if m.kind == MaterialKind::Hardwood {
        let quarters = m.rough_thickness.inches() * 4.;
        return if quarters > 0. && quarters.fract().abs() < 1e-9 {
            format!("{quarters:.0}/4 hardwood")
        } else {
            format!("{} hardwood", m.rough_thickness)
        };
    }
    let lower = m.name.to_lowercase();
    let kind = if m.kind == MaterialKind::Edging {
        "edging"
    } else if lower.contains("plywood") || lower.contains("ply ") {
        "plywood"
    } else if lower.contains("mdf") {
        "MDF"
    } else if lower.contains("glass") {
        "glass"
    } else {
        "sheet stock"
    };
    let nominal = m.nominal.trim().trim_end_matches(" in");
    let thickness = if nominal.is_empty() {
        m.thickness.to_string()
    } else {
        nominal.into()
    };
    format!("{thickness} {kind}")
}

/// Held requirements are omitted from the existing purchase quantities. Price
/// absence alone does not make those quantities partial.
pub(super) fn partial_quantities(d: &Design, cuts: &CutPlan) -> bool {
    !cuts.exclusions.is_empty()
        || d.parts.iter().any(|p| !p.ready)
        || d.hardware.iter().any(|h| !h.ready)
        || d.issues.iter().any(|i| i.severity != Severity::Warning)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_parts_share_prepared_scoped_labels() {
        let mut p = crate::defaults::legacy_project();
        let mut second = p.material("ply34").unwrap().clone();
        second.id = "zz-second".into();
        second.name = "Second plywood".into();
        p.materials.push(second);
        p.rooms[0].runs.push(Run::new("Test wall", RunKind::Wall));
        p.rooms[0].runs[0]
            .cabinets
            .push(Cabinet::preset(CabinetKind::Base, "test"));
        let session = crate::application::Session::new(p);
        let mut d = session.design().clone();
        let template = d
            .parts
            .iter()
            .find(|part| part.material_id == "ply34")
            .unwrap()
            .clone();
        d.parts = (0..4096)
            .map(|i| {
                let mut part = template.clone();
                part.id = format!("part-{i}");
                if i % 2 == 1 {
                    part.material_id = "zz-second".into();
                }
                part
            })
            .collect();
        let labels = scoped_nominal_labels(session.project(), &d);
        assert_eq!(labels.len(), 2);
        assert_eq!(labels["ply34"], "3/4 plywood (1)");
        assert_eq!(labels["zz-second"], "3/4 plywood (2)");
        let descriptions = MaterialDescriptions::new(session.project(), &d);
        assert_eq!(descriptions.descriptions.len(), 4096);
        // Lookup needs only the immutable index and part, not Project or Design.
        for part in &d.parts {
            assert!(
                descriptions
                    .get(part)
                    .compact
                    .starts_with(&labels[&part.material_id])
            );
        }
        d.parts.retain(|part| part.material_id == "zz-second");
        assert_eq!(
            scoped_nominal_labels(session.project(), &d)["zz-second"],
            "3/4 plywood"
        );
    }
}
