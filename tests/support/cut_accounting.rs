//! Independent demand oracle: never derive expected sizes/counts from placements.
use sawdraft::{cutting::CutPlan, measure::Length, model::*};
use std::collections::{BTreeMap, BTreeSet};

pub fn reconcile(p: &Project, d: &Design, plan: &CutPlan) -> Result<(), String> {
    macro_rules! require {
        ($condition:expr, $message:expr) => {
            if !$condition {
                return Err($message.into());
            }
        };
    }
    require!(
        plan.project_id == p.id && plan.revision == p.revision,
        "wrong source revision"
    );
    let source: BTreeMap<_, _> = d.parts.iter().map(|v| (v.id.as_str(), v)).collect();
    require!(
        source.len() == d.parts.len(),
        "duplicate source part identity"
    );
    let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
    let mut instances = BTreeSet::new();
    let mut stock_ids = BTreeSet::new();
    let mut stock_counts = BTreeMap::new();
    for (is_sheet, stock) in plan
        .sheets
        .iter()
        .map(|s| (true, s))
        .chain(plan.boards.iter().map(|s| (false, s)))
    {
        require!(
            stock_ids.insert(&stock.id),
            "duplicate physical stock identity"
        );
        let catalog = p
            .stocks
            .iter()
            .find(|s| s.id == stock.stock_id)
            .ok_or("unknown stock")?;
        let material = p
            .material(&stock.material_id)
            .ok_or("unknown stock material")?;
        require!(
            stock.material_id == catalog.material_id,
            "stock material mismatch"
        );
        require!(
            (stock.width, stock.length) == (catalog.width, catalog.length),
            "stock dimensions mismatch"
        );
        require!(
            is_sheet == (material.kind == MaterialKind::Sheet),
            "wrong stock category"
        );
        let expected_thickness = if is_sheet {
            material.thickness
        } else {
            material.rough_thickness.max(material.thickness)
        };
        require!(
            stock.thickness == expected_thickness,
            "stock thickness mismatch"
        );
        require!(
            stock.existing == (catalog.existing || catalog.kind == StockKind::Offcut),
            "wrong existing-stock status"
        );
        require!(
            catalog.kind != StockKind::Offcut || p.cutting.use_offcuts,
            "disabled offcut used"
        );
        let used = stock_counts.entry(&catalog.id).or_insert(0u32);
        *used += 1;
        require!(
            catalog.available.is_none_or(|limit| *used <= limit),
            "stock limit exceeded"
        );
        require!(
            catalog.kind != StockKind::Offcut || *used == 1,
            "physical offcut reused"
        );
        let trim = if is_sheet {
            p.cutting.trim
        } else {
            p.cutting.lumber_trim
        };
        for (i, item) in stock.placements.iter().enumerate() {
            let part = source
                .get(item.part_id.as_str())
                .ok_or("unexpected mapped part")?;
            require!(part.ready, "provisional part released for cutting");
            require!(
                item.instance > 0 && item.instance <= part.quantity,
                "instance outside source quantity"
            );
            require!(
                instances.insert((&item.part_id, item.instance)),
                "duplicate mapped instance"
            );
            require!(
                part.material_id == stock.material_id,
                "part material mismatch"
            );
            require!(
                if is_sheet {
                    part.thickness == stock.thickness
                } else {
                    part.thickness <= stock.thickness
                },
                "part thickness mismatch"
            );
            require!(
                !item.rotated || (part.allow_rotation && part.grain == Grain::Any),
                "grain/rotation violation"
            );
            let expected = if item.rotated {
                (part.length, part.width)
            } else {
                (part.width, part.length)
            };
            require!(
                (item.width, item.length) == expected,
                "raw part dimensions mismatch"
            );
            require!(
                item.width > Length::ZERO && item.length > Length::ZERO,
                "nonpositive blank"
            );
            require!(
                item.x >= trim
                    && item.y >= trim
                    && item.x + item.width <= stock.width - trim
                    && item.y + item.length <= stock.length - trim,
                "blank outside usable stock"
            );
            require!(
                item.width <= p.cutting.max_panel_width
                    && item.length <= p.cutting.max_panel_length,
                "panel limit exceeded"
            );
            for other in &stock.placements[..i] {
                require!(
                    item.x + item.width <= other.x
                        || other.x + other.width <= item.x
                        || item.y + item.length <= other.y
                        || other.y + other.length <= item.y,
                    "overlapping blanks"
                );
            }
            *counts.entry(item.part_id.as_str()).or_default() += 1;
        }
    }
    for scheduled in &plan.schedule_only {
        let part = source
            .get(scheduled.part_id.as_str())
            .ok_or("unexpected scheduled part")?;
        require!(
            part.ready
                && p.material(&part.material_id)
                    .is_some_and(|m| m.kind == MaterialKind::Hardwood),
            "invalid scheduled part"
        );
        require!(
            p.hardwood_purchasing
                .get(&part.material_id)
                .is_some_and(|offer| offer.mode == HardwoodMode::BulkBoardFeet),
            "non-bulk part scheduled without stock"
        );
        require!(
            scheduled.quantity > 0 && !scheduled.reason.is_empty(),
            "empty schedule entry"
        );
        *counts.entry(&scheduled.part_id).or_default() += u64::from(scheduled.quantity);
    }
    for excluded in &plan.exclusions {
        require!(
            source.contains_key(excluded.part_id.as_str()),
            "unexpected excluded part"
        );
        require!(!excluded.reason.is_empty(), "unexplained exclusion");
        *counts.entry(&excluded.part_id).or_default() += u64::from(excluded.quantity);
    }
    for (id, part) in source {
        require!(
            counts.get(id).copied().unwrap_or(0) == u64::from(part.quantity),
            format!("unreconciled source quantity: {id}")
        );
    }
    Ok(())
}
