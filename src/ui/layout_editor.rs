use super::*;

impl DesignerApp {
    /// Properties for selectable appliance openings and built-in planning groups.
    pub(super) fn layout_properties(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        let selected = self.selected.clone();
        if let Some((_room, run, opening)) = project.rooms.iter().find_map(|room| {
            room.runs.iter().find_map(|run| {
                run.appliance_openings
                    .iter()
                    .find(|o| o.id == selected)
                    .map(|o| (room, run, o))
            })
        }) {
            let run_id = run.id.clone();
            let opening_id = opening.id.clone();
            if opening.reserved_space {
                ui.heading("Reserved empty space");
                ui.small(
                    "This space stays empty. It has no cabinet parts, hardware, or purchase cost.",
                );
                let mut remove = false;
                if let Some(item) = project
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .find(|r| r.id == run_id)
                    .and_then(|r| r.appliance_openings.iter_mut().find(|o| o.id == opening_id))
                {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut item.name);
                    self.length(
                        ui,
                        "layout.opening.offset",
                        "Position from run start",
                        &mut item.offset,
                    );
                    self.length(
                        ui,
                        "layout.opening.width",
                        "Reserved width",
                        &mut item.width,
                    );
                    self.editor_disclosure(ui, "Height and depth", "Height and depth", false)
                        .show(ui, |ui| {
                            self.length(
                                ui,
                                "layout.opening.height",
                                "Reserved height",
                                &mut item.height,
                            );
                            self.length(
                                ui,
                                "layout.opening.depth",
                                "Reserved depth",
                                &mut item.depth,
                            );
                            self.length(
                                ui,
                                "layout.opening.mount",
                                "Bottom height",
                                &mut item.mount_height,
                            );
                        });
                    remove = self.button(ui, "layout.opening.delete", "Remove reservation");
                }
                if remove {
                    for run in project.rooms.iter_mut().flat_map(|r| &mut r.runs) {
                        run.appliance_openings.retain(|o| o.id != opening_id);
                    }
                    self.selected = run_id;
                }
                return true;
            }
            let linked_upper = project
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.cabinets)
                .find(|c| {
                    c.above_appliance
                        .as_ref()
                        .is_some_and(|link| link.opening_id == opening_id)
                })
                .map(|c| (c.id.clone(), c.name.clone()));
            ui.heading(&opening.name);
            ui.label(format!("{:?} · run {}", opening.kind, run.name));
            let mut add_fridge_upper = false;
            let mut next = project.clone();
            let changed = if let Some(item) = next
                .rooms
                .iter_mut()
                .flat_map(|r| &mut r.runs)
                .find(|r| r.id == run_id)
                .and_then(|r| r.appliance_openings.iter_mut().find(|o| o.id == opening_id))
            {
                let mut changed = false;
                changed |=
                    self.edit_length(ui, "layout.opening.offset", "Offset", &mut item.offset);
                changed |= self.edit_length(
                    ui,
                    "layout.opening.width",
                    "Clear opening width",
                    &mut item.width,
                );
                changed |= self.edit_length(
                    ui,
                    "layout.opening.height",
                    "Clear opening height",
                    &mut item.height,
                );
                changed |=
                    self.edit_length(ui, "layout.opening.depth", "Opening depth", &mut item.depth);
                changed |= self.edit_length(
                    ui,
                    "layout.opening.mount",
                    "Mount height",
                    &mut item.mount_height,
                );
                let name = ui.text_edit_singleline(&mut item.name);
                changed |= name.changed();
                if item.kind.is_misc_element() {
                    ui.small(
                        "Visual planning only. No cabinet parts or purchase quantities are added.",
                    );
                } else {
                    changed |= self.appliance_installation_fields(ui, item, &project.materials);
                }
                if item.supports_linked_upper() {
                    if let Some((cabinet_id, cabinet_name)) = &linked_upper {
                        ui.label(format!("Linked upper: {cabinet_name}"));
                        if self.button(
                            ui,
                            "layout.opening.inspect_fridge_upper",
                            format!("Inspect {cabinet_name}").as_str(),
                        ) {
                            self.select(cabinet_id.clone());
                        }
                    } else if self.button(
                        ui,
                        "layout.opening.add_fridge_upper",
                        &format!("Add cabinet above {}", item.kind.label().to_lowercase()),
                    ) {
                        add_fridge_upper = true;
                    }
                }
                if linked_upper.is_some() {
                    ui.label("Delete the linked upper before deleting this appliance opening.");
                } else if self.button(ui, "layout.opening.delete", "Delete opening") {
                    let mut deletion = project.clone();
                    for r in deletion.rooms.iter_mut().flat_map(|r| &mut r.runs) {
                        r.appliance_openings.retain(|o| o.id != opening_id);
                    }
                    self.proposal(deletion, true);
                }
                changed
            } else {
                false
            };
            if changed {
                *project = next;
            }
            if add_fridge_upper {
                self.add_refrigerator_upper(project, &opening_id);
            }
            return true;
        }
        if let Some((run, group)) = project.rooms.iter().flat_map(|r| &r.runs).find_map(|run| {
            run.built_ins
                .iter()
                .find(|g| g.id == selected)
                .map(|g| (run, g))
        }) {
            let run_id = run.id.clone();
            let group_id = group.id.clone();
            ui.heading(&group.name);
            ui.label(
                "Planning group · construction/mounting verification is separate from visual fit.",
            );
            let mut next = project.clone();
            let mut changed = false;
            if let Some(item) = next
                .rooms
                .iter_mut()
                .flat_map(|r| &mut r.runs)
                .find(|r| r.id == run_id)
                .and_then(|r| r.built_ins.iter_mut().find(|g| g.id == group_id))
            {
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.offset",
                    "Position on wall / island",
                    &mut item.offset,
                );
                changed |=
                    self.edit_length(ui, "layout.builtin.width", "Overall width", &mut item.width);
                changed |=
                    self.edit_length(ui, "layout.builtin.depth", "Overall depth", &mut item.depth);
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.height",
                    "Overall installed height",
                    &mut item.height,
                );
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.base",
                    "Base/platform height",
                    &mut item.base_height,
                );
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.trim",
                    "Ceiling trim",
                    &mut item.top_trim,
                );
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.ceiling_allowance",
                    "Ceiling installation allowance",
                    &mut item.ceiling_allowance,
                );
                changed |= self.edit_length(
                    ui,
                    "layout.builtin.side_allowance",
                    "Side scribe/filler allowance",
                    &mut item.side_allowance,
                );
                changed |= ui
                    .checkbox(&mut item.auto_height, "Fit height to ceiling")
                    .changed();
                changed |= ui
                    .checkbox(&mut item.construction_verified, "Construction verified")
                    .changed();
                let n = ui.text_edit_singleline(&mut item.source);
                changed |= n.changed();
                ui.label(format!(
                    "Face {} · offset {} · {} module column(s)",
                    item.row + 1,
                    item.offset,
                    item.columns.len()
                ));
                for (ci, column) in item.columns.iter_mut().enumerate() {
                    ui.label(format!(
                        "Column {} · {} module(s)",
                        ci + 1,
                        column.modules.len()
                    ));
                    changed |= self.edit_optional(
                        ui,
                        &format!("layout.builtin.column.{ci}"),
                        "Column width",
                        &mut column.width,
                    );
                    for (module_index, id) in column.modules.iter().enumerate() {
                        let module_name = project
                            .cabinet(id)
                            .map(|(_, _, cabinet)| cabinet.name.clone())
                            .unwrap_or_else(|| format!("Module {}", module_index + 1));
                        if self.button(
                            ui,
                            &format!("layout.builtin.module.{id}"),
                            &format!("Inspect {module_name}"),
                        ) {
                            self.select(id.clone());
                        }
                    }
                }
                if self.button(ui, "layout.builtin.resize", "Preview group resize") {
                    match crate::layout::resize_built_in(project, &group_id) {
                        Ok(p) => self.proposal(p, true),
                        Err(e) => self.status = e,
                    }
                }
            }
            self.built_in_structure(ui, project, &group_id);
            if changed {
                match crate::layout::resize_built_in(&next, &group_id) {
                    Ok(resized) => *project = resized,
                    Err(e) => self.status = e,
                }
            }
            return true;
        }
        false
    }

    pub(super) fn appliance_installation_fields(
        &mut self,
        ui: &mut egui::Ui,
        item: &mut ApplianceOpening,
        materials: &[Material],
    ) -> bool {
        let mut changed = false;
        changed |= self.edit_optional(
            ui,
            "layout.opening.body_width",
            "Appliance body width",
            &mut item.body_width,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.body_depth",
            "Appliance body depth",
            &mut item.body_depth,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.body_height",
            "Appliance body height",
            &mut item.body_height,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.clearance_left",
            "Clearance left",
            &mut item.clearance_left,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.clearance_right",
            "Clearance right",
            &mut item.clearance_right,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.clearance_top",
            "Clearance top",
            &mut item.clearance_top,
        );
        changed |= self.edit_optional(
            ui,
            "layout.opening.clearance_back",
            "Clearance back",
            &mut item.clearance_back,
        );
        changed |= self.opening_extras(ui, item, materials);
        ui.label("Appliance evidence");
        ui.label("Appliance model");
        let model = ui.text_edit_singleline(&mut item.model);
        self.remember("layout.opening.model", &model);
        changed |= model.changed();
        ui.label("Manufacturer/source reference");
        let source = ui.text_edit_singleline(&mut item.source);
        self.remember("layout.opening.source", &source);
        changed |= source.changed();
        changed |= ui
            .checkbox(
                &mut item.clearances_verified,
                "Supplied clearances verified",
            )
            .changed();
        changed
    }

    /// Align selected cabinet against another cabinet/opening in the same run.
    pub(super) fn alignment_controls(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some((_, run, cabinet)) = project.cabinet(&self.selected) else {
            return;
        };
        let cabinet_id = cabinet.id.clone();
        let targets: Vec<(String, String)> = run
            .cabinets
            .iter()
            .filter(|c| c.id != cabinet_id && c.row == cabinet.row)
            .map(|c| (c.id.clone(), c.name.clone()))
            .chain(
                run.appliance_openings
                    .iter()
                    .filter(|o| o.row == cabinet.row)
                    .map(|o| (o.id.clone(), o.name.clone())),
            )
            .collect();
        if targets.is_empty() {
            return;
        }
        let align = self
            .editor_disclosure(ui, "Align edges", "Align edges", false)
            .show(ui, |ui| {
                let chooser = egui::ComboBox::from_id_salt("layout.alignment.target")
                    .width((ui.available_width() - 8.).max(100.))
                    .truncate()
                    .selected_text(
                        targets
                            .iter()
                            .find(|(id, _)| id == &self.alignment_target)
                            .map(|(_, name)| name.as_str())
                            .unwrap_or("Choose cabinet or appliance"),
                    )
                    .show_ui(ui, |ui| {
                        for (id, name) in &targets {
                            let r =
                                ui.selectable_value(&mut self.alignment_target, id.clone(), name);
                            self.remember(format!("layout.alignment.target.{id}"), &r);
                        }
                    });
                self.remember("layout.alignment.target", &chooser.response);
                let target_selected = targets.iter().any(|(id, _)| id == &self.alignment_target);
                for (align, label) in [
                    (Alignment::Left, "Align left"),
                    (Alignment::Center, "Align center"),
                    (Alignment::Right, "Align right"),
                ] {
                    let r = ui.add_enabled(target_selected, egui::Button::new(label));
                    self.remember(format!("layout.align.{align:?}"), &r);
                    if r.clicked() {
                        match crate::layout::align_cabinet(
                            project,
                            &cabinet_id,
                            &self.alignment_target,
                            align,
                        ) {
                            Ok(p) => self.proposal(p, true),
                            Err(e) => self.status = e,
                        }
                    }
                    r.on_disabled_hover_text("Choose a cabinet or appliance to align with first.");
                }
            });
        self.remember_disclosure("cabinet.alignment", &align);
    }

    fn edit_length(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Length,
    ) -> bool {
        let before = *value;
        self.length(ui, key, label, value);
        before != *value
    }
    fn edit_optional(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Option<Length>,
    ) -> bool {
        let before = *value;
        self.optional_length(ui, key, label, value);
        before != *value
    }
}
