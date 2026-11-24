//! Provenance and cost allocations from the combined project purchase plan.
use crate::{
    cutting::CutPlan,
    estimate::{Estimate, PurchaseLine},
    model::*,
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Contribution {
    pub cabinet_id: String,
    pub part_id: Option<String>,
    pub stock_plan_id: Option<String>,
    pub description: String,
}

fn part_contributions(
    project: &Project,
    part: &Part,
    plan: Option<&str>,
    out: &mut BTreeSet<Contribution>,
) {
    let members: BTreeSet<_> = std::iter::once(part.cabinet_id.as_str())
        .chain(part.shared_with.iter().map(String::as_str))
        .filter(|id| project.cabinet(id).is_some())
        .collect();
    if members.is_empty()
        && part.cabinet_id.is_empty()
        && let Some(run) = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .find(|r| r.id == part.run_id)
    {
        out.insert(Contribution {
            cabinet_id: String::new(),
            part_id: Some(part.id.clone()),
            stock_plan_id: plan.map(str::to_owned),
            description: format!(
                "Independent run component: {} / {} ({})",
                run.name, part.name, part.id
            ),
        });
    }
    for id in members {
        out.insert(Contribution {
            cabinet_id: id.into(),
            part_id: Some(part.id.clone()),
            stock_plan_id: plan.map(str::to_owned),
            description: format!(
                "{} ({}){}",
                part.name,
                part.id,
                if part.shared_with.is_empty() {
                    ""
                } else {
                    "; shared physical component counted once"
                }
            ),
        });
    }
}

/// Drill-down provenance only: entries do not add quantities to the purchase line.
pub fn contributors(
    project: &Project,
    design: &Design,
    cuts: &CutPlan,
    line: &PurchaseLine,
) -> Vec<Contribution> {
    let mut out = BTreeSet::new();
    match line.kind.as_str() {
        "stock" => {
            for plan in cuts
                .sheets
                .iter()
                .chain(&cuts.boards)
                .filter(|p| p.stock_id == line.id)
            {
                for placement in &plan.placements {
                    if let Some(part) = design.parts.iter().find(|p| p.id == placement.part_id) {
                        part_contributions(project, part, Some(&plan.id), &mut out);
                    }
                }
            }
        }
        "hardware" => {
            for usage in design
                .hardware
                .iter()
                .filter(|h| h.ready && h.hardware_id == line.id)
            {
                if project.cabinet(&usage.cabinet_id).is_some() {
                    out.insert(Contribution {
                        cabinet_id: usage.cabinet_id.clone(),
                        part_id: None,
                        stock_plan_id: None,
                        description: format!(
                            "{}: {} configured product units; {}",
                            line.name, usage.quantity, usage.purpose
                        ),
                    });
                }
            }
        }
        "bulk_hardwood" | "estimated_allowance" => {
            if let Some(material) = line
                .id
                .strip_prefix("allowance-")
                .or_else(|| line.id.strip_prefix("bulk-"))
            {
                for part in design.parts.iter().filter(|p| {
                    p.ready
                        && p.material_id == material
                        && (line.kind != "bulk_hardwood"
                            || !cuts.exclusions.iter().any(|e| e.part_id == p.id))
                }) {
                    part_contributions(project, part, None, &mut out);
                }
            }
        }
        _ => {}
    }
    out.into_iter().collect()
}

/// Resolve a valid scope to actual, distinct member cabinets.
pub fn scope_members(project: &Project, scope: &str, id: &str) -> Result<BTreeSet<String>, String> {
    let mut ids = BTreeSet::new();
    let mut found = false;
    if scope == "project" && id == project.id {
        found = true;
    }
    for room in &project.rooms {
        if scope == "room" && room.id == id {
            found = true;
        }
        for run in &room.runs {
            if scope == "run" && run.id == id {
                found = true;
            }
            if scope == "built_in"
                && let Some(group) = run.built_ins.iter().find(|g| g.id == id)
            {
                found = true;
                ids.extend(
                    group
                        .columns
                        .iter()
                        .flat_map(|c| &c.modules)
                        .filter(|id| project.cabinet(id).is_some())
                        .cloned(),
                );
            }
            for cab in &run.cabinets {
                if scope == "cabinet" && cab.id == id {
                    found = true;
                }
                if (scope == "project" && id == project.id)
                    || (scope == "room" && room.id == id)
                    || (scope == "run" && run.id == id)
                    || (scope == "cabinet" && cab.id == id)
                {
                    ids.insert(cab.id.clone());
                }
            }
        }
    }
    if found {
        Ok(ids)
    } else {
        Err(format!("Unknown {scope} purchasing scope: {id}"))
    }
}

/// Missing rows are zero only for a complete combined estimate. An incomplete
/// estimate cannot prove that an absent row has no excluded or unpriced needs.
pub fn allocated_cost(
    project: &Project,
    estimate: &Estimate,
    scope: &str,
    id: &str,
) -> Result<Option<i64>, String> {
    if estimate.project_id != project.id || estimate.revision != project.revision {
        return Err("Estimate belongs to a different project or revision".into());
    }
    let members = scope_members(project, scope, id)?;
    let absent = || {
        if estimate.purchase_total_cents.is_some() {
            Some(0)
        } else {
            None
        }
    };
    if scope != "built_in" {
        return Ok(estimate
            .scopes
            .iter()
            .find(|s| s.scope == scope && s.id == id)
            .map(|s| s.purchase_total_cents)
            .unwrap_or_else(absent));
    }
    let mut total = 0_i64;
    for member in members {
        let value = estimate
            .scopes
            .iter()
            .find(|s| s.scope == "cabinet" && s.id == member)
            .map(|s| s.purchase_total_cents)
            .unwrap_or_else(absent);
        let Some(value) = value else {
            return Ok(None);
        };
        let Some(sum) = total.checked_add(value) else {
            return Ok(None);
        };
        total = sum;
    }
    // Empty groups have no allocated purchase needs, even if other scopes are incomplete.
    Ok(Some(total))
}
