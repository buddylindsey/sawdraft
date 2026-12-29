use super::*;
use crate::{cutting::CutPlan, estimate::Estimate};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PurchaseBasis {
    Standalone,
    Allocation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExportOutcome {
    Completed,
    Failed,
    Cancelled,
}
#[derive(Clone)]
pub(super) struct ExportFeedback {
    pub key: crate::application::ReportKey,
    pub outcome: ExportOutcome,
    pub message: String,
}
#[derive(Clone)]
pub(super) struct ReportCache {
    key: (
        uuid::Uuid,
        String,
        u64,
        String,
        String,
        crate::application::PurchaseBasis,
    ),
    pub project: Project,
    pub design: Design,
    pub cuts: CutPlan,
    pub cut_index: crate::build_packet::CutIndex,
    pub estimate: Estimate,
    pub plywood: Vec<crate::application::PlywoodBuyingDiagnostic>,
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
    pub(super) fn cached_reports(&mut self, full: bool) -> Result<Rc<ReportCache>, String> {
        self.poll_report_jobs();
        let scope = if full { "project" } else { self.scope_kind() };
        let id = if full {
            self.session.project().id.clone()
        } else {
            self.output_target.clone()
        };
        let purchase_basis = if full {
            crate::application::PurchaseBasis::WholeProject
        } else {
            crate::application::PurchaseBasis::IndependentScope
        };
        let key = (
            self.session.instance_id(),
            self.session.project().id.clone(),
            self.session.project().revision,
            scope.into(),
            id.clone(),
            purchase_basis,
        );
        // Keep recently viewed named bases, including their warm captured source
        // for export. Switching scopes must not evict the project's cutting work.
        // Only completed, currently accepted results enter this bounded LRU.
        if let Some(index) = self
            .warm_report_bases
            .iter()
            .position(|(_, c)| c.key == key)
        {
            let (source, report) = self.warm_report_bases.remove(index).unwrap();
            if full {
                self.project_report_source_cache = Some(source.clone());
                self.project_reports_cache = Some(report.clone());
            } else {
                self.report_source_cache = Some(source.clone());
                self.scope_reports_cache = Some(report.clone());
            }
            self.warm_report_bases.push_back((source, report.clone()));
            return Ok(report);
        }
        let cache = if full {
            &self.project_reports_cache
        } else {
            &self.scope_reports_cache
        };
        if let Some(cache) = cache.as_ref().filter(|c| c.key == key) {
            return Ok(cache.clone());
        }
        let cached_source = if full {
            &self.project_report_source_cache
        } else {
            &self.report_source_cache
        };
        let source = if let Some(source) = cached_source.as_ref().filter(|s| {
            s.key().session_id == key.0
                && s.key().project_id == key.1
                && s.key().revision == key.2
                && s.key().scope_kind == key.3
                && s.key().scope_id == key.4
                && s.key().purchase_basis == key.5
        }) {
            source.clone()
        } else {
            let source = if full {
                self.session.report_source()
            } else {
                self.session.report_source().with_scope(
                    scope,
                    &id,
                    &self.scope_name(),
                    purchase_basis,
                )?
            };
            if full {
                self.project_report_source_cache = Some(source.clone());
            } else {
                self.report_source_cache = Some(source.clone());
            }
            source
        };
        let report_key = source.key().clone();
        if self
            .report_failure
            .as_ref()
            .is_some_and(|(failed, _)| failed != &report_key)
        {
            self.report_failure = None;
        }
        if let Some((failed_key, message)) = &self.report_failure
            && failed_key == &report_key
        {
            return Err(format!(
                "Report calculation failed: {message} Select Retry report to try again."
            ));
        }
        let requested = if full {
            &self.project_report_requested
        } else {
            &self.report_requested
        };
        if requested
            .as_ref()
            .is_none_or(|(requested, _)| requested != &report_key)
        {
            self.report_generation = self.report_generation.wrapping_add(1);
            let generation = self.report_generation;
            let actual_generation =
                self.report_jobs
                    .submit_calculation(generation, report_key.clone(), source);
            if full {
                self.project_report_requested = Some((report_key, actual_generation));
            } else {
                self.report_requested = Some((report_key, actual_generation));
            }
        }
        Err("Preparing this report in the background. You can keep navigating; this view will update when it is ready.".into())
    }
    pub(super) fn poll_report_jobs(&mut self) {
        self.warm_report_bases.retain(|(source, _)| {
            let key = source.key();
            key.session_id == self.session.instance_id()
                && key.project_id == self.session.project().id
                && key.revision == self.session.project().revision
        });
        for result in self.report_jobs.take_results() {
            match result {
                super::report_jobs::ResultItem::Calculated {
                    generation,
                    key,
                    source,
                    result,
                    plywood,
                } => {
                    let whole = key.scope_kind == "project"
                        && key.purchase_basis == crate::application::PurchaseBasis::WholeProject;
                    let current_scope = whole
                        || (self.scope_kind() == key.scope_kind
                            && self.output_target == key.scope_id);
                    let requested = if whole {
                        &self.project_report_requested
                    } else {
                        &self.report_requested
                    };
                    let current = requested
                        .as_ref()
                        .is_some_and(|(expected, g)| expected == &key && *g == generation)
                        && key.session_id == self.session.instance_id()
                        && key.project_id == self.session.project().id
                        && key.revision == self.session.project().revision
                        && current_scope;
                    // A terminal result retires its request even when the user has
                    // navigated away. Returning to that scope must be able to retry.
                    let requested = if whole {
                        &mut self.project_report_requested
                    } else {
                        &mut self.report_requested
                    };
                    if requested
                        .as_ref()
                        .is_some_and(|(k, g)| k == &key && *g == generation)
                    {
                        *requested = None;
                    }
                    if !current {
                        continue;
                    }
                    match result {
                        Ok(calculations) => {
                            let (project, design) =
                                (source.project().clone(), source.design().clone());
                            let cuts = calculations.cuts.clone();
                            let estimate = calculations.estimate.clone();
                            let cache_key = (
                                key.session_id,
                                key.project_id,
                                key.revision,
                                key.scope_kind,
                                key.scope_id,
                                key.purchase_basis,
                            );
                            let report = Rc::new(ReportCache {
                                key: cache_key,
                                plywood,
                                project,
                                design,
                                cut_index: crate::build_packet::CutIndex::new(&cuts),
                                cuts,
                                estimate,
                            });
                            self.warm_report_bases
                                .retain(|(_, cached)| cached.key != report.key);
                            self.warm_report_bases
                                .push_back((source.clone(), report.clone()));
                            const WARM_REPORT_LIMIT: usize = 8;
                            while self.warm_report_bases.len() > WARM_REPORT_LIMIT {
                                // Keep the two project purchase bases warm even
                                // when browsing many different cabinet scopes.
                                let oldest_scope = self
                                    .warm_report_bases
                                    .iter()
                                    .position(|(s, _)| s.key().scope_kind != "project")
                                    .unwrap_or(0);
                                self.warm_report_bases.remove(oldest_scope);
                            }
                            if source.key().scope_kind == "project"
                                && source.key().purchase_basis
                                    == crate::application::PurchaseBasis::WholeProject
                            {
                                self.project_reports_cache = Some(report);
                            } else {
                                self.scope_reports_cache = Some(report);
                            }
                            self.report_failure = None;
                        }
                        Err(error) => self.report_failure = Some((key, error)),
                    }
                }
                super::report_jobs::ResultItem::Exported {
                    generation,
                    key,
                    scope_name,
                    project_name,
                    paths,
                } => {
                    let (outcome, message) = match paths {
                        Ok(paths) => {
                            let folder = paths
                                .first()
                                .and_then(|p| p.parent())
                                .unwrap_or(std::path::Path::new("."));
                            (
                                ExportOutcome::Completed,
                                format!(
                                    "Export complete · {project_name} · revision {} · {} {} · {} files in {}.",
                                    key.revision,
                                    key.scope_kind,
                                    scope_name,
                                    paths.len(),
                                    folder.display()
                                ),
                            )
                        }
                        Err(error) if error == "Export cancelled before publication." => (
                            ExportOutcome::Cancelled,
                            format!(
                                "Export cancelled · {project_name} · captured project revision {} · {} {}. No packet was published.",
                                key.revision, key.scope_kind, scope_name
                            ),
                        ),
                        Err(error) => (
                            ExportOutcome::Failed,
                            format!(
                                "Export failed · {project_name} · captured project revision {} · {} {}: {error}",
                                key.revision, key.scope_kind, scope_name
                            ),
                        ),
                    };
                    self.status = message.clone();
                    self.export_feedback = Some(ExportFeedback {
                        key,
                        outcome,
                        message,
                    });
                    let _ = generation;
                }
                super::report_jobs::ResultItem::Discarded { generation, key } => {
                    if self
                        .report_requested
                        .as_ref()
                        .is_some_and(|(requested, g)| requested == &key && *g == generation)
                    {
                        self.report_requested = None;
                    }
                    if self
                        .project_report_requested
                        .as_ref()
                        .is_some_and(|(requested, g)| requested == &key && *g == generation)
                    {
                        self.project_report_requested = None;
                    }
                }
            }
        }
    }
    pub(super) fn retry_report(&mut self) {
        self.warm_report_bases.clear();
        self.report_failure = None;
        self.report_requested = None;
        self.project_report_requested = None;
        self.report_source_cache = None;
        self.project_report_source_cache = None;
        self.scope_reports_cache = None;
        self.project_reports_cache = None;
    }

    pub(super) fn export_feedback_banner(&mut self, ui: &mut egui::Ui) {
        let Some(feedback) = self.export_feedback.clone() else {
            return;
        };
        egui::Frame::new()
            .fill(appearance::ROW)
            .inner_margin(10.)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let color = match feedback.outcome {
                        ExportOutcome::Completed => appearance::GREEN,
                        ExportOutcome::Failed => appearance::RED,
                        ExportOutcome::Cancelled => appearance::INK,
                    };
                    let response = ui.add(
                        egui::Label::new(egui::RichText::new(&feedback.message).color(color))
                            .wrap(),
                    );
                    self.remember("report.export_feedback", &response);
                    if self.button(ui, "report.dismiss_export", "Dismiss") {
                        self.export_feedback = None;
                    }
                });
            });
    }

    pub(super) fn report_source_for_export(
        &mut self,
    ) -> Result<crate::application::ReportSource, String> {
        let kind = self.scope_kind().to_owned();
        let id = self.output_target.clone();
        let name = self.scope_name();
        let whole = if let Some(source) = self.project_report_source_cache.as_ref().filter(|s| {
            s.key().session_id == self.session.instance_id()
                && s.key().project_id == self.session.project().id
                && s.key().revision == self.session.project().revision
                && s.key().purchase_basis == crate::application::PurchaseBasis::WholeProject
        }) {
            source.clone()
        } else {
            let source = self.session.report_source();
            self.project_report_source_cache = Some(source.clone());
            source
        };
        let basis = if self.purchase_basis == PurchaseBasis::Allocation {
            crate::application::PurchaseBasis::CombinedAllocation
        } else {
            crate::application::PurchaseBasis::IndependentScope
        };
        if basis == crate::application::PurchaseBasis::IndependentScope
            && let Some(source) = self.report_source_cache.as_ref().filter(|s| {
                s.key().session_id == self.session.instance_id()
                    && s.key().project_id == self.session.project().id
                    && s.key().revision == self.session.project().revision
                    && s.key().scope_kind == kind
                    && s.key().scope_id == id
                    && s.key().purchase_basis == basis
            })
        {
            return Ok(source.clone());
        }
        whole.with_scope(&kind, &id, &name, basis)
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
            self.project_setup_open = true;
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
                    let supply_panel=self.editor_disclosure(ui, "Record / correct supply for this scope", "Record / correct supply for this scope", false).show(ui,|ui|{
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
    pub(super) fn enqueue_export_current(
        &mut self,
        dir: &std::path::Path,
    ) -> Result<(crate::application::ReportKey, String), String> {
        let source = self.report_source_for_export()?;
        let key = source.key().clone();
        let scope_name = source.scope().name.clone();
        self.report_generation = self.report_generation.wrapping_add(1);
        self.report_jobs.submit_export(
            self.report_generation,
            source,
            dir.to_owned(),
            self.detailed_output,
        )?;
        Ok((key, scope_name))
    }
}
