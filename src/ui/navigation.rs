use super::*;
use crate::measure::DisplayUnits;
impl DesignerApp {
    pub(super) fn toolbar(&mut self, ctx: &egui::Context, enabled: bool) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            if !enabled {
                ui.disable();
            }
            ui.horizontal_wrapped(|ui| {
                ui.strong("CABINET DESIGNER");
                if self.button(ui, "new", "New") {
                    self.request_replace(ReplaceAction::New);
                }
                if self.button(ui, "open", "Open")
                    && let Some(p) = rfd::FileDialog::new()
                        .add_filter("Cabinet JSON", &["json"])
                        .pick_file()
                {
                    self.request_replace(ReplaceAction::Open(p));
                }
                if self.button(ui, "save", "Save") {
                    self.save_requested = Some(false);
                }
                if self.button(ui, "save_as", "Save As") {
                    self.save_requested = Some(true);
                }
                if self.button(ui, "undo", "Undo") {
                    self.session.undo();
                    self.clear_input_drafts();
                }
                if self.button(ui, "redo", "Redo") {
                    self.session.redo();
                    self.clear_input_drafts();
                }
                if self.button(ui, "import", "Import JSON") {
                    self.import_open = true;
                }
                if self.button(ui, "export", "Export PDF + CSV") {
                    self.export();
                }
                ui.label(format!(
                    "Revision {}{}",
                    self.session.project.revision,
                    if self.session.dirty {
                        " · unsaved"
                    } else {
                        ""
                    }
                ));
            });
            ui.horizontal_wrapped(|ui| {
                let prior = self.output_scope;
                let combo = egui::ComboBox::from_id_salt("output_scope")
                    .selected_text(format!("Scope: {:?}", self.output_scope))
                    .width(110.)
                    .show_ui(ui, |ui| {
                        for scope in [
                            OutputScope::Project,
                            OutputScope::Room,
                            OutputScope::Run,
                            OutputScope::Cabinet,
                            OutputScope::BuiltIn,
                        ] {
                            let r = ui.selectable_value(
                                &mut self.output_scope,
                                scope,
                                format!("{scope:?}"),
                            );
                            self.remember(format!("scope.{scope:?}"), &r);
                        }
                    });
                self.remember("scope.selector", &combo.response);
                if prior != self.output_scope {
                    self.capture_scope();
                }
                if self.button(ui, "scope.use_selected", "Use selected item") {
                    self.capture_scope();
                }
                ui.label(short_name(&self.scope_name(), 30))
                    .on_hover_text(self.scope_name());
                let compact = ctx.content_rect().width() < 1200.;
                let mut house = self.show_house.unwrap_or(!compact);
                let r = ui.checkbox(&mut house, "House");
                self.remember("panels.house", &r);
                if r.changed() {
                    self.show_house = Some(house);
                }
                let mut details = self.show_details.unwrap_or(!matches!(
                    self.workspace,
                    Workspace::Purchases | Workspace::Cutting
                ));
                let r = ui.checkbox(&mut details, "Details");
                self.remember("panels.details", &r);
                if r.changed() {
                    self.show_details = Some(details);
                }
                let old = self.units;
                let combo = egui::ComboBox::from_id_salt("display_units")
                    .selected_text(match self.units {
                        DisplayUnits::Inches => "Inches",
                        DisplayUnits::Millimeters => "Millimeters",
                    })
                    .width(95.)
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
                ui.menu_button("Advanced", |ui| {
                    if self.button(ui, "source", "Source JSON") {
                        self.advanced_text =
                            serde_json::to_string_pretty(&self.session.project).unwrap_or_default();
                        self.advanced_open = true;
                        ui.close();
                    }
                });
            });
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
            ui.label("Next: check this run's measured length, reserve appliance spaces, then choose a cabinet preset in House.");
        } else if run.cabinets.is_empty() {
            ui.label(
                "Next: choose a free gap and add cabinet presets or request a fit suggestion.",
            );
        }
    }
    pub(super) fn issues_panel(&mut self, ctx: &egui::Context, enabled: bool) {
        egui::TopBottomPanel::bottom("issues").resizable(true).default_height(88.).min_height(35.).max_height(180.).show(ctx,|ui|{
            if !enabled{ui.disable();}
            let mut groups:BTreeMap<(u8,String,String,String,String),Vec<Issue>>=BTreeMap::new();
            for issue in &self.session.design.issues{
                let severity=match issue.severity{Severity::Error=>0,Severity::Provisional=>1,Severity::Warning=>2};
                groups.entry((severity,self.object_name(&issue.entity_id),issue_owner_for(&self.session.project,&issue.entity_id),issue.field.clone(),issue.message.clone())).or_default().push(issue.clone());
            }
            ui.horizontal_wrapped(|ui|{
                ui.strong(format!("Review · {} task(s)",groups.len()));
                if !self.field_errors.is_empty(){ui.colored_label(Color32::from_rgb(170,45,25),"Last edit rejected — accepted design unchanged. Correct the marked field.");}
                else{ui.label(&self.status);}
            });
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
fn short_name(s: &str, limit: usize) -> String {
    if s.chars().count() > limit {
        format!("{}…", s.chars().take(limit).collect::<String>())
    } else {
        s.into()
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
