//! Focused project settings, using the existing project transaction and catalogs.
use super::*;
impl DesignerApp {
    pub(super) fn project_setup_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        if !self.project_setup_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Materials & hardware").id(egui::Id::new("project_setup"))
            .open(&mut open).default_width(700.).max_width(ctx.content_rect().width()-48.)
            .show(ctx, |ui| {
                ui.style_mut().spacing.item_spacing=Vec2::new(10.,7.);
                ui.style_mut().text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(14.));
                ui.style_mut().text_styles.insert(egui::TextStyle::Button,appearance::bold(ctx,14.));
                ui.horizontal_wrapped(|ui| {
                    for (i,label) in ["Materials", "Hardware", "Construction", "Saw & stock"].iter().enumerate() {
                        let r=ui.selectable_value(&mut self.project_setup_tab,i,*label);
                        self.remember(format!("setup.tab.{i}"),&r);
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().id_salt(("project_setup",self.project_setup_tab))
                    .max_height((ctx.content_rect().height()-225.).max(230.)).show(ui,|ui| {
                    self.widget_rects.insert("setup.viewport".into(),input_fields::scroll_viewport(ui));
                    match self.project_setup_tab {
                        0=>{
                            ui.label("These are the materials used for parts and your shopping list.");
                            ui.small("The walnut elevation is a visual preview. It does not select a wood species or change these materials.");
                            self.project_materials(ui,project);
                        },
                        1=>{
                            self.project_hardware_defaults(ui,project);
                            self.project_hardware_products(ui,project);
                        },
                        2=>{
                            ui.label("Shared construction methods apply to cabinets using that method. Cabinet-specific overrides stay separate.");
                            self.project_material_assignments(ui,project);
                            self.project_construction_defaults(ui,project);
                        },
                        _=>{
                            self.project_cutting_defaults(ui,project);
                            self.project_stock(ui,project);
                        }
                    }
                });
                ui.separator();
                if self.button(ui,"setup.close","Done") { self.project_setup_open=false; }
            });
        if !open {
            self.project_setup_open = false;
        }
    }
    fn project_material_assignments(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        for profile in &mut project.profiles {
            egui::CollapsingHeader::new(&profile.name)
                .id_salt(("setup.profile", &profile.id))
                .default_open(true)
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
                        ui.label(label);
                        let r = egui::ComboBox::from_id_salt((&profile.id, key))
                            .width(ui.available_width() - 12.)
                            .selected_text(
                                project
                                    .materials
                                    .iter()
                                    .find(|m| m.id == *value)
                                    .map(|m| m.name.as_str())
                                    .unwrap_or("Choose material"),
                            )
                            .show_ui(ui, |ui| {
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
                        self.remember(format!("setup.profile.{}.{key}", profile.id), &r.response);
                    }
                });
        }
    }
    pub(super) fn simple_space_settings(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
    ) -> bool {
        let Some(room) = project.rooms.iter_mut().find(|r| r.id == self.selected) else {
            return false;
        };
        ui.heading("Room settings");
        ui.small("Design each wall or island separately. Choose Room in Plans or Shopping to combine them.");
        ui.label("Room name");
        let r = ui.text_edit_singleline(&mut room.name);
        self.remember("room.name", &r);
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
                self.status = "add-run-request".into();
            }
            if self.button(ui, "room.add_island", "+ Add island") {
                self.status = "add-island-request".into();
            }
        });
        ui.separator();
        self.length(ui, "room.width", "Room width", &mut room.width);
        self.length(ui, "room.depth", "Room depth", &mut room.depth);
        self.length(
            ui,
            "room.ceiling",
            "Default ceiling height",
            &mut room.ceiling,
        );
        ui.small("Measure your room first. You can set a different ceiling height for each wall above the elevation.");
        ui.separator();
        ui.label(
            "Add doors, windows and appliances to the selected wall or island with Add opening.",
        );
        if !room.obstacles.is_empty() {
            ui.collapsing("Existing room site records", |ui| {
                ui.small("Older projects can contain site records positioned in room coordinates.");
                for record in &room.obstacles {
                    if self.button(ui, &format!("room.record.{}", record.id), &record.name) {
                        self.select(record.id.clone());
                    }
                }
            });
        }
        true
    }
}

impl DesignerApp {
    pub(super) fn project_info_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        if !self.project_info_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Project name & currency")
            .open(&mut open)
            .default_width(420.)
            .show(ctx, |ui| {
                ui.label("Project name");
                let name = ui.add(
                    egui::TextEdit::singleline(&mut project.name)
                        .desired_width(ui.available_width()),
                );
                self.remember("project.name", &name);
                ui.label("Currency code for prices (for example USD)");
                let currency = ui.text_edit_singleline(&mut project.currency);
                self.remember("project.currency", &currency);
                if self.button(ui, "project.info.close", "Done") {
                    self.project_info_open = false;
                }
            });
        if !open {
            self.project_info_open = false;
        }
    }
}
