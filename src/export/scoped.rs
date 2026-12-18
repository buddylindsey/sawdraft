//! Scope context for independent plans and shares of combined purchases.
use super::*;
use crate::{
    application::{ReportScopeSelection, ReportSource},
    purchasing::{allocated_cost, contributors, scope_members},
};
/// Prefix records without splitting quoted multiline fields or escaped quotes.
fn contextualize(path: &Path, scope: &ReportScopeSelection, basis: &str) -> Result<(), String> {
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let context = [
        scope.kind.as_str(),
        scope.id.as_str(),
        scope.name.as_str(),
        basis,
    ]
    .into_iter()
    .map(csv)
    .collect::<Vec<_>>()
    .join(",")
        + ",";
    let mut output = String::from("report_scope,report_scope_id,report_scope_name,purchase_basis,");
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
    write_file(path, output)
}
fn relevant(
    p: &Project,
    d: &Design,
    c: &crate::purchasing::Contribution,
    scope: &ReportScopeSelection,
) -> bool {
    scope.kind == "project"
        || scope_members(p, &scope.kind, &scope.id).is_ok_and(|m| m.contains(&c.cabinet_id))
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
    scope: &ReportScopeSelection,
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
pub(super) fn export_scoped_plan_into(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
    independent_scope_label: bool,
) -> Result<Vec<PathBuf>, String> {
    let scope = source.scope();
    let p = source.project();
    let d = source.design();
    let calculations = source.calculations()?;
    let mut labeled = p.clone();
    labeled.name = if independent_scope_label {
        format!(
            "Independent buying scope | {}: {} ({}) | {}",
            scope.kind,
            scope.name,
            scope.id,
            source.source_project().name
        )
    } else {
        format!(
            "Standalone shopping plan | {}: {} ({})",
            scope.kind, scope.name, scope.id
        )
    };
    let mut out = export_with_context(
        &labeled,
        d,
        &calculations.cuts,
        &calculations.estimate,
        dir,
        detailed_parts,
        source.aliases(),
        &scope.id,
        source.source_project(),
    )?;
    write_provenance(
        &labeled,
        provenance(p, d, &calculations.cuts, &calculations.estimate, scope),
        dir,
        &mut out,
    )?;
    for path in &out {
        if path.extension().is_some_and(|ext| ext == "csv") {
            contextualize(path, scope, "standalone_scope_plan")?;
        }
    }
    Ok(out)
}
/// No scoped buy counts or cutting maps: these are shares of combined purchases.
pub(super) fn export_allocation_into(
    source: &ReportSource,
    dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let scope = source.scope();
    let p = source.project();
    let d = source.design();
    let calculations = source.calculations()?;
    let cuts = &calculations.cuts;
    let e = &calculations.estimate;
    let amount = allocated_cost(p, e, &scope.kind, &scope.id)?;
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
            scope.kind.clone(),
            scope.id.clone(),
            scope.name.clone(),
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
    write_file(&path, pdf(&pages))?;
    out.push(path);
    Ok(out)
}
