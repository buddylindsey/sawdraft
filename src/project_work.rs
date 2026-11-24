//! Project-specific supply, production and instruction snapshots, derived from saved facts.
use crate::{
    application::part_fingerprint,
    cutting::CutPlan,
    estimate::{Estimate, PurchaseLine},
    measure::Length,
    model::*,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcurementRow {
    pub id: String,
    pub name: String,
    pub basis: SupplyBasis,
    pub required: f64,
    pub confirmed_available: f64,
    pub pending: f64,
    pub physical_shortage: f64,
    pub to_order: f64,
    pub surplus: f64,
    pub planned_owned_quantity: f64,
    pub purchase_quantity: u32,
    pub purchase_coverage: f64,
    pub purchase_board_feet: f64,
    pub package_size: u32,
    pub unit_price_cents: Option<i64>,
    pub net_cost_cents: Option<i64>,
    pub recorded: bool,
    pub minimum_blank_width: Length,
    pub minimum_blank_length: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcurementSummary {
    pub scope_id: String,
    pub rows: Vec<ProcurementRow>,
    pub known_cost_cents: i64,
    pub total_cost_cents: Option<i64>,
    pub issues: Vec<String>,
}
/// The units of a confirmation are physical sheets/boards, logical hardware uses
/// (a pair remains one use), or rough board feet. Packages are calculated separately.
pub fn requirement_basis(p: &Project, line: &PurchaseLine) -> Option<SupplyBasis> {
    if line.kind == "bulk_hardwood" || line.kind == "estimated_allowance" {
        let id = line
            .id
            .strip_prefix("bulk-")
            .or_else(|| line.id.strip_prefix("allowance-"))?;
        return Some(SupplyBasis::BulkBoardFeet {
            material_id: id.into(),
            rough_thickness: p
                .material(id)?
                .rough_thickness
                .max(p.material(id)?.thickness),
        });
    }
    if line.kind == "hardware" {
        let h = p.hardware_item(&line.id)?;
        return Some(SupplyBasis::Hardware {
            hardware_id: h.id.clone(),
            revision: h.revision,
            unit: if h.price_unit == PriceUnit::Package {
                PriceUnit::Each
            } else {
                h.price_unit
            },
            package_quantity: h.package_quantity,
        });
    }
    let s = p
        .stocks
        .iter()
        .find(|s| s.id == line.id && line.kind == "stock")?;
    let m = p.material(&s.material_id)?;
    Some(if m.kind == MaterialKind::Sheet {
        SupplyBasis::Sheet {
            material_id: m.id.clone(),
            thickness: m.thickness,
            width: s.width,
            length: s.length,
        }
    } else {
        SupplyBasis::Board {
            material_id: m.id.clone(),
            rough_thickness: m.rough_thickness.max(m.thickness),
            width: s.width,
            length: s.length,
        }
    })
}
fn checked_cost(quantity: f64, price: Option<i64>) -> Option<i64> {
    if quantity == 0. {
        return Some(0);
    }
    let value = quantity * price? as f64;
    (value.is_finite() && value >= 0. && value < i64::MAX as f64).then(|| value.round() as i64)
}
/// Records for another scope never become supply here. Catalog stock is a planning
/// input, not a receipt: explicit confirmations replace, rather than add to, owned credit.
pub fn procurement(
    p: &Project,
    _d: &Design,
    _cuts: &CutPlan,
    e: &Estimate,
    scope_id: &str,
) -> ProcurementSummary {
    let mut out = ProcurementSummary {
        scope_id: scope_id.into(),
        rows: vec![],
        known_cost_cents: 0,
        total_cost_cents: Some(0),
        issues: e.issues.clone(),
    };
    for line in &e.lines {
        let Some(basis) = requirement_basis(p, line) else {
            out.issues
                .push(format!("No compatible supply basis for {}", line.name));
            continue;
        };
        // In bulk mode measured owned boards are informational; the gross bulk row
        // already contains their requirement. They cannot create another buy row.
        if line.kind == "stock"
            && p.stocks
                .iter()
                .find(|s| s.id == line.id)
                .is_some_and(|s| p.bulk_hardwood(&s.material_id).is_some())
        {
            continue;
        }
        if let Some(row) = out.rows.iter_mut().find(|r| r.basis == basis) {
            row.required += line.required + f64::from(line.existing_quantity);
            row.planned_owned_quantity += f64::from(line.existing_quantity);
            continue;
        }
        let bulk = matches!(basis, SupplyBasis::BulkBoardFeet { .. });
        let consumption = e.materials.iter().find(|m| match &basis {
            SupplyBasis::BulkBoardFeet { material_id, .. } => m.material_id == *material_id,
            _ => false,
        });
        let planned_owned = if bulk {
            consumption.map_or(0., |m| m.selected_stock_board_feet)
        } else {
            f64::from(line.existing_quantity)
        };
        out.rows.push(ProcurementRow {
            id: line.id.clone(),
            name: line.name.clone(),
            basis,
            required: line.required
                + if bulk {
                    0.
                } else {
                    f64::from(line.existing_quantity)
                },
            confirmed_available: 0.,
            pending: 0.,
            physical_shortage: 0.,
            to_order: 0.,
            surplus: 0.,
            planned_owned_quantity: planned_owned,
            purchase_quantity: 0,
            purchase_coverage: 0.,
            purchase_board_feet: 0.,
            package_size: 1,
            unit_price_cents: line.unit_price_cents,
            net_cost_cents: None,
            recorded: false,
            minimum_blank_width: consumption.map_or(Length::ZERO, |m| m.minimum_blank_width),
            minimum_blank_length: consumption.map_or(Length::ZERO, |m| m.minimum_blank_length),
        });
    }
    for row in &mut out.rows {
        let records: Vec<_> = p
            .material_records
            .iter()
            .filter(|r| r.scope_id == scope_id && r.basis == row.basis)
            .collect();
        row.recorded = !records.is_empty();
        if records.len() > 1 {
            out.issues
                .push(format!("Duplicate supply confirmations for {}", row.name));
        }
        // Validation permits one authoritative snapshot per basis and scope.
        if let Some(record) = records.first() {
            row.confirmed_available = record.available_quantity + record.received_quantity;
            row.pending = (record.ordered_quantity - record.received_quantity).max(0.);
        }
        row.physical_shortage = (row.required - row.confirmed_available).max(0.);
        row.to_order = (row.physical_shortage - row.pending).max(0.);
        row.surplus = (row.confirmed_available + row.pending - row.required).max(0.);
        row.net_cost_cents = match &row.basis {
            SupplyBasis::BulkBoardFeet { .. } => checked_cost(row.to_order, row.unit_price_cents),
            SupplyBasis::Hardware {
                hardware_id,
                package_quantity,
                ..
            } => {
                let q = package_quantity.max(&1);
                row.purchase_quantity = (row.to_order / f64::from(*q)).ceil() as u32;
                checked_cost(
                    f64::from(row.purchase_quantity),
                    p.hardware_item(hardware_id).and_then(|h| h.price_cents),
                )
            }
            _ => {
                let s = p.stocks.iter().find(|s| s.id == row.id);
                s.and_then(|s| {
                    p.material(&s.material_id).map(|m| {
                        let buy = crate::stock_cost::purchase(s, m, row.to_order.ceil() as u32);
                        row.purchase_quantity = buy.purchase_quantity;
                        buy.purchase_cost_cents
                    })
                })
                .flatten()
            }
        };
        match &row.basis {
            SupplyBasis::BulkBoardFeet { .. } => {
                row.purchase_coverage = row.to_order;
            }
            SupplyBasis::Hardware {
                package_quantity, ..
            } => {
                row.package_size = *package_quantity;
                row.purchase_coverage =
                    f64::from(row.purchase_quantity) * f64::from(*package_quantity);
            }
            _ => {
                if let Some(stock) = p.stocks.iter().find(|s| s.id == row.id)
                    && let Some(material) = p.material(&stock.material_id)
                {
                    let buying =
                        crate::stock_cost::purchase(stock, material, row.to_order.ceil() as u32);
                    row.purchase_coverage = buying.physical_pieces as f64;
                    row.package_size = if matches!(
                        stock.price_unit,
                        PriceUnit::BoardFoot | PriceUnit::LinearFoot
                    ) {
                        1
                    } else {
                        stock.package_quantity
                    };
                }
            }
        }
        row.purchase_board_feet = match &row.basis {
            SupplyBasis::BulkBoardFeet { .. } => row.purchase_coverage,
            SupplyBasis::Board {
                material_id,
                rough_thickness,
                width,
                length,
            } if p
                .material(material_id)
                .is_some_and(|m| m.kind == MaterialKind::Hardwood) =>
            {
                row.purchase_coverage * rough_thickness.inches() * width.inches() * length.inches()
                    / 144.
            }
            _ => 0.,
        };
        if let Some(cost) = row.net_cost_cents {
            if let Some(sum) = out.known_cost_cents.checked_add(cost) {
                out.known_cost_cents = sum;
            } else {
                out.issues
                    .push("Remaining purchase cost exceeds the supported range".into());
            }
        }
    }
    // Historical snapshots remain inspectable even when changed material/product
    // requirements make them incompatible; they never reduce current demand.
    for record in p.material_records.iter().filter(|r| r.scope_id == scope_id) {
        if !out.rows.iter().any(|r| r.basis == record.basis) {
            out.issues.push(format!("Confirmation {} does not match a current requirement; retained as historical supply",record.id));
        }
    }
    if e.purchase_total_cents.is_none() && !e.issues.is_empty()
        || !out.issues.is_empty()
        || out.rows.iter().any(|r| r.net_cost_cents.is_none())
    {
        out.total_cost_cents = None;
    } else {
        out.total_cost_cents = Some(out.known_cost_cents);
    }
    out
}
fn hash(bytes: &[u8]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
/// A receipt, recorded cut, or verification refresh must not stale design drawings.
pub fn source_basis(p: &Project) -> String {
    let mut value = serde_json::to_value(p).expect("serializable project");
    let obj = value.as_object_mut().expect("project object");
    for field in [
        "revision",
        "progress",
        "build_history",
        "material_records",
        "workshop_handoff",
    ] {
        obj.remove(field);
    }
    if let Some(clearances) = obj
        .get_mut("operating_clearances")
        .and_then(|v| v.as_array_mut())
    {
        for c in clearances {
            if let Some(o) = c.as_object_mut() {
                o.remove("verified_input_basis");
            }
        }
    }
    hash(&serde_json::to_vec(&value).expect("serializable design basis"))
}
pub fn requirements_basis(d: &Design) -> String {
    hash(&serde_json::to_vec(&(&d.parts, &d.hardware)).expect("serializable requirements"))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HandoffChange {
    pub part_id: String,
    pub cabinet_id: String,
    pub name: String,
    pub before: Option<Part>,
    pub after: Option<Part>,
    pub cut_quantity: u32,
    pub assembled_quantity: u32,
}
pub fn handoff_changes(p: &Project, d: &Design) -> Vec<HandoffChange> {
    let Some(h) = &p.workshop_handoff else {
        return vec![];
    };
    let ids: BTreeSet<_> = h
        .parts
        .iter()
        .chain(&d.parts)
        .map(|p| p.id.clone())
        .collect();
    ids.into_iter()
        .filter_map(|id| {
            let before = h.parts.iter().find(|p| p.id == id);
            let after = d.parts.iter().find(|p| p.id == id);
            if before.map(part_fingerprint) == after.map(part_fingerprint) {
                return None;
            }
            let part = after.or(before)?;
            let (cut, assembled) = p
                .progress
                .get(&id)
                .map_or((0, 0), |r| r.quantities(part.quantity));
            Some(HandoffChange {
                part_id: id,
                cabinet_id: part.cabinet_id.clone(),
                name: part.name.clone(),
                before: before.cloned(),
                after: after.cloned(),
                cut_quantity: cut,
                assembled_quantity: assembled,
            })
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProductionState {
    NotStarted,
    Partial,
    Cut,
    Assembled,
    NeedsAttention,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CabinetProduction {
    pub cabinet_id: String,
    pub name: String,
    pub required_quantity: u64,
    pub cut_quantity: u64,
    pub assembled_quantity: u64,
    pub changed_started_parts: u64,
    pub unresolved_parts: u64,
    pub state: ProductionState,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProductionSummary {
    pub cabinets: Vec<CabinetProduction>,
    pub required_parts: u64,
    pub cut_parts: u64,
    pub assembled_parts: u64,
    pub changed_started_parts: u64,
}
pub fn production_summary(p: &Project, d: &Design) -> ProductionSummary {
    let mut out = ProductionSummary {
        cabinets: vec![],
        required_parts: 0,
        cut_parts: 0,
        assembled_parts: 0,
        changed_started_parts: 0,
    };
    for part in &d.parts {
        out.required_parts += u64::from(part.quantity);
        let (cut, assembled) = p
            .progress
            .get(&part.id)
            .filter(|r| r.fingerprint == part_fingerprint(part))
            .map_or((0, 0), |r| r.quantities(part.quantity));
        out.cut_parts += u64::from(cut.min(part.quantity));
        out.assembled_parts += u64::from(assembled.min(part.quantity));
    }
    for (id, r) in &p.progress {
        if r.quantities(0).0 > 0
            && d.parts
                .iter()
                .find(|p| p.id == *id)
                .is_none_or(|p| r.fingerprint != part_fingerprint(p))
        {
            out.changed_started_parts += 1;
        }
    }
    for cab in p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
    {
        let mut row = CabinetProduction {
            cabinet_id: cab.id.clone(),
            name: cab.name.clone(),
            required_quantity: 0,
            cut_quantity: 0,
            assembled_quantity: 0,
            changed_started_parts: 0,
            unresolved_parts: 0,
            state: ProductionState::NotStarted,
        };
        for part in d
            .parts
            .iter()
            .filter(|x| x.cabinet_id == cab.id || x.shared_with.contains(&cab.id))
        {
            row.required_quantity += u64::from(part.quantity);
            if !part.ready {
                row.unresolved_parts += u64::from(part.quantity);
            }
            if let Some(r) = p.progress.get(&part.id) {
                let (cut, assembled) = r.quantities(part.quantity);
                if r.fingerprint == part_fingerprint(part) {
                    row.cut_quantity += u64::from(cut.min(part.quantity));
                    row.assembled_quantity += u64::from(assembled.min(part.quantity));
                } else if cut > 0 {
                    row.changed_started_parts += 1;
                }
            }
        }
        for (id, r) in &p.progress {
            if !d.parts.iter().any(|part| part.id == *id)
                && r.original.as_ref().is_some_and(|part| {
                    part.cabinet_id == cab.id || part.shared_with.contains(&cab.id)
                })
                && r.quantities(0).0 > 0
            {
                row.changed_started_parts += 1;
            }
        }
        row.state = if row.required_quantity == 0
            || row.changed_started_parts > 0
            || row.unresolved_parts > 0
        {
            ProductionState::NeedsAttention
        } else if row.assembled_quantity == row.required_quantity {
            ProductionState::Assembled
        } else if row.cut_quantity == row.required_quantity {
            ProductionState::Cut
        } else if row.cut_quantity > 0 {
            ProductionState::Partial
        } else {
            ProductionState::NotStarted
        };
        out.cabinets.push(row);
    }
    out
}

/// Status-only revisions do not stale a handoff, but source or requirement changes do.
pub fn handoff_is_current(p: &Project, d: &Design) -> bool {
    p.workshop_handoff.as_ref().is_some_and(|h| {
        h.source_basis == source_basis(p) && h.requirement_basis == requirements_basis(d)
    })
}

/// Unit of confirmed supply and installed coverage, distinct from priced packages.
pub fn supply_unit(basis: &SupplyBasis) -> &'static str {
    match basis {
        SupplyBasis::BulkBoardFeet { .. } => "board ft",
        SupplyBasis::Sheet { .. } => "sheets",
        SupplyBasis::Board { .. } => "boards",
        SupplyBasis::Hardware {
            unit: PriceUnit::Pair,
            ..
        } => "pairs",
        SupplyBasis::Hardware {
            unit: PriceUnit::Set,
            ..
        } => "sets",
        SupplyBasis::Hardware { .. } => "configured units",
    }
}

/// A purchasable quantity after whole-package rounding, shared by screen and paper.
pub fn purchase_instruction(row: &ProcurementRow) -> String {
    if matches!(row.basis, SupplyBasis::BulkBoardFeet { .. }) {
        return format!("Buy {:.2} board ft", row.purchase_coverage);
    }
    let unit = supply_unit(&row.basis);
    if row.package_size > 1 {
        if matches!(row.basis, SupplyBasis::Hardware { .. }) {
            format!(
                "Buy {} packages · {} {unit} per package · {:.0} {unit} total ({:.0} spare)",
                row.purchase_quantity,
                row.package_size,
                row.purchase_coverage,
                (row.purchase_coverage - row.to_order).max(0.)
            )
        } else {
            format!(
                "Buy {:.0} {unit} · {} package(s) × {} ({:.0} spare)",
                row.purchase_coverage,
                row.purchase_quantity,
                row.package_size,
                (row.purchase_coverage - row.to_order).max(0.)
            )
        }
    } else {
        format!("Buy {:.0} {unit}", row.purchase_coverage)
    }
}

/// Human-readable production state, shared by persona summaries.
pub fn production_label(state: ProductionState) -> &'static str {
    match state {
        ProductionState::NotStarted => "Not started",
        ProductionState::Partial => "Partly built",
        ProductionState::Cut => "Cut",
        ProductionState::Assembled => "Assembled",
        ProductionState::NeedsAttention => "Needs review",
    }
}
