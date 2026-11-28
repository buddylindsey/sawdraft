//! Human workshop summaries derived from allocated and schedule-only blanks and rounded purchases.
//! No persistent design state or purchase rounding is introduced here.
use crate::{
    cutting::{CutPlan, StockPlan},
    estimate::{Estimate, PurchaseLine},
    measure::Length,
    model::*,
};
use std::collections::{BTreeMap, BTreeSet};

pub struct StockPurchase<'a> {
    pub stock: &'a Stock,
    pub line: &'a PurchaseLine,
    pub purchased_pieces: u64,
    pub allocated_new_pieces: u64,
    pub existing_pieces: u64,
}
pub struct StockGroup<'a> {
    pub material: &'a Material,
    pub thickness: Length,
    pub width: Length,
    pub length: Length,
    pub purchases: Vec<StockPurchase<'a>>,
    pub purchased_pieces: u64,
    pub allocated_new_pieces: u64,
    pub existing_pieces: u64,
    pub purchased_board_feet: f64,
    pub existing_board_feet: f64,
}
pub struct BlankMember<'a> {
    pub part: &'a Part,
    pub quantity: u32,
    pub plan_ids: Vec<String>,
    pub allocated_quantity: u32,
    pub schedule_only_quantity: u32,
}
pub struct BlankBatch<'a> {
    pub width: Length,
    pub length: Length,
    pub finished_width: Length,
    pub finished_length: Length,
    pub finished_thickness: Length,
    pub grain: Grain,
    pub allow_rotation: bool,
    pub quantity: u64,
    pub members: Vec<BlankMember<'a>>,
}
pub struct BlankGroup<'a> {
    pub material: &'a Material,
    pub thickness: Length,
    pub batches: Vec<BlankBatch<'a>>,
}
pub struct StockBatch<'a> {
    pub material: &'a Material,
    pub thickness: Length,
    pub width: Length,
    pub length: Length,
    pub plans: Vec<&'a StockPlan>,
}
pub struct Uncut<'a> {
    pub part: &'a Part,
    pub quantity: u32,
    pub reason: String,
}
pub struct HardwoodUsage<'a> {
    pub material: &'a Material,
    pub demand: &'a crate::estimate::MaterialConsumption,
    pub new_selected_board_feet: f64,
    pub new_purchased_board_feet: f64,
    pub existing_board_feet: f64,
    pub reserve_board_feet: f64,
}
pub struct WorkshopSummary<'a> {
    pub sheet_goods: Vec<StockGroup<'a>>,
    pub hardwood_usage: Vec<HardwoodUsage<'a>>,
    pub hardwood: Vec<StockGroup<'a>>,
    pub hardware: Vec<&'a PurchaseLine>,
    pub reserves: Vec<&'a PurchaseLine>,
    pub bulk_hardwood: Vec<&'a PurchaseLine>,
    pub blank_groups: Vec<BlankGroup<'a>>,
    pub stock_batches: Vec<StockBatch<'a>>,
    pub uncut: Vec<Uncut<'a>>,
    pub total_new_sheets: u64,
    pub total_existing_sheets: u64,
    pub total_new_boards: u64,
    pub new_hardwood_board_feet: f64,
    pub existing_hardwood_board_feet: f64,
    pub reserve_board_feet: f64,
    pub allocated_blanks: u64,
    pub unallocated_blanks: u64,
    pub scheduled_blanks: u64,
    pub schedule_only_blanks: u64,
}
fn grain_key(grain: Grain) -> u8 {
    match grain {
        Grain::Any => 0,
        Grain::AlongLength => 1,
    }
}
pub fn grain_label(grain: Grain, allow_rotation: bool) -> &'static str {
    match grain {
        Grain::AlongLength => "Grain along length; no rotation",
        Grain::Any if allow_rotation => "Any grain; rotation allowed",
        Grain::Any => "Keep stated orientation",
    }
}
pub fn cabinet_name<'a>(p: &'a Project, part: &'a Part) -> &'a str {
    p.cabinet(&part.cabinet_id)
        .map(|(_, _, c)| c.name.as_str())
        .unwrap_or("Run component")
}
pub fn summarize<'a>(
    p: &'a Project,
    d: &'a Design,
    cuts: &'a CutPlan,
    e: &'a Estimate,
) -> WorkshopSummary<'a> {
    let mut groups = BTreeMap::new();
    for line in &e.lines {
        let Some(stock) = p
            .stocks
            .iter()
            .find(|s| s.id == line.id && line.kind == "stock")
        else {
            continue;
        };
        let Some(material) = p.material(&stock.material_id) else {
            continue;
        };
        let thickness = if material.kind == MaterialKind::Hardwood {
            material.rough_thickness.max(material.thickness)
        } else {
            material.thickness
        };
        // The estimate is authoritative for rounded purchases. Never round contributing parts again.
        let packaged = matches!(
            stock.price_unit,
            PriceUnit::Each | PriceUnit::Pair | PriceUnit::Set | PriceUnit::Package
        );
        let purchased_pieces = u64::from(line.purchase_quantity)
            * if packaged {
                u64::from(stock.package_quantity.max(1))
            } else {
                1
            };
        let plans: Vec<_> = cuts
            .sheets
            .iter()
            .chain(&cuts.boards)
            .filter(|s| s.stock_id == stock.id)
            .collect();
        let allocated_new_pieces = plans.iter().filter(|s| !s.existing).count() as u64;
        let existing_pieces = plans.iter().filter(|s| s.existing).count() as u64;
        let key = (material.id.clone(), thickness, stock.width, stock.length);
        let group = groups.entry(key).or_insert_with(|| StockGroup {
            material,
            thickness,
            width: stock.width,
            length: stock.length,
            purchases: vec![],
            purchased_pieces: 0,
            allocated_new_pieces: 0,
            existing_pieces: 0,
            purchased_board_feet: 0.,
            existing_board_feet: 0.,
        });
        group.purchased_pieces += purchased_pieces;
        group.allocated_new_pieces += allocated_new_pieces;
        group.existing_pieces += existing_pieces;
        if material.kind == MaterialKind::Hardwood {
            let volume = stock.width.inches() * stock.length.inches() * thickness.inches() / 144.;
            group.purchased_board_feet += volume * purchased_pieces as f64;
            group.existing_board_feet += volume * existing_pieces as f64;
        }
        group.purchases.push(StockPurchase {
            stock,
            line,
            purchased_pieces,
            allocated_new_pieces,
            existing_pieces,
        });
    }
    let mut result = WorkshopSummary {
        sheet_goods: vec![],
        hardwood_usage: vec![],
        hardwood: vec![],
        hardware: e.lines.iter().filter(|l| l.kind == "hardware").collect(),
        reserves: e
            .lines
            .iter()
            .filter(|l| l.kind == "estimated_allowance")
            .collect(),
        bulk_hardwood: e
            .lines
            .iter()
            .filter(|l| l.kind == "bulk_hardwood")
            .collect(),
        blank_groups: vec![],
        stock_batches: vec![],
        uncut: vec![],
        total_new_sheets: 0,
        total_existing_sheets: 0,
        total_new_boards: 0,
        new_hardwood_board_feet: 0.,
        existing_hardwood_board_feet: 0.,
        reserve_board_feet: 0.,
        allocated_blanks: 0,
        unallocated_blanks: 0,
        scheduled_blanks: 0,
        schedule_only_blanks: 0,
    };
    for group in groups.into_values() {
        if group.material.kind == MaterialKind::Sheet {
            result.total_new_sheets += group.purchased_pieces;
            result.total_existing_sheets += group.existing_pieces;
            result.sheet_goods.push(group);
        } else {
            result.total_new_boards += group.purchased_pieces;
            result.new_hardwood_board_feet += group.purchased_board_feet;
            result.existing_hardwood_board_feet += group.existing_board_feet;
            result.hardwood.push(group);
        }
    }
    result.new_hardwood_board_feet += result
        .bulk_hardwood
        .iter()
        .map(|l| l.billed_quantity)
        .sum::<f64>();
    let reserve = result
        .reserves
        .iter()
        .map(|l| l.billed_quantity)
        .sum::<f64>();
    result.reserve_board_feet = if reserve > 0. { reserve } else { 0. };
    let mut stock_groups = BTreeMap::new();
    let mut allocations: BTreeMap<&str, (BTreeSet<u32>, BTreeSet<String>)> = BTreeMap::new();
    for plan in cuts.sheets.iter().chain(&cuts.boards) {
        if let Some(material) = p.material(&plan.material_id) {
            stock_groups
                .entry((material.id.clone(), plan.thickness, plan.width, plan.length))
                .or_insert_with(|| StockBatch {
                    material,
                    thickness: plan.thickness,
                    width: plan.width,
                    length: plan.length,
                    plans: vec![],
                })
                .plans
                .push(plan);
        }
        for placement in &plan.placements {
            let (instances, ids) = allocations.entry(&placement.part_id).or_default();
            instances.insert(placement.instance);
            ids.insert(plan.id.clone());
        }
    }
    result.stock_batches = stock_groups.into_values().collect();
    let mut blank_groups: BTreeMap<_, BlankGroup<'a>> = BTreeMap::new();
    for part in &d.parts {
        let (allocated_quantity, ids) = allocations
            .get(part.id.as_str())
            .map(|(instances, ids)| {
                (
                    instances.len().min(part.quantity as usize) as u32,
                    ids.iter().cloned().collect(),
                )
            })
            .unwrap_or_default();
        result.allocated_blanks += u64::from(allocated_quantity);
        let schedule_only = cuts
            .schedule_only
            .iter()
            .filter(|s| s.part_id == part.id)
            .map(|s| s.quantity)
            .sum::<u32>()
            .min(part.quantity - allocated_quantity);
        result.schedule_only_blanks += u64::from(schedule_only);
        let quantity = allocated_quantity + schedule_only;
        result.scheduled_blanks += u64::from(quantity);
        let unallocated = part.quantity - quantity;
        if unallocated > 0 {
            let reasons: BTreeSet<_> = cuts
                .exclusions
                .iter()
                .filter(|x| x.part_id == part.id)
                .map(|x| x.reason.as_str())
                .collect();
            result.uncut.push(Uncut {
                part,
                quantity: unallocated,
                reason: if reasons.is_empty() {
                    if !part.ready {
                        "Provisional construction; not released for cutting".into()
                    } else {
                        "Not allocated to stock; review cutting plan".into()
                    }
                } else {
                    reasons.into_iter().collect::<Vec<_>>().join("; ")
                },
            });
            result.unallocated_blanks += u64::from(unallocated);
        }
        if quantity == 0 {
            continue;
        }
        let Some(material) = p.material(&part.material_id) else {
            continue;
        };
        let group = blank_groups
            .entry((material.id.clone(), part.thickness))
            .or_insert_with(|| BlankGroup {
                material,
                thickness: part.thickness,
                batches: vec![],
            });
        if let Some(batch) = group.batches.iter_mut().find(|b| {
            b.width == part.width
                && b.length == part.length
                && b.finished_width == part.finished_width
                && b.finished_length == part.finished_length
                && b.finished_thickness == part.assembled_thickness()
                && b.grain == part.grain
                && b.allow_rotation == part.allow_rotation
                && b.members
                    .first()
                    .is_some_and(|m| m.part.machining == part.machining)
        }) {
            batch.quantity += u64::from(quantity);
            batch.members.push(BlankMember {
                part,
                quantity,
                plan_ids: ids,
                allocated_quantity,
                schedule_only_quantity: schedule_only,
            });
        } else {
            group.batches.push(BlankBatch {
                width: part.width,
                length: part.length,
                finished_width: part.finished_width,
                finished_length: part.finished_length,
                finished_thickness: part.assembled_thickness(),
                grain: part.grain,
                allow_rotation: part.allow_rotation,
                quantity: u64::from(quantity),
                members: vec![BlankMember {
                    part,
                    quantity,
                    plan_ids: ids,
                    allocated_quantity,
                    schedule_only_quantity: schedule_only,
                }],
            });
        }
    }
    result.blank_groups = blank_groups.into_values().collect();
    for group in &mut result.blank_groups {
        group.batches.sort_by(|a, b| {
            a.width
                .cmp(&b.width)
                .then(b.length.cmp(&a.length))
                .then(a.finished_width.cmp(&b.finished_width))
                .then(a.finished_length.cmp(&b.finished_length))
                .then(grain_key(a.grain).cmp(&grain_key(b.grain)))
                .then(a.allow_rotation.cmp(&b.allow_rotation))
        });
        for batch in &mut group.batches {
            batch.members.sort_by_key(|m| &m.part.id);
        }
    }
    for groups in [&mut result.sheet_goods, &mut result.hardwood] {
        groups.sort_by(|a, b| {
            a.material
                .name
                .cmp(&b.material.name)
                .then(a.thickness.cmp(&b.thickness))
                .then(a.width.cmp(&b.width))
                .then(a.length.cmp(&b.length))
                .then(a.material.id.cmp(&b.material.id))
        });
    }
    result.blank_groups.sort_by(|a, b| {
        a.material
            .name
            .cmp(&b.material.name)
            .then(a.thickness.cmp(&b.thickness))
            .then(a.material.id.cmp(&b.material.id))
    });
    result.stock_batches.sort_by(|a, b| {
        a.material
            .name
            .cmp(&b.material.name)
            .then(a.thickness.cmp(&b.thickness))
            .then(a.width.cmp(&b.width))
            .then(a.length.cmp(&b.length))
            .then(a.material.id.cmp(&b.material.id))
    });
    for demand in &e.materials {
        let Some(material) = p
            .material(&demand.material_id)
            .filter(|m| m.kind == MaterialKind::Hardwood)
        else {
            continue;
        };
        let groups: Vec<_> = result
            .hardwood
            .iter()
            .filter(|g| g.material.id == material.id)
            .collect();
        let new_selected_board_feet = groups
            .iter()
            .map(|g| {
                g.allocated_new_pieces as f64
                    * g.width.inches()
                    * g.length.inches()
                    * g.thickness.inches()
                    / 144.
            })
            .sum::<f64>()
            .max(0.)
            .abs();
        let new_purchased_board_feet = groups
            .iter()
            .map(|g| g.purchased_board_feet)
            .sum::<f64>()
            .max(0.)
            .abs();
        let existing_board_feet = groups
            .iter()
            .map(|g| g.existing_board_feet)
            .sum::<f64>()
            .max(0.)
            .abs();
        let bulk = result
            .bulk_hardwood
            .iter()
            .find(|l| l.id == format!("bulk-{}", material.id));
        let new_purchased_board_feet =
            new_purchased_board_feet + bulk.map_or(0., |l| l.billed_quantity);
        let extra = if bulk.is_some() {
            0.
        } else {
            demand.estimated_purchase_board_feet - new_purchased_board_feet - existing_board_feet
        };
        result.hardwood_usage.push(HardwoodUsage {
            material,
            demand,
            new_selected_board_feet,
            new_purchased_board_feet,
            existing_board_feet,
            reserve_board_feet: if extra > 0.000001 { extra } else { 0. },
        });
    }
    result
}

use crate::estimate;
fn noun(count: u32, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}
fn stock_noun(kind: StockKind, count: u32) -> String {
    match kind {
        StockKind::Sheet => noun(count, "sheet", "sheets"),
        StockKind::Board => noun(count, "board", "boards"),
        StockKind::Offcut => noun(count, "offcut", "offcuts"),
    }
}
fn hardware_unit(h: &Hardware, count: u32) -> String {
    match h.price_unit {
        PriceUnit::Pair => noun(count, "pair", "pairs"),
        PriceUnit::Set => noun(count, "set", "sets"),
        _ => match h.kind {
            HardwareKind::Hinge => noun(count, "hinge", "hinges"),
            HardwareKind::Pull => noun(count, "pull", "pulls"),
            HardwareKind::Knob => noun(count, "knob", "knobs"),
            HardwareKind::ShelfPin => noun(count, "pin", "pins"),
            HardwareKind::Mounting => noun(count, "fastener", "fasteners"),
            _ => noun(count, "unit", "units"),
        },
    }
}
pub fn buy_label(p: &Project, line: &estimate::PurchaseLine) -> String {
    if let Some(s) = p.stocks.iter().find(|s| s.id == line.id) {
        let packaged = matches!(
            s.price_unit,
            PriceUnit::Each | PriceUnit::Pair | PriceUnit::Set | PriceUnit::Package
        );
        let physical = if packaged {
            u64::from(line.purchase_quantity) * u64::from(s.package_quantity.max(1))
        } else {
            u64::from(line.purchase_quantity)
        };
        let quantity = match s.kind {
            StockKind::Sheet => {
                if physical == 1 {
                    "sheet"
                } else {
                    "sheets"
                }
            }
            StockKind::Board => {
                if physical == 1 {
                    "board"
                } else {
                    "boards"
                }
            }
            StockKind::Offcut => {
                if physical == 1 {
                    "offcut"
                } else {
                    "offcuts"
                }
            }
        };
        let package = if packaged && s.package_quantity > 1 {
            format!(
                " · {} of {} each",
                noun(line.purchase_quantity, "package", "packages"),
                stock_noun(s.kind, s.package_quantity)
            )
        } else {
            String::new()
        };
        return format!("Buy {physical} {quantity} — {}{package}", line.name);
    }
    if let Some(h) = p.hardware_item(&line.id) {
        let quantity = if h.package_quantity > 1 || h.price_unit == PriceUnit::Package {
            format!(
                "{} · {} per package",
                noun(line.purchase_quantity, "package", "packages"),
                hardware_unit(h, h.package_quantity.max(1))
            )
        } else {
            hardware_unit(h, line.purchase_quantity)
        };
        return format!("Buy {quantity} — {}", line.name);
    }
    if line.kind == "bulk_hardwood" {
        return format!(
            "Buy {:.2} board ft — {} (estimate)",
            line.billed_quantity, line.name
        );
    }
    if line.kind == "estimated_allowance" {
        return format!(
            "Allow {:.2} board ft — {} (estimate)",
            line.billed_quantity, line.name
        );
    }
    format!(
        "Buy {} — {}",
        noun(line.purchase_quantity, "unit", "units"),
        line.name
    )
}
pub fn line_detail(p: &Project, line: &estimate::PurchaseLine) -> String {
    if line.kind == "bulk_hardwood" {
        return line.note.clone();
    }
    if let Some(h) = p.hardware_item(&line.id) {
        return format!(
            "Required installed: {} · package surplus: {}",
            hardware_unit(h, line.required as u32),
            hardware_unit(h, line.leftover as u32)
        );
    }
    if let Some(s) = p.stocks.iter().find(|s| s.id == line.id) {
        return format!(
            "New stock needed: {} · existing stock allocated: {} · reusable remnants: {:.2} sq ft",
            stock_noun(s.kind, line.required as u32),
            stock_noun(s.kind, line.existing_quantity),
            line.leftover
        );
    }
    format!(
        "Additional milling reserve: {:.2} board ft (estimated, not an exact board count)",
        line.required
    )
}
