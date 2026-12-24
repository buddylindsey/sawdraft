use crate::{cutting::CutPlan, model::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Estimate {
    pub project_id: String,
    pub revision: u64,
    pub currency: String,
    pub lines: Vec<PurchaseLine>,
    pub materials: Vec<MaterialConsumption>,
    pub scopes: Vec<ScopeCost>,
    pub known_purchase_cents: i64,
    pub purchase_total_cents: Option<i64>,
    pub known_consumed_cents: i64,
    pub consumed_total_cents: Option<i64>,
    pub missing_prices: Vec<String>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PurchaseLine {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub unit: String,
    pub required: f64,
    pub purchase_quantity: u32,
    pub existing_quantity: u32,
    pub leftover: f64,
    pub billed_quantity: f64,
    pub unit_price_cents: Option<i64>,
    pub purchase_cost_cents: Option<i64>,
    pub consumed_cost_cents: Option<i64>,
    pub note: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialConsumption {
    pub material_id: String,
    pub name: String,
    pub raw_square_feet: f64,
    pub finished_board_feet: f64,
    pub rough_required_board_feet: f64,
    pub selected_stock_board_feet: f64,
    pub estimated_purchase_board_feet: f64,
    pub allowance_percent: f64,
    pub minimum_blank_width: crate::measure::Length,
    pub minimum_blank_length: crate::measure::Length,
    pub provisional_square_feet: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScopeCost {
    pub scope: String,
    pub id: String,
    pub name: String,
    pub known_purchase_cents: i64,
    pub purchase_total_cents: Option<i64>,
}
fn unit(u: PriceUnit) -> String {
    match u {
        PriceUnit::Each => "each",
        PriceUnit::Pair => "pair",
        PriceUnit::Set => "set",
        PriceUnit::Package => "package",
        PriceUnit::BoardFoot => "board foot",
        PriceUnit::LinearFoot => "linear foot",
    }
    .into()
}
fn checked_money(v: f64) -> Option<i64> {
    if v.is_finite() && v >= 0. && v < i64::MAX as f64 {
        Some(v.round() as i64)
    } else {
        None
    }
}
fn money(v: f64) -> i64 {
    v.round() as i64
}
fn stock_price(s: &Stock, m: &Material) -> Option<f64> {
    s.price_cents.map(|v| match s.price_unit {
        PriceUnit::BoardFoot => {
            v as f64
                * s.width.inches()
                * s.length.inches()
                * m.rough_thickness.max(m.thickness).inches()
                / 144.
        }
        PriceUnit::LinearFoot => v as f64 * s.length.inches() / 12.,
        _ => v as f64 / s.package_quantity.max(1) as f64,
    })
}
fn scope_keys(p: &Project, cab: &str, run: &str, room: &str) -> Vec<(String, String, String)> {
    let mut out = vec![];
    if !cab.is_empty() {
        out.push((
            "cabinet".into(),
            cab.into(),
            p.cabinet(cab)
                .map(|(_, _, c)| c.name.clone())
                .unwrap_or_else(|| cab.into()),
        ));
    }
    if !run.is_empty() {
        out.push((
            "run".into(),
            run.into(),
            p.rooms
                .iter()
                .flat_map(|r| &r.runs)
                .find(|r| r.id == run)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| run.into()),
        ));
    }
    if !room.is_empty() {
        out.push((
            "room".into(),
            room.into(),
            p.rooms
                .iter()
                .find(|r| r.id == room)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| room.into()),
        ));
    }
    out
}
fn allocate(
    p: &Project,
    scopes: &mut BTreeMap<(String, String), ScopeCost>,
    cost: Option<i64>,
    weights: &BTreeMap<(String, String, String), f64>,
) {
    for level in ["cabinet", "run", "room"] {
        let entries: Vec<_> = weights
            .iter()
            .filter(|((scope, _, _), w)| scope == level && **w > 0.)
            .collect();
        let total: f64 = entries.iter().map(|(_, w)| **w).sum();
        let mut assigned = 0;
        for (i, ((scope, id, name), w)) in entries.iter().enumerate() {
            let share = cost.map(|c| {
                if i + 1 == entries.len() {
                    c - assigned
                } else {
                    (c as f64 * **w / total).floor() as i64
                }
            });
            if let Some(c) = share {
                assigned += c;
            }
            let s = scopes
                .entry((scope.clone(), id.clone()))
                .or_insert(ScopeCost {
                    scope: scope.clone(),
                    id: id.clone(),
                    name: name.clone(),
                    known_purchase_cents: 0,
                    purchase_total_cents: Some(0),
                });
            if let Some(c) = share {
                s.known_purchase_cents = s.known_purchase_cents.checked_add(c).unwrap_or(i64::MAX);
                if let Some(v) = &mut s.purchase_total_cents {
                    if let Some(sum) = v.checked_add(c) {
                        *v = sum;
                    } else {
                        s.purchase_total_cents = None;
                    }
                }
            } else {
                s.purchase_total_cents = None;
            }
        }
    }
    let _ = p;
}
// Split one physical component among distinct members present in this purchasing scope.
fn add_part_weight(
    p: &Project,
    part: &Part,
    amount: f64,
    weights: &mut BTreeMap<(String, String, String), f64>,
) {
    let members: BTreeSet<&str> = std::iter::once(part.cabinet_id.as_str())
        .chain(part.shared_with.iter().map(String::as_str))
        .filter(|id| p.cabinet(id).is_some())
        .collect();
    if members.is_empty() {
        for key in scope_keys(p, "", &part.run_id, &part.room_id) {
            *weights.entry(key).or_default() += amount;
        }
        return;
    }
    let share = amount / members.len() as f64;
    for id in members {
        let (room, run, _) = p.cabinet(id).expect("filtered member");
        for key in scope_keys(p, id, &run.id, &room.id) {
            *weights.entry(key).or_default() += share;
        }
    }
}
fn part_weights(
    p: &Project,
    d: &Design,
    material: &str,
    cuts: Option<&CutPlan>,
) -> BTreeMap<(String, String, String), f64> {
    let mut w = BTreeMap::new();
    for part in d.parts.iter().filter(|x| {
        x.material_id == material
            && x.ready
            && cuts.is_none_or(|c| !c.exclusions.iter().any(|e| e.part_id == x.id))
    }) {
        let amount = part.width.inches() * part.length.inches() * part.quantity as f64;
        add_part_weight(p, part, amount, &mut w);
    }
    w
}
/// Purchase rounding happens once at project scope. Scope rows allocate that purchase and are not shopping lists.
pub fn estimate(project: &Project, design: &Design, cuts: &CutPlan) -> Estimate {
    let mut e = Estimate {
        project_id: project.id.clone(),
        revision: project.revision,
        currency: project.currency.clone(),
        lines: vec![],
        materials: vec![],
        scopes: vec![],
        known_purchase_cents: 0,
        purchase_total_cents: Some(0),
        known_consumed_cents: 0,
        consumed_total_cents: Some(0),
        missing_prices: vec![],
        issues: vec![],
    };
    e.issues
        .extend(design.crowns.iter().map(crate::crown::note));
    let mut scopes = BTreeMap::new();
    let incomplete = !cuts.exclusions.is_empty()
        || design.parts.iter().any(|p| !p.ready)
        || design.hardware.iter().any(|h| !h.ready)
        || design
            .issues
            .iter()
            .any(|i| i.severity != Severity::Warning);
    if incomplete {
        e.issues.push("Incomplete project: purchases below cover ready supported components only; resolve provisional/excluded construction and hardware before treating totals as the whole job".into());
    }
    if cuts.project_id != project.id || cuts.revision != project.revision {
        e.issues
            .push("Cut plan belongs to a different project or revision".into());
    }
    let mut stock_groups: BTreeMap<String, Vec<&crate::cutting::StockPlan>> = BTreeMap::new();
    for plan in cuts.sheets.iter().chain(&cuts.boards) {
        stock_groups
            .entry(plan.stock_id.clone())
            .or_default()
            .push(plan);
    }
    for (stock_id, plans) in stock_groups {
        let Some(stock) = project.stocks.iter().find(|s| s.id == stock_id) else {
            e.issues
                .push(format!("Unknown stock {stock_id} in cutting plan"));
            continue;
        };
        let Some(m) = project.material(&stock.material_id) else {
            continue;
        };
        let existing = plans.iter().filter(|p| p.existing).count() as u32;
        let required = plans.len() as u32 - existing;
        let buying = crate::stock_cost::purchase(stock, m, required);
        let packages = buying.purchase_quantity;
        let billed = buying.billed_quantity;
        let purchase = buying.purchase_cost_cents;
        let used_area: f64 = plans
            .iter()
            .flat_map(|p| &p.placements)
            .map(|p| p.width.inches() * p.length.inches())
            .sum();
        let consumed = stock_price(stock, m).and_then(|price| {
            checked_money(price * used_area / (stock.width.inches() * stock.length.inches()))
        });
        let leftover_area: f64 = plans
            .iter()
            .flat_map(|p| &p.leftovers)
            .map(|r| r.width.inches() * r.length.inches() / 144.)
            .sum();
        if stock.price_cents.is_none() {
            e.missing_prices.push(format!(
                "{}{}",
                stock.name,
                if required == 0 {
                    " (existing stock consumption valuation)"
                } else {
                    ""
                }
            ));
        }
        let mut weights = BTreeMap::new();
        for placement in plans.iter().flat_map(|p| &p.placements) {
            if let Some(part) = design.parts.iter().find(|p| p.id == placement.part_id) {
                add_part_weight(
                    project,
                    part,
                    placement.width.inches() * placement.length.inches(),
                    &mut weights,
                );
            }
        }
        allocate(project, &mut scopes, purchase, &weights);
        e.lines.push(PurchaseLine{id:stock.id.clone(),kind:"stock".into(),name:stock.name.clone(),unit:unit(stock.price_unit),required:required as f64,purchase_quantity:packages,existing_quantity:existing,leftover:leftover_area,billed_quantity:billed,unit_price_cents:stock.price_cents,purchase_cost_cents:purchase,consumed_cost_cents:consumed,note:format!("{} selected physical stock pieces; {} sq ft reusable remnants. Existing stock has zero cash purchase; consumption uses catalog replacement valuation. Whole-package surplus: {} pieces.",plans.len(),leftover_area,buying.physical_pieces-u64::from(required))});
    }
    for material in &project.materials {
        let bulk_offer = project
            .bulk_hardwood(&material.id)
            .filter(|_| material.kind == MaterialKind::Hardwood);
        let parts: Vec<_> = design
            .parts
            .iter()
            .filter(|p| p.material_id == material.id)
            .collect();
        if parts.is_empty() {
            continue;
        }
        let valid_ready = |p: &&&Part| {
            p.ready && (bulk_offer.is_none() || !cuts.exclusions.iter().any(|x| x.part_id == p.id))
        };
        let raw: f64 = parts
            .iter()
            .filter(valid_ready)
            .map(|p| p.width.inches() * p.length.inches() * p.quantity as f64 / 144.)
            .sum();
        let provisional: f64 = parts
            .iter()
            .filter(|p| !p.ready)
            .map(|p| p.width.inches() * p.length.inches() * p.quantity as f64 / 144.)
            .sum();
        let hardwood = material.kind == MaterialKind::Hardwood;
        let finished: f64 = if hardwood {
            parts
                .iter()
                .filter(valid_ready)
                .map(|p| {
                    p.finished_width.inches()
                        * p.finished_length.inches()
                        * p.assembled_thickness().inches()
                        * p.quantity as f64
                        / 144.
                })
                .sum()
        } else {
            0.
        };
        let rough = if hardwood {
            raw * if bulk_offer.is_some() {
                material.rough_thickness.inches()
            } else {
                material.rough_thickness.max(material.thickness).inches()
            }
        } else {
            0.
        };
        let selected: f64 = if hardwood {
            cuts.boards
                .iter()
                .filter(|b| b.material_id == material.id)
                .map(|b| b.width.inches() * b.length.inches() * b.thickness.inches() / 144.)
                .sum()
        } else {
            0.
        };
        // Already purchased package surplus can cover milling reserve as well as selected boards.
        let supplied = if hardwood {
            e.lines
                .iter()
                .filter_map(|line| {
                    let stock = project
                        .stocks
                        .iter()
                        .find(|s| s.id == line.id && s.material_id == material.id)?;
                    let buying = crate::stock_cost::purchase(stock, material, line.required as u32);
                    let pieces = buying.physical_pieces + u64::from(line.existing_quantity);
                    Some(
                        pieces as f64
                            * stock.width.inches()
                            * stock.length.inches()
                            * material.rough_thickness.max(material.thickness).inches()
                            / 144.,
                    )
                })
                .sum::<f64>()
        } else {
            0.
        };
        let target = rough * (1. + material.purchase_allowance_percent.max(0.) / 100.);
        let extra = if hardwood {
            (target - supplied).max(0.)
        } else {
            0.
        };
        e.materials.push(MaterialConsumption {
            material_id: material.id.clone(),
            name: material.name.clone(),
            raw_square_feet: raw,
            provisional_square_feet: provisional,
            finished_board_feet: finished,
            rough_required_board_feet: rough,
            selected_stock_board_feet: selected,
            estimated_purchase_board_feet: if bulk_offer.is_some() {
                target
            } else {
                supplied + extra
            },
            allowance_percent: material.purchase_allowance_percent,
            minimum_blank_width: parts
                .iter()
                .filter(valid_ready)
                .map(|p| p.width)
                .max()
                .unwrap_or(crate::measure::Length::ZERO),
            minimum_blank_length: parts
                .iter()
                .filter(valid_ready)
                .map(|p| p.length)
                .max()
                .unwrap_or(crate::measure::Length::ZERO),
        });
        if let Some(offer) = bulk_offer {
            let price = offer.price_per_board_foot_cents;
            let cost = if extra == 0. {
                Some(0)
            } else {
                price.and_then(|v| checked_money(v as f64 * extra))
            };
            // Physical-placement consumption already has its own replacement valuation above.
            let allocated_rough: f64 = cuts
                .boards
                .iter()
                .filter(|b| b.material_id == material.id)
                .flat_map(|b| &b.placements)
                .map(|p| {
                    p.width.inches() * p.length.inches() * material.rough_thickness.inches() / 144.
                })
                .sum();
            let remaining_consumption = (rough - allocated_rough).max(0.);
            let consumed = if remaining_consumption == 0. {
                Some(0)
            } else {
                price.and_then(|v| checked_money(v as f64 * remaining_consumption))
            };
            allocate(
                project,
                &mut scopes,
                cost,
                &part_weights(project, design, &material.id, Some(cuts)),
            );
            if price.is_none() && extra > 0. {
                e.missing_prices
                    .push(format!("{} bulk hardwood", material.name));
            }
            e.lines.push(PurchaseLine {
                id: format!("bulk-{}", material.id), kind: "bulk_hardwood".into(),
                name: format!("{} {} rough", material.name, material.rough_thickness),
                unit: "board foot estimate".into(), required: target, purchase_quantity: 0,
                existing_quantity: 0, leftover: 0., billed_quantity: extra,
                unit_price_cents: price, purchase_cost_cents: cost, consumed_cost_cents: consumed,
                note: format!("Gross target includes {:.2}% allowance once; {:.3} board ft of selected measured supply credited once; {:.3} board ft new bulk purchase. Volume estimate requires suitable usable widths and lengths; no exact board layout implied.", material.purchase_allowance_percent, supplied, extra),
            });
        } else if extra > 0.000001 {
            let price = project
                .stocks
                .iter()
                .filter(|s| {
                    s.material_id == material.id && !s.existing && s.kind != StockKind::Offcut
                })
                .filter_map(|s| {
                    stock_price(s, material).map(|v| {
                        v / (s.width.inches()
                            * s.length.inches()
                            * material.rough_thickness.max(material.thickness).inches()
                            / 144.)
                    })
                })
                .min_by(f64::total_cmp);
            let cost = price.and_then(|v| checked_money(v * extra));
            allocate(
                project,
                &mut scopes,
                cost,
                &part_weights(project, design, &material.id, None),
            );
            if price.is_none() {
                e.missing_prices
                    .push(format!("{} extra milling/waste reserve", material.name));
            }
            e.lines.push(PurchaseLine{id:format!("allowance-{}",material.id),kind:"estimated_allowance".into(),name:format!("{} additional milling/waste reserve",material.name),unit:"board foot estimate".into(),required:extra,purchase_quantity:0,existing_quantity:0,leftover:extra,billed_quantity:extra,unit_price_cents:price.map(money),purchase_cost_cents:cost,consumed_cost_cents:Some(0),note:"Additional allowance only beyond already selected stock and cutting waste; estimated board feet, not an exact set of boards. Confirm supplier sizes before buying.".into()});
        }
    }
    let mut hardware: BTreeMap<String, Vec<&HardwareUse>> = BTreeMap::new();
    for h in design.hardware.iter().filter(|h| h.ready) {
        hardware.entry(h.hardware_id.clone()).or_default().push(h);
    }
    for (id, uses) in hardware {
        let Some(quantity) = uses.iter().try_fold(0u32, |n, h| n.checked_add(h.quantity)) else {
            e.issues.push(format!("Hardware quantity for {id} exceeds the supported integer range; purchase total is incomplete."));
            continue;
        };
        let Some(h) = project.hardware_item(&id) else {
            e.missing_prices.push(format!("Unknown hardware {id}"));
            e.lines.push(PurchaseLine {
                id,
                kind: "hardware".into(),
                name: "Unknown hardware".into(),
                unit: "configured unit".into(),
                required: quantity as f64,
                purchase_quantity: quantity,
                existing_quantity: 0,
                leftover: 0.,
                billed_quantity: quantity as f64,
                unit_price_cents: None,
                purchase_cost_cents: None,
                consumed_cost_cents: None,
                note: "Missing hardware product".into(),
            });
            continue;
        };
        let package = h.package_quantity.max(1);
        let packages = quantity.div_ceil(package);
        let cost = h.price_cents.and_then(|v| v.checked_mul(packages as i64));
        let consumed = h
            .price_cents
            .and_then(|v| checked_money(v as f64 * quantity as f64 / package as f64));
        if h.price_cents.is_none() {
            e.missing_prices.push(h.name.clone());
        }
        let mut weights = BTreeMap::new();
        for usage in uses {
            if let Some((room, run, _)) = project.cabinet(&usage.cabinet_id) {
                for k in scope_keys(project, &usage.cabinet_id, &run.id, &room.id) {
                    *weights.entry(k).or_default() += usage.quantity as f64;
                }
            }
        }
        allocate(project, &mut scopes, cost, &weights);
        e.lines.push(PurchaseLine{id:h.id.clone(),kind:"hardware".into(),name:h.name.clone(),unit:unit(h.price_unit),required:quantity as f64,purchase_quantity:packages,existing_quantity:0,leftover:(packages*package-quantity) as f64,billed_quantity:packages as f64,unit_price_cents:h.price_cents,purchase_cost_cents:cost,consumed_cost_cents:consumed,note:format!("{package} configured product units per priced package; pair/set products count one use per pair/set. Accessories are separate resolved hardware lines.")});
    }
    let purchase_sum = e
        .lines
        .iter()
        .filter_map(|l| l.purchase_cost_cents)
        .try_fold(0i64, |a, b| a.checked_add(b));
    let consumed_sum = e
        .lines
        .iter()
        .filter_map(|l| l.consumed_cost_cents)
        .try_fold(0i64, |a, b| a.checked_add(b));
    e.known_purchase_cents = purchase_sum.unwrap_or(0);
    e.known_consumed_cents = consumed_sum.unwrap_or(0);
    if purchase_sum.is_none() || consumed_sum.is_none() {
        e.issues.push("Monetary total exceeds supported integer range; subtotal is unavailable (shown as zero).".into());
    }
    e.purchase_total_cents = if incomplete
        || !e.issues.is_empty()
        || e.lines.iter().any(|l| l.purchase_cost_cents.is_none())
    {
        None
    } else {
        Some(e.known_purchase_cents)
    };
    e.consumed_total_cents = if incomplete
        || consumed_sum.is_none()
        || e.lines.iter().any(|l| l.consumed_cost_cents.is_none())
    {
        None
    } else {
        Some(e.known_consumed_cents)
    };
    // Incompleteness follows physical contributors, just like purchase allocation.
    // A project-wide failure must not erase a configured cabinet's known total.
    let mut unresolved = BTreeMap::new();
    for part in &design.parts {
        if !part.ready || cuts.exclusions.iter().any(|e| e.part_id == part.id) {
            add_part_weight(project, part, 1., &mut unresolved);
        }
    }
    for usage in &design.hardware {
        if (!usage.ready || project.hardware_item(&usage.hardware_id).is_none())
            && let Some((room, run, _)) = project.cabinet(&usage.cabinet_id)
        {
            for key in scope_keys(project, &usage.cabinet_id, &run.id, &room.id) {
                unresolved.insert(key, 1.);
            }
        }
    }
    let ownership = crate::scope_ownership::ScopeOwnership::captured(project, design);
    for room in &project.rooms {
        for run in &room.runs {
            for key in scope_keys(project, "", &run.id, &room.id)
                .into_iter()
                .chain(
                    run.cabinets
                        .iter()
                        .flat_map(|c| scope_keys(project, &c.id, &run.id, &room.id)),
                )
            {
                if design.issues.iter().any(|issue| {
                    issue.severity != Severity::Warning
                        && ownership.affects(&issue.entity_id, &key.0, &key.1)
                }) {
                    unresolved.insert(key, 1.);
                }
            }
        }
    }
    allocate(project, &mut scopes, None, &unresolved);
    e.scopes = scopes.into_values().collect();
    e.scopes.push(ScopeCost {
        scope: "project".into(),
        id: project.id.clone(),
        name: project.name.clone(),
        known_purchase_cents: e.known_purchase_cents,
        purchase_total_cents: e.purchase_total_cents,
    });
    e
}
