use super::*;
use crate::measure::DisplayUnits;
impl DesignerApp {
    pub(super) fn contextual_target(&mut self, ui: &mut egui::Ui) {
        let prefix = match self.destination {
            Destination::Materials => "Materials for",
            Destination::Workshop => {
                if self.workshop_tab == WorkshopTab::Cutting {
                    "Cutting for"
                } else {
                    "Assembly for"
                }
            }
            Destination::Progress => "Progress for",
            Destination::Design => return,
        };
        let project = self.session.project.clone();
        let target_label = self.scope_name();
        let mut selected = self.output_target.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{prefix}:"));
            let combo = egui::ComboBox::from_id_salt("scope.selector")
                .selected_text(&target_label)
                .width(260.)
                .show_ui(ui, |ui| {
                    let id = project.id.clone();
                    let response = ui.selectable_value(
                        &mut selected,
                        id.clone(),
                        format!("Project · {}", project.name),
                    );
                    self.remember("target.project", &response);
                    for room in &project.rooms {
                        let room_id = room.id.clone();
                        let label = format!("Room · {}", room.name);
                        let response = ui.selectable_value(&mut selected, room_id, label);
                        self.remember(format!("target.room.{}", room.id), &response);
                        for run in &room.runs {
                            let run_id = run.id.clone();
                            let label = format!("Run · {} / {}", room.name, run.name);
                            let response = ui.selectable_value(&mut selected, run_id, label);
                            self.remember(format!("target.run.{}", run.id), &response);
                            for cabinet in &run.cabinets {
                                let cabinet_id = cabinet.id.clone();
                                let label = format!(
                                    "Cabinet · {} / {} / {}",
                                    room.name, run.name, cabinet.name
                                );
                                let response =
                                    ui.selectable_value(&mut selected, cabinet_id, label);
                                self.remember(format!("target.cabinet.{}", cabinet.id), &response);
                            }
                            for builtin in &run.built_ins {
                                let builtin_id = builtin.id.clone();
                                let label = format!(
                                    "Built-in · {} / {} / {}",
                                    room.name, run.name, builtin.name
                                );
                                let response =
                                    ui.selectable_value(&mut selected, builtin_id, label);
                                self.remember(format!("target.builtin.{}", builtin.id), &response);
                            }
                        }
                    }
                });
            self.remember("scope.selector", &combo.response);
        });
        if selected != self.output_target {
            self.output_scope = if selected == project.id {
                OutputScope::Project
            } else if project.rooms.iter().any(|room| room.id == selected) {
                OutputScope::Room
            } else if project
                .rooms
                .iter()
                .flat_map(|room| &room.runs)
                .any(|run| run.id == selected)
            {
                OutputScope::Run
            } else if project
                .rooms
                .iter()
                .flat_map(|room| &room.runs)
                .flat_map(|run| &run.cabinets)
                .any(|cabinet| cabinet.id == selected)
            {
                OutputScope::Cabinet
            } else {
                OutputScope::BuiltIn
            };
            self.output_target = selected;
        }
        if target_label.starts_with("Target no longer exists") {
            ui.colored_label(Color32::from_rgb(160, 70, 30), "This saved target no longer exists. Choose a valid project, room, run, cabinet or built-in above.");
        }
    }

    pub(super) fn open_detail(&mut self, id: String) {
        if self.detail_return.is_none() {
            self.detail_return = Some(DetailReturn {
                destination: self.destination,
                workspace: self.workspace,
                part_view: self.part_view,
                zoom: self.zoom,
                pan: self.pan,
                show_details: self.show_details,
                show_house: self.show_house,
            });
            self.zoom = 1.;
            self.pan = Vec2::ZERO;
        }
        self.select(id.clone());
        let part = self.session.design.parts.iter().find(|part| part.id == id);
        let cabinet_id = part.map(|part| part.cabinet_id.clone()).or_else(|| {
            self.session
                .project
                .cabinet(&id)
                .map(|(_, _, cabinet)| cabinet.id.clone())
        });
        if self.cabinet_id != cabinet_id {
            self.view = View::Front;
        }
        self.cabinet_id = cabinet_id;
        self.part_view = part.is_some();
        self.workspace = Workspace::Cabinet;
    }

    pub(super) fn close_detail(&mut self) {
        if let Some(origin) = self.detail_return.take() {
            self.destination = origin.destination;
            self.workspace = origin.workspace;
            self.part_view = origin.part_view;
            self.zoom = origin.zoom;
            self.pan = origin.pan;
            self.show_details = origin.show_details;
            self.show_house = origin.show_house;
        }
    }

    pub(super) fn toolbar(&mut self, ctx: &egui::Context, enabled: bool) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            if !enabled {
                ui.disable();
            }
            ui.horizontal_wrapped(|ui| {
                ui.add_sized(
                    [
                        if ctx.content_rect().width() < 1200. {
                            180.
                        } else {
                            250.
                        },
                        24.,
                    ],
                    egui::Label::new(egui::RichText::new(&self.session.project.name).strong())
                        .truncate(),
                )
                .on_hover_text(&self.session.project.name);
                ui.label(if self.session.dirty {
                    "Unsaved changes"
                } else if self.session.path.is_none() {
                    "Not saved yet"
                } else {
                    "Saved"
                });
                let file_menu = ui.menu_button("File", |ui| {
                    if self.button(ui, "new", "New") {
                        self.request_replace(ReplaceAction::New);
                        ui.close();
                    }
                    if self.button(ui, "open", "Open…")
                        && let Some(p) = rfd::FileDialog::new()
                            .add_filter("Cabinet JSON", &["json"])
                            .pick_file()
                    {
                        self.request_replace(ReplaceAction::Open(p));
                        ui.close();
                    }
                    if self.button(ui, "save_as", "Save As…") {
                        self.save_requested = Some(true);
                        ui.close();
                    }
                    if self.button(ui, "import", "Import JSON…") {
                        self.import_open = true;
                        ui.close();
                    }
                    if self.button(ui, "source", "Source JSON") {
                        self.advanced_text =
                            serde_json::to_string_pretty(&self.session.project).unwrap_or_default();
                        self.advanced_open = true;
                        ui.close();
                    }
                    if self.button(ui, "export", "Export PDF + CSV") {
                        self.export();
                        ui.close();
                    }
                });
                self.remember("file.menu", &file_menu.response);
                if self.button(ui, "save", "Save") {
                    self.save_requested = Some(false);
                }
                if self.button(ui, "undo", "Undo") {
                    self.session.undo();
                    self.clear_input_drafts();
                }
                if self.button(ui, "redo", "Redo") {
                    self.session.redo();
                    self.clear_input_drafts();
                }
                ui.label(format!("Revision {}", self.session.project.revision));
                let old = self.units;
                let combo = egui::ComboBox::from_id_salt("display_units")
                    .selected_text(match self.units {
                        DisplayUnits::Inches => "Inches",
                        DisplayUnits::Millimeters => "Millimeters",
                    })
                    .show_ui(ui, |ui| {
                        for (units, label) in [
                            (DisplayUnits::Inches, "Inches"),
                            (DisplayUnits::Millimeters, "Millimeters"),
                        ] {
                            let r = ui.selectable_value(&mut self.units, units, label);
                            self.remember(format!("units.{units:?}"), &r);
                        }
                    });
                self.remember("units.selector", &combo.response);
                if self.units != old {
                    self.buffers.clear();
                    self.dirty_fields.clear();
                    self.status =
                        "Display units changed; exact design dimensions are unchanged.".into();
                }
                ui.menu_button("Settings", |ui| {
                    if self.button(ui, "settings.project", "Project settings") {
                        self.show_details = Some(true);
                        self.select(self.session.project.id.clone());
                        ui.close();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for (destination, label) in [
                    (Destination::Design, "Design"),
                    (Destination::Materials, "Materials"),
                    (Destination::Workshop, "Workshop"),
                    (Destination::Progress, "Progress"),
                ] {
                    let r = ui.selectable_label(self.destination == destination, label);
                    self.remember(format!("destination.{destination:?}"), &r);
                    if r.clicked() && self.destination != destination {
                        if self.detail_return.is_some() {
                            self.close_detail();
                        }
                        self.destination = destination;
                        if destination == Destination::Design {
                            self.show_details = None;
                        }
                        if destination != Destination::Design {
                            self.show_details = Some(false);
                        }
                        match destination {
                            Destination::Design => self.workspace = Workspace::Elevation,
                            Destination::Materials => self.workspace = Workspace::Purchases,
                            Destination::Workshop => self.workspace = Workspace::Cutting,
                            Destination::Progress => {}
                        }
                    }
                }
            });
            if self.destination == Destination::Design {
                ui.horizontal_wrapped(|ui| {
                    let compact = ctx.content_rect().width() < 1200.;
                    if self.destination == Destination::Design {
                        ui.separator();
                        let add_menu = ui.menu_button("Space", |ui| {
                            if self.button(ui, "space.add_room", "Add room") {
                                self.status = "add-room-request".into();
                                ui.close();
                            }
                            if self.button(ui, "space.add_run", "Add straight run") {
                                self.status = "add-run-request".into();
                                ui.close();
                            }
                            if self.button(ui, "space.add_island", "Add island") {
                                self.status = "add-island-request".into();
                                ui.close();
                            }
                            if self.button(ui, "space.room_details", "Room measurements") {
                                self.select(self.room_id.clone());
                                self.show_details = Some(true);
                                ui.close();
                            }
                            if !self.run_id.is_empty()
                                && self.button(ui, "space.run_details", "Run measurements")
                            {
                                self.select(self.run_id.clone());
                                self.show_details = Some(true);
                                ui.close();
                            }
                        });
                        self.remember("space.menu", &add_menu.response);
                        let project = self.session.project.clone();
                        egui::ComboBox::from_id_salt("design_room")
                            .selected_text(
                                project
                                    .rooms
                                    .iter()
                                    .find(|r| r.id == self.room_id)
                                    .map(|r| r.name.clone())
                                    .unwrap_or_else(|| "Choose room".into()),
                            )
                            .show_ui(ui, |ui| {
                                for room in &project.rooms {
                                    let id = room.id.clone();
                                    let name = room.name.clone();
                                    let first_run = room.runs.first().map(|run| run.id.clone());
                                    let r = ui.selectable_label(self.room_id == id, &name);
                                    self.remember(format!("room.{id}"), &r);
                                    if r.clicked() {
                                        if self.detail_return.is_some() {
                                            self.close_detail();
                                        }
                                        self.workspace = Workspace::Elevation;
                                        self.select(id);
                                        self.run_id = first_run.unwrap_or_default();
                                    }
                                }
                            });
                        if let Some(room) =
                            project.rooms.iter().find(|r| r.id == self.room_id).cloned()
                        {
                            egui::ComboBox::from_id_salt("design_run")
                                .selected_text(
                                    room.runs
                                        .iter()
                                        .find(|r| r.id == self.run_id)
                                        .map(|r| r.name.clone())
                                        .unwrap_or_else(|| "Choose run".into()),
                                )
                                .show_ui(ui, |ui| {
                                    for run in &room.runs {
                                        let id = run.id.clone();
                                        let name = run.name.clone();
                                        let r = ui.selectable_label(self.run_id == id, &name);
                                        self.remember(format!("run.{id}"), &r);
                                        if r.clicked() {
                                            if self.detail_return.is_some() {
                                                self.close_detail();
                                            }
                                            self.workspace = Workspace::Elevation;
                                            self.select(id);
                                        }
                                    }
                                });
                        }
                        let mut house = self.show_house.unwrap_or(!compact);
                        let house_response = ui.checkbox(&mut house, "Navigator");
                        self.remember("panels.house", &house_response);
                        if house_response.changed() {
                            self.show_house = Some(house);
                        }
                        let mut details = self.show_details.unwrap_or(!compact);
                        let details_response = ui.checkbox(&mut details, "Inspector");
                        self.remember("panels.details", &details_response);
                        if details_response.changed() {
                            self.show_details = Some(details);
                        }
                        if self.button(ui, "design.add", "Add") {
                            let project = self.session.project.clone();
                            self.begin_add(&project);
                        }
                    }
                });
            }
        });
    }
    pub(super) fn setup_guidance(&mut self, ui: &mut egui::Ui, p: &mut Project) {
        if p.rooms.is_empty() {
            ui.label("Start: add a room, then enter its measured dimensions.");
            return;
        }
        let Some((_, run)) = crate::layout::run(p, &self.run_id) else {
            ui.horizontal_wrapped(|ui| {
                ui.label("Next: enter your room measurements in Details, then add a run.");
                if self.button(ui, "guide.details", "Room measurements") {
                    self.show_details = Some(true);
                    self.selected = self.room_id.clone();
                }
                if self.button(ui, "guide.run", "Add straight run") {
                    self.add_run(p, RunKind::Wall);
                    self.show_house = Some(true);
                }
            });
            return;
        };
        let empty = run.cabinets.is_empty() && run.appliance_openings.is_empty();
        if empty {
            ui.label(
                "Choose a cabinet for this run with Add, or click an empty area in the elevation.",
            );
        } else if run.cabinets.is_empty() {
            ui.label(
                "Choose a cabinet for an open area with Add, or click that area in the elevation.",
            );
        }
    }
    pub(super) fn issues_panel(&mut self, ctx: &egui::Context, enabled: bool) {
        egui::TopBottomPanel::bottom("issues").resizable(true).default_height(if self.show_checks {155.} else {38.}).min_height(35.).max_height(210.).show(ctx,|ui|{
            if !enabled{ui.disable();}
            let mut groups:BTreeMap<(u8,String,String,String,String),Vec<Issue>>=BTreeMap::new();
            for issue in &self.session.design.issues{
                let severity=match issue.severity{Severity::Error=>0,Severity::Provisional=>1,Severity::Warning=>2};
                groups.entry((severity,self.object_name(&issue.entity_id),issue_owner_for(&self.session.project,&issue.entity_id),issue.field.clone(),issue.message.clone())).or_default().push(issue.clone());
            }
            ui.horizontal_wrapped(|ui|{
                ui.strong(format!("Review · {} task(s)",groups.len()));
                let r=ui.checkbox(&mut self.show_checks,"Show checks");self.remember("checks.toggle",&r);
                if !self.field_errors.is_empty(){ui.colored_label(Color32::from_rgb(170,45,25),"Last edit rejected — accepted design unchanged. Correct the marked field.");}
                else{ui.label(&self.status);}
            });
            if !self.show_checks { return; }
            egui::ScrollArea::vertical().id_salt("issues_scroll").show(ui,|ui|{
                if groups.is_empty()&&self.field_errors.is_empty(){ui.colored_label(Color32::from_rgb(30,111,106),"Accepted design has no issues. Review the cutting plan before making cuts.");}
                for (i,((severity,name,_owner,field,message),members)) in groups.into_iter().enumerate(){
                    let label=match severity{0=>"Fix",1=>"Verify",_=>"Note"};
                    let text=format!("{label} · {name}: {message}{}",if members.len()>1{format!(" ({} occurrences)",members.len())}else{String::new()});
                    let r=ui.add(egui::Button::new(text).wrap());self.remember(format!("issue.{i}"),&r);
                    if r.clicked(){self.show_details=Some(true);self.select(self.object_target(&members[0].entity_id));self.status=format!("{name}: {message}");}
                    let details=egui::CollapsingHeader::new("Affected items / technical details").id_salt(("issue_details",i)).show(ui,|ui|{let mut shown=std::collections::BTreeSet::new();for item in &members{
                        if !shown.insert(&item.entity_id){continue;}
                        let label=self.issue_item_name(&item.entity_id);
                        if self.button(ui,&format!("issue.inspect.{}",item.entity_id),&format!("Inspect {label}")){self.show_details=Some(true);self.select(self.object_target(&item.entity_id));}
                        ui.small(&item.entity_id);
                    }ui.small(format!("Controlling input: {field}"));});self.remember(format!("issue.details.{i}"),&details.header_response);
                }
            });
        });
    }
    fn issue_item_name(&self, id: &str) -> String {
        for c in self
            .session
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
        {
            if let Some((index, f)) = c
                .sections
                .iter()
                .flat_map(|s| &s.fronts)
                .enumerate()
                .find(|(_, f)| f.id == id)
            {
                return format!(
                    "{} · {} {}",
                    c.name,
                    if f.kind == FrontKind::Drawer {
                        "drawer"
                    } else {
                        "front"
                    },
                    index + 1
                );
            }
        }
        self.object_name(id)
    }
    fn object_name(&self, id: &str) -> String {
        let p = &self.session.project;
        if p.id == id {
            return p.name.clone();
        }
        for room in &p.rooms {
            if room.id == id {
                return room.name.clone();
            }
            for run in &room.runs {
                if run.id == id {
                    return format!("{} / {}", room.name, run.name);
                }
                if let Some(o) = run
                    .appliance_openings
                    .iter()
                    .find(|o| o.id == id || o.enclosure_panels.iter().any(|v| v.id == id))
                {
                    return o.name.clone();
                }
                if let Some(g) = run.built_ins.iter().find(|g| g.id == id) {
                    return g.name.clone();
                }
                for c in &run.cabinets {
                    if c.id == id
                        || c.sections
                            .iter()
                            .any(|s| s.id == id || s.fronts.iter().any(|f| f.id == id))
                        || c.sinks.iter().any(|s| s.id == id)
                    {
                        return c.name.clone();
                    }
                }
            }
        }
        if let Some(part) = self.session.design.parts.iter().find(|part| part.id == id) {
            return part.name.clone();
        }
        "Project settings".into()
    }
    fn object_target(&self, id: &str) -> String {
        self.session
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.appliance_openings)
            .find(|o| o.enclosure_panels.iter().any(|v| v.id == id))
            .map(|o| o.id.clone())
            .unwrap_or_else(|| id.into())
    }
}
pub(super) fn issue_owner_for(project: &Project, id: &str) -> String {
    project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .find(|c| {
            c.id == id
                || c.sections
                    .iter()
                    .any(|s| s.id == id || s.fronts.iter().any(|f| f.id == id))
                || c.sinks.iter().any(|s| s.id == id)
        })
        .map(|c| c.id.clone())
        .unwrap_or_else(|| id.into())
}
