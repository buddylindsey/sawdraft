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
    key: (uuid::Uuid, String, u64, String, String),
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
    pub(super) fn scope_name(&self) -> String {
        let p = self.session.project();
        let id = &self.output_target;
        match self.output_scope {
            OutputScope::Project => Some(p.name.clone()).filter(|_| p.id == *id),
            OutputScope::Room => p.rooms.iter().find(|r| r.id == *id).map(|r| r.name.clone()),
            OutputScope::Run => p.rooms.iter().find_map(|room| {
                room.runs
                    .iter()
                    .find(|run| run.id == *id)
                    .map(|run| format!("{} / {}", room.name, run.name))
            }),
            OutputScope::Cabinet => p
                .cabinet(id)
                .map(|(room, run, c)| format!("{} / {} / {}", room.name, run.name, c.name)),
            OutputScope::BuiltIn => p.rooms.iter().find_map(|room| {
                room.runs.iter().find_map(|run| {
                    run.built_ins
                        .iter()
                        .find(|g| g.id == *id)
                        .map(|g| format!("{} / {} / {}", room.name, run.name, g.name))
                })
            }),
        }
        .unwrap_or_else(|| "Target no longer exists — choose a target".into())
    }
    pub(super) fn cached_reports(&mut self, full: bool) -> Result<ReportCache, String> {
        let scope = if full { "project" } else { self.scope_kind() };
        let id = if full {
            self.session.project().id.clone()
        } else {
            self.output_target.clone()
        };
        let key = (
            self.session.instance_id(),
            self.session.project().id.clone(),
            self.session.project().revision,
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
            self.session.project(),
            self.session.design(),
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
            "Materials · {} · {}",
            self.scope_kind(),
            self.scope_name()
        ));
        ui.small(format!(
            "Revision {} · quantities belong only to this named buying scope.",
            self.session.project().revision
        ));
        let basis = ui.collapsing("Purchase scope and cost allocation", |ui| {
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
        });
        self.remember("shopping.basis.options", &basis.header_response);
        if self.button(ui, "project.catalog", "Materials & prices…") {
            self.show_details = Some(true);
            self.cabinet_id = None;
            self.selected = self.session.project().id.clone();
            self.buffers.clear();
        }
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        if self.purchase_basis == PurchaseBasis::Allocation {
            ui.strong("Share of combined project stock/package costs before supply confirmations; not a separate shopping list.");
            if let Ok(full) = self.cached_reports(true) {
                let amount = crate::purchasing::allocated_cost(
                    &full.project,
                    &full.estimate,
                    self.scope_kind(),
                    &self.output_target,
                );
                ui.label(match amount {
                    Ok(Some(c)) => format!(
                        "Share of house purchase cost: {} {:.2}",
                        full.project.currency,
                        c as f64 / 100.
                    ),
                    _ => "Share of house purchase cost: unavailable / incomplete".into(),
                });
            }
            ui.small("Choose Buy for this scope for current confirmed supply and remaining purchases. This reference divides the combined buying plan, without claiming availability.");
            return;
        }
        let scope = self.output_target.clone();
        let buying = crate::project_work::procurement(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
            &scope,
        );
        ui.strong(
            if buying.total_cost_cents.is_none() && buying.known_cost_cents == 0 {
                format!(
                    "Estimate unavailable for {} · requirements / prices incomplete",
                    self.scope_name()
                )
            } else {
                match buying.total_cost_cents {
                    Some(c) => format!(
                        "Remaining purchases · {} {:.2} estimated",
                        report.project.currency,
                        c as f64 / 100.
                    ),
                    None => format!(
                        "Remaining purchases · {} {:.2} known · estimate incomplete",
                        report.project.currency,
                        buying.known_cost_cents as f64 / 100.
                    ),
                }
            },
        );
        ui.label(format!(
            "To buy: {:.0} sheets · {:.2} board ft hardwood · {:.0} measured boards",
            buying
                .rows
                .iter()
                .filter(|r| matches!(r.basis, SupplyBasis::Sheet { .. }))
                .map(|r| r.purchase_coverage)
                .fold(0., |total, value| total + value),
            buying
                .rows
                .iter()
                .map(|r| r.purchase_board_feet)
                .fold(0., |total, value| total + value),
            buying
                .rows
                .iter()
                .filter(|r| matches!(r.basis, SupplyBasis::Board { .. }))
                .map(|r| r.purchase_coverage)
                .fold(0., |total, value| total + value)
        ));
        ui.small("Available = checked existing supply + received. Pending = ordered, not received. Still to order also deducts pending orders; it does not mean material is on hand.");
        self.shopping_readiness(ui, &report);
        if buying.rows.is_empty() {
            ui.label("No supported material requirements yet. Add cabinets in Design or resolve construction checks.");
        }
        egui::ScrollArea::vertical().id_salt("shopping_scroll").show(ui,|ui|{
            for (title,category) in [("Sheet goods",0),("Hardwood · board feet",1),("Measured boards",2),("Hardware",3)] {
                let rows:Vec<_>=buying.rows.iter().filter(|r|match r.basis{SupplyBasis::Sheet{..}=>category==0,SupplyBasis::BulkBoardFeet{..}=>category==1,SupplyBasis::Board{..}=>category==2,SupplyBasis::Hardware{..}=>category==3}).collect();
                if rows.is_empty(){continue}ui.heading(title);
                for row in rows {ui.push_id(&row.id,|ui|{ui.group(|ui|{ui.set_min_width(ui.available_width().min(1040.)-16.);
                    let(unit,spec)=match &row.basis{
                        SupplyBasis::BulkBoardFeet{rough_thickness,..}=>("board ft".to_string(),format!("{} rough thickness",self.dimension(*rough_thickness))),
                        SupplyBasis::Sheet{thickness,width,length,..}=>("sheets".into(),format!("{} thick · {} × {}",self.dimension(*thickness),self.dimension(*width),self.dimension(*length))),
                        SupplyBasis::Board{rough_thickness,width,length,..}=>("boards".into(),format!("{} rough · {} × {}",self.dimension(*rough_thickness),self.dimension(*width),self.dimension(*length))),
                        SupplyBasis::Hardware{package_quantity,..}=>(crate::project_work::supply_unit(&row.basis).to_string(),format!("{package_quantity} logical units per priced package")),
                    };
                    ui.strong(&row.name);ui.small(spec);
                    if matches!(row.basis,SupplyBasis::BulkBoardFeet{..}) {ui.label(row.unit_price_cents.map(|c|format!("Price: {} {:.2} / board ft",report.project.currency,c as f64/100.)).unwrap_or_else(||"Price per board foot unknown".into()));}
                    ui.horizontal_wrapped(|ui|{ui.strong(format!("Required {:.2} {unit}",row.required));ui.label(format!("Available {:.2}",row.confirmed_available));ui.label(format!("Pending {:.2}",row.pending));ui.strong(format!("Still to order {:.2}",row.to_order));});
                    ui.strong(crate::project_work::purchase_instruction(row));
                    ui.label(format!("Not yet available {:.2} · surplus including orders {:.2}",row.physical_shortage,row.surplus));
                    if !row.recorded{ui.small("Supply not checked for this scope yet.");}
                    if row.minimum_blank_length>Length::ZERO {ui.small(format!("Usable blanks need up to {} wide × {} long. Volume coverage is estimated; confirm suitable stock before cutting.",self.dimension(row.minimum_blank_width),self.dimension(row.minimum_blank_length)));}
                    if row.planned_owned_quantity>0. {ui.small(format!("Catalog allocation includes {:.2} existing {unit}. Confirm it in the available total below once; catalog entries alone are not receipts.",row.planned_owned_quantity));}
                    ui.label(row.net_cost_cents.map(|c|format!("Estimated remaining cost: {} {:.2}",report.project.currency,c as f64/100.)).unwrap_or_else(||"Price missing · remaining estimate unknown".into()));
                    let supply_panel=ui.collapsing("Record / correct supply for this scope",|ui|{
                        let old=self.session.project().material_records.iter().find(|r|r.scope_id==scope&&r.basis==row.basis).cloned();
                        let key=format!("supply.{}.{}",scope,row.id);
                        let mut values=[old.as_ref().map_or(0.,|r|r.available_quantity),old.as_ref().map_or(0.,|r|r.ordered_quantity),old.as_ref().map_or(0.,|r|r.received_quantity)];
                        for (index,label) in ["Existing supply checked (exclude receipts)","Ordered total (includes received)","Received total from those orders"].iter().enumerate(){ui.horizontal(|ui|{ui.label(*label);let entry=self.buffers.entry(format!("{key}.{index}")).or_insert_with(||values[index].to_string());let response=ui.text_edit_singleline(entry);values[index]=entry.parse().unwrap_or(f64::NAN);self.remember(format!("supply.{}.{}",row.id,index),&response);});}
                        ui.label("Confirmation / order reference and date");
                        let source=self.buffers.entry(format!("{key}.source")).or_insert_with(||old.as_ref().map(|r|r.source.clone()).unwrap_or_default());let response=ui.text_edit_singleline(source);let source=source.clone();self.remember(format!("supply.{}.source",row.id),&response);
                        ui.small("Enter cumulative quantities. A partial receipt increases Received; do not add it to Existing. This explicit action also corrects mistaken entries.");
                        if self.button(ui,&format!("supply.record.{}",row.id),"Record quantities"){
                            let record=MaterialRecord{id:old.as_ref().map(|r|r.id.clone()).unwrap_or_else(||new_id("supply")),scope_id:scope.clone(),basis:row.basis.clone(),available_quantity:values[0],ordered_quantity:values[1],received_quantity:values[2],source,recorded_revision:self.session.project().revision};
                            self.status=match self.session.record_material(record){Ok(())=>"Project supply recorded. Remaining purchases recalculated.".into(),Err(e)=>e};
                        }
                    });self.remember(format!("supply.options.{}",row.id),&supply_panel.header_response);
                    let details=ui.collapsing("Usage and cutting references",|ui|{
                        if matches!(row.basis,SupplyBasis::Hardware{..}) {ui.label(format!("Required installed: {:.0} {}",row.required,crate::project_work::supply_unit(&row.basis)));ui.label(format!("Whole-package surplus: {:.0} {}",(row.purchase_coverage-row.to_order).max(0.),crate::project_work::supply_unit(&row.basis)));}
                        for line in report.estimate.lines.iter().filter(|line|crate::project_work::requirement_basis(&report.project,line).as_ref()==Some(&row.basis)){for c in crate::purchasing::contributors(&report.project,&report.design,&report.cuts,line){ui.label(c.description);if !c.cabinet_id.is_empty()&&self.button(ui,&format!("purchase.cabinet.{}.{}",line.id,c.cabinet_id),"Inspect cabinet"){self.open_detail(c.cabinet_id);}
                        if let Some(id)=c.stock_plan_id&&self.button(ui,&format!("purchase.map.{}.{}",line.id,id),"Open cutting map"){self.selected=id;self.destination=Destination::Plans;self.workshop_tab=WorkshopTab::Cutting;self.workspace=Workspace::Cutting;self.show_details=Some(false);self.cutting_tab=super::cutting_view::Tab::Maps;}}}
                    });self.remember(format!("purchase.details.{}",row.id),&details.header_response);self.remember(format!("purchase.references.{}",row.id),&details.header_response);
                });});}
            }
            ui.collapsing("Checks, history and purchase allocation",|ui|{
                for issue in &buying.issues{ui.label(issue);}
                for record in report.project.material_records.iter().filter(|r|r.scope_id==scope){ui.label(format!("{} · {} · recorded revision {}",record.id,record.source,record.recorded_revision));}
                for m in &report.estimate.materials{ui.label(format!("{} · finished {:.2} BF · raw {:.2} BF · allowance {:.1}% · required estimate {:.2} BF",m.name,m.finished_board_feet,m.rough_required_board_feet,m.allowance_percent,m.estimated_purchase_board_feet));}
                if self.output_scope!=OutputScope::Project{ui.small("Independent scope confirmations are not reused as whole-project supply. Buy the whole project together when sharing materials.");}

                ui.checkbox(&mut self.detailed_output,"Include exhaustive technical appendix in export");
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
            crate::export::export_project_scope(
                self.session.project(),
                self.session.design(),
                &context,
                dir,
                self.detailed_output,
            )
        }
    }
}
