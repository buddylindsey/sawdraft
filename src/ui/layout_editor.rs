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
            room.ceiling - z - run.ceiling_allowance
        } else {
            run.counter_height
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(run_name);
            let response = ui.checkbox(&mut self.snap_enabled, "Snap");
            self.remember("layout.snap", &response);
            ui.checkbox(&mut self.layout_band_upper, "Upper band");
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
                "Upper band"
            } else {
                "Base band"
            },
            run_length - free,
            run_length,
            free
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
            for (index, gap) in gaps.iter().enumerate() {
                let response = ui.selectable_label(
                    self.selected_gap
                        .as_ref()
                        .is_some_and(|g| g.start == gap.start && g.end == gap.end),
                    format!("Gap {}: {}", index + 1, gap.end - gap.start),
                );
                self.remember(format!("layout.gap.{index}"), &response);
                if response.clicked() {
                    self.selected_gap = Some(gap.clone());
                }
            }
            if let Some(gap) = self.selected_gap.clone() {
                for (key, label, custom) in [
                    ("standard", "Suggest standard cabinets", false),
                    ("custom", "Suggest custom fit", true),
                ] {
                    if self.button(ui, &format!("layout.gap.{key}"), label) {
                        match crate::layout::suggest_gap(project, &gap, custom) {
                            Ok(p) => self.proposal(p, true),
                            Err(e) => self.status = e,
                        }
                    }
                }
                if self.button(ui, "layout.gap.close", "Close gap") {
                    match crate::layout::close_gap(project, &gap) {
                        Ok(p) => self.proposal(p, true),
                        Err(e) => self.status = e,
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui|{
            let menu=ui.menu_button("Add appliance opening",|ui|{
                for (kind,label,width,height,depth) in [
                    (ApplianceKind::Range,"Range",l("30"),l("36"),l("25")),
                    (ApplianceKind::Dishwasher,"Dishwasher",l("24"),l("34"),l("24")),
                    (ApplianceKind::IceMachine,"Ice machine",l("15"),l("34"),l("24")),
                    (ApplianceKind::Refrigerator,"Refrigerator",l("36"),l("72"),l("30")),
                    (ApplianceKind::Other,"Other",l("24"),l("34"),l("24"))]{
                    if self.button(ui,&format!("layout.add.{kind:?}"),label){
                        let free=crate::layout::gaps(project,&run_id,row,Length::ZERO,height);
                        if let Some(gap)=free.into_iter().find(|g|g.end-g.start>=width){
                            let mut next=project.clone();let id=new_id("opening");
                            if let Some(r)=next.rooms.iter_mut().flat_map(|r|&mut r.runs).find(|r|r.id==run_id){
                                r.appliance_openings.push(ApplianceOpening{id:id.clone(),name:format!("{label} opening"),kind,row,offset:gap.start,width,depth,mount_height:Length::ZERO,height,
                                    body_width:None,body_depth:None,body_height:None,clearance_left:None,clearance_right:None,clearance_top:None,clearance_back:None,
                                    model:String::new(),source:String::new(),clearances_verified:false,service_zones:vec![],door_swing_zones:vec![],enclosure_panels:vec![]});
                            }
                            self.selected=id;self.cabinet_id=None;self.workspace=Workspace::Elevation;self.proposal(next,true);
                        }else{self.status=format!("No available floor-level gap fits this {width}-wide opening. Adjust the run or cabinets.");}
                        ui.close();
                    }
                }
            });self.remember("layout.add_menu",&menu.response);
            if self.button(ui,"layout.builtin.add","Add floor-to-ceiling built-in"){
                match crate::layout::add_built_in(project,&run_id){
                    Ok(next)=>{
                        if let Some((_,r))=crate::layout::run(&next,&run_id)&&let Some(g)=r.built_ins.last(){self.selected=g.id.clone();self.cabinet_id=None;self.workspace=Workspace::Elevation;}
                        self.proposal(next,true);
                    }
                    Err(e)=>self.status=e,
                }
            }
        });
        ui.small("Appliance presets are editable planning placeholders. Enter the selected model's required opening and clearances.");
        ui.collapsing("Independent cabinet kick plates", |ui| {
            if self.button(
                ui,
                "layout.platform.materialize",
                "Create individual kick plates",
            ) {
                let mut next = project.clone();
                crate::layout::materialize_platforms(&mut next);
                self.proposal(next, true);
            }
            let spans = crate::layout::run(project, &run_id)
                .and_then(|(_, r)| r.platform_spans.clone())
                .unwrap_or_default();
            for span in spans {
                ui.push_id(&span.id, |ui| {
                    let owner = span
                        .members
                        .first()
                        .and_then(|id| project.cabinet(id))
                        .map(|(_, _, c)| c.name.as_str())
                        .unwrap_or("Separate base");
                    ui.label(format!("{owner} · {} wide at {}", span.width, span.offset));
                    if self.button(
                        ui,
                        &format!("layout.platform.remove.{}", span.id),
                        "Remove this kick plate",
                    ) {
                        let mut next = project.clone();
                        if let Some(r) = next
                            .rooms
                            .iter_mut()
                            .flat_map(|r| &mut r.runs)
                            .find(|r| r.id == run_id)
                            && let Some(spans) = &mut r.platform_spans
                        {
                            spans.retain(|s| s.id != span.id);
                        }
                        self.proposal(next, true);
                    }
                    let mut next = project.clone();
                    let mut changed = false;
                    if let Some(item) = next
                        .rooms
                        .iter_mut()
                        .flat_map(|r| &mut r.runs)
                        .find(|r| r.id == run_id)
                        .and_then(|r| r.platform_spans.as_mut())
                        .and_then(|v| v.iter_mut().find(|s| s.id == span.id))
                    {
                        changed |= self.edit_length(
                            ui,
                            &format!("layout.platform.{}.offset", span.id),
                            "Offset",
                            &mut item.offset,
                        );
                        changed |= self.edit_length(
                            ui,
                            &format!("layout.platform.{}.width", span.id),
                            "Width",
                            &mut item.width,
                        );
                        changed |= self.edit_length(
                            ui,
                            &format!("layout.platform.{}.depth", span.id),
                            "Depth",
                            &mut item.depth,
                        );
                        changed |= self.edit_length(
                            ui,
                            &format!("layout.platform.{}.height", span.id),
                            "Base height",
                            &mut item.platform.height,
                        );
                        changed |= self.edit_length(
                            ui,
                            &format!("layout.platform.{}.setback", span.id),
                            "Setback",
                            &mut item.platform.setback,
                        );
                        changed |= ui.checkbox(&mut item.platform.enabled, "Enabled").changed();
                    }
                    if changed {
                        self.proposal(next, true);
                    }
                });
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
                let model = ui.text_edit_singleline(&mut item.model);
                changed |= model.changed();
                let source = ui.text_edit_singleline(&mut item.source);
                changed |= source.changed();
                changed |= ui
                    .checkbox(
                        &mut item.clearances_verified,
                        "Supplied clearances verified",
                    )
                    .changed();
                if item.kind == ApplianceKind::Refrigerator
                    && self.button(
                        ui,
                        "layout.opening.add_fridge_upper",
                        "Preview cabinet above refrigerator",
                    )
                {
                    match crate::layout::add_fridge_upper(project, &opening_id) {
                        Ok(p) => self.proposal(p, true),
                        Err(e) => self.status = e,
                    }
                }
                let referenced = project
                    .rooms
                    .iter()
                    .flat_map(|r| &r.runs)
                    .flat_map(|r| &r.cabinets)
                    .any(|c| {
                        c.above_appliance
                            .as_ref()
                            .is_some_and(|f| f.opening_id == opening_id)
                    });
                if referenced {
                    ui.label("This refrigerator opening is linked to a cabinet above; remove or relink that cabinet first.");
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
                    for id in &column.modules {
                        if self.button(
                            ui,
                            &format!("layout.builtin.module.{id}"),
                            &format!("Inspect module {id}"),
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
