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
                "case-back" => "Cabinet backs".into(),
                "brace" => "Cabinet bracing".into(),
                "mounting-rail" => "Mounting rails".into(),
                role if role.starts_with("case-") => "Cabinet boxes".into(),
                "frame-stile" | "frame-rail" => "Face frames".into(),
                "front-spacer" => "Fitted drawer pull spacers".into(),
                "front-stile" | "front-rail" => "Shaker door & drawer frames".into(),
                "front-panel" if p.name.contains("door") => "Door panels".into(),
                "front-panel" if p.name.contains("drawer") => "Drawer front panels".into(),
                "front-panel" => "Front panels".into(),
                "drawer-bottom" => "Drawer bottoms".into(),
                role if role.starts_with("drawer-") => "Drawer boxes".into(),
                "shelf" | "fixed-shelf" => "Shelves".into(),
                "platform" => "Independent kick plates".into(),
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
                .project()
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
        project: &mut Project,
    ) {
        for (group, title, icon) in [
            (0, "Plywood & sheet goods", 0),
            (1, "Hardwood", 1),
            (2, "Hardware", 2),
            (3, "Purchased glass inserts", 7),
        ] {
            let rows: Vec<_> = buying
                .rows
                .iter()
                .filter(|row| match (&row.basis, group) {
                    (SupplyBasis::Sheet { .. }, 0) => true,
                    (SupplyBasis::BulkBoardFeet { .. } | SupplyBasis::Board { .. }, 1) => true,
                    (SupplyBasis::Hardware { hardware_id, .. }, 2 | 3) => {
                        let glass = report
                            .project
                            .hardware_item(hardware_id)
                            .is_some_and(|h| h.kind == HardwareKind::GlassInsert);
                        glass == (group == 3)
                    }
                    _ => false,
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            ui.add_space(10.);
            let frame=egui::Frame::new().fill(appearance::PAPER).stroke(Stroke::new(1.,appearance::BORDER)).corner_radius(8).show(ui,|ui|{
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(12,4)).show(ui,|ui|{
                        ui.horizontal(|ui|{
                            self.shopping_art(ui,icon,Vec2::splat(46.),&format!("shopping.icon.group.{group}"));
                            ui.label(egui::RichText::new(title).font(appearance::bold(ui.ctx(),24.)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                                let summary=match group{0=>format!("{:.0} sheets",rows.iter().map(|r|r.purchase_coverage).sum::<f64>()),1=>format!("{:.2} board ft",rows.iter().map(|r|r.purchase_board_feet).sum::<f64>()),_=>format!("{} items",rows.len())};
                                ui.label(egui::RichText::new(summary).font(appearance::bold(ui.ctx(),18.)).color(Color32::from_rgb(77,92,70)));
                            });
                        });
                    });
                    let compact=ui.available_width()<1100.;
                    let buy=if compact{112.}else{142.};let cost_width=if compact{132.}else{155.};
                    let remaining=(ui.available_width()-28.-48.-buy-cost_width-24.).max(250.);
                    let widths=[buy,remaining*0.59,remaining*0.41,cost_width,24.];
                    egui::Frame::new().fill(appearance::SAGE).inner_margin(egui::Margin::symmetric(14,6)).show(ui,|ui|{
                        ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=12.;for (i,text) in ["BUY","MATERIAL / SPECIFICATION","USED FOR","ESTIMATED COST",""] .iter().enumerate(){cell(ui,widths[i],|ui|{ui.label(egui::RichText::new(*text).font(appearance::bold(ui.ctx(),12.)));});}});
                    });
                    for (index,row) in rows.iter().enumerate(){
                        let mut clicked=false;
                        let row_frame=egui::Frame::new().fill(if index%2==0{appearance::PAPER}else{appearance::ROW}).inner_margin(egui::Margin::symmetric(14,7)).show(ui,|ui|{
                            ui.horizontal_top(|ui|{
                                ui.spacing_mut().item_spacing.x=12.;
                                cell(ui,widths[0],|ui|{
                                    let r=ui.label(egui::RichText::new(quantity(row)).font(appearance::bold(ui.ctx(),17.)));
                                    self.remember(format!("shopping.quantity.{}",row.id),&r);
                                    if row.package_size>1{ui.small(format!("{} packages",row.purchase_quantity));}
                                });
                                cell(ui,widths[1],|ui|{
                                    ui.horizontal_top(|ui|{
                                        self.shopping_art(ui,super::shopping_art::row_tile(&report.project,row),Vec2::splat(46.),&format!("shopping.icon.{}",row.id));
                                        ui.vertical(|ui|{
                                            ui.set_max_width((widths[1]-56.).max(80.));
                                            ui.label(egui::RichText::new(name(row,report)).font(appearance::bold(ui.ctx(),15.)));
                                            let spec=self.shopping_spec(row);if !spec.is_empty(){ui.small(spec);}
                                        });
                                    });
                                });
                                cell(ui,widths[2],|ui|{
                                    ui.label(used_for(row,report));
                                    if row.package_size>1{ui.small(format!("{} {} per package · {:.0} spare",row.package_size,unit(row),(row.purchase_coverage-row.to_order).max(0.)));}
                                    if row.recorded{ui.small(format!("Available {:.2} · pending {:.2}",row.confirmed_available,row.pending));}
                                    if row.unfulfilled_order>0.{ui.colored_label(appearance::AMBER_INK,"Supplier offer needed");}
                                });
                                cell(ui,widths[3],|ui|{
                                    if let Some(amount)=row.net_cost_cents {
                                        ui.label(egui::RichText::new(cost(report,Some(amount))).font(appearance::bold(ui.ctx(),16.)));
                                        if let Some(price)=row.unit_price_cents{
                                            let label=match &row.basis{SupplyBasis::BulkBoardFeet{..}=>"board ft".to_string(),SupplyBasis::Hardware{hardware_id,..}=>report.project.hardware_item(hardware_id).map_or_else(||"item".into(),super::shopping_view::hardware_price_unit),_=>row.offers.first().and_then(|o|report.project.stocks.iter().find(|s|s.id==o.stock_id)).map_or_else(||"item".into(),super::shopping_view::stock_price_unit)};
                                            ui.small(format!("{} / {label}",cost(report,Some(price))));
                                        }
                                    }else if self.button(ui,&format!("shopping.add_price.{}",row.id),if super::shopping_view::needs_price(row){"Add price"}else{"Check stock"}){self.shopping_bom_detail=Some(row.id.clone());self.shopping_focus_row=Some(row.id.clone());}
                                });
                                cell(ui,widths[4],|ui|{
                                    let open=self.shopping_bom_detail.as_deref()==Some(&row.id);
                                    let r=ui.add(egui::Button::new("").frame(false).min_size(Vec2::splat(24.)));
                                    let center=r.rect.center();
                                    let points=if open{vec![center+Vec2::new(-4.,-2.),center+Vec2::new(0.,2.),center+Vec2::new(4.,-2.)]}else{vec![center+Vec2::new(-2.,-4.),center+Vec2::new(2.,0.),center+Vec2::new(-2.,4.)]};
                                    ui.painter().add(egui::Shape::line(points,Stroke::new(1.8,appearance::INK)));
                                    self.remember(format!("shopping.details.{}",row.id),&r);clicked=r.clicked();
                                    r.on_hover_text(if open{"Close item details"}else{"Open item details"});
                                });
                            });
                        });
                        let response=ui.interact(row_frame.response.rect,ui.id().with(("shopping.row",&row.id)),Sense::click());
                        self.remember(format!("shopping.row.{}",row.id),&response);
                        if clicked||response.clicked(){self.shopping_bom_detail=if self.shopping_bom_detail.as_deref()==Some(&row.id){None}else{self.shopping_focus_row=Some(row.id.clone());Some(row.id.clone())};}
                        if self.shopping_bom_detail.as_deref()==Some(&row.id){
                            let details=egui::Frame::new().fill(Color32::from_rgb(240,245,232)).inner_margin(14.).show(ui,|ui|{
                                ui.set_min_width(ui.available_width());
                                ui.horizontal_wrapped(|ui|{ui.strong(name(row,report));if self.button(ui,&format!("shopping.details.close.{}",row.id),"Close details"){self.shopping_bom_detail=None;}});
                                ui.label(format!("Required {:.2} {} · still to order {:.2} {} before package rounding",row.required,unit(row),row.to_order,unit(row)));
                                if row.recorded{ui.small(format!("Confirmed available {:.2} · ordered/pending {:.2} {}",row.confirmed_available,row.pending,unit(row)));}
                                if row.minimum_blank_length>Length::ZERO{ui.small(format!("Largest usable blanks: {} wide × {} long. Buy by volume; choose suitable boards at the lumberyard.",self.dimension(row.minimum_blank_width),self.dimension(row.minimum_blank_length)));}
                                if row.offers.len()>1{for offer in &row.offers{ui.small(format!("{} · {} packages · {}",offer.name,offer.purchase_quantity,cost(report,offer.cost_cents)));}}
                                self.shopping_price_fields(ui,project,row);
                            });
                            if self.shopping_focus_row.as_deref()==Some(&row.id){
                                let rect=details.response.rect; let clip=ui.clip_rect();
                                if rect.top()>=clip.top()-1. && rect.bottom()<=clip.bottom()+1. { self.shopping_focus_row=None; }
                                else { details.response.scroll_to_me(Some(egui::Align::Center)); }
                            }
                        }
                    }
                });
            self.remember(format!("shopping.group.{group}"), &frame.response);
        }
        if buying.rows.is_empty() {
            ui.add_space(16.);
            ui.heading("Your shopping list starts with your design");
            ui.label("Add cabinets in Design. Supported material requirements will appear here.");
        }
        ui.add_space(12.);
        ui.small("Quantities include whole sheets and packages. Open a row to see its calculation and enter prices.");
        ui.small("Illustrations and wood colors are visual cues. Buy using the listed product and specification.");
        if self.button(
            ui,
            "shopping.advanced",
            "Advanced purchasing & recorded supply…",
        ) {
            self.advanced_shopping = true;
        }
    }
}
