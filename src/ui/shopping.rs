use super::*;
use crate::{
    cutting::{self, CutPlan},
    estimate::{self, Estimate},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PurchaseBasis {
    Standalone,
    Allocation,
}
#[derive(Clone)]
pub(super) struct ReportCache {
    key: (String, u64, String, String),
    pub project: Project,
    pub design: Design,
    pub cuts: CutPlan,
    pub estimate: Estimate,
}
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
fn buy_label(p: &Project, line: &estimate::PurchaseLine) -> String {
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
fn line_detail(p: &Project, line: &estimate::PurchaseLine) -> String {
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
fn purchase_total_label(e: &Estimate, cuts: &CutPlan, name: &str) -> String {
    if e.known_purchase_cents == 0
        && (e.purchase_total_cents.is_none() || !cuts.exclusions.is_empty())
    {
        return format!(
            "Estimate unavailable for {name}: resolve {} excluded part groups, missing prices or provisional construction.",
            cuts.exclusions.len()
        );
    }
    match e.purchase_total_cents {
        Some(c) => format!(
            "{name}: {} {:.2} estimated purchase cost",
            e.currency,
            c as f64 / 100.
        ),
        None => format!(
            "{name}: {} {:.2} known purchases · estimate incomplete",
            e.currency,
            e.known_purchase_cents as f64 / 100.
        ),
    }
}
impl DesignerApp {
    pub(super) fn scope_kind(&self) -> &'static str {
        match self.output_scope {
            OutputScope::Project => "project",
            OutputScope::Room => "room",
            OutputScope::Run => "run",
            OutputScope::Cabinet => "cabinet",
            OutputScope::BuiltIn => "built_in",
        }
    }
    pub(super) fn capture_scope(&mut self) {
        self.output_target = match self.output_scope {
            OutputScope::Project => self.session.project.id.clone(),
            OutputScope::Room => self.room_id.clone(),
            OutputScope::Run => self.run_id.clone(),
            OutputScope::Cabinet => self.cabinet_id.clone().unwrap_or_default(),
            OutputScope::BuiltIn => self
                .session
                .project
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.built_ins)
                .find(|g| {
                    g.id == self.selected
                        || g.columns.iter().any(|col| {
                            col.modules
                                .iter()
                                .any(|id| Some(id) == self.cabinet_id.as_ref())
                        })
                })
                .map(|g| g.id.clone())
                .unwrap_or_default(),
        };
    }
    pub(super) fn scope_name(&self) -> String {
        let p = &self.session.project;
        let id = &self.output_target;
        match self.output_scope {
            OutputScope::Project => Some(p.name.clone()).filter(|_| p.id == *id),
            OutputScope::Room => p.rooms.iter().find(|r| r.id == *id).map(|r| r.name.clone()),
            OutputScope::Run => p
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .find(|r| r.id == *id)
                .map(|r| r.name.clone()),
            OutputScope::Cabinet => p.cabinet(id).map(|(_, _, c)| c.name.clone()),
            OutputScope::BuiltIn => p
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.built_ins)
                .find(|g| g.id == *id)
                .map(|g| g.name.clone()),
        }
        .unwrap_or_else(|| "Missing target — use selected item".into())
    }
    pub(super) fn cached_reports(&mut self, full: bool) -> Result<ReportCache, String> {
        let scope = if full { "project" } else { self.scope_kind() };
        let id = if full {
            self.session.project.id.clone()
        } else {
            self.output_target.clone()
        };
        let key = (
            self.session.project.id.clone(),
            self.session.project.revision,
            scope.into(),
            id.clone(),
        );
        let cache = if full {
            &self.project_reports_cache
        } else {
            &self.scope_reports_cache
        };
        if let Some(cache) = cache.as_ref().filter(|c| c.key == key) {
            return Ok(cache.clone());
        }
        let (project, design) = crate::application::scoped_export(
            &self.session.project,
            &self.session.design,
            scope,
            &id,
        )?;
        let cuts = cutting::optimize(&project, &design);
        let estimate = estimate::estimate(&project, &design, &cuts);
        let report = ReportCache {
            key,
            project,
            design,
            cuts,
            estimate,
        };
        if full {
            self.project_reports_cache = Some(report.clone());
        } else {
            self.scope_reports_cache = Some(report.clone());
        }
        Ok(report)
    }
    pub(super) fn shopping_purchases(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!(
            "Shopping & Building · {} · {}",
            self.scope_kind(),
            self.scope_name()
        ));
        ui.small(format!(
            "Revision {} · Selecting a drawing keeps this shopping scope.",
            self.session.project.revision
        ));
        ui.horizontal_wrapped(|ui| {
            let r = ui.selectable_value(
                &mut self.purchase_basis,
                PurchaseBasis::Standalone,
                "Buy for this scope",
            );
            self.remember("shopping.basis.standalone", &r);
            let r = ui.selectable_value(
                &mut self.purchase_basis,
                PurchaseBasis::Allocation,
                "Share of house purchases",
            );
            self.remember("shopping.basis.allocation", &r);
        });
        if self.button(ui, "project.catalog", "Edit materials & prices") {
            self.show_details = Some(true);
            self.cabinet_id = None;
            self.selected = self.session.project.id.clone();
            self.buffers.clear();
        }
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.colored_label(Color32::RED, e);
                return;
            }
        };
        let e = &report.estimate;
        if self.purchase_basis == PurchaseBasis::Allocation {
            ui.strong("Your share of the house buying plan. Shared sheets and packages are divided for cost comparison; this is not a separate shopping list.");
            let full = match self.cached_reports(true) {
                Ok(r) => r,
                Err(e) => {
                    ui.label(e);
                    return;
                }
            };
            self.shopping_readiness(ui, &full);
            let allocated = crate::purchasing::allocated_cost(
                &full.project,
                &full.estimate,
                self.scope_kind(),
                &self.output_target,
            );
            ui.label(match allocated {
                Ok(Some(c)) => format!(
                    "Share of house purchase cost: {} {:.2}",
                    e.currency,
                    c as f64 / 100.
                ),
                Ok(None) => {
                    "Estimate unavailable: house purchases have missing prices or unresolved construction."
                        .into()
                }
                Err(e) => e,
            });
            ui.small("Choose Buy for this scope for whole sheets, boards and packages for only this scope.");
            egui::ScrollArea::vertical().id_salt("allocation_scroll").show(ui,|ui|{
                ui.collapsing("Purchase contributors and calculations",|ui| {
                for m in &e.materials {
                    ui.label(format!("{} · consumed raw panels {:.2} sq ft · finished hardwood {:.2} board ft",m.name,m.raw_square_feet,m.finished_board_feet));
                }
                let members:std::collections::BTreeSet<_>=report.project.rooms.iter().flat_map(|r|&r.runs).flat_map(|r|&r.cabinets).map(|c|c.id.as_str()).collect();
                for line in &full.estimate.lines {
                    let contributors=crate::purchasing::contributors(&full.project,&full.design,&full.cuts,line);
                    if self.output_scope!=OutputScope::Project && !contributors.iter().any(|c|members.contains(c.cabinet_id.as_str()) || c.cabinet_id.is_empty() && c.part_id.as_ref().is_some_and(|id|report.design.parts.iter().any(|part|&part.id==id))){continue;}
                    ui.collapsing(format!("Project purchase context · {}",line.name),|ui|{
                        for c in contributors{ui.label(format!("{} · {}",c.cabinet_id,c.description));}
                    });
                }
                });
            });
            return;
        }
        ui.strong(purchase_total_label(e, &report.cuts, &self.scope_name()));
        self.shopping_readiness(ui, &report);
        ui.small("Whole quantities to buy for this scope. Buying scopes separately can cost more than buying the house together. Shared components keep their full size.");
        egui::ScrollArea::vertical().id_salt("shopping_scroll").show(ui,|ui|{
            for line in &e.lines {
                ui.group(|ui|{
                    ui.strong(buy_label(&report.project,line));
                    if let Some(stock)=report.project.stocks.iter().find(|s|s.id==line.id)
                        && let Some(material)=report.project.material(&stock.material_id) {
                        ui.label(format!("{} · {} thick · {} × {}",material.name,self.dimension(material.thickness),self.dimension(stock.width),self.dimension(stock.length)));
                    }
                    ui.label(line.purchase_cost_cents.map(|c|format!("{} {:.2} total",e.currency,c as f64/100.)).unwrap_or_else(||"Price missing — enter a price in materials & prices".into()));
                    let contributors=crate::purchasing::contributors(&report.project,&report.design,&report.cuts,line);
                    let header=egui::CollapsingHeader::new("Details: usage, leftovers & contributing parts").id_salt((&line.id,"contributors")).show(ui,|ui|{
                        ui.label(line_detail(&report.project,line));
                        if let Some(price)=line.unit_price_cents {ui.label(format!("Entered price: {} {:.2} per {}",e.currency,price as f64/100.,line.unit));}
                        ui.small(&line.note);
                        for (index,c) in contributors.into_iter().enumerate() {
                            ui.push_id(index,|ui| {
                            ui.label(&c.description);
                            if !c.cabinet_id.is_empty(){
                                let name=report.project.cabinet(&c.cabinet_id).map(|(_,_,c)|c.name.clone()).unwrap_or_else(||c.cabinet_id.clone());
                                if self.button(ui,&format!("purchase.cabinet.{}.{}",line.id,c.cabinet_id),&format!("Inspect {name}")){self.select(c.cabinet_id.clone());}
                            }
                            if let Some(id)=c.part_id
                                && self.button(ui,&format!("purchase.part.{}.{}",line.id,id),&format!("Part {id}")){self.select(id);}
                            if let Some(id)=c.stock_plan_id
                                && self.button(ui,&format!("purchase.map.{}.{}",line.id,id),&format!("Cutting map {id}")){self.selected=id;self.workspace=Workspace::Cutting;}
                            });
                        }
                    });self.remember(format!("purchase.details.{}",line.id),&header.header_response);
                });
            }
            ui.collapsing("Material use and estimate details", |ui| {
                ui.label(format!("Known consumed material/hardware value: {} {:.2}",e.currency,e.known_consumed_cents as f64/100.));
                for missing in &e.missing_prices {ui.colored_label(Color32::from_rgb(172,94,19),format!("Missing price: {missing}"));}
                for issue in &e.issues {ui.label(issue);}
                for excluded in &report.cuts.exclusions {
                    let name=report.design.parts.iter().find(|p|p.id==excluded.part_id).map(|p|p.name.as_str()).unwrap_or("Part");
                    ui.label(format!("Excluded {name} × {}: {}",excluded.quantity,excluded.reason));
                }
                for m in &e.materials {
                    ui.label(format!("{} · ready raw panels {:.2} sq ft · provisional {:.2} sq ft",m.name,m.raw_square_feet,m.provisional_square_feet));
                    if m.finished_board_feet>0. {
                        ui.label(format!("Finished hardwood {:.2} board ft · rough required {:.2} board ft · estimate including {:.1}% milling allowance {:.2} board ft · selected stock {:.2} board ft",m.finished_board_feet,m.rough_required_board_feet,m.allowance_percent,m.estimated_purchase_board_feet,m.selected_stock_board_feet));
                    }
                }
                let detailed=ui.checkbox(&mut self.detailed_output,"Export all side views and individual part/machining pages");
                self.remember("shopping.detailed",&detailed);
            });
        });
    }
    fn shopping_readiness(&self, ui: &mut egui::Ui, report: &ReportCache) {
        let provisional = report
            .design
            .parts
            .iter()
            .filter(|p| !p.ready)
            .map(|p| u64::from(p.quantity))
            .sum::<u64>();
        let hardware = report.design.hardware.iter().filter(|h| !h.ready).count();
        let excluded = report
            .cuts
            .exclusions
            .iter()
            .map(|e| u64::from(e.quantity))
            .sum::<u64>();
        if !report.estimate.missing_prices.is_empty()
            || provisional > 0
            || hardware > 0
            || excluded > 0
            || report.estimate.purchase_total_cents.is_none()
        {
            ui.colored_label(Color32::from_rgb(172,94,19),format!("Incomplete estimate · {} missing prices · {provisional} provisional parts · {hardware} unresolved hardware assignments · {excluded} excluded parts. Review details before buying.",report.estimate.missing_prices.len()));
        }
    }
    pub(super) fn export_current(
        &mut self,
        dir: &std::path::Path,
    ) -> Result<Vec<std::path::PathBuf>, String> {
        let scope = self.scope_kind();
        let id = self.output_target.clone();
        let name = self.scope_name();
        let context = crate::export::ReportScope {
            kind: scope,
            id: &id,
            name: &name,
        };
        if self.purchase_basis == PurchaseBasis::Allocation {
            let full = self.cached_reports(true)?;
            crate::export::export_allocation(
                &full.project,
                &full.design,
                &full.cuts,
                &full.estimate,
                &context,
                dir,
            )
        } else {
            let report = self.cached_reports(false)?;
            crate::export::export_scoped_plan(
                &report.project,
                &report.design,
                &report.cuts,
                &report.estimate,
                &context,
                dir,
                self.detailed_output,
            )
        }
    }
}
