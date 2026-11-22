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
            "Captured scope {} · revision {}. Changing drawing selection keeps this scope.",
            self.output_target, self.session.project.revision
        ));
        ui.horizontal_wrapped(|ui| {
            let r = ui.selectable_value(
                &mut self.purchase_basis,
                PurchaseBasis::Standalone,
                "Standalone shopping plan",
            );
            self.remember("shopping.basis.standalone", &r);
            let r = ui.selectable_value(
                &mut self.purchase_basis,
                PurchaseBasis::Allocation,
                "Share of combined project purchases",
            );
            self.remember("shopping.basis.allocation", &r);
        });
        let detailed = ui.checkbox(
            &mut self.detailed_output,
            "Include all side views and individual part/machining pages on export",
        );
        self.remember("shopping.detailed", &detailed);
        if self.button(ui, "project.catalog", "Edit materials, stock & prices") {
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
            ui.strong("Allocation only — these are shares of combined project purchases, not a standalone shopping list.");
            let full = match self.cached_reports(true) {
                Ok(r) => r,
                Err(e) => {
                    ui.label(e);
                    return;
                }
            };
            let allocated = crate::purchasing::allocated_cost(
                &full.project,
                &full.estimate,
                self.scope_kind(),
                &self.output_target,
            );
            ui.label(match allocated {
                Ok(Some(c)) => format!(
                    "Allocated project purchase cost: {} {:.2}",
                    e.currency,
                    c as f64 / 100.
                ),
                Ok(None) => {
                    "Allocated estimate incomplete: missing prices or unresolved construction."
                        .into()
                }
                Err(e) => e,
            });
            ui.small("Choose Standalone shopping plan for whole sheets, boards and hardware packages to buy for this scope.");
            egui::ScrollArea::vertical().id_salt("allocation_scroll").show(ui,|ui|{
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
            return;
        }
        ui.strong(format!(
            "Whole-stock purchases for {}: {}",
            self.scope_kind(),
            self.scope_name()
        ));
        ui.label(match e.purchase_total_cents {
            Some(c) => format!(
                "Estimated cash purchase cost: {} {:.2}",
                e.currency,
                c as f64 / 100.
            ),
            None => format!(
                "INCOMPLETE · known purchases {} {:.2}; resolve missing prices/exclusions",
                e.currency,
                e.known_purchase_cents as f64 / 100.
            ),
        });
        ui.label(format!(
            "Known consumed material/hardware value: {} {:.2}",
            e.currency,
            e.known_consumed_cents as f64 / 100.
        ));
        ui.small("Whole sheets/packages round once within this scope. Full shared components keep their original dimensions; this standalone list can differ from an allocation of whole-project purchases.");
        egui::ScrollArea::both().id_salt("shopping_scroll").show(ui,|ui|{
            for line in &e.lines {
                ui.group(|ui|{
                    ui.strong(&line.name);
                    if let Some(stock)=report.project.stocks.iter().find(|s|s.id==line.id){
                        let thickness=report.project.material(&stock.material_id).map(|m|m.thickness).unwrap_or(Length::ZERO);
                        ui.label(format!("Stock: {} × {} × {} actual thickness · {:?}",stock.width,stock.length,thickness,stock.kind));
                    }
                    let buy=if line.kind=="estimated_allowance"{format!("{:.2} board ft estimated reserve",line.billed_quantity)}
                        else{format!("{} whole stock pieces/packages · billed {:.2} {}",line.purchase_quantity,line.billed_quantity,line.unit)};
                    ui.label(format!("NEW BUY: {buy}"));
                    ui.label(format!("Required {:.2} · existing stock allocated {} · leftover {:.2} (sheet remnants in sq ft; hardware in product units)",line.required,line.existing_quantity,line.leftover));
                    ui.label(line.purchase_cost_cents.map(|c|format!("Purchase estimate {} {:.2}",e.currency,c as f64/100.)).unwrap_or_else(||"Price unknown".into()));
                    ui.small(&line.note);
                    let contributors=crate::purchasing::contributors(&report.project,&report.design,&report.cuts,line);
                    let header=egui::CollapsingHeader::new("Contributing cabinets / parts / cutting maps").id_salt((&line.id,"contributors")).show(ui,|ui|{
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
            for missing in &e.missing_prices {ui.colored_label(Color32::from_rgb(172,94,19),format!("Missing price: {missing}"));}
            for issue in &e.issues{ui.label(issue);}
            ui.separator();ui.strong("Material consumption and rough-stock purchase estimates");
            for m in &e.materials{
                ui.label(format!("{} · ready raw panels {:.2} sq ft · provisional {:.2} sq ft",m.name,m.raw_square_feet,m.provisional_square_feet));
                if m.finished_board_feet>0.{
                    ui.label(format!("Finished hardwood {:.2} BF · rough required {:.2} BF · estimate with {:.1}% milling allowance {:.2} BF · selected stock {:.2} BF",m.finished_board_feet,m.rough_required_board_feet,m.allowance_percent,m.estimated_purchase_board_feet,m.selected_stock_board_feet));
                }
            }
        });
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
