use super::*;
impl DesignerApp {
    pub(super) fn progress(&mut self, ui: &mut egui::Ui) {
        ui.heading("Progress");
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        ui.small(format!(
            "{} · revision {} · {}",
            self.session.project().name,
            self.session.project().revision,
            self.scope_name()
        ));
        let supply = crate::project_work::procurement(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
            &self.output_target,
        );
        let production = crate::project_work::production_summary(&report.project, &report.design);
        egui::ScrollArea::vertical().id_salt("progress_contents").show(ui,|ui|{self.widget_rects.insert("progress.viewport".into(),ui.clip_rect());
            ui.group(|ui|{
                ui.heading("Design & instructions");
                let errors=report.design.issues.iter().filter(|i|i.severity==Severity::Error).count();let unverified=report.design.issues.iter().filter(|i|i.severity==Severity::Provisional).count();
                ui.label(format!("{errors} blocking checks · {unverified} unverified construction / site checks"));
                match self.session.project().workshop_handoff.clone() {
                    None=>{ui.label("Workshop basis not recorded. Current content is a design preview.");},
                    Some(h)=>{let current=h.source_basis==crate::project_work::source_basis(self.session.project());ui.strong(format!("Workshop handoff revision {} · {}",h.recorded_revision,if current{"current source basis"}else{"SOURCE CHANGED · review instructions"}));ui.label(format!("{} unresolved checks recorded at handoff",h.unresolved_checks.len()));
                        let include_removed=self.output_scope==OutputScope::Project;
                        let mut changes:Vec<_>=crate::project_work::handoff_changes(self.session.project(),self.session.design()).into_iter().filter(|c|include_removed||report.design.parts.iter().any(|p|p.id==c.part_id)||report.project.cabinet(&c.cabinet_id).is_some()).collect();
                        changes.sort_by_key(|c|(std::cmp::Reverse(c.cut_quantity),c.name.clone(),c.part_id.clone()));
                        let started=changes.iter().filter(|c|c.cut_quantity>0).count();
                        let changed=ui.collapsing(format!("Review {} changed part groups · {started} already started",changes.len()),|ui|{
                        for change in changes {
                            egui::CollapsingHeader::new(format!("Changed · {} · {} cut, {} assembled",change.name,change.cut_quantity,change.assembled_quantity)).id_salt(("handoff.part",&change.part_id)).show(ui,|ui|{
                                if let Some(before)=&change.before{ui.label(format!("Handed off: {} × {} × {} · qty {} · material {}",self.dimension(before.width),self.dimension(before.length),self.dimension(before.thickness),before.quantity,before.material_id));}
                                if let Some(after)=&change.after{ui.label(format!("Current: {} × {} × {} · qty {} · material {}",self.dimension(after.width),self.dimension(after.length),self.dimension(after.thickness),after.quantity,after.material_id));}else{ui.label("Removed from current design; original work remains recorded.");}
                                if change.after.is_some()&&self.button(ui,&format!("handoff.change.{}",change.part_id),"Inspect current cabinet"){self.open_detail(change.cabinet_id.clone());}
                            });
                        }
                        });self.remember("progress.changed_parts",&changed.header_response);
                        ui.collapsing("Checks recorded with the handoff",|ui|{for check in &h.unresolved_checks{ui.label(check);}});
                    }
                }
                ui.small("Recording a handoff snapshots the whole project’s current instructions and unresolved checks. Exporting alone does not establish a handoff.");
                if self.button(ui,"progress.handoff","Record current whole-project workshop basis") {self.status=match self.session.record_handoff(){Ok(())=>"Workshop basis recorded; unresolved checks remain visible.".into(),Err(e)=>e};}
                ui.collapsing(format!("Review {} design / installation checks",report.design.issues.len()),|ui|{
                for (index,issue) in report.design.issues.iter().enumerate(){ui.horizontal_wrapped(|ui|{
                    ui.label(format!("{:?} · {}",issue.severity,issue.message));
                    if self.button(ui,&format!("progress.issue.{index}"),"Open item") {if report.project.cabinet(&issue.entity_id).is_some()||report.design.parts.iter().any(|p|p.id==issue.entity_id){self.open_detail(issue.entity_id.clone());}else{self.destination=Destination::Design;self.workspace=Workspace::Elevation;self.open_issue_target(&issue.entity_id);}}
                });}
                });
            });
            ui.group(|ui|{
                ui.heading("Materials on hand & remaining");
                if supply.rows.is_empty(){ui.label("No supported requirements yet.");}
                ui.label(format!("{} requirement lines · {} unconfirmed · {} with a physical shortage",supply.rows.len(),supply.rows.iter().filter(|r|!r.recorded).count(),supply.rows.iter().filter(|r|r.physical_shortage>0.).count()));
                ui.collapsing("Material quantities by type",|ui|{for row in &supply.rows{ui.label(format!("{} · {:.2} available · {:.2} pending · {:.2} still to order · {}",row.name,row.confirmed_available,row.pending,row.to_order,if row.recorded{"recorded"}else{"supply unconfirmed"}));}});
                ui.small("Pending orders are unavailable to the builder until received. Requirement estimates may remain incomplete while design checks are unresolved.");
                if self.button(ui,"progress.materials","Review / record Materials"){self.destination=Destination::Shopping;self.advanced_shopping=true;}
            });
            ui.group(|ui|{
                ui.heading("Production · actual recorded work");
                let assembled=production.cabinets.iter().filter(|c|c.state==crate::project_work::ProductionState::Assembled).count();let untouched=production.cabinets.iter().filter(|c|c.cut_quantity==0).count();
                let started=production.cabinets.iter().filter(|c|c.cut_quantity>0&&c.state!=crate::project_work::ProductionState::Assembled).count();
                let attention=production.cabinets.iter().filter(|c|c.state==crate::project_work::ProductionState::NeedsAttention).count();
                ui.strong(format!("{} cabinets · {assembled} assembled · {started} partly built · {untouched} not started · {attention} need attention",production.cabinets.len()));
                ui.label(format!("Physical pieces · {} required · {} cut (includes assembled) · {} assembled",production.required_parts,production.cut_parts,production.assembled_parts));
                if production.changed_started_parts>0{ui.strong(format!("{} recorded part groups changed or removed after work started; their original work remains recorded.",production.changed_started_parts));}
                for cabinet in &production.cabinets{ui.label(format!("{} · {} · cut {}/{} · assembled {}/{} · {} unresolved parts · {} changed started parts",cabinet.name,crate::project_work::production_label(cabinet.state),cabinet.cut_quantity,cabinet.required_quantity,cabinet.assembled_quantity,cabinet.required_quantity,cabinet.unresolved_parts,cabinet.changed_started_parts));}
                if self.output_scope==OutputScope::Project {
                    let removed:Vec<_>=self.session.project().progress.iter().filter(|(id,r)|r.quantities(0).0>0&&!self.session.design().parts.iter().any(|p|p.id==**id)).filter_map(|(_,r)|r.original.clone()).collect();
                    if !removed.is_empty(){
                        let history=self.editor_disclosure(ui, format!("Original recorded work from removed parts ({})",removed.len()), format!("Original recorded work from removed parts ({})",removed.len()), false).show(ui,|ui| {
                            ui.small("These pieces remain recorded on their original dimensions.");
                            for part in removed {ui.push_id(("removed_work",&part.id),|ui|{ui.strong(&part.name);self.part_progress_controls(ui,&report.project,&part);});}
                        });self.remember("workshop.removed_work",&history.header_response);
                    }
                }
                if self.button(ui,"progress.workshop","Open cabinet plans"){self.destination=Destination::Plans;self.workshop_tab=WorkshopTab::Assembly;}
            });
        });
    }
}
