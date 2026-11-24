use super::*;
use crate::{
    build_packet::{AliasMap, BuildPacket, MeasurementKind, format_measurement},
    project_work,
};

impl DesignerApp {
    pub(super) fn workshop(&mut self, ui: &mut egui::Ui, _project: &mut Project) {
        ui.heading("Workshop");
        let scoped = match self.cached_reports(false) {
            Ok(report) => report,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let whole = match self.cached_reports(true) {
            Ok(report) => report,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let aliases = AliasMap::new(&whole.project, &whole.design);
        let packet = BuildPacket::new(&scoped.project, &scoped.design, &aliases);
        let production = project_work::production_summary(&whole.project, &whole.design);
        let cabinets = &packet.cabinet_sheets;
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
        if self.workshop_tab == WorkshopTab::Assembly && self.output_scope == OutputScope::Project {
            let removed: Vec<_> = whole
                .project
                .progress
                .iter()
                .filter(|(id, r)| {
                    r.quantities(0).0 > 0 && !whole.design.parts.iter().any(|p| p.id == **id)
                })
                .filter_map(|(_, r)| r.original.clone())
                .collect();
            if !removed.is_empty() {
                let history=ui.collapsing(format!("Original recorded work from removed parts ({})",removed.len()),|ui|{
                ui.small("These physical pieces are no longer required by the current design. Corrections change the original recorded basis; they do not create replacement parts.");
                let height=(ui.available_height()*0.35).clamp(100.,220.);
                egui::ScrollArea::vertical().id_salt("removed_work_history").max_height(height).show(ui,|ui|{for part in removed{ui.push_id(("removed_work",&part.id),|ui|{ui.strong(&part.name);self.part_progress_controls(ui,&whole.project,&part);});}});
            });
                self.remember("workshop.removed_work", &history.header_response);
            }
        }
        match self.workshop_tab {
            WorkshopTab::Cutting => {
                ui.heading(format!(
                    "{} cabinet(s) · {} part instances in scope",
                    cabinets.len(),
                    scoped.design.parts.iter().map(|p| p.quantity).sum::<u32>()
                ));
                egui::ScrollArea::vertical()
                    .max_height(155.)
                    .show(ui, |ui| {
                        for sheet in cabinets {
                            let status = production
                                .cabinets
                                .iter()
                                .find(|row| row.cabinet_id == sheet.cabinet.id);
                            let alias = aliases.cabinet(&sheet.cabinet.id).unwrap_or("X00");
                            let line = status
                                .map(|row| {
                                    format!(
                                        "{} · {} · W {} × H {} × D {} · {} / {} cut / {} assembled",
                                        alias,
                                        sheet.cabinet.name,
                                        self.dimension(sheet.cabinet.width),
                                        self.dimension(sheet.cabinet.height),
                                        self.dimension(sheet.cabinet.depth),
                                        project_work::production_label(row.state),
                                        row.cut_quantity,
                                        row.assembled_quantity
                                    )
                                })
                                .unwrap_or_else(|| {
                                    format!(
                                        "{} · {} · production status unavailable",
                                        alias, sheet.cabinet.name
                                    )
                                });
                            ui.label(line);
                        }
                    });
                self.cutting(ui);
            }
            WorkshopTab::Assembly => self.workshop_assembly(
                ui,
                &scoped.project,
                &scoped.design,
                &packet,
                &aliases,
                &production,
            ),
        }
    }

    fn workshop_assembly(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        design: &Design,
        packet: &BuildPacket<'_>,
        aliases: &AliasMap,
        production: &project_work::ProductionSummary,
    ) {
        if packet.cabinet_sheets.is_empty() {
            ui.label("Choose a project, room or run scope containing cabinets to see the build schedule.");
            return;
        }
        ui.heading("Assembly and build schedule");
        ui.small("Progress is recorded per physical part quantity. Changed started work needs review before its previous counts are carried forward.");

        let selected_exists = self
            .workshop_cabinet_id
            .as_ref()
            .is_some_and(|id| packet.cabinet_sheets.iter().any(|s| &s.cabinet.id == id));
        if !selected_exists {
            self.workshop_cabinet_id = Some(packet.cabinet_sheets[0].cabinet.id.clone());
        }
        let selected_name = self
            .workshop_cabinet_id
            .as_deref()
            .and_then(|id| packet.cabinet_sheets.iter().find(|s| s.cabinet.id == id))
            .map(|s| {
                format!(
                    "{} · {}",
                    aliases.cabinet(&s.cabinet.id).unwrap_or("X00"),
                    s.cabinet.name
                )
            })
            .unwrap_or_default();
        egui::ComboBox::from_id_salt("workshop.cabinet.chooser")
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                for sheet in &packet.cabinet_sheets {
                    let text = format!(
                        "{} · {}",
                        aliases.cabinet(&sheet.cabinet.id).unwrap_or("X00"),
                        sheet.cabinet.name
                    );
                    ui.selectable_value(
                        &mut self.workshop_cabinet_id,
                        Some(sheet.cabinet.id.clone()),
                        text,
                    );
                }
            });
        let Some(sheet) = self
            .workshop_cabinet_id
            .as_deref()
            .and_then(|id| packet.cabinet_sheets.iter().find(|s| s.cabinet.id == id))
        else {
            return;
        };
        let cabinet = sheet.cabinet;
        let alias = aliases.cabinet(&cabinet.id).unwrap_or("X00");
        let production_row = production
            .cabinets
            .iter()
            .find(|row| row.cabinet_id == cabinet.id);
        ui.group(|ui| {
            ui.heading(format!("{} · {}",alias,cabinet.name));
            ui.label(format!("{} / {} / face {} · W {} × H {} × D {}",sheet.room.name,sheet.run.name,cabinet.row+1,self.dimension(cabinet.width),self.dimension(cabinet.height),self.dimension(cabinet.depth)));
            if let Some(row)=production_row {
                ui.label(format!("{} · {} / {} physical parts cut · {} assembled · {} unresolved · {} started parts changed",project_work::production_label(row.state),row.cut_quantity,row.required_quantity,row.assembled_quantity,row.unresolved_parts,row.changed_started_parts));
                if row.changed_started_parts>0 { ui.colored_label(Color32::from_rgb(160,65,24),"NEEDS REVIEW · recorded counts refer to dimensions before a design change."); }
                if row.unresolved_parts>0 { ui.colored_label(Color32::from_rgb(160,65,24),"BUILD PROVISIONAL · some required parts are not released."); }
            }
            if self.button(ui,&format!("workshop.assembly.cabinet.{}",cabinet.id),"Inspect cabinet") { self.open_detail(cabinet.id.clone()); }
            ui.collapsing("Record work for all pieces in this cabinet / run",|ui|{
                self.progress_buttons(ui,&cabinet.id);
                if self.output_scope==OutputScope::Run {self.progress_buttons(ui,&sheet.run.id);}
            });
            let mut front=drawing::cabinet_scene(project,design,&cabinet.id,View::Front,None,true);
            ui.collapsing("Cabinet identifying elevation",|ui|{self.thumbnail(ui,&mut front,project,"workshop.build.front");});
        });

        egui::ScrollArea::vertical().id_salt("workshop_assembly_details").show(ui,|ui|{self.widget_rects.insert("workshop.viewport".into(),ui.clip_rect());
            if let Some(assembly)=sheet.assembly {
                ui.group(|ui| {
                    ui.heading("Assembly steps");
                    for (index,step) in assembly.steps.iter().enumerate().filter(|(_,s)|!s.trim().is_empty()) {
                        ui.label(format!("{}. {}",index+1,step));
                    }
                });
            }
            for chunk in &sheet.chunks {
                ui.group(|ui| {
                    ui.heading(chunk.title);
                    for item in chunk.grouped_parts() {
                        let part=item.part;
                                ui.label(format!("{} | {} instance(s) | material {} | thickness {} | raw {} × {} | finished {} × {} | {}",item.aliases.join(", "),item.aliases.len(),part.material_id,format_measurement(part.thickness,MeasurementKind::Ordinary),format_measurement(part.width,MeasurementKind::Ordinary),format_measurement(part.length,MeasurementKind::Ordinary),format_measurement(part.finished_width,MeasurementKind::Ordinary),format_measurement(part.finished_length,MeasurementKind::Ordinary),crate::workshop::grain_label(part.grain,part.allow_rotation)));
                        for machining in &part.machining {
                            ui.small(format!("{} · reference {} · x {} y {} · {} × {} · depth {} · {}",machining.kind,machining.face,format_measurement(machining.x,MeasurementKind::Ordinary),format_measurement(machining.y,MeasurementKind::Ordinary),format_measurement(machining.width,MeasurementKind::Ordinary),format_measurement(machining.length,MeasurementKind::Ordinary),format_measurement(machining.depth,MeasurementKind::Ordinary),machining.note));
                            if part.role.to_ascii_lowercase().contains("case-side") && (machining.kind.to_ascii_lowercase().contains("rabbet") || machining.kind.to_ascii_lowercase().contains("groove")) {
                                let mut joint=crate::build_packet::joint_scene(part,machining);
                                self.thumbnail(ui,&mut joint,project,&format!("workshop.build.joint.{}.{}",item.aliases.first().map(String::as_str).unwrap_or("part"),machining.kind));
                            }
                        }
                        let mut scene=crate::build_packet::part_scene(project,design,&part.id,true);
                        self.thumbnail(ui,&mut scene,project,&format!("workshop.build.part.{}",item.aliases.first().map(String::as_str).unwrap_or("part")));
                        for source in &item.sources {ui.label(format!("{} · {}",aliases.part(&source.id,1).unwrap_or("part"),source.name));self.part_progress_controls(ui,project,source);}
                    }
                });
            }
            if !sheet.openings.is_empty() {
                ui.group(|ui| {
                    ui.heading("Front openings and drawers");
                    for (index,opening) in sheet.openings.iter().enumerate() {
                        let dim=|v:Option<Length>|v.map(|n|format_measurement(n,MeasurementKind::MetricCritical)).unwrap_or_else(||"not calculated".into());
                        ui.label(format!("Opening {} · clear {} × {} · front {} × {} · drawer clear width {} · outside width {} · box height {}",index+1,format_measurement(opening.width,MeasurementKind::Ordinary),format_measurement(opening.height,MeasurementKind::Ordinary),format_measurement(opening.front_width,MeasurementKind::Ordinary),format_measurement(opening.front_height,MeasurementKind::Ordinary),dim(opening.drawer_inside_width),dim(opening.drawer_outside_width),dim(opening.drawer_box_height)));
                    }
                });
            }
            if !sheet.hardware.is_empty() {
                ui.group(|ui| {
                    ui.heading("Applicable hardware");
                    for usage in &sheet.hardware {
                        let selected=project.hardware.iter().find(|h|h.id==usage.hardware_id);
                        ui.label(format!("{} × {} · {}",selected.map(|h|h.name.as_str()).unwrap_or("Unspecified hardware"),usage.quantity,usage.purpose));
                        if let Some(slide)=selected.and_then(|h|h.slide.as_ref()) { ui.small(format!("Slide dimensions · opening width deduction {} · drawer length {} · minimum depth {} · notch {} × {} · hook {} depth {}.",format_measurement(slide.inside_width_deduction,MeasurementKind::MetricCritical),format_measurement(slide.drawer_length,MeasurementKind::MetricCritical),format_measurement(slide.minimum_depth,MeasurementKind::MetricCritical),format_measurement(slide.notch_width,MeasurementKind::MetricCritical),format_measurement(slide.notch_height,MeasurementKind::MetricCritical),format_measurement(slide.hook_diameter,MeasurementKind::MetricCritical),format_measurement(slide.hook_depth,MeasurementKind::MetricCritical))); }
                        if let Some(hinge)=selected.and_then(|h|h.hinge.as_ref()) { ui.small(format!("Hinge · overlay {} · cup diameter/depth {} / {} · center from edge {} · opening {} degrees.",format_measurement(hinge.overlay,MeasurementKind::Ordinary),format_measurement(hinge.cup_diameter,MeasurementKind::MetricCritical),format_measurement(hinge.cup_depth,MeasurementKind::MetricCritical),format_measurement(hinge.cup_center_from_edge,MeasurementKind::MetricCritical),hinge.opening_degrees)); }
                    }
                });
            }
            if !sheet.local_checks.is_empty() {
                ui.group(|ui| {
                    ui.heading("Local checks · resolve before relying on these instructions");
                    for issue in &sheet.local_checks { ui.colored_label(Color32::from_rgb(160,65,24),issue); }
                });
            }
        });
    }

    fn thumbnail(&mut self, ui: &mut egui::Ui, scene: &mut Scene, project: &Project, salt: &str) {
        let available = ui.available_width().max(120.);
        let zoom = self.zoom;
        let pan = self.pan;
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
        let selected = self.selected.clone();
        ui.push_id(salt, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(
                    available,
                    if salt == "workshop.build.front" {
                        240.
                    } else {
                        180.
                    },
                ),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let mut project_preview = project.clone();
                        self.paint_scene(ui, scene.clone(), &mut project_preview);
                    });
                },
            );
        });
        self.zoom = zoom;
        self.pan = pan;
        self.selected = selected;
    }

    fn part_progress_controls(&mut self, ui: &mut egui::Ui, project: &Project, part: &Part) {
        let record = project.progress.get(&part.id);
        let current = self.session.design.parts.iter().any(|p| p.id == part.id);
        let stale = record.is_some_and(|r| {
            !current || r.fingerprint != crate::application::part_fingerprint(part)
        });
        let (cut, assembled) = record
            .map(|r| r.quantities(part.quantity))
            .unwrap_or((0, 0));
        let basis_quantity = record
            .and_then(|r| r.original.as_ref().map(|original| original.quantity))
            .unwrap_or(part.quantity);
        let prefix = format!("workshop.progress.{}", part.id);
        if stale {
            ui.colored_label(
                Color32::from_rgb(160, 65, 24),
                "Needs review · physical counts are tied to the original part dimensions.",
            );
            if !current {
                ui.label("Removed from current design; original recorded dimensions remain authoritative for this work.");
            }
            if let Some(original) = record.and_then(|r| r.original.as_ref()) {
                if !current {
                    ui.small(format!("Original: {} × {} × {} · {cut} cut, {assembled} assembled of {basis_quantity}",format_measurement(original.width,MeasurementKind::Ordinary),format_measurement(original.length,MeasurementKind::Ordinary),format_measurement(original.thickness,MeasurementKind::Ordinary)));
                } else {
                    ui.small(format!("Original part: {} x {} x {}; current planned: {} x {} x {}. Prior counts: {} cut, {} assembled of {}.", format_measurement(original.width, MeasurementKind::Ordinary), format_measurement(original.length, MeasurementKind::Ordinary), format_measurement(original.thickness, MeasurementKind::Ordinary), format_measurement(part.width, MeasurementKind::Ordinary), format_measurement(part.length, MeasurementKind::Ordinary), format_measurement(part.thickness, MeasurementKind::Ordinary), cut, assembled, basis_quantity));
                }
            }
            let correction = egui::CollapsingHeader::new("Correct recorded quantities")
                .id_salt(format!("{}.correction", prefix))
                .show(ui, |ui| {
                    ui.label(format!(
                        "Edits are explicit corrections against the original {}-piece part basis.",
                        basis_quantity
                    ));
                    self.progress_count_editor(
                        ui,
                        part,
                        (cut, assembled),
                        basis_quantity,
                        true,
                        &format!("{prefix}.correction"),
                    );
                });
            self.remember(
                format!("{prefix}.correction.open"),
                &correction.header_response,
            );
            if current
                && self.button(
                    ui,
                    &format!("{}.supersede", prefix),
                    "Archive prior basis and start replacement work",
                )
            {
                match self.session.supersede_part_progress(&part.id) {
                    Ok(()) => {
                        self.project_reports_cache = None;
                        self.scope_reports_cache = None;
                        self.buffers.remove(&format!("{}.cut", prefix));
                        self.buffers.remove(&format!("{}.assembled", prefix));
                        self.field_errors.remove(&format!("{}.status", prefix));
                    }
                    Err(error) => {
                        self.field_errors
                            .insert(format!("{}.status", prefix), error);
                    }
                }
            }
        } else {
            self.progress_count_editor(ui, part, (cut, assembled), basis_quantity, false, &prefix);
            let correction=egui::CollapsingHeader::new("Correct recorded quantities")
                .id_salt(format!("{}.correction", prefix))
                .show(ui, |ui| {
                    ui.label("Use a correction when an earlier work count was entered incorrectly; this is recorded in build history.");
                    self.progress_count_editor(ui,part,(cut,assembled),basis_quantity,true,&format!("{prefix}.correction"));
                });
            self.remember(
                format!("{prefix}.correction.open"),
                &correction.header_response,
            );
        }
        if let Some(error) = self
            .field_errors
            .get(&format!("{prefix}.correction.status"))
        {
            ui.colored_label(Color32::RED, error);
        }
        if let Some(error) = self.field_errors.get(&format!("{}.status", prefix)) {
            ui.colored_label(Color32::RED, error);
        }
        if current
            && self.button(
                ui,
                &format!("workshop.assembly.inspect.{}", part.id),
                "Inspect part",
            )
        {
            self.open_detail(part.id.clone());
        }
    }

    fn progress_count_editor(
        &mut self,
        ui: &mut egui::Ui,
        part: &Part,
        accepted: (u32, u32),
        maximum: u32,
        correction: bool,
        prefix: &str,
    ) {
        let (accepted_cut, accepted_assembled) = accepted;
        let cut_key = format!("{prefix}.cut");
        let assembled_key = format!("{prefix}.assembled");
        ui.horizontal_wrapped(|ui| {
            ui.label("Recorded physical quantities");
            let cut_default = accepted_cut.to_string();
            let cut_response = {
                let draft = self.buffers.entry(cut_key.clone()).or_insert(cut_default);
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .id_salt(&cut_key)
                        .desired_width(52.)
                        .hint_text("cut"),
                )
            };
            self.remember(&cut_key, &cut_response);
            let assembled_default = accepted_assembled.to_string();
            let assembled_response = {
                let draft = self
                    .buffers
                    .entry(assembled_key.clone())
                    .or_insert(assembled_default);
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .id_salt(&assembled_key)
                        .desired_width(52.)
                        .hint_text("assembled"),
                )
            };
            self.remember(&assembled_key, &assembled_response);
            ui.label(format!("of {maximum}"));
            let button_key = if correction {
                format!("{prefix}.correct")
            } else {
                format!("{prefix}.record")
            };
            if self.button(
                ui,
                &button_key,
                if correction {
                    "Correct recorded quantities"
                } else {
                    "Record work"
                },
            ) {
                let cut = self
                    .buffers
                    .get(&cut_key)
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let assembled = self
                    .buffers
                    .get(&assembled_key)
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let result = match (cut, assembled) {
                    (Some(cut), Some(assembled)) if assembled <= cut && cut <= maximum => {
                        if correction {
                            self.session
                                .correct_part_quantities(&part.id, cut, assembled)
                        } else {
                            self.session
                                .record_part_quantities(&part.id, cut, assembled)
                        }
                    }
                    (Some(_), Some(_)) => Err(
                        "Counts must satisfy assembled <= cut <= original part quantity.".into(),
                    ),
                    _ => Err("Enter whole-number cut and assembled quantities.".into()),
                };
                match result {
                    Ok(()) => {
                        self.project_reports_cache = None;
                        self.scope_reports_cache = None;
                        self.buffers.retain(|key, _| {
                            !key.starts_with(&format!("workshop.progress.{}.", part.id))
                        });
                        self.field_errors.remove(&format!("{prefix}.status"));
                    }
                    Err(error) => {
                        self.field_errors.insert(format!("{prefix}.status"), error);
                    }
                }
            }
        });
    }
}
