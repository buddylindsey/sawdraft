//! Illustrated buying list using the same procurement facts as the native app.
use super::*;
use crate::project_work::ProcurementRow;
use std::fmt::Write;

fn icon(c: &mut String, tile: usize, x: f64, y: f64, size: f64) {
    // White-composited 48px thumbnails of the existing app atlas. Available in
    // headless builds without introducing a raster decoder dependency.
    let data = include_bytes!("../../../assets/shopping/pdf-tiles.rgb");
    let bytes = &data[tile * 6912..(tile + 1) * 6912];
    let _ = writeln!(
        c,
        "q {size} 0 0 {size} {x} {y} cm BI /W 48 /H 48 /CS /RGB /BPC 8 /F /AHx ID"
    );
    for b in bytes {
        let _ = write!(c, "{b:02x}");
    }
    c.push_str(">\nEI Q\n");
}
fn material<'a>(p: &'a Project, r: &ProcurementRow) -> Option<&'a Material> {
    match &r.basis {
        SupplyBasis::Sheet { material_id, .. }
        | SupplyBasis::Board { material_id, .. }
        | SupplyBasis::BulkBoardFeet { material_id, .. } => p.material(material_id),
        _ => None,
    }
}
fn spec(r: &ProcurementRow) -> String {
    match &r.basis {
        SupplyBasis::Sheet {
            width,
            length,
            thickness,
            ..
        } => format!(
            "{} x {} sheets | {} actual thickness",
            measure(*width),
            measure(*length),
            measure(*thickness)
        ),
        SupplyBasis::Board {
            width,
            length,
            rough_thickness,
            ..
        } => format!(
            "{} x {} boards | {} rough",
            measure(*width),
            measure(*length),
            measure(*rough_thickness)
        ),
        SupplyBasis::BulkBoardFeet {
            rough_thickness, ..
        } => format!(
            "{} rough | select boards that fit the cut pieces",
            measure(*rough_thickness)
        ),
        _ => "Use the named product and its selling unit".into(),
    }
}
fn tile(p: &Project, r: &ProcurementRow) -> usize {
    if let Some(m) = material(p, r) {
        return if m.name.to_lowercase().contains("walnut") {
            8
        } else {
            9
        };
    }
    if let SupplyBasis::Hardware { hardware_id, .. } = &r.basis {
        match p.hardware_item(hardware_id).map(|h| h.kind) {
            Some(HardwareKind::Hinge) => 2,
            Some(HardwareKind::Slide) => 3,
            Some(HardwareKind::Pull | HardwareKind::Knob) => 4,
            Some(HardwareKind::GlassInsert) => 7,
            Some(HardwareKind::ShelfPin) => 6,
            _ => 5,
        }
    } else {
        0
    }
}
fn uses(d: &Design, r: &ProcurementRow) -> String {
    match &r.basis {
        SupplyBasis::Hardware { hardware_id, .. } => d
            .hardware
            .iter()
            .filter(|h| h.ready && h.hardware_id == *hardware_id)
            .map(|h| h.purpose.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", "),
        SupplyBasis::Sheet { material_id, .. }
        | SupplyBasis::Board { material_id, .. }
        | SupplyBasis::BulkBoardFeet { material_id, .. } => d
            .parts
            .iter()
            .filter(|p| p.ready && p.material_id == *material_id)
            .map(|p| match p.role.as_str() {
                "case-back" => "Backs",
                "frame-stile" | "frame-rail" => "Face frames",
                "front-stile" | "front-rail" => "Shaker frames",
                "front-panel" => "Front panels",
                "drawer-bottom" => "Drawer bottoms",
                "brace" => "Braces",
                "platform" => "Toe-kicks",
                s if s.starts_with("case-") => "Cabinet boxes",
                s if s.starts_with("drawer-") => "Drawer boxes",
                _ => "Other cabinet parts",
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", "),
    }
}
pub(super) fn pages(
    shown: &Project,
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    scope: &str,
    output: (&mut Vec<String>, &mut Vec<String>),
) {
    let (pages, reference) = output;
    let proc = crate::project_work::procurement(p, d, cuts, e, scope);
    let mut c = page(shown, "Your shopping list");
    let sheets: f64 = proc
        .rows
        .iter()
        .filter(|r| matches!(r.basis, SupplyBasis::Sheet { .. }))
        .map(|r| r.purchase_coverage)
        .sum();
    let bf: f64 = proc.rows.iter().map(|r| r.purchase_board_feet).sum();
    let partial = material_description::partial_quantities(d, cuts);
    for (x, title, sub) in [
        (
            36.,
            format!("{sheets:.0} sheets{}", if partial { " known" } else { "" }),
            "Plywood & sheet goods",
        ),
        (
            280.,
            format!("{bf:.2} board ft{}", if partial { " known" } else { "" }),
            "Hardwood to buy",
        ),
        (
            524.,
            proc.total_cost_cents
                .map(|v| crate::money::format(&p.currency, v))
                .unwrap_or_else(|| {
                    format!(
                        "{} known",
                        crate::money::format(&p.currency, proc.known_cost_cents)
                    )
                }),
            if proc.total_cost_cents.is_none() {
                "Cost incomplete"
            } else {
                "Estimated remaining purchases"
            },
        ),
    ] {
        c.push_str(&format!("0.90 0.93 0.85 rg {x} 466 232 60 re f\n"));
        bold(&mut c, x + 10., 501., 19., &title);
        text_at(&mut c, x + 10., 480., 10., sub);
    }
    let warning = if proc.issues.is_empty() {
        "Whole sheets and packages; confirmed stock and pending orders already deducted."
    } else {
        "Before buying: some requirements or prices need review. See Buying checks after the build drawings."
    };
    text_at(&mut c, 36., 447., 10., warning);
    let index = CutIndex::new(cuts);
    let held = d
        .parts
        .iter()
        .flat_map(|p| index.instances(p))
        .filter(|(_, status)| *status == CutDisposition::Held)
        .count();
    text_at(
        &mut c,
        36.,
        431.,
        10.,
        &format!(
            "{} physical pieces | {} held - see marked drawings and Not released appendix.",
            d.parts.iter().map(|p| p.quantity as usize).sum::<usize>(),
            held
        ),
    );
    let mut y = 410.;
    let mut overflow = Vec::new();
    for (cat, title, category_tile) in [
        (0, "Plywood & sheet goods", 0),
        (1, "Hardwood - board feet", 1),
        (2, "Measured boards", 1),
        (3, "Hardware & glass", 2),
    ] {
        let rows: Vec<_> = proc
            .rows
            .iter()
            .filter(|r| match r.basis {
                SupplyBasis::Sheet { .. } => cat == 0,
                SupplyBasis::BulkBoardFeet { .. } => cat == 1,
                SupplyBasis::Board { .. } => cat == 2,
                SupplyBasis::Hardware { .. } => cat == 3,
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        let mut heading = true;
        for r in rows {
            let name = material(p, r).map(|m| m.name.as_str()).unwrap_or(&r.name);
            let buy = if r.offers.len() <= 1 && r.unfulfilled_order == 0. {
                let mut display = r.clone();
                display.offers.clear();
                crate::project_work::purchase_instruction(&display)
            } else {
                crate::project_work::purchase_instruction(r)
            };
            let mut name_lines = shop::table_lines(name, 340., 11.);
            let detail = uses(d, r);
            let mut detail_lines =
                shop::table_lines(&format!("{} | {}", spec(r), detail), 500., 9.);
            let mut buy_lines = shop::table_lines(&buy, 145., 11.);
            for (list, max) in [
                (&mut name_lines, 3),
                (&mut detail_lines, 3),
                (&mut buy_lines, 6),
            ] {
                if list.len() > max {
                    overflow.push(list.join(" "));
                    list.truncate(max - 1);
                    list.push("Continued in Buying checks".into());
                }
            }
            let height = (name_lines.len() as f64 * 14. + detail_lines.len() as f64 * 12. + 18.)
                .max(buy_lines.len() as f64 * 14. + 18.)
                .max(56.);
            if y - height - if heading { 34. } else { 0. } < 42. {
                pages.push(c);
                c = page(shown, "Your shopping list - continued");
                y = 522.;
                heading = true;
            }
            if heading {
                c.push_str(&format!("0.90 0.93 0.85 rg 36 {} 720 30 re f\n", y - 30.));
                icon(&mut c, category_tile, 43., y - 27., 24.);
                bold(&mut c, 78., y - 20., 14., title);
                y -= 36.;
                heading = false;
            }
            c.push_str(&format!(
                "0.97 0.96 0.93 rg 36 {} 720 {} re f\n",
                y - height,
                height - 3.
            ));
            for (i, line) in buy_lines.iter().enumerate() {
                bold(&mut c, 44., y - 17. - i as f64 * 14., 11., line);
            }
            icon(&mut c, tile(p, r), 198., y - 44., 32.);
            for (i, line) in name_lines.iter().enumerate() {
                bold(&mut c, 240., y - 17. - i as f64 * 14., 11., line);
            }
            let cost = r
                .net_cost_cents
                .map(|v| crate::money::format(&p.currency, v))
                .unwrap_or_else(|| "Price needed".into());
            text_at(&mut c, 658., y - 17., 10., &cost);
            let next = y - 20. - name_lines.len() as f64 * 14.;
            for (i, line) in detail_lines.iter().enumerate() {
                text_at(&mut c, 240., next - i as f64 * 12., 9., line);
            }
            y -= height;
        }
        y -= 10.;
    }
    pages.push(c);
    let mut w = shop::Writer::new(shown, "Buying checks", reference);
    for (name, count) in crate::construction::pending_fasteners(p, d) {
        w.paragraph(&format!(
            "Specify before buying: {count} {name}. Not included in ready totals."
        ));
    }
    if !crate::construction::consumable_notes(p).is_empty() {
        w.paragraph("Workshop supplies: allow for glue, pocket screws, brads and plugs; quantities are not included. See machining reference.");
    }
    for text in &overflow {
        w.paragraph(text);
    }
    for issue in &proc.issues {
        w.paragraph(issue);
    }
    w.finish();
}
