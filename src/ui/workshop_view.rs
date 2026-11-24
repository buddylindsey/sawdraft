use super::*;
use crate::build_packet::{AliasMap, BuildPacket, MeasurementKind, format_measurement};

impl DesignerApp {
    pub(super) fn workshop(&mut self, ui: &mut egui::Ui, _project: &mut Project) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Plans");
            for (tab, label, key) in [
                (
                    WorkshopTab::Assembly,
                    "Cabinet plans",
                    "workshop.tab.assembly",
                ),
                (WorkshopTab::Cutting, "Cut list", "workshop.tab.cutting"),
            ] {
                let response = ui.selectable_label(self.workshop_tab == tab, label);
                self.remember(key, &response);
                if response.clicked() {
                    self.workshop_tab = tab;
                }
            }
            if self.button(ui, "plans.print", "Print / export plans") {
                self.export();
            }
        });
        let scoped = match self.cached_reports(false) {
            Ok(r) => r,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let whole = match self.cached_reports(true) {
            Ok(r) => r,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let aliases = AliasMap::new(&whole.project, &whole.design);
        let packet = BuildPacket::new(&scoped.project, &scoped.design, &aliases);
        ui.small(format!(
            "{} cabinets · {} · revision {}",
            packet.cabinet_sheets.len(),
            self.scope_name(),
            self.session.project.revision
        ));
        ui.add_space(8.);
        if self.workshop_tab == WorkshopTab::Cutting {
            self.cutting(ui);
            return;
        }
        if packet.cabinet_sheets.is_empty() {
            ui.label("Add cabinets in Design to see their drawings and building plans.");
            return;
        }
        if !self
            .workshop_cabinet_id
            .as_ref()
            .is_some_and(|id| packet.cabinet_sheets.iter().any(|s| &s.cabinet.id == id))
        {
            self.workshop_cabinet_id = self
                .cabinet_id
                .clone()
                .filter(|id| packet.cabinet_sheets.iter().any(|s| &s.cabinet.id == id))
                .or_else(|| Some(packet.cabinet_sheets[0].cabinet.id.clone()));
        }
        let name = packet
            .cabinet_sheets
            .iter()
            .find(|s| Some(&s.cabinet.id) == self.workshop_cabinet_id.as_ref())
            .map(|s| s.cabinet.name.as_str())
            .unwrap_or("Choose cabinet");
        let response = egui::ComboBox::from_id_salt("workshop.cabinet.chooser")
            .width(300.)
            .selected_text(name)
            .show_ui(ui, |ui| {
                for sheet in &packet.cabinet_sheets {
                    let response = ui.selectable_value(
                        &mut self.workshop_cabinet_id,
                        Some(sheet.cabinet.id.clone()),
                        format!(
                            "{} · {}",
                            aliases.cabinet(&sheet.cabinet.id).unwrap_or("X00"),
                            sheet.cabinet.name
                        ),
                    );
                    self.remember(format!("plans.cabinet.{}", sheet.cabinet.id), &response);
                }
            });
        self.remember("plans.cabinet.chooser", &response.response);
        let Some(sheet) = packet
            .cabinet_sheets
            .iter()
            .find(|s| Some(&s.cabinet.id) == self.workshop_cabinet_id.as_ref())
        else {
            return;
        };
        let cabinet = sheet.cabinet;
        egui::ScrollArea::vertical().id_salt("workshop_assembly_details").show(ui,|ui| {
            self.widget_rects.insert("workshop.viewport".into(),ui.clip_rect());
            ui.add_space(12.);
            ui.heading(format!("{} · {}",aliases.cabinet(&cabinet.id).unwrap_or("X00"),cabinet.name));
            ui.label(format!("{} wide × {} high × {} deep · {} / {}",self.dimension(cabinet.width),self.dimension(cabinet.height),self.dimension(cabinet.depth),sheet.room.name,sheet.run.name));
            ui.horizontal_wrapped(|ui| {
                if self.button(ui,&format!("workshop.assembly.cabinet.{}",cabinet.id),"All sides & details"){self.open_detail(cabinet.id.clone());}
                if self.button(ui,"plans.edit","Edit in Design"){self.select(cabinet.id.clone());self.destination=Destination::Design;self.workspace=Workspace::Elevation;self.show_details=Some(true);}
            });
            let mut front=drawing::cabinet_scene(&scoped.project,&scoped.design,&cabinet.id,View::Front,None,false);
            let elevation=egui::CollapsingHeader::new("Cabinet drawing").default_open(true).show(ui,|ui|{self.thumbnail(ui,&mut front,&scoped.project,"workshop.build.front");});self.remember("plans.elevation",&elevation.header_response);
            if !sheet.local_checks.is_empty(){let checks=ui.collapsing(format!("Construction / installation checks ({})",sheet.local_checks.len()),|ui|{for issue in &sheet.local_checks{ui.label(issue);}});self.remember("plans.checks",&checks.header_response);}
            if let Some(assembly)=sheet.assembly {ui.collapsing("How to build this cabinet",|ui|{for (index,step) in assembly.steps.iter().enumerate().filter(|(_,s)|!s.trim().is_empty()){ui.label(format!("{}. {}",index+1,step));}});}
            for chunk in &sheet.chunks {
                ui.add_space(14.);
                egui::Frame::group(ui.style()).inner_margin(14.).show(ui,|ui| {
                    ui.set_min_width((ui.available_width()-8.).max(120.));
                    ui.heading(chunk.title);ui.add_space(6.);
                    let table_width=(ui.available_width()-48.).max(450.);
                    let widths=[table_width*0.30,40.,table_width*0.30,(table_width*0.40-40.).max(120.)];
                    egui::Grid::new(("plans.parts",&cabinet.id,chunk.title)).num_columns(4).striped(true).spacing([16.,10.]).show(ui,|ui| {
                        for (label,width) in ["Part / key","Qty","Material · thickness","Raw size W × L"].into_iter().zip(widths) {ui.add_sized([width,20.],egui::Label::new(egui::RichText::new(label).strong()));}ui.end_row();
                        for item in chunk.grouped_parts(){let part=item.part;
                            ui.vertical(|ui|{ui.set_width(widths[0]);let response=ui.link(&part.name);self.remember(format!("part.{}",part.id),&response);if response.clicked(){self.open_detail(part.id.clone());}ui.small(item.aliases.join(", "));});
                            ui.label(item.aliases.len().to_string());
                            ui.vertical(|ui|{ui.set_width(widths[2]);ui.label(scoped.project.material(&part.material_id).map(|m|m.name.as_str()).unwrap_or(&part.material_id));ui.small(format_measurement(part.thickness,MeasurementKind::Ordinary));});
                            ui.vertical(|ui|{ui.set_width(widths[3]);ui.label(format!("{} × {}",format_measurement(part.width,MeasurementKind::Ordinary),format_measurement(part.length,MeasurementKind::Ordinary)));ui.small(crate::workshop::grain_label(part.grain,part.allow_rotation));if part.width!=part.finished_width||part.length!=part.finished_length{ui.small(format!("Finished {} × {}",format_measurement(part.finished_width,MeasurementKind::Ordinary),format_measurement(part.finished_length,MeasurementKind::Ordinary)));}});
                            ui.end_row();
                        }
                    });
                    ui.push_id(("plans.details",&cabinet.id,chunk.title),|ui|{ui.collapsing("Joint, machining & part drawings",|ui| {
                        for item in chunk.grouped_parts(){let part=item.part;ui.strong(&part.name);
                            for machining in &part.machining{ui.label(crate::build_packet::format_machining(part,machining));ui.small(&machining.note);
                                if part.role.to_ascii_lowercase().contains("case-side")&&(machining.kind.contains("rabbet")||machining.kind.contains("groove")){let mut joint=crate::build_packet::joint_scene(part,machining);self.thumbnail(ui,&mut joint,&scoped.project,&format!("plans.joint.{}.{}",part.id,machining.kind));}
                            }
                            let mut scene=crate::build_packet::part_scene(&scoped.project,&scoped.design,&part.id,true);self.thumbnail(ui,&mut scene,&scoped.project,&format!("plans.part.{}",part.id));
                        }
                    });});
                });
            }
            if !sheet.openings.is_empty(){ui.add_space(14.);ui.heading("Individual drawers & openings");for(index,opening)in sheet.openings.iter().enumerate(){ui.label(format!("{} · clear {} × {} · visible front {} × {}",index+1,format_measurement(opening.width,MeasurementKind::Ordinary),format_measurement(opening.height,MeasurementKind::Ordinary),format_measurement(opening.front_width,MeasurementKind::Ordinary),format_measurement(opening.front_height,MeasurementKind::Ordinary)));if let(Some(inside),Some(outside))=(opening.drawer_inside_width,opening.drawer_outside_width){ui.small(format!("Box inside {} · outside {} · height {}",format_measurement(inside,MeasurementKind::MetricCritical),format_measurement(outside,MeasurementKind::MetricCritical),opening.drawer_box_height.map(|v|format_measurement(v,MeasurementKind::MetricCritical)).unwrap_or_else(||"not calculated".into())));}}}
            ui.collapsing("Hardware & installation dimensions",|ui|{for usage in &sheet.hardware{let item=scoped.project.hardware_item(&usage.hardware_id);ui.label(format!("{} × {}",usage.quantity,item.map(|h|h.name.as_str()).unwrap_or("Unspecified hardware")));if let Some(slide)=item.and_then(|h|h.slide.as_ref()){ui.small(format!("Width deduction {} · drawer length {} · notch {} × {} · hook bore {} / depth {}",format_measurement(slide.inside_width_deduction,MeasurementKind::MetricCritical),format_measurement(slide.drawer_length,MeasurementKind::MetricCritical),format_measurement(slide.notch_width,MeasurementKind::MetricCritical),format_measurement(slide.notch_height,MeasurementKind::MetricCritical),format_measurement(slide.hook_diameter,MeasurementKind::MetricCritical),format_measurement(slide.hook_depth,MeasurementKind::MetricCritical)));}}});
            ui.collapsing("Advanced · original recorded physical work",|ui|{for part in scoped.design.parts.iter().filter(|p|p.cabinet_id==cabinet.id){if whole.project.progress.contains_key(&part.id){ui.strong(&part.name);self.part_progress_controls(ui,&whole.project,part);}}});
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
                    let mut project_preview = project.clone();
                    self.paint_static_scene(ui, scene.clone(), &mut project_preview);
                },
            );
        });
        self.zoom = zoom;
        self.pan = pan;
        self.selected = selected;
    }

    pub(super) fn part_progress_controls(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        part: &Part,
    ) {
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
