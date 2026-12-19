//! Scope context for independent plans and shares of combined purchases.
use super::*;
use crate::purchasing::{allocated_cost, contributors, scope_members};

pub struct ReportScope<'a> {
    pub kind: &'a str,
    pub id: &'a str,
    pub name: &'a str,
}
fn validate(
    p: &Project,
    cuts: &CutPlan,
    e: &Estimate,
    scope: &ReportScope<'_>,
) -> Result<(), String> {
    scope_members(p, scope.kind, scope.id)?;
    if cuts.project_id != p.id
        || e.project_id != p.id
        || cuts.revision != p.revision
        || e.revision != p.revision
    {
        return Err("Refusing export: reports do not match project/revision".into());
    }
    Ok(())
}
/// Prefix records without splitting quoted multiline fields or escaped quotes.
fn contextualize(path: &Path, scope: &ReportScope<'_>, basis: &str) -> Result<(), String> {
    crate::persistence::with_output_destination(path, |path| {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let context = [scope.kind, scope.id, scope.name, basis]
            .into_iter()
            .map(csv)
            .collect::<Vec<_>>()
            .join(",")
            + ",";
        let mut output =
            String::from("report_scope,report_scope_id,report_scope_name,purchase_basis,");
        let mut quoted = false;
        let mut chars = data.chars().peekable();
        while let Some(ch) = chars.next() {
            output.push(ch);
            if ch == '"' {
                if quoted && chars.peek() == Some(&'"') {
                    output.push(chars.next().expect("peeked quote"));
                } else {
                    quoted = !quoted;
                }
            }
            if ch == '\n' && !quoted && chars.peek().is_some() {
                output.push_str(&context);
            }
        }
        crate::persistence::atomic_write(path, output.as_bytes(), false)
    })
}
fn relevant(
    p: &Project,
    d: &Design,
    c: &crate::purchasing::Contribution,
    scope: &ReportScope<'_>,
) -> bool {
    scope.kind == "project"
        || scope_members(p, scope.kind, scope.id).is_ok_and(|m| m.contains(&c.cabinet_id))
        || (c.cabinet_id.is_empty()
            && c.part_id.as_ref().is_some_and(|id| {
                d.parts.iter().any(|part| {
                    part.id == *id
                        && ((scope.kind == "run" && part.run_id == scope.id)
                            || (scope.kind == "room" && part.room_id == scope.id))
                })
            }))
}
fn provenance(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    scope: &ReportScope<'_>,
) -> Vec<Vec<String>> {
    e.lines
        .iter()
        .flat_map(|line| {
            contributors(p, d, cuts, line)
                .into_iter()
                .filter(|c| relevant(p, d, c, scope))
                .map(|c| {
                    vec![
                        line.id.clone(),
                        c.cabinet_id,
                        c.part_id.unwrap_or_default(),
                        c.stock_plan_id.unwrap_or_default(),
                        c.description,
                    ]
                })
        })
        .collect()
}
fn write_provenance(
    p: &Project,
    rows: Vec<Vec<String>>,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    write_csv(
        dir,
        "contributors.csv",
        vec![
            "purchase_item_id",
            "cabinet_id",
            "part_id",
            "stock_plan_id",
            "contribution",
        ],
        rows,
        p,
        out,
    )
}
/// Callers filter the original design, then recompute only stock/package allocation.
#[allow(clippy::too_many_arguments)]
pub fn export_scoped_plan(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    scope: &ReportScope<'_>,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    validate(p, cuts, e, scope)?;
    let mut labeled = p.clone();
    labeled.name = format!(
        "Standalone shopping plan | {}: {} ({})",
        scope.kind, scope.name, scope.id
    );
    let mut out = export_all_with_options(&labeled, d, cuts, e, dir, detailed_parts)?;
    write_provenance(p, provenance(p, d, cuts, e, scope), dir, &mut out)?;
    for path in &out {
        if path.extension().is_some_and(|ext| ext == "csv") {
            contextualize(path, scope, "standalone_scope_plan")?;
        }
    }
    Ok(out)
}
/// No scoped buy counts or cutting maps: these are shares of combined purchases.
pub fn export_allocation(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    scope: &ReportScope<'_>,
    dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    validate(p, cuts, e, scope)?;
    let amount = allocated_cost(p, e, scope.kind, scope.id)?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    retire_cut_sequence(dir)?;
    let mut out = vec![];
    let note = "Share of combined project purchases; allocation only, not a standalone shopping list. Whole-stock/package rounding occurs once in the combined project plan.";
    write_csv(
        dir,
        "allocation.csv",
        vec![
            "scope",
            "scope_id",
            "name",
            "allocated_purchase_cents",
            "currency",
            "basis_note",
        ],
        vec![vec![
            scope.kind.into(),
            scope.id.into(),
            scope.name.into(),
            optional(amount),
            e.currency.clone(),
            note.into(),
        ]],
        p,
        &mut out,
    )?;
    let provenance = provenance(p, d, cuts, e, scope);
    write_provenance(p, provenance.clone(), dir, &mut out)?;
    let mut issues: Vec<Vec<String>> = e
        .issues
        .iter()
        .chain(&cuts.issues)
        .map(|s| vec!["issue".into(), s.clone()])
        .collect();
    issues.extend(
        e.missing_prices
            .iter()
            .map(|s| vec!["missing_price".into(), s.clone()]),
    );
    issues.extend(cuts.exclusions.iter().map(|x| {
        vec![
            "excluded".into(),
            format!("{} x{}: {}", x.part_id, x.quantity, x.reason),
        ]
    }));
    issues.extend(d.issues.iter().map(|i| {
        vec![
            format!("{:?}", i.severity),
            format!("{}: {}", i.entity_id, i.message),
        ]
    }));
    write_csv(
        dir,
        "allocation-issues.csv",
        vec!["status", "message"],
        issues.clone(),
        p,
        &mut out,
    )?;
    for path in &out {
        contextualize(path, scope, "combined_project_allocation")?;
    }
    let mut labeled = p.clone();
    labeled.name = format!(
        "{}: {} ({}) | Combined project allocation",
        scope.kind, scope.name, scope.id
    );
    let mut lines = vec![note.into(), format!("{} {} ({}) | revision {} | allocated purchase cost: {} {} cents", scope.kind, scope.name, scope.id, p.revision, e.currency, optional(amount)), "Unknown totals remain incomplete; contributors describe membership, not additional purchases.".into()];
    lines.extend(issues.into_iter().map(|r| r.join(": ")));
    let mut pages = vec![];
    table_pages(
        &labeled,
        "Share of combined project purchases",
        lines,
        &mut pages,
    );
    table_pages(
        &labeled,
        "Contributors to combined purchases",
        provenance.into_iter().map(|r| r.join(" | ")).collect(),
        &mut pages,
    );
    let path = dir.join(format!("allocation-revision-{}.pdf", p.revision));
    crate::persistence::write_output(&path, &pdf(&pages)).map_err(|e| e.to_string())?;
    out.push(path);
    Ok(out)
}

/// Build a scoped packet from the whole project so labels and handoff identity never renumber.
pub fn export_project_scope(
    project: &Project,
    design: &Design,
    scope: &ReportScope<'_>,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    let aliases = crate::build_packet::AliasMap::new(project, design);
    let (mut p, d) = crate::application::scoped_export(project, design, scope.kind, scope.id)?;
    let cuts = crate::cutting::optimize(&p, &d);
    let estimate = crate::estimate::estimate(&p, &d, &cuts);
    p.name = format!(
        "Independent buying scope | {}: {} ({}) | {}",
        scope.kind, scope.name, scope.id, project.name
    );
    let mut out = export_with_context(
        &p,
        &d,
        &cuts,
        &estimate,
        dir,
        detailed_parts,
        &aliases,
        scope.id,
        project,
    )?;
    write_provenance(
        &p,
        provenance(&p, &d, &cuts, &estimate, scope),
        dir,
        &mut out,
    )?;
    for path in &out {
        if path.extension().is_some_and(|e| e == "csv") {
            contextualize(path, scope, "standalone_scope_plan")?;
        }
    }
    Ok(out)
}
