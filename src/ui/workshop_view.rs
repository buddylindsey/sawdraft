use super::*;

impl DesignerApp {
    pub(super) fn workshop(&mut self, ui: &mut egui::Ui, _project: &mut Project) {
        ui.heading("Workshop");
        let report = match self.cached_reports(false) {
            Ok(report) => report,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let cabinets: Vec<_> = report
            .project
            .rooms
            .iter()
            .flat_map(|room| &room.runs)
            .flat_map(|run| &run.cabinets)
            .collect();
        let has_cabinets = !cabinets.is_empty();
        ui.label(format!(
            "{} cabinet(s) · {} parts in this scope",
            cabinets.len(),
            report.design.parts.len()
        ));
        ui.small(format!(
            "{} · {} · revision {}",
            self.scope_name(),
            self.session.project.name,
            self.session.project.revision
        ));
        ui.horizontal_wrapped(|ui| {
            for (tab, label, key) in [
                (WorkshopTab::Cutting, "Cutting", "workshop.tab.cutting"),
                (WorkshopTab::Assembly, "Assembly", "workshop.tab.assembly"),
            ] {
                let response = ui.selectable_label(self.workshop_tab == tab, label);
                self.remember(key, &response);
                if response.clicked() {
                    self.workshop_tab = tab;
                }
            }
        });
        ui.separator();
        match self.workshop_tab {
            WorkshopTab::Cutting => {
                ui.collapsing(format!("Cabinets in this scope ({})",cabinets.len()),|ui| {
                    egui::ScrollArea::vertical().max_height(150.).show(ui,|ui| {
                        for cabinet in &cabinets {
                            let counts=report.design.parts.iter().filter(|p|p.cabinet_id==cabinet.id).fold((0,0,0),|mut n,part|{match report.project.progress.get(&part.id).map(|r|r.state){Some(BuildState::Cut)=>n.1+=1,Some(BuildState::Assembled)=>n.2+=1,_=>n.0+=1}n});
                            ui.label(format!("{} · W {} × H {} × D {} · part groups: {} planned, {} cut, {} assembled",cabinet.name,self.dimension(cabinet.width),self.dimension(cabinet.height),self.dimension(cabinet.depth),counts.0,counts.1,counts.2));
                        }
                    });
                });
                self.cutting(ui);
            }
            WorkshopTab::Assembly => {
                ui.heading("Assembly schedule");
                ui.small("Part order and recorded progress are shown here. This schedule does not mean a cabinet is assembled.");
                egui::ScrollArea::vertical()
                    .id_salt("workshop_assembly")
                    .show(ui, |ui| {
                        for cabinet in cabinets {
                            ui.group(|ui| {
                                ui.heading(&cabinet.name);
                                ui.label(format!(
                                    "W {} × H {} × D {}",
                                    self.dimension(cabinet.width),
                                    self.dimension(cabinet.height),
                                    self.dimension(cabinet.depth)
                                ));
                                if self.button(
                                    ui,
                                    &format!("workshop.assembly.cabinet.{}", cabinet.id),
                                    "Inspect cabinet",
                                ) {
                                    self.open_detail(cabinet.id.clone());
                                }
                                if let Some(assembly) = report
                                    .design
                                    .assemblies
                                    .iter()
                                    .find(|assembly| assembly.cabinet_id == cabinet.id)
                                {
                                    for (index, step) in assembly
                                        .steps
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, s)| !s.is_empty())
                                    {
                                        ui.label(format!("Stage {} · {}", index + 1, step));
                                    }
                                }
                                let parts: Vec<_> = report
                                    .design
                                    .parts
                                    .iter()
                                    .filter(|part| part.cabinet_id == cabinet.id)
                                    .collect();
                                for part in parts {
                                    let state = report
                                        .project
                                        .progress
                                        .get(&part.id)
                                        .map(|record| format!("{:?}", record.state))
                                        .unwrap_or_else(|| "Planned".into());
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(format!(
                                            "Step {} · {} × {} · {}",
                                            part.assembly_step, part.name, part.quantity, state
                                        ));
                                        if self.button(
                                            ui,
                                            &format!("workshop.assembly.inspect.{}", part.id),
                                            "Inspect part",
                                        ) {
                                            self.open_detail(part.id.clone());
                                        }
                                    });
                                }
                            });
                        }
                    });
                if !has_cabinets {
                    ui.label("Choose a project or room scope containing cabinets to see an assembly schedule.");
                }
                ui.small("The schedule and recorded part groups do not certify that assembly is complete.");
            }
        }
    }
}
