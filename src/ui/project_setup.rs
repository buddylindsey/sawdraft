//! Focused project settings, using the existing project transaction and catalogs.
use super::*;
use crate::measure::DisplayUnits;
impl DesignerApp {
    pub(super) fn project_setup_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        self.reset_replaced_stock_draft();
        if !self.project_setup_open {
            self.discard_stock_draft();
            return;
        }
        let mut open = true;
        egui::Window::new("Project settings").id(egui::Id::new("project_setup"))
            .open(&mut open).collapsible(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).default_width(900.).max_width(ctx.content_rect().width()-48.)
            .show(ctx, |ui| {
                ui.style_mut().spacing.item_spacing = Vec2::new(10., 8.);
                ui.style_mut().text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.));
                ui.style_mut().text_styles.insert(egui::TextStyle::Button, appearance::bold(ctx, 14.));
                ui.label("Project-wide choices. Individual cabinets can keep their own overrides.");
                ui.horizontal_wrapped(|ui| {
                    for (i, label) in [(4,"General"),(0,"Materials"),(1,"Hardware"),(2,"Construction"),(3,"Saw & stock")] {
                        let r = ui.selectable_value(&mut self.project_setup_tab, i, label);
                        self.remember(format!("setup.tab.{i}"), &r);
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let (value, options): (&mut bool, [(&str, &str, bool); 2]) = match self.project_setup_tab {
                        0 => (&mut self.catalog.material_details, [("settings.material.choices", "Choose materials", false), ("project.materials", "Edit material details", true)]),
                        1 => (&mut self.catalog.hardware_products, [("settings.hardware.choices", "Choose hardware", false), ("project.hardware", "Product catalog", true)]),
                        3 => (&mut self.catalog.stock_offers, [("settings.saw", "Saw settings", false), ("project.stocks", "Stock & offcuts", true)]),
                        _ => return,
                    };
                    let mut activated = vec![];
                    for (key, label, selected) in options {
                        let r = ui.selectable_value(value, selected, label);
                        activated.push((key, r));
                    }
                    for (key, r) in activated { if self.project_setup_tab == 1 && r.clicked() { self.hardware_focus = None; } self.remember(key, &r); }
                });
                let page = (self.project_setup_tab, self.catalog.material_details, self.catalog.hardware_products, self.catalog.stock_offers, self.hardware_focus.clone());
                let family_footer = if self.project_setup_tab == 0 && (self.catalog.family.is_some() || !self.catalog.material_details) { 110. } else if self.project_setup_tab == 3 && self.catalog.stock_offers && self.catalog.stock_draft.is_some() { 60. } else { 0. };
                egui::ScrollArea::vertical().id_salt(("project_setup", page))
                    .max_height((ctx.content_rect().height()-260.-family_footer).clamp(180., 560.)).auto_shrink([false, false]).show(ui, |ui| {
                        self.widget_rects.insert("setup.viewport".into(), input_fields::scroll_viewport(ui));
                        match self.project_setup_tab {
                            4 => {
                                ui.heading("Project");
                                ui.label("Name");
                                let r=ui.text_edit_singleline(&mut project.name); self.remember("project.name",&r);
                                ui.label("Currency code (USD, CAD, EUR, GBP…)");
                                let r=ui.text_edit_singleline(&mut project.currency); self.remember("project.currency",&r);
                                ui.add_space(12.);
                                ui.label("Display measurements");
                                let old=self.units;
                                ui.horizontal(|ui|for (unit,label) in [(DisplayUnits::Inches,"Inches"),(DisplayUnits::Millimeters,"mm")] {
                                    let r=ui.selectable_value(&mut self.units,unit,label); self.remember(format!("units.{unit:?}"),&r);
                                });
                                if old!=self.units {self.clear_input_drafts();}
                                ui.small("Display units change how measurements are shown; they do not resize your design.");
                            },
                            0 => {
                                if self.catalog.material_details { self.project_materials(ui, project); }
                                else {
                                    self.plywood_defaults_editor(ui, project);
                                    self.project_material_assignments(ui, project, false);
                                }
                            },
                            1 => {
                                if self.hardware_focus.is_some() {
                                    ui.heading("Shelf-support product & drilling");
                                    ui.label("Changes apply wherever this product is selected.");
                                    if self.button(ui, "hardware.show_all", "All hardware products") { self.hardware_focus = None; self.catalog.hardware_products = true; }
                                    self.project_hardware_products(ui, project);
                                } else if self.catalog.hardware_products { self.project_hardware_products(ui, project); }
                                else { self.project_hardware_defaults(ui, project); }
                            },
                            2 => {
                                ui.small("Shared build settings apply to cabinets using the selected construction method.");
                                self.project_construction_defaults(ui, project);
                                ui.heading("Construction material fallbacks");
                                self.project_material_assignments(ui, project, true);
                            },
                            _ => {
                                if self.catalog.stock_offers { self.contextual_stock(ui, project); }
                                else { self.project_cutting_defaults(ui, project); }
                            },
                        }
                    });
                ui.separator();
                if self.project_setup_tab == 0 && self.catalog.material_details {
                    self.plywood_catalog_actions(ui, project);
                }
                if self.project_setup_tab == 0 && !self.catalog.material_details { self.plywood_defaults_actions(ui, project); }
                if self.project_setup_tab == 3 && self.catalog.stock_offers { self.stock_actions(ui, project); }
                ui.horizontal(|ui| {
                    let footer = ui.small(if self.catalog.stock_draft.is_some() && self.project_setup_tab == 3 && self.catalog.stock_offers { "Offer edits need Apply. Cancel or Done discards them." } else if self.project_setup_tab == 0 && self.catalog.material_details { "Family and color edits need Apply. Other details apply as you edit." } else if self.project_setup_tab == 0 { "Plywood defaults need Apply. Other details apply as you edit." } else { "Changes apply as you edit. Undo is available after closing." });
                    self.remember("setup.footer", &footer);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = ui.add(egui::Button::new(egui::RichText::new("Done").color(Color32::WHITE)).fill(appearance::GREEN));
                        self.remember("setup.close", &r);
                        if r.clicked() { self.project_setup_open = false; }
                    });
                });
            });
        if !open {
            self.project_setup_open = false;
        }
        if !self.project_setup_open {
            self.hardware_focus = None;
            self.catalog.family = None;
            self.catalog.plywood = Default::default();
            self.catalog.material_colors.clear();
            self.discard_stock_draft();
        }
    }
    pub(super) fn settings_profile_choice(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
    ) -> Option<String> {
        let mut selected = self
            .catalog
            .profile_selected
            .clone()
            .filter(|id| project.profiles.iter().any(|p| &p.id == id))
            .or_else(|| project.profiles.first().map(|p| p.id.clone()));
        if project.profiles.len() > 1 {
            let r = egui::ComboBox::from_id_salt("settings.profile")
                .width((ui.available_width() - 12.).min(620.))
                .truncate()
                .selected_text(
                    selected
                        .as_ref()
                        .and_then(|id| project.profiles.iter().find(|p| &p.id == id))
                        .map_or("Choose a build method", |p| p.name.as_str()),
                )
                .show_ui(ui, |ui| {
                    self.widget_rects.insert(
                        "settings.profile.options".into(),
                        input_fields::scroll_viewport(ui),
                    );
                    for p in &project.profiles {
                        let r = ui.selectable_value(&mut selected, Some(p.id.clone()), &p.name);
                        self.remember(format!("settings.profile.{}", p.id), &r);
                    }
                });
            self.remember("settings.profile", &r.response);
        } else if let Some(p) = project.profiles.first() {
            ui.small(&p.name);
        }
        self.catalog.profile_selected = selected.clone();
        selected
    }
    fn project_material_assignments(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
        construction: bool,
    ) {
        let family_choices =
            project.plywood_defaults.is_some() || !project.plywood_type_defaults.is_empty();
        if !construction && family_choices {
            ui.heading("Hardwood & frames");
            ui.small("Plywood uses the family choices above. Edit recipe fallback materials under Construction.");
        }
        let selected = if construction {
            // Construction already selected the method above its recipe fields.
            self.catalog.profile_selected.clone()
        } else {
            self.settings_profile_choice(ui, project)
        };
        for profile in project
            .profiles
            .iter_mut()
            .filter(|p| selected.as_ref() == Some(&p.id))
        {
            egui::Frame::new()
                .fill(appearance::ROW)
                .inner_margin(14.)
                .corner_radius(6)
                .show(ui, |ui| {
                    let picker_width = (ui.available_width() - 190.).clamp(180., 620.);
                    egui::Grid::new(("material.assignments", &profile.id))
                        .num_columns(2)
                        .striped(true)
                        .min_row_height(40.)
                        .spacing(Vec2::new(18., 8.))
                        .show(ui, |ui| {
                            for (key, label, value) in [
                                ("case", "Cabinet boxes", &mut profile.case_material),
                                ("back", "Backs", &mut profile.back_material),
                                (
                                    "frame",
                                    "Face frames & Shaker frames",
                                    &mut profile.frame_material,
                                ),
                                ("drawer", "Drawer boxes", &mut profile.drawer_material),
                                (
                                    "drawer_bottom",
                                    "Drawer bottoms",
                                    &mut profile.drawer_bottom_material,
                                ),
                                (
                                    "drawer_panel",
                                    "Drawer front panels",
                                    &mut profile.drawer_panel_material,
                                ),
                                (
                                    "door_panel",
                                    "Door panels",
                                    &mut profile.door_panel_material,
                                ),
                            ] {
                                if !construction && family_choices && key != "frame" {
                                    continue;
                                }
                                ui.label(label);
                                let r = egui::ComboBox::from_id_salt((&profile.id, key))
                                    .width(picker_width)
                                    .truncate()
                                    .selected_text(
                                        project
                                            .materials
                                            .iter()
                                            .find(|m| m.id == *value)
                                            .map(|m| m.name.as_str())
                                            .unwrap_or("Choose material"),
                                    )
                                    .show_ui(ui, |ui| {
                                        self.widget_rects.insert(
                                            "settings.material.options".into(),
                                            input_fields::scroll_viewport(ui),
                                        );
                                        for material in &project.materials {
                                            let r = ui.selectable_value(
                                                value,
                                                material.id.clone(),
                                                format!(
                                                    "{} · {} thick",
                                                    material.name,
                                                    self.dimension(material.thickness)
                                                ),
                                            );
                                            self.remember(
                                                format!(
                                                    "setup.profile.{}.{key}.{}",
                                                    profile.id, material.id
                                                ),
                                                &r,
                                            );
                                        }
                                    });
                                self.remember(
                                    format!("setup.profile.{}.{key}", profile.id),
                                    &r.response,
                                );
                                ui.end_row();
                            }
                        });
                });
        }
    }
    pub(super) fn simple_space_settings(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
    ) -> bool {
        let unresolved = project
            .rooms
            .iter()
            .find(|r| r.id == self.selected)
            .map(|room| {
                room.obstacles
                    .iter()
                    .filter(|o| crate::placement::obstacle_owner(project, o).is_none())
                    .map(|o| o.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let Some(room) = project.rooms.iter_mut().find(|r| r.id == self.selected) else {
            return false;
        };
        ui.heading("Room settings");
        ui.small("Design each wall or island separately. Choose Room in Plans or Shopping to combine them.");
        ui.label("Room name");
        let r = ui.text_edit_singleline(&mut room.name);
        self.remember("room.name", &r);
        self.length(ui, "room.width", "Room width", &mut room.width);
        self.length(ui, "room.depth", "Room depth", &mut room.depth);
        self.length(
            ui,
            "room.ceiling",
            "Default ceiling height",
            &mut room.ceiling,
        );
        ui.small("New walls start at the room width and inherit this ceiling. In Wall settings, use room depth for a side wall or enter its measured length. Existing wall lengths stay unchanged.");
        ui.separator();
        ui.heading("Walls & islands in this room");
        ui.small(navigation::room_areas(room));
        if room.runs.is_empty() {
            ui.label("Add a wall or island to start designing this room.");
        }
        for run in &room.runs {
            let label = format!("{} · {}", navigation::area_kind(run.kind), run.name);
            if self.button(ui, &format!("room.area.{}", run.id), &label) {
                self.select(run.id.clone());
                self.workspace = Workspace::Elevation;
                self.show_details = Some(false);
            }
        }
        ui.horizontal_wrapped(|ui| {
            if self.button(ui, "room.add_wall", "+ Add wall") {
                self.queue_ui_action(UiActionKind::AddRun {
                    room_id: room.id.clone(),
                    kind: RunKind::Wall,
                });
            }
            if self.button(ui, "room.add_island", "+ Add island") {
                self.queue_ui_action(UiActionKind::AddRun {
                    room_id: room.id.clone(),
                    kind: RunKind::Island,
                });
            }
        });
        ui.separator();
        ui.label(
            "Add doors, windows and appliances to the selected wall or island with Add opening.",
        );
        if !room.obstacles.is_empty() {
            let records=egui::CollapsingHeader::new(if unresolved.is_empty(){"Existing room site records"}else{"Site records needing a wall"}).default_open(!unresolved.is_empty()).show(ui,|ui| {
                if !unresolved.is_empty() { ui.colored_label(appearance::AMBER_INK,"Choose the wall above, then select an unassigned record below to assign it. Unassigned records do not reserve space on an elevation."); }
                for record in &room.obstacles {
                    let label=if unresolved.contains(&record.id){format!("{} · no wall assigned",record.name)}else{record.name.clone()};
                    if self.button(ui,&format!("room.record.{}",record.id),&label) { self.select(record.id.clone()); }
                }
            });
            self.remember_disclosure("room.site_records", &records);
        }
        let defaults = self.editor_disclosure(ui, "Small top cabinet defaults", "Small top cabinet defaults", false).show(ui, |ui| {
            self.optional_length(ui, "upper.room_default", "Room box height (blank = project)", &mut room.top_box_height);
            self.optional_length(ui, "upper.project_default", "Project box height (blank = square doors)", &mut project.top_box_height);
            ui.small("Existing cabinets without their own height and new small top cabinets use these settings. Their lower boxes fill the remaining space.");
        });
        self.remember_disclosure("room.upper_defaults", &defaults);
        true
    }
}
