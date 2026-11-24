//! Compact shopping presentation over the existing procurement reconciliation.
use super::*;
use crate::{
    project_work::{self, ProcurementRow, ProcurementSummary},
    ui::shopping::ReportCache,
};
use std::collections::BTreeSet;

fn unit(row: &ProcurementRow) -> &'static str {
    match row.basis {
        SupplyBasis::Hardware {
            unit: PriceUnit::Pair,
            ..
        } => "pairs",
        SupplyBasis::Hardware {
            unit: PriceUnit::Set,
            ..
        } => "sets",
        SupplyBasis::Hardware { .. } => "each",
        _ => project_work::supply_unit(&row.basis),
    }
}
fn quantity(row: &ProcurementRow) -> String {
    if matches!(row.basis, SupplyBasis::BulkBoardFeet { .. }) {
        format!("{:.2} board ft", row.purchase_coverage)
    } else {
        let mut unit = unit(row);
        if row.purchase_coverage == 1. {
            unit = match unit {
                "sheets" => "sheet",
                "boards" => "board",
                "pairs" => "pair",
                "sets" => "set",
                other => other,
            };
        }
        format!("{:.0} {}", row.purchase_coverage, unit)
    }
}
fn material_id(row: &ProcurementRow) -> Option<&str> {
    match &row.basis {
        SupplyBasis::Sheet { material_id, .. }
        | SupplyBasis::Board { material_id, .. }
        | SupplyBasis::BulkBoardFeet { material_id, .. } => Some(material_id),
        _ => None,
    }
}
fn name(row: &ProcurementRow, report: &ReportCache) -> String {
    material_id(row)
        .and_then(|id| report.project.material(id))
        .map(|m| m.name.clone())
        .unwrap_or_else(|| row.name.clone())
}
fn used_for(row: &ProcurementRow, report: &ReportCache) -> String {
    let uses: BTreeSet<String> = match &row.basis {
        SupplyBasis::Hardware { hardware_id, .. } => report
            .design
            .hardware
            .iter()
            .filter(|h| h.ready && h.hardware_id == *hardware_id)
            .map(|h| {
                match report
                    .project
                    .hardware_item(hardware_id)
                    .map(|item| item.kind)
                {
                    Some(HardwareKind::GlassInsert) => {
                        "Glass door inserts · supplier sizing/retention required".into()
                    }
                    Some(HardwareKind::Hinge) => "Door hinges".into(),
                    Some(HardwareKind::Slide) => "Drawer runners".into(),
                    Some(HardwareKind::Pull | HardwareKind::Knob) => "Door & drawer handles".into(),
                    Some(HardwareKind::ShelfPin) => "Adjustable shelves".into(),
                    _ if h.purpose == "required accessory" => {
                        let parents: Vec<_> = report
                            .project
                            .hardware
                            .iter()
                            .filter(|parent| {
                                parent
                                    .accessories
                                    .iter()
                                    .any(|a| a.hardware_id == *hardware_id)
                                    && report.design.hardware.iter().any(|use_| {
                                        use_.ready
                                            && use_.hardware_id == parent.id
                                            && use_.cabinet_id == h.cabinet_id
                                    })
                            })
                            .collect();
                        if !parents.is_empty()
                            && parents
                                .iter()
                                .all(|parent| parent.kind == HardwareKind::Slide)
                        {
                            "Drawer slide accessories".into()
                        } else {
                            "Hardware accessories".into()
                        }
                    }
                    _ => h.purpose.clone(),
                }
            })
            .collect(),
        _ => report
            .design
            .parts
            .iter()
            .filter(|p| {
                p.ready
                    && Some(p.material_id.as_str()) == material_id(row)
                    && match row.basis {
                        SupplyBasis::Sheet { thickness, .. } => p.thickness == thickness,
                        _ => true,
                    }
            })
            .map(|p| match p.role.as_str() {
                "case-back" => "Carcass backs".into(),
                "brace" => "Carcass braces".into(),
                "mounting-rail" => "Mounting rails".into(),
                role if role.starts_with("case-") => "Carcasses".into(),
                "frame-stile" => "Face-frame stiles".into(),
                "frame-rail" => "Face-frame rails".into(),
                "front-stile" => "Door/drawer stiles".into(),
                "front-rail" => "Door/drawer rails".into(),
                "front-panel" if p.name.contains("door") => "Door panels".into(),
                "front-panel" if p.name.contains("drawer") => "Drawer front panels".into(),
                "front-panel" => "Front panels".into(),
                "drawer-bottom" => "Drawer bottoms".into(),
                role if role.starts_with("drawer-") => "Drawer boxes".into(),
                "shelf" | "fixed-shelf" => "Shelves".into(),
                "platform" => "Independent bases / kick plates".into(),
                _ => p.name.clone(),
            })
            .collect(),
    };
    if uses.is_empty() {
        "See requirement details".into()
    } else {
        uses.into_iter().collect::<Vec<_>>().join(", ")
    }
}
fn cost(report: &ReportCache, amount: Option<i64>) -> String {
    amount
        .map(|c| format!("{} {:.2}", report.project.currency, c as f64 / 100.))
        .unwrap_or_else(|| "Price needed".into())
}
fn cell(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 0.),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            add(ui);
        },
    );
}
impl DesignerApp {
    fn shopping_spec(&self, row: &ProcurementRow) -> String {
        match row.basis {
            SupplyBasis::Sheet {
                thickness,
                width,
                length,
                ..
            } => format!(
                "{} thick · {} × {} sheets",
                self.dimension(thickness),
                self.dimension(width),
                self.dimension(length)
            ),
            SupplyBasis::BulkBoardFeet {
                rough_thickness, ..
            } => format!(
                "{} rough · allowance included",
                self.dimension(rough_thickness)
            ),
            SupplyBasis::Board {
                rough_thickness,
                width,
                length,
                ..
            } => format!(
                "{} rough · measured {} × {} boards",
                self.dimension(rough_thickness),
                self.dimension(width),
                self.dimension(length)
            ),
            SupplyBasis::Hardware {
                ref hardware_id, ..
            } => self
                .session
                .project
                .hardware_item(hardware_id)
                .filter(|h| !h.sku.is_empty())
                .map(|h| format!("SKU {}", h.sku))
                .unwrap_or_default(),
        }
    }
    pub(super) fn shopping_bom(
        &mut self,
        ui: &mut egui::Ui,
        report: &ReportCache,
        buying: &ProcurementSummary,
    ) {
        egui::ScrollArea::vertical().id_salt("shopping_scroll").show(ui, |ui| {
            self.widget_rects.insert("shopping.viewport".into(), ui.clip_rect());
            ui.small("To buy includes package rounding. Used for describes the cabinet parts these purchases support.");
            for (group, title) in [(0, "Plywood & sheet goods"), (1, "Hardwood"), (2, "Hardware"), (3, "Purchased glass inserts")] {
                let rows: Vec<_> = buying.rows.iter().filter(|r| match group {
                    0 => matches!(r.basis, SupplyBasis::Sheet { .. }),
                    1 => matches!(r.basis, SupplyBasis::BulkBoardFeet { .. } | SupplyBasis::Board { .. }),
                    _ => match &r.basis { SupplyBasis::Hardware { hardware_id, .. } => {
                        let glass=report.project.hardware_item(hardware_id).is_some_and(|h|h.kind==HardwareKind::GlassInsert);
                        if group==3 {glass}else{!glass}
                    }, _=>false },
                }).collect();
                if rows.is_empty() { continue; }
                ui.add_space(12.);
                ui.heading(title);
                ui.add_space(6.);
                let available = (ui.available_width() - 64. - 80.).max(300.);
                let widths = [available * 0.36, available * 0.14, available * 0.34, available * 0.16, 80.];
                let mut reveal_details = false;
                egui::Grid::new(("shopping.bom", group)).num_columns(5).striped(true).spacing([16., 12.]).show(ui, |ui| {
                    for (index, heading) in ["Item / specification", "To buy", "Used for / notes", "Est. cost", ""].iter().enumerate() {
                        cell(ui, widths[index], |ui| { ui.label(egui::RichText::new(*heading).font(appearance::bold(ui.ctx(), 14.))); });
                    }
                    ui.end_row();
                    for row in &rows {
                        cell(ui, widths[0], |ui| { ui.label(egui::RichText::new(name(row, report)).font(appearance::bold(ui.ctx(), 14.))); let spec = self.shopping_spec(row); if !spec.is_empty() { ui.small(spec); } });
                        cell(ui, widths[1], |ui| {
                            let response = ui.label(egui::RichText::new(quantity(row)).font(appearance::bold(ui.ctx(), 14.)));
                            self.remember(format!("shopping.quantity.{}", row.id), &response);
                            if row.package_size > 1 { ui.small(format!("{} packages", row.purchase_quantity)); }
                        });
                        cell(ui, widths[2], |ui| {
                            ui.label(used_for(row, report));
                            if row.package_size > 1 { ui.small(format!("{} {} per package · {:.0} spare", row.package_size, unit(row), (row.purchase_coverage - row.to_order).max(0.))); }
                            if row.recorded { ui.small(format!("Required {:.2} · available {:.2} · pending {:.2} {}", row.required, row.confirmed_available, row.pending, unit(row))); }
                            if row.unfulfilled_order > 0. { ui.colored_label(Color32::from_rgb(149,83,34), format!("{:.2} {} lack a supplier offer", row.unfulfilled_order, unit(row))); }
                        });
                        cell(ui, widths[3], |ui| { ui.label(cost(report, row.net_cost_cents)); });
                        cell(ui, widths[4], |ui| {
                            let open = self.shopping_bom_detail.as_deref() == Some(&row.id);
                            if self.button(ui, &format!("shopping.details.{}", row.id), if open { "Hide" } else { "Details" }) {
                                self.shopping_bom_detail = if open { None } else { Some(row.id.clone()) };
                                reveal_details = !open;
                            }
                        });
                        ui.end_row();
                    }
                });
                if let Some(row) = rows.into_iter().find(|r| self.shopping_bom_detail.as_deref() == Some(&r.id)) {
                    let details = egui::Frame::group(ui.style()).inner_margin(12.).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.strong(name(row, report));
                            if self.button(ui, &format!("shopping.details.close.{}", row.id), "Close details") { self.shopping_bom_detail = None; }
                        });
                        ui.label(format!("Required {:.2} {} · still to order {:.2} {} before package rounding", row.required, unit(row), row.to_order, unit(row)));
                        if row.minimum_blank_length > Length::ZERO { ui.label(format!("Select usable stock at least {} wide × {} long for the largest blanks. Volume is an estimate, not an exact board layout.", self.dimension(row.minimum_blank_width), self.dimension(row.minimum_blank_length))); }
                        for offer in &row.offers { ui.label(format!("{} · {} packages · {}", offer.name, offer.purchase_quantity, cost(report, offer.cost_cents))); }
                    });
                    if reveal_details { details.response.scroll_to_me(Some(egui::Align::Center)); }
                }
            }
            if buying.rows.is_empty() { ui.label("Add cabinets in Design to calculate your shopping list."); }
            if !buying.issues.is_empty() { ui.collapsing(format!("Items to check ({})", buying.issues.len()), |ui| { for issue in &buying.issues { ui.label(issue); } }); }
            if self.button(ui, "shopping.advanced", "Advanced purchasing & recorded supply…") { self.advanced_shopping = true; }
        });
    }
}
