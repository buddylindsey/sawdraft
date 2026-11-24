use super::*;

impl DesignerApp {
    /// Run tools use the same gaps/constraints as placement and reports.
    pub(super) fn layout_tools(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let run_id = self.run_id.clone();
        let Some((room, run)) = crate::layout::run(project, &run_id) else {
            ui.label("Add or select a straight run to begin.");
            return;
        };
        let run_name = run.name.clone();
        let run_length = run.length;
        let z = if self.layout_band_upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let height = if self.layout_band_upper {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(run_name);
            let response = ui.checkbox(&mut self.snap_enabled, "Snap");
            self.remember("layout.snap", &response);
            ui.checkbox(&mut self.layout_band_upper, "Upper area");
            if run.kind == RunKind::Island {
                for (row, label) in [(0u8, "Face 1"), (1u8, "Face 2")] {
                    let response = ui.selectable_value(&mut self.face, row, label);
                    self.remember(format!("layout.row.{row}"), &response);
                }
            } else {
                self.face = 0;
            }
        });
        let row = self.face;
        let gaps = crate::layout::gaps(project, &run_id, row, z, height);
        let free = gaps
            .iter()
            .map(|g| g.end - g.start)
            .fold(Length::ZERO, |a, b| a + b);
        ui.label(format!(
            "{} · reserved / occupied {} of {} · free {}",
            if self.layout_band_upper {
                "Upper area"
            } else {
                "Lower area"
            },
            self.dimension(run_length - free),
            self.dimension(run_length),
            self.dimension(free)
        ));
        self.layout_gaps = gaps.clone();
        if let Some(selected) = self.selected_gap.clone() {
            self.selected_gap = gaps
                .iter()
                .find(|g| {
                    g.run_id == selected.run_id
                        && g.row == selected.row
                        && g.z == selected.z
                        && g.start == selected.start
                        && g.end == selected.end
                })
                .cloned();
        }
        ui.horizontal_wrapped(|ui| {
            let menu = ui.menu_button("Choose empty space", |ui| {
                for (index, gap) in gaps.iter().enumerate() {
                    let r = ui.button(format!(
                        "{} wide at {}",
                        self.dimension(gap.end - gap.start),
                        self.dimension(gap.start)
                    ));
                    self.remember(format!("layout.gap.{index}"), &r);
                    if r.clicked() {
                        self.select(crate::drawing::gap_id(gap));
                        ui.close();
                    }
                }
            });
            self.remember("layout.empty_menu", &menu.response);
            if let Some(gap) = self.selected_gap.clone() {
                if self.button(ui, "layout.add_here", "Add here") {
                    let id = crate::drawing::gap_id(&gap);
                    if self.selected != id {
                        self.select(id);
                    }
                    self.show_details = Some(true);
                }
            } else {
                ui.label("Click an empty area in the drawing to add something there.");
            }
        });
        ui.collapsing("Advanced arrangement", |ui| {
            if let Some(gap) = self.selected_gap.clone() {
                for (key, label, custom) in [
                    ("standard", "Suggest standard cabinets", false),
                    ("custom", "Suggest custom fit", true),
                ] {
                    if self.button(ui, &format!("layout.gap.{key}"), label) {
                        match crate::layout::suggest_gap(project, &gap, custom) {
                            Ok(next) => self.proposal(next, true),
                            Err(e) => self.status = e,
                        }
                    }
                }
                if self.button(ui, "layout.gap.close", "Close this empty space") {
                    match crate::layout::close_gap(project, &gap) {
                        Ok(next) => self.proposal(next, true),
                        Err(e) => self.status = e,
                    }
                }
            }
            if self.button(ui, "layout.builtin.add", "Add floor-to-ceiling built-in") {
                match crate::layout::add_built_in(project, &run_id) {
                    Ok(next) => {
                        if let Some((_, r)) = crate::layout::run(&next, &run_id)
                            && let Some(g) = r.built_ins.last()
                        {
                            self.selected = g.id.clone();
                            self.cabinet_id = None;
                            self.workspace = Workspace::Elevation;
                        }
                        self.proposal(next, true);
                    }
                    Err(e) => self.status = e,
                }
            }
        });
    }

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
                    ui.collapsing("Height and depth", |ui| {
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
                changed |= self.opening_extras(ui, item, &project.materials);
                let name = ui.text_edit_singleline(&mut item.name);
                changed |= name.changed();
                ui.label("Appliance evidence");
                ui.label("Appliance model");
                let model = ui.text_edit_singleline(&mut item.model);
                changed |= model.changed();
                ui.label("Manufacturer/source reference");
                let source = ui.text_edit_singleline(&mut item.source);
                changed |= source.changed();
                changed |= ui
                    .checkbox(
                        &mut item.clearances_verified,
                        "Supplied clearances verified",
                    )
                    .changed();
                if item.kind == ApplianceKind::Refrigerator {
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
                        "Add cabinet above refrigerator",
                    ) {
                        match crate::layout::add_fridge_upper(project, &opening_id) {
                            Ok(p) => self.proposal(p, true),
                            Err(e) => self.status = e,
                        }
                    }
                }
                if linked_upper.is_some() {
                    ui.label("Delete the linked upper before deleting this refrigerator opening.");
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
                    "Run position",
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

    /// Align selected cabinet against another cabinet/opening in the same run.
    pub(super) fn alignment_controls(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some((_, run, cabinet)) = project.cabinet(&self.selected) else {
            return;
        };
        let cabinet_id = cabinet.id.clone();
        let run_id = run.id.clone();
        let targets: Vec<(String, String)> = run
            .cabinets
            .iter()
            .filter(|c| c.id != cabinet_id)
            .map(|c| (c.id.clone(), c.name.clone()))
            .chain(
                run.appliance_openings
                    .iter()
                    .map(|o| (o.id.clone(), o.name.clone())),
            )
            .collect();
        ui.collapsing("Align with same-run item", |ui| {
            egui::ComboBox::from_id_salt("layout.alignment.target")
                .selected_text(if self.alignment_target.is_empty() {
                    "Choose reference"
                } else {
                    &self.alignment_target
                })
                .show_ui(ui, |ui| {
                    for (id, name) in &targets {
                        let r = ui.selectable_value(&mut self.alignment_target, id.clone(), name);
                        self.remember(format!("layout.alignment.target.{id}"), &r);
                    }
                });
            for (align, label) in [
                (Alignment::Left, "Align left"),
                (Alignment::Center, "Align center"),
                (Alignment::Right, "Align right"),
            ] {
                if self.button(ui, &format!("layout.align.{align:?}"), label) {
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
            }
        });
        let _ = run_id;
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
