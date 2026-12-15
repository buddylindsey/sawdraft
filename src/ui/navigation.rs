use super::*;
use crate::measure::DisplayUnits;
use std::collections::BTreeSet;
impl DesignerApp {
    pub(super) fn contextual_target(&mut self, ui: &mut egui::Ui) {
        let prefix = match self.destination {
            Destination::Shopping => "Shopping for",
            Destination::Plans => {
                if self.workshop_tab == WorkshopTab::Cutting {
                    "Cut list for"
                } else {
                    "Plans for"
                }
            }
            Destination::Progress => "Progress for",
            Destination::Design => return,
        };
        let project = self.session.project().clone();
        let target_label = self.scope_name();
        let mut selected = self.output_target.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{prefix}:"));
            let combo = egui::ComboBox::from_id_salt("scope.selector")
                .selected_text(&target_label)
                .truncate()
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
                            let label =
                                format!("{} · {} / {}", area_kind(run.kind), room.name, run.name);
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
            combo.response.on_hover_text(&target_label);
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
            ui.colored_label(Color32::from_rgb(160, 70, 30), "This saved target no longer exists. Choose a valid project, room, wall, island, cabinet or built-in above.");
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
        let part = self
            .session
            .design()
            .parts
            .iter()
            .find(|part| part.id == id);
        let cabinet_id = part.map(|part| part.cabinet_id.clone()).or_else(|| {
            self.session
                .project()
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
            self.restore_elevation_selection();
        }
    }

    fn restore_elevation_selection(&mut self) {
        // A calculated part has no everyday editor. Elevation editing selects its cabinet.
        if self.workspace == Workspace::Elevation
            && self
                .session
                .design()
                .parts
                .iter()
                .any(|p| p.id == self.selected)
            && let Some(id) = self.cabinet_id.clone()
        {
            self.select(id);
        }
    }

    pub(super) fn toolbar(&mut self, ctx: &egui::Context, enabled: bool, project: &mut Project) {
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(252, 251, 248))
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| {
                if !enabled {
                    ui.disable();
                }
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("SawDraft").font(appearance::bold(
                        ui.ctx(),
                        if ctx.content_rect().width() < 1200. {
                            22.
                        } else {
                            28.
                        },
                    )));
                    ui.separator();
                    let mut project_label = project.name.clone();
                    let mut short: String = project.name.chars().take(32).collect();
                    let max_name_width = if ctx.content_rect().width() < 1200. {
                        60.
                    } else {
                        195.
                    };
                    let font = egui::TextStyle::Button.resolve(ui.style());
                    ui.fonts_mut(|fonts| {
                        while fonts
                            .layout_no_wrap(project_label.clone(), font.clone(), appearance::INK)
                            .size()
                            .x
                            > max_name_width
                        {
                            short.pop();
                            project_label = format!("{short}…");
                        }
                    });
                    let (menu, _) =
                        egui::containers::menu::MenuButton::new(format!("{project_label}   "))
                            .config(
                                egui::containers::menu::MenuConfig::new()
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
                            )
                            .ui(ui, |ui| {
                                self.file_details(ui);
                                ui.separator();
                                if self.button(ui, "new", "New project") {
                                    self.request_replace(ReplaceAction::New);
                                    ui.close();
                                }
                                if self.button(ui, "open", "Open project…") {
                                    if let Some(path) = self.open_dialog().pick_file()
                                    {
                                        self.queue_open_project(path);
                                    }
                                    ui.close();
                                }
                                if self.button(ui, "save_as", "Save as…") {
                                    self.save_requested = Some(true);
                                    ui.close();
                                }
                                ui.separator();
                                if self.button(ui, "project.details", "Project name & currency…")
                                {
                                    self.project_info_open = true;
                                    ui.close();
                                }
                                if self.button(ui, "settings.project", "Materials & hardware") {
                                    self.project_setup_open = true;
                                    ui.close();
                                }
                                let old = self.units;
                                ui.horizontal(|ui| {
                                    ui.label("Display");
                                    let r = ui.selectable_value(
                                        &mut self.units,
                                        DisplayUnits::Inches,
                                        "Inches",
                                    );
                                    self.remember("units.Inches", &r);
                                    let r = ui.selectable_value(
                                        &mut self.units,
                                        DisplayUnits::Millimeters,
                                        "mm",
                                    );
                                    self.remember("units.Millimeters", &r);
                                });
                                if old != self.units {
                                    self.clear_input_drafts();
                                }
                                let tools = ui.collapsing("Advanced tools", |ui| {
                                    if self.button(ui, "import", "Import JSON…") {
                                        self.json_error = None;
                                        self.import_open = true;
                                        ui.close_kind(egui::UiKind::Menu);
                                    }
                                    if self.button(ui, "source", "Source JSON…") {
                                        self.advanced_text = serde_json::to_string_pretty(project)
                                            .unwrap_or_default();
                                        self.json_error = None;
                                        self.advanced_open = true;
                                        ui.close_kind(egui::UiKind::Menu);
                                    }
                                    if self.button(ui, "management.open", "Recorded supply & work")
                                    {
                                        self.destination = Destination::Progress;
                                        self.show_details = Some(false);
                                        ui.close_kind(egui::UiKind::Menu);
                                    }
                                    let mut house = self.show_house.unwrap_or(false);
                                    let r = ui.checkbox(&mut house, "Project navigator");
                                    self.remember("panels.house", &r);
                                    if r.changed() {
                                        self.show_house = Some(house);
                                    }
                                });
                                self.remember("tools.advanced", &tools.header_response);
                            });
                    let center = menu.rect.right_center() - Vec2::new(10., 0.);
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![
                            center + Vec2::new(-4., -2.),
                            center + Vec2::new(4., -2.),
                            center + Vec2::new(0., 3.),
                        ],
                        appearance::INK,
                        Stroke::NONE,
                    ));
                    self.remember("file.menu", &menu);
                    menu.on_hover_text(&project.name);
                    let tabs_width = if ctx.content_rect().width() < 1200. {
                        300.
                    } else {
                        450.
                    };
                    let right_width = if ctx.content_rect().width() < 1200. {
                        245.
                    } else {
                        290.
                    };
                    ui.add_space(if ctx.content_rect().width() < 1200. {
                        12.
                    } else {
                        ((ui.available_width() - tabs_width - right_width) / 2.).max(12.)
                    });
                    for (destination, label) in [
                        (Destination::Design, "Design"),
                        (Destination::Plans, "Plans"),
                        (Destination::Shopping, "Shopping"),
                    ] {
                        let active = self.destination == destination;
                        let mut button = egui::Button::new(
                            egui::RichText::new(label)
                                .font(appearance::bold(ui.ctx(), 17.))
                                .color(if active {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgb(35, 45, 35)
                                }),
                        )
                        .min_size(Vec2::new(
                            if ctx.content_rect().width() < 1200. {
                                90.
                            } else {
                                140.
                            },
                            42.,
                        ));
                        if active {
                            button = button.fill(appearance::GREEN);
                        }

                        let r = ui.add(button);
                        self.remember(format!("destination.{destination:?}"), &r);
                        if r.clicked() && !active {
                            if self.detail_return.is_some() {
                                self.close_detail();
                            }
                            self.destination = destination;
                            if destination == Destination::Shopping {
                                self.advanced_shopping = false;
                            }
                            self.show_details = Some(
                                destination == Destination::Design && self.cabinet_id.is_some(),
                            );
                            self.workspace = match destination {
                                Destination::Design => Workspace::Elevation,
                                Destination::Plans => Workspace::Cutting,
                                Destination::Shopping => Workspace::Purchases,
                                Destination::Progress => self.workspace,
                            };
                            self.restore_elevation_selection();
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let menu = ui.menu_button("…", |ui| {
                            self.file_details(ui);
                            ui.separator();
                            ui.small("Save As creates another file and makes it the current project file.");
                            if self.button(ui, "save_as", "Save As…") {
                                self.save_requested = Some(true);
                                ui.close();
                            }
                        });
                        self.remember("save.menu", &menu.response);
                        menu.response.on_hover_text("Save options and file location");
                        let r = ui.add(
                            egui::Button::new(
                                egui::RichText::new("Save")
                                    .font(appearance::bold(ui.ctx(), 17.))
                                    .color(Color32::WHITE),
                            )
                            .fill(appearance::GREEN)
                            .min_size(Vec2::new(90., 42.)),
                        );
                        self.remember("save", &r);
                        if r.clicked() {
                            self.save_requested = Some(false);
                        }
                        let redo = ui.add_enabled(self.session.can_redo(), egui::Button::new("Redo"));
                        self.remember("redo", &redo);
                        redo.clone().on_disabled_hover_text("No later design change to restore.");
                        if redo.clicked() {
                            self.session.redo();
                            self.clear_input_drafts();
                            *project = self.session.project().clone();
                        }
                        let undo = ui.add_enabled(self.session.can_undo(), egui::Button::new("Undo"));
                        self.remember("undo", &undo);
                        undo.clone().on_disabled_hover_text("No earlier design change to restore.");
                        if undo.clicked() {
                            self.session.undo();
                            self.clear_input_drafts();
                            *project = self.session.project().clone();
                        }
                        ui.small(if !self.dirty_fields.is_empty() || !self.field_errors.is_empty() {
                            "Check input"
                        } else if self.session.dirty {
                            "Unsaved"
                        } else if self.session.path.is_none() {
                            "Not saved"
                        } else {
                            "Saved"
                        });
                    });
                });
                if self.destination == Destination::Design {
                    ui.add_space(12.);
                    self.simple_run_toolbar(ui, project);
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
                ui.label("This room is empty. Use + Wall or + Island above to start designing.");
                if self.button(ui, "guide.details", "Room measurements") {
                    self.show_details = Some(true);
                    self.selected = self.room_id.clone();
                }
            });
            return;
        };
        let empty = run.cabinets.is_empty() && run.appliance_openings.is_empty();
        if empty {
            ui.label("Choose Add cabinet, or click an empty area in this elevation.");
        } else if run.cabinets.is_empty() {
            ui.label(
                "Choose a cabinet for an open area with Add, or click that area in the elevation.",
            );
        }
    }
    pub(super) fn review_task_count(&self) -> usize {
        self.session
            .design()
            .issues
            .iter()
            .map(|issue| {
                (
                    issue_owner_for(self.session.project(), &issue.entity_id),
                    issue.field.clone(),
                    issue.message.clone(),
                )
            })
            .collect::<BTreeSet<_>>()
            .len()
    }
    pub(super) fn issues_panel(&mut self, ctx: &egui::Context, enabled: bool) {
        egui::TopBottomPanel::bottom("issues").resizable(true).default_height(if self.show_checks {155.} else {38.}).min_height(35.).max_height(210.).show(ctx,|ui|{
            if !enabled{ui.disable();}
            let mut groups:BTreeMap<(u8,String,String,String,String),Vec<Issue>>=BTreeMap::new();
            for issue in &self.session.design().issues{
                let severity=match issue.severity{Severity::Error=>0,Severity::Provisional=>1,Severity::Warning=>2};
                groups.entry((severity,self.object_name(&issue_owner_for(self.session.project(),&issue.entity_id)),issue_owner_for(self.session.project(),&issue.entity_id),issue.field.clone(),issue.message.clone())).or_default().push(issue.clone());
            }
            ui.horizontal_wrapped(|ui|{
                ui.strong(format!("Whole project · {} build checks",groups.len()));
                let r=ui.checkbox(&mut self.show_checks,"Show details");self.remember("checks.toggle",&r);
                if !self.field_errors.is_empty(){ui.colored_label(Color32::from_rgb(170,45,25),"Last edit rejected — accepted design unchanged. Correct the marked field.");}
                else{ui.label(&self.status);}
            });
            if !self.show_checks { return; }
            if !self.session.design().issues.iter().any(|i| i.severity == Severity::Error) {
                ui.small("Keep designing. These checks are decisions to complete before building.");
            }
            let selected_owner = self.session.design().parts.iter().find(|p| p.id == self.selected).map(|p|p.cabinet_id.clone()).unwrap_or_else(||issue_owner_for(self.session.project(), &self.selected));
            let mut groups: Vec<_> = groups.into_iter().collect();
            groups.sort_by_key(|((severity,_,owner,_,_),_)| (*severity, owner != &selected_owner));
            egui::ScrollArea::vertical().id_salt("issues_scroll").show(ui,|ui|{
                if groups.is_empty()&&self.field_errors.is_empty(){ui.colored_label(Color32::from_rgb(30,111,106),"Accepted design has no issues. Review the cutting plan before making cuts.");}
                for (i,((severity,name,_owner,field,message),members)) in groups.into_iter().enumerate(){
                    let label=match severity{0=>"Fix design",1=>"Before building",_=>"Note"};
                    let text=format!("{label} · {} · {name}{}",issue_action(&members[0]),if members.len()>1{format!(" ({} occurrences)",members.len())}else{String::new()});
                    let r=ui.add(egui::Button::new(text).wrap());self.remember(format!("issue.{i}"),&r);
                    if r.clicked(){self.open_issue_target(&members[0].entity_id);self.status=format!("{name}: {message}");}
                    ui.label(&message);
                    let details=egui::CollapsingHeader::new("Affected items / technical details").id_salt(("issue_details",i)).show(ui,|ui|{let mut shown=std::collections::BTreeSet::new();for item in &members{
                        if !shown.insert(&item.entity_id){continue;}
                        let label=self.issue_item_name(&item.entity_id);
                        if self.button(ui,&format!("issue.inspect.{}",item.entity_id),&format!("Inspect {label}")){self.open_issue_target(&item.entity_id);}
                        ui.small(&item.entity_id);
                    }ui.small(format!("Controlling input: {field}"));});self.remember(format!("issue.details.{i}"),&details.header_response);
                }
            });
        });
    }
    fn issue_item_name(&self, id: &str) -> String {
        for c in self
            .session
            .project()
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
        let p = self.session.project();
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
                        || c.sections.iter().any(|s| {
                            s.id == id
                                || s.fronts.iter().any(|f| f.id == id)
                                || s.shelves.iter().any(|sh| sh.id == id)
                        })
                        || c.sinks.iter().any(|s| s.id == id)
                    {
                        return c.name.clone();
                    }
                }
            }
        }
        if let Some(part) = self
            .session
            .design()
            .parts
            .iter()
            .find(|part| part.id == id)
        {
            return part.name.clone();
        }
        "Project settings".into()
    }
    pub(super) fn open_issue_target(&mut self, id: &str) {
        self.show_details = Some(true);
        if self.session.design().parts.iter().any(|p| p.id == id) {
            self.open_detail(id.to_owned());
            return;
        }
        let project = self.session.project();
        let target = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.appliance_openings)
            .find(|o| o.enclosure_panels.iter().any(|p| p.id == id))
            .map(|o| o.id.clone())
            .unwrap_or_else(|| {
                let drawer = project
                    .rooms
                    .iter()
                    .flat_map(|r| &r.runs)
                    .flat_map(|r| &r.cabinets)
                    .flat_map(|c| &c.sections)
                    .flat_map(|s| &s.fronts)
                    .any(|f| f.id == id && f.kind == FrontKind::Drawer);
                if drawer {
                    id.to_owned()
                } else {
                    issue_owner_for(project, id)
                }
            });
        self.select(target);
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
                || c.sections.iter().any(|s| {
                    s.id == id
                        || s.fronts.iter().any(|f| f.id == id)
                        || s.shelves.iter().any(|sh| sh.id == id)
                })
                || c.sinks.iter().any(|s| s.id == id)
        })
        .map(|c| c.id.clone())
        .unwrap_or_else(|| id.into())
}

/// Action headings group the explanation by the decision the builder needs to make.
pub(super) fn issue_action(issue: &Issue) -> &'static str {
    let field = issue.field.as_str();
    if field.contains("hinge") {
        "Check door hinges & spacing"
    } else if field.contains("slide") {
        "Check drawer slides & fit"
    } else if field.contains("clearance") {
        "Confirm opening clearance"
    } else if field.contains("sink") || field.contains("plumbing") {
        "Confirm sink & plumbing fit"
    } else if field.contains("mount") {
        "Confirm cabinet mounting"
    } else if field.contains("crown") {
        "Choose the actual crown trim"
    } else if field.contains("shelf") || field.contains("pin") {
        "Confirm shelf supports"
    } else if field.contains("source") || field.contains("verified") {
        "Confirm product & construction details"
    } else if field.contains("stock") || field.contains("material") {
        "Check material & stock size"
    } else {
        "Review this build detail"
    }
}

/// Everyday labels; portable files and project operations retain their run identities.
pub(super) fn area_kind(kind: RunKind) -> &'static str {
    match kind {
        RunKind::Wall => "Wall",
        RunKind::Island => "Island",
    }
}

pub(super) fn room_areas(room: &Room) -> String {
    let walls = room.runs.iter().filter(|r| r.kind == RunKind::Wall).count();
    let islands = room.runs.len() - walls;
    format!(
        "{} wall{} · {} island{}",
        walls,
        if walls == 1 { "" } else { "s" },
        islands,
        if islands == 1 { "" } else { "s" }
    )
}

/// Relevant cabinet/part decisions, rather than unrelated project checks, lead inspection.
pub(super) fn part_issues(project: &Project, design: &Design, part: &Part) -> Vec<Issue> {
    let mut issues: Vec<_> = design
        .issues
        .iter()
        .filter(|issue| {
            issue.entity_id == part.id
                || part.id.starts_with(&format!("{}/", issue.entity_id))
                || issue_owner_for(project, &issue.entity_id) == part.cabinet_id
        })
        .cloned()
        .collect();
    if part.role == "shelf" && issues.iter().any(|i| i.field == "shelf_pin_id") {
        issues.retain(|i| i.field == "shelf_pin_id" || i.severity == Severity::Error);
    }
    issues.sort_by_key(|i| match i.severity {
        Severity::Error => 0,
        Severity::Provisional => 1,
        Severity::Warning => 2,
    });
    issues.dedup_by(|a, b| a.message == b.message && a.field == b.field);
    issues
}
