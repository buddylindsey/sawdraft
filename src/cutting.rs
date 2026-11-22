use crate::{measure::Length, model::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CutPlan {
    pub project_id: String,
    pub revision: u64,
    pub sheets: Vec<StockPlan>,
    pub boards: Vec<StockPlan>,
    pub exclusions: Vec<Exclusion>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StockPlan {
    pub id: String,
    pub stock_id: String,
    pub material_id: String,
    pub width: Length,
    pub length: Length,
    pub thickness: Length,
    pub existing: bool,
    pub placements: Vec<Placement>,
    pub cuts: Vec<Cut>,
    pub leftovers: Vec<Offcut>,
    pub waste_area: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Placement {
    pub part_id: String,
    pub instance: u32,
    pub x: Length,
    pub y: Length,
    pub width: Length,
    pub length: Length,
    pub rotated: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offcut {
    pub x: Length,
    pub y: Length,
    pub width: Length,
    pub length: Length,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CutAxis {
    Rip,
    Crosscut,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cut {
    pub step: u32,
    pub axis: CutAxis,
    pub position: Length,
    pub start: Length,
    pub end: Length,
    pub kerf: Length,
    pub panel: Offcut,
    pub note: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Exclusion {
    pub part_id: String,
    pub quantity: u32,
    pub reason: String,
}
fn orientations(p: &Part) -> Vec<(Length, Length, bool)> {
    let mut v = vec![(p.width, p.length, false)];
    if p.allow_rotation && p.grain == Grain::Any && p.width != p.length {
        v.push((p.length, p.width, true));
    }
    v
}
fn fits(p: &Part, r: &Offcut, s: &CuttingSettings) -> Option<(Length, Length, bool)> {
    orientations(p).into_iter().find(|(w, l, _)| {
        *w <= r.width && *l <= r.length && *w <= s.max_panel_width && *l <= s.max_panel_length
    })
}
fn compatible(m: &Material, s: &Stock, p: &Part, use_offcuts: bool) -> bool {
    s.material_id == p.material_id
        && (s.kind != StockKind::Offcut || use_offcuts)
        && (if m.kind == MaterialKind::Sheet {
            s.kind != StockKind::Board && m.thickness == p.thickness
        } else {
            s.kind != StockKind::Sheet && m.rough_thickness.max(m.thickness) >= p.thickness
        })
}
fn cut(plan: &mut StockPlan, axis: CutAxis, pos: Length, panel: &Offcut, kerf: Length, note: &str) {
    let (start, end) = match axis {
        CutAxis::Rip => (panel.y, panel.y + panel.length),
        CutAxis::Crosscut => (panel.x, panel.x + panel.width),
    };
    plan.cuts.push(Cut {
        step: plan.cuts.len() as u32 + 1,
        axis,
        position: pos,
        start,
        end,
        kerf,
        panel: panel.clone(),
        note: note.into(),
    });
}
fn initial(s: &Stock, m: &Material, n: u32, settings: &CuttingSettings) -> Option<StockPlan> {
    let trim = if m.kind == MaterialKind::Sheet {
        settings.trim
    } else {
        settings.lumber_trim
    };
    if s.width <= trim * 2 || s.length <= trim * 2 {
        return None;
    }
    let mut p = StockPlan {
        id: format!("{}-{}", s.id, n),
        stock_id: s.id.clone(),
        material_id: s.material_id.clone(),
        width: s.width,
        length: s.length,
        thickness: if m.kind == MaterialKind::Sheet {
            m.thickness
        } else {
            m.rough_thickness.max(m.thickness)
        },
        existing: s.existing || s.kind == StockKind::Offcut,
        placements: vec![],
        cuts: vec![],
        leftovers: vec![],
        waste_area: 0.,
    };
    let mut r = Offcut {
        x: Length::ZERO,
        y: Length::ZERO,
        width: s.width,
        length: s.length,
    };
    if trim > Length::ZERO {
        cut(
            &mut p,
            CutAxis::Rip,
            trim - settings.kerf,
            &r,
            settings.kerf,
            "Trim left edge; keep right panel",
        );
        r.x = trim;
        r.width = r.width - trim;
        cut(
            &mut p,
            CutAxis::Rip,
            s.width - trim,
            &r,
            settings.kerf,
            "Trim right edge; keep left panel",
        );
        r.width = r.width - trim;
        cut(
            &mut p,
            CutAxis::Crosscut,
            trim - settings.kerf,
            &r,
            settings.kerf,
            "Trim bottom reference edge; keep upper panel",
        );
        r.y = trim;
        r.length = r.length - trim;
        cut(
            &mut p,
            CutAxis::Crosscut,
            s.length - trim,
            &r,
            settings.kerf,
            "Trim top edge; keep lower panel",
        );
        r.length = r.length - trim;
    }
    p.leftovers.push(r);
    Some(p)
}
fn place(
    plan: &mut StockPlan,
    index: usize,
    p: &Part,
    instance: u32,
    dims: (Length, Length, bool),
    settings: &CuttingSettings,
) {
    let kerf = settings.kerf;
    let mut r = plan.leftovers.remove(index);
    let (w, l, rotated) = dims;
    if r.length > settings.max_panel_length {
        cut(
            plan,
            CutAxis::Crosscut,
            r.y + settings.max_panel_length,
            &r,
            kerf,
            "Initial breakdown to manageable panel length; preserve upper remainder",
        );
        let rem = r.length - settings.max_panel_length - kerf;
        if rem > Length::ZERO {
            plan.leftovers.push(Offcut {
                x: r.x,
                y: r.y + settings.max_panel_length + kerf,
                width: r.width,
                length: rem,
            });
        }
        r.length = settings.max_panel_length;
    }
    if r.width > settings.max_panel_width {
        cut(
            plan,
            CutAxis::Rip,
            r.x + settings.max_panel_width,
            &r,
            kerf,
            "Initial breakdown to manageable panel width; preserve right remainder",
        );
        let rem = r.width - settings.max_panel_width - kerf;
        if rem > Length::ZERO {
            plan.leftovers.push(Offcut {
                x: r.x + settings.max_panel_width + kerf,
                y: r.y,
                width: rem,
                length: r.length,
            });
        }
        r.width = settings.max_panel_width;
    }
    if r.width > w {
        cut(
            plan,
            CutAxis::Rip,
            r.x + w,
            &r,
            kerf,
            "Rip strip; preserve right remainder",
        );
        let rw = r.width - w - kerf;
        if rw > Length::ZERO {
            plan.leftovers.push(Offcut {
                x: r.x + w + kerf,
                y: r.y,
                width: rw,
                length: r.length,
            });
        }
    }
    let strip = Offcut {
        x: r.x,
        y: r.y,
        width: w,
        length: r.length,
    };
    if r.length > l {
        cut(
            plan,
            CutAxis::Crosscut,
            r.y + l,
            &strip,
            kerf,
            "Crosscut blank to raw length",
        );
        let rl = r.length - l - kerf;
        if rl > Length::ZERO {
            plan.leftovers.push(Offcut {
                x: r.x,
                y: r.y + l + kerf,
                width: w,
                length: rl,
            });
        }
    }
    plan.placements.push(Placement {
        part_id: p.id.clone(),
        instance,
        x: r.x,
        y: r.y,
        width: w,
        length: l,
        rotated,
    });
}
/// Deterministic guillotine heuristic; a chosen feasible plan, never a global-optimality claim.
pub fn optimize(project: &Project, design: &Design) -> CutPlan {
    let mut result = CutPlan {
        project_id: project.id.clone(),
        revision: project.revision,
        sheets: vec![],
        boards: vec![],
        exclusions: vec![],
        issues: vec![],
    };
    let settings = &project.cutting;
    if settings.kerf < Length::ZERO
        || settings.trim < Length::ZERO
        || settings.lumber_trim < Length::ZERO
        || (settings.trim > Length::ZERO && settings.trim < settings.kerf)
        || (settings.lumber_trim > Length::ZERO && settings.lumber_trim < settings.kerf)
        || settings.max_panel_width <= Length::ZERO
        || settings.max_panel_length <= Length::ZERO
    {
        result.issues.push("Invalid cutting settings: use nonnegative kerf/trim, trim zero or at least kerf, and positive panel limits".into());
        for p in &design.parts {
            result.exclusions.push(Exclusion {
                part_id: p.id.clone(),
                quantity: p.quantity,
                reason: "Invalid cutting settings".into(),
            });
        }
        return result;
    }
    let mut parts: Vec<_> = design.parts.iter().collect();
    parts.sort_by(|a, b| {
        b.length
            .max(b.width)
            .cmp(&a.length.max(a.width))
            .then(b.width.cmp(&a.width))
            .then(a.id.cmp(&b.id))
    });
    let mut allocated: BTreeMap<String, u32> = BTreeMap::new();
    let mut plans: Vec<StockPlan> = vec![];
    for p in parts {
        let reason = if !p.ready {
            Some("Provisional construction or hardware: excluded from ready cutting".to_string())
        } else if p.width <= Length::ZERO || p.length <= Length::ZERO || p.thickness <= Length::ZERO
        {
            Some("Nonpositive raw dimensions".into())
        } else if project.material(&p.material_id).is_none() {
            Some("Unknown material".into())
        } else {
            None
        };
        if let Some(reason) = reason {
            result.exclusions.push(Exclusion {
                part_id: p.id.clone(),
                quantity: p.quantity,
                reason,
            });
            continue;
        }
        let m = project.material(&p.material_id).unwrap();
        let mut failed = 0;
        for instance in 1..=p.quantity {
            let old = plans
                .iter()
                .enumerate()
                .filter(|(_, plan)| {
                    plan.material_id == p.material_id
                        && project
                            .stocks
                            .iter()
                            .find(|s| s.id == plan.stock_id)
                            .is_some_and(|s| compatible(m, s, p, settings.use_offcuts))
                })
                .find_map(|(pi, plan)| {
                    plan.leftovers
                        .iter()
                        .enumerate()
                        .find_map(|(ri, r)| fits(p, r, settings).map(|d| (pi, ri, d)))
                });
            if let Some((pi, ri, d)) = old {
                place(&mut plans[pi], ri, p, instance, d, settings);
                continue;
            }
            let mut candidates: Vec<_> = project
                .stocks
                .iter()
                .filter(|s| compatible(m, s, p, settings.use_offcuts))
                .filter(|s| {
                    let used = *allocated.get(&s.id).unwrap_or(&0);
                    let availability = if s.kind == StockKind::Offcut {
                        s.available.unwrap_or(1).min(1)
                    } else if let Some(n) = s.available {
                        if !s.existing
                            && matches!(
                                s.price_unit,
                                PriceUnit::Each
                                    | PriceUnit::Pair
                                    | PriceUnit::Set
                                    | PriceUnit::Package
                            )
                        {
                            let q = s.package_quantity.max(1);
                            n / q * q
                        } else {
                            n
                        }
                    } else {
                        u32::MAX
                    };
                    used < availability
                })
                .filter_map(|s| {
                    let n = allocated.get(&s.id).copied().unwrap_or(0) + 1;
                    let plan = initial(s, m, n, settings)?;
                    let dims = fits(p, &plan.leftovers[0], settings)?;
                    Some((s, plan, dims))
                })
                .collect();
            candidates.sort_by(|(a, _, _), (b, _, _)| {
                let price = |s: &Stock| {
                    if s.existing || s.kind == StockKind::Offcut {
                        0.
                    } else {
                        match (s.price_cents, s.price_unit) {
                            (Some(v), PriceUnit::BoardFoot) => {
                                v as f64
                                    * s.width.inches()
                                    * s.length.inches()
                                    * m.rough_thickness.max(m.thickness).inches()
                                    / 144.
                            }
                            (Some(v), PriceUnit::LinearFoot) => v as f64 * s.length.inches() / 12.,
                            (Some(v), _) => v as f64 / s.package_quantity.max(1) as f64,
                            (None, _) => f64::INFINITY,
                        }
                    }
                };
                (!(a.existing || a.kind == StockKind::Offcut))
                    .cmp(&(!(b.existing || b.kind == StockKind::Offcut)))
                    .then_with(|| {
                        if settings.prefer_low_cost {
                            price(a).total_cmp(&price(b))
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    })
                    .then_with(|| {
                        (a.width.inches() * a.length.inches())
                            .total_cmp(&(b.width.inches() * b.length.inches()))
                    })
                    .then(a.id.cmp(&b.id))
            });
            if let Some((s, mut plan, dims)) = candidates.into_iter().next() {
                *allocated.entry(s.id.clone()).or_default() += 1;
                place(&mut plan, 0, p, instance, dims, settings);
                plans.push(plan);
            } else {
                failed += 1;
            }
        }
        if failed > 0 {
            result.exclusions.push(Exclusion{part_id:p.id.clone(),quantity:failed,reason:"No available compatible stock fits raw dimensions, grain, trim, thickness and manageable panel limits".into()});
        }
    }
    for mut plan in plans {
        let consumed: f64 = plan
            .placements
            .iter()
            .map(|p| p.width.inches() * p.length.inches())
            .sum();
        plan.waste_area = plan.width.inches() * plan.length.inches() - consumed;
        if project
            .material(&plan.material_id)
            .is_some_and(|m| m.kind == MaterialKind::Sheet)
        {
            result.sheets.push(plan)
        } else {
            result.boards.push(plan)
        }
    }
    if !result.exclusions.is_empty() {
        result.issues.push(
            "Cutting plan is incomplete; review every exclusion before purchasing or cutting"
                .into(),
        );
    }
    result
}
