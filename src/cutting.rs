use crate::{measure::Length, model::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CutPlan {
    pub project_id: String,
    pub revision: u64,
    pub sheets: Vec<StockPlan>,
    pub boards: Vec<StockPlan>,
    #[serde(default)]
    pub schedule_only: Vec<ScheduledBlank>,
    pub exclusions: Vec<Exclusion>,
    pub issues: Vec<String>,
}
/// Ready bulk-hardwood blanks without an exact measured-board placement.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScheduledBlank {
    pub part_id: String,
    pub quantity: u32,
    pub reason: String,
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
#[derive(Clone, Copy, PartialEq, Eq)]
struct Strategy {
    order: u8,
    best_fit: bool,
    crosscut_first: bool,
}
const BASELINE: Strategy = Strategy {
    order: 0,
    best_fit: false,
    crosscut_first: false,
};
fn fit_score(r: &Offcut, dims: (Length, Length, bool), s: &CuttingSettings) -> (Length, Length) {
    let dw = r.width.min(s.max_panel_width) - dims.0;
    let dl = r.length.min(s.max_panel_length) - dims.1;
    (dw.min(dl), dw.max(dl))
}
fn fits(
    p: &Part,
    r: &Offcut,
    s: &CuttingSettings,
    best_fit: bool,
) -> Option<(Length, Length, bool)> {
    let mut options = orientations(p).into_iter().filter(|(w, l, _)| {
        *w <= r.width && *l <= r.length && *w <= s.max_panel_width && *l <= s.max_panel_length
    });
    if best_fit {
        options.min_by_key(|d| (fit_score(r, *d, s), d.2))
    } else {
        options.next()
    }
}
fn compatible(m: &Material, s: &Stock, p: &Part, use_offcuts: bool) -> bool {
    compatible_material_stock(m, s, p.thickness, use_offcuts)
}
/// Catalog compatibility shared by demand and selection-only setup diagnostics.
pub(crate) fn compatible_material_stock(
    m: &Material,
    s: &Stock,
    thickness: Length,
    use_offcuts: bool,
) -> bool {
    s.material_id == m.id
        && (s.kind != StockKind::Offcut || use_offcuts)
        && (if m.kind == MaterialKind::Sheet {
            s.kind != StockKind::Board && m.thickness == thickness
        } else {
            s.kind != StockKind::Sheet && m.rough_thickness.max(m.thickness) >= thickness
        })
}
/// Catalog compatibility only: exhausted supply and blank fit are separate failures.
/// Uses the same material/thickness/offcut policy as the optimizer.
pub(crate) fn missing_sheet_offer(project: &Project, part: &Part) -> bool {
    project.material(&part.material_id).is_some_and(|material| {
        material.kind == MaterialKind::Sheet
            && !project
                .stocks
                .iter()
                .any(|stock| compatible(material, stock, part, project.cutting.use_offcuts))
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
    crosscut_first: bool,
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
    if crosscut_first {
        if r.length > l {
            cut(
                plan,
                CutAxis::Crosscut,
                r.y + l,
                &r,
                kerf,
                "Crosscut panel; preserve upper remainder",
            );
            let rl = r.length - l - kerf;
            if rl > Length::ZERO {
                plan.leftovers.push(Offcut {
                    x: r.x,
                    y: r.y + l + kerf,
                    width: r.width,
                    length: rl,
                });
            }
        }
        let row = Offcut {
            x: r.x,
            y: r.y,
            width: r.width,
            length: l,
        };
        if r.width > w {
            cut(
                plan,
                CutAxis::Rip,
                r.x + w,
                &row,
                kerf,
                "Rip blank to raw width",
            );
            let rw = r.width - w - kerf;
            if rw > Length::ZERO {
                plan.leftovers.push(Offcut {
                    x: r.x + w + kerf,
                    y: r.y,
                    width: rw,
                    length: l,
                });
            }
        }
    } else {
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
fn optimize_pass(project: &Project, design: &Design, strategy: Strategy) -> CutPlan {
    let mut result = CutPlan {
        project_id: project.id.clone(),
        revision: project.revision,
        sheets: vec![],
        boards: vec![],
        schedule_only: vec![],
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
        let primary = match strategy.order {
            1 => (b.width.inches() * b.length.inches())
                .total_cmp(&(a.width.inches() * a.length.inches())),
            2 => b.width.cmp(&a.width),
            _ => std::cmp::Ordering::Equal,
        };
        primary
            .then_with(|| b.length.max(b.width).cmp(&a.length.max(a.width)))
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
        let bulk = m.kind == MaterialKind::Hardwood && project.bulk_hardwood(&m.id).is_some();
        if bulk
            && (m.rough_thickness <= Length::ZERO
                || m.rough_thickness < p.thickness
                || !m.purchase_allowance_percent.is_finite()
                || m.purchase_allowance_percent < 0.)
        {
            result.exclusions.push(Exclusion {
                part_id: p.id.clone(),
                quantity: p.quantity,
                reason:
                    "Invalid rough thickness, incompatible finished thickness or hardwood allowance"
                        .into(),
            });
            continue;
        }
        let mut failed = 0;
        for instance in 1..=p.quantity {
            let mut old_options = Vec::new();
            for (pi, plan) in plans.iter().enumerate() {
                if plan.material_id != p.material_id
                    || !project
                        .stocks
                        .iter()
                        .find(|s| s.id == plan.stock_id)
                        .is_some_and(|s| compatible(m, s, p, settings.use_offcuts))
                {
                    continue;
                }
                for (ri, r) in plan.leftovers.iter().enumerate() {
                    if let Some(d) = fits(p, r, settings, strategy.best_fit) {
                        old_options.push((pi, ri, d));
                    }
                }
            }
            if strategy.best_fit {
                old_options.sort_by(|(api, ari, ad), (bpi, bri, bd)| {
                    let ar = &plans[*api].leftovers[*ari];
                    let br = &plans[*bpi].leftovers[*bri];
                    let slack = |r: &Offcut, d: (Length, Length, bool)| {
                        r.width.min(settings.max_panel_width).inches()
                            * r.length.min(settings.max_panel_length).inches()
                            - d.0.inches() * d.1.inches()
                    };
                    slack(ar, *ad)
                        .total_cmp(&slack(br, *bd))
                        .then(fit_score(ar, *ad, settings).cmp(&fit_score(br, *bd, settings)))
                        .then(api.cmp(bpi))
                        .then(ari.cmp(bri))
                        .then(ad.2.cmp(&bd.2))
                });
            }
            let old = old_options.into_iter().next();
            if let Some((pi, ri, d)) = old {
                place(
                    &mut plans[pi],
                    ri,
                    p,
                    instance,
                    d,
                    settings,
                    strategy.crosscut_first,
                );
                continue;
            }
            let mut candidates: Vec<_> = project
                .stocks
                .iter()
                .filter(|s| compatible(m, s, p, settings.use_offcuts))
                .filter(|s| !bulk || s.existing || s.kind == StockKind::Offcut)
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
                    let dims = fits(p, &plan.leftovers[0], settings, strategy.best_fit)?;
                    Some((s, plan, dims))
                })
                .collect();
            candidates.sort_by(|(a, _, _), (b, _, _)| {
                let price = |s: &Stock| {
                    if s.existing || s.kind == StockKind::Offcut {
                        0.
                    } else if strategy != BASELINE {
                        // Alternative passes compare the incremental cash purchase,
                        // including any package already opened by this pass.
                        let used = allocated.get(&s.id).copied().unwrap_or(0);
                        let before = crate::stock_cost::purchase(s, m, used).purchase_cost_cents;
                        let after = crate::stock_cost::purchase(s, m, used + 1).purchase_cost_cents;
                        after
                            .zip(before)
                            .map(|(a, b)| (a - b) as f64)
                            .unwrap_or(f64::INFINITY)
                    } else {
                        // Preserve the historical per-piece ranking in candidate zero.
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
                        // Width-first passes also explore opening larger stock;
                        // otherwise smallest-first can hide every larger-sheet layout.
                        if strategy.order == 2 {
                            (b.width.inches() * b.length.inches())
                                .total_cmp(&(a.width.inches() * a.length.inches()))
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    })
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
                place(
                    &mut plan,
                    0,
                    p,
                    instance,
                    dims,
                    settings,
                    strategy.crosscut_first,
                );
                plans.push(plan);
            } else {
                failed += 1;
            }
        }
        if failed > 0 && bulk {
            result.schedule_only.push(ScheduledBlank { part_id: p.id.clone(), quantity: failed,
                reason: "Ready hardwood schedule; exact board layout unavailable until measured stock is supplied".into() });
        } else if failed > 0 {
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

// Cash scoring covers selected stock and package surplus, not estimated milling reserve.
struct PlanScore {
    excluded_count: u64,
    excluded_area: f64,
    schedule_only_count: u64,
    cash: Option<i64>,
    purchased_area: f64,
    selected_area: f64,
    pieces: usize,
    cuts: usize,
}
fn exclusions(plan: &CutPlan) -> BTreeMap<&str, u64> {
    let mut counts = BTreeMap::new();
    for e in &plan.exclusions {
        *counts.entry(e.part_id.as_str()).or_default() += u64::from(e.quantity);
    }
    counts
}
fn score(project: &Project, design: &Design, plan: &CutPlan) -> PlanScore {
    let mut score = PlanScore {
        excluded_count: 0,
        excluded_area: 0.,
        schedule_only_count: plan
            .schedule_only
            .iter()
            .map(|p| u64::from(p.quantity))
            .sum(),
        cash: Some(0),
        purchased_area: 0.,
        selected_area: 0.,
        pieces: 0,
        cuts: 0,
    };
    for e in &plan.exclusions {
        score.excluded_count += u64::from(e.quantity);
        if let Some(p) = design.parts.iter().find(|p| p.id == e.part_id) {
            score.excluded_area += f64::from(e.quantity) * p.width.inches() * p.length.inches();
        }
    }
    let mut required: BTreeMap<&str, u32> = BTreeMap::new();
    for p in plan.sheets.iter().chain(&plan.boards) {
        score.selected_area += p.width.inches() * p.length.inches();
        score.pieces += 1;
        score.cuts += p.cuts.len();
        if !p.existing {
            *required.entry(&p.stock_id).or_default() += 1;
        }
    }
    for (id, count) in required {
        let Some(stock) = project.stocks.iter().find(|s| s.id == id) else {
            score.cash = None;
            continue;
        };
        let Some(material) = project.material(&stock.material_id) else {
            score.cash = None;
            continue;
        };
        let purchase = crate::stock_cost::purchase(stock, material, count);
        score.cash = score
            .cash
            .zip(purchase.purchase_cost_cents)
            .and_then(|(a, b)| a.checked_add(b));
        score.purchased_area +=
            purchase.physical_pieces as f64 * stock.width.inches() * stock.length.inches();
    }
    score
}
impl PlanScore {
    fn compare(&self, other: &Self, low_cost: bool) -> std::cmp::Ordering {
        self.excluded_count
            .cmp(&other.excluded_count)
            .then_with(|| self.excluded_area.total_cmp(&other.excluded_area))
            .then(self.schedule_only_count.cmp(&other.schedule_only_count))
            .then_with(|| {
                if low_cost {
                    match (self.cash, other.cash) {
                        (Some(a), Some(b)) => a.cmp(&b),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => std::cmp::Ordering::Equal,
                    }
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| self.purchased_area.total_cmp(&other.purchased_area))
            .then_with(|| self.selected_area.total_cmp(&other.selected_area))
            .then(self.pieces.cmp(&other.pieces))
            .then(self.cuts.cmp(&other.cuts))
    }
}
/// Compare twelve deterministic guillotine passes, retaining the original on ties.
/// This is a chosen feasible plan, never a global-optimality claim.
pub fn optimize(project: &Project, design: &Design) -> CutPlan {
    let mut best = optimize_pass(project, design, BASELINE);
    let baseline_exclusions = exclusions(&best)
        .into_iter()
        .map(|(id, n)| (id.to_owned(), n))
        .collect::<BTreeMap<_, _>>();
    let mut best_score = score(project, design, &best);
    for order in 0..3 {
        for best_fit in [false, true] {
            for crosscut_first in [false, true] {
                if order == 0 && !best_fit && !crosscut_first {
                    continue;
                }
                let candidate = optimize_pass(
                    project,
                    design,
                    Strategy {
                        order,
                        best_fit,
                        crosscut_first,
                    },
                );
                if exclusions(&candidate)
                    .iter()
                    .any(|(id, n)| *n > baseline_exclusions.get(*id).copied().unwrap_or(0))
                {
                    continue;
                }
                let candidate_score = score(project, design, &candidate);
                if candidate_score
                    .compare(&best_score, project.cutting.prefer_low_cost)
                    .is_lt()
                {
                    best = candidate;
                    best_score = candidate_score;
                }
            }
        }
    }
    best
}
