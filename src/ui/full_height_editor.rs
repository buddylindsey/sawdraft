//! One assembly editor; each member remains an ordinary physical cabinet in plans.
use super::*;
use crate::full_height;
impl DesignerApp {
    fn full_height_count(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut u32,
        max: u32,
    ) {
        ui.horizontal(|ui| {
            ui.label(label);
            let r = ui.add_enabled(
                !self.transition_input_pending() && *value > 1,
                egui::Button::new("−"),
            );
            self.remember(format!("{key}.decrease"), &r);
            if r.clicked() {
                *value -= 1;
            }
            ui.strong(value.to_string());
            let r = ui.add_enabled(
                !self.transition_input_pending() && *value < max,
                egui::Button::new("+"),
            );
            self.remember(format!("{key}.increase"), &r);
            if r.clicked() {
                *value += 1;
            }
        });
    }
    pub(super) fn full_height_insert_form(
        &mut self,
        ui: &mut egui::Ui,
        opt: &mut full_height::Options,
    ) {
        ui.strong("Build from the bottom up");
        self.length(ui, "full.insert.width", "Width", &mut opt.width);
        self.length(ui, "full.insert.depth", "Depth", &mut opt.depth);
        let mut fill = opt.height.is_none();
        let r = ui.add_enabled(
            !self.transition_input_pending(),
            egui::Checkbox::new(&mut fill, "Fill to ceiling"),
        );
        self.remember("full.insert.fill", &r);
        if r.changed() {
            opt.height = if fill { None } else { Some(l("96")) };
        }
        if let Some(h) = &mut opt.height {
            self.length(ui, "full.insert.height", "Overall height", h);
        }
        ui.separator();
        self.full_height_count(
            ui,
            "full.insert.drawers",
            "Drawers at bottom",
            &mut opt.drawers,
            12,
        );
        self.length(
            ui,
            "full.insert.drawer_height",
            "Each drawer front height",
            &mut opt.drawer_height,
        );
        self.full_height_count(
            ui,
            "full.insert.doors",
            "Door boxes above",
            &mut opt.door_boxes,
            8,
        );
        ui.small("Separate boxes: drawers below, door boxes above. Door boxes share the remaining height equally. Adjust individual drawers after adding.");
    }
    pub(super) fn full_height_inspector(&mut self, ui: &mut egui::Ui, p: &mut Project) -> bool {
        let Some(id) = self.cabinet_id.clone() else {
            return false;
        };
        let Some((_, run, g, root)) = full_height::group(p, &id) else {
            return false;
        };
        let gid = g.id.clone();
        let rid = run.id.clone();
        let root_id = root.id.clone();
        let mut next = p.clone();
        let mut name = g.name.clone();
        let mut width = g.width;
        let mut depth = g.depth;
        let mut height = g.height;
        let mut auto = g.auto_height;
        let mut offset = g.offset;
        let mut allowance = g.ceiling_allowance;
        let mut base = g.base_height;
        let mut drawers = root.sections[0].fronts.len() as u32;
        let mut doors = g.columns[0].modules.len() as u32 - 1;
        let old_counts = (drawers, doors);
        let mut shared = g.full_height.as_ref().unwrap().drawer_front_height;
        let old_shared = shared;
        let members = g.columns[0].modules.clone();
        ui.heading("Full-height cabinet");
        let response = ui.text_edit_singleline(&mut name);
        self.remember("full.name", &response);
        self.length(ui, "full.width", "Width", &mut width);
        self.length(ui, "full.depth", "Depth", &mut depth);
        let r = ui.add_enabled(
            !self.transition_input_pending(),
            egui::Checkbox::new(&mut auto, "Fill to ceiling"),
        );
        self.remember("full.fill", &r);
        if auto {
            ui.label(format!("Overall height · {}", self.dimension(height)));
        } else {
            self.length(ui, "full.height", "Overall height", &mut height);
        }
        ui.small("One cabinet for the drawers, with separate door cabinets stacked above it.");
        ui.separator();
        ui.strong("Drawers at bottom");
        self.full_height_count(ui, "full.drawers", "Number of drawers", &mut drawers, 12);
        self.length(
            ui,
            "full.drawer_height",
            "Set all front heights",
            &mut shared,
        );
        ui.small("Visible front height, including its Shaker frame. Changing this resets individual drawer heights.");
        let drawer_details = self
            .editor_disclosure(
                ui,
                "Individual drawer heights",
                "Individual drawer heights",
                false,
            )
            .show(ui, |ui| {
                for (i, front) in next.cabinet_mut(&root_id).unwrap().sections[0]
                    .fronts
                    .iter_mut()
                    .rev()
                    .enumerate()
                {
                    self.length(
                        ui,
                        &format!("full.drawer.{}", front.id),
                        &format!("Drawer {} · from bottom", i + 1),
                        front.height.as_mut().unwrap(),
                    );
                }
            });
        self.remember_disclosure("full.individual", &drawer_details);
        ui.separator();
        ui.strong("Door cabinets above");
        self.full_height_count(ui, "full.doors", "Number of boxes", &mut doors, 8);
        ui.small("Changing box count shares the remaining height equally among unlocked boxes.");
        let box_list = self
            .editor_disclosure(
                ui,
                "Box sizes & build views",
                "Box sizes & build views",
                false,
            )
            .show(ui, |ui| {
                for (i, cid) in members.iter().enumerate() {
                    let c = p.cabinet(cid).unwrap().2;
                    let box_height = c.height - if i == 0 { base } else { Length::ZERO };
                    ui.label(format!(
                        "{} · {} W × {} H × {} D",
                        if i == 0 {
                            "Drawer cabinet".to_owned()
                        } else {
                            format!("Door box {i}")
                        },
                        self.dimension(c.width),
                        self.dimension(box_height),
                        self.dimension(c.depth)
                    ));
                    if self.button(
                        ui,
                        &format!("full.inspect.{cid}"),
                        "View this box's sides & parts",
                    ) {
                        self.open_detail(cid.clone());
                    }
                }
            });
        self.remember_disclosure("full.boxes", &box_list);
        let position = self
            .editor_disclosure(ui, "Position & fitting", "Position & fitting", false)
            .show(ui, |ui| {
                self.length(ui, "full.offset", "From wall start", &mut offset);
                self.length(ui, "full.base", "Kick-plate height", &mut base);
                self.length(ui, "full.allowance", "Space below ceiling", &mut allowance);
            });
        self.remember_disclosure("full.position", &position);
        let group = next
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .flat_map(|r| &mut r.built_ins)
            .find(|g| g.id == gid)
            .unwrap();
        group.name = name;
        group.width = width;
        group.depth = depth;
        group.height = height;
        group.auto_height = auto;
        group.offset = offset;
        group.base_height = base;
        group.ceiling_allowance = allowance;
        let candidate = if (drawers, doors) != old_counts || shared != old_shared {
            full_height::configure(&next, &id, drawers, doors, shared)
        } else {
            Ok(next)
        };
        match candidate {
            Ok(next) => *p = next,
            Err(error) => self.reject_edit(&error),
        }
        self.crown_editor(ui, p, &id);
        let installation = self
            .editor_disclosure(
                ui,
                "Stack installation details",
                "Stack installation details",
                false,
            )
            .show(ui, |ui| {
                if let Some(group) = p
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .flat_map(|r| &mut r.built_ins)
                    .find(|g| g.id == gid)
                {
                    ui.label("Construction / mounting source");
                    let r = ui.text_edit_singleline(&mut group.source);
                    self.remember("full.source", &r);
                    let r = ui.add_enabled(
                        !group.source.trim().is_empty(),
                        egui::Checkbox::new(
                            &mut group.construction_verified,
                            "Stack construction and mounting checked",
                        ),
                    );
                    self.remember("full.verified", &r);
                    if group.source.trim().is_empty() {
                        group.construction_verified = false;
                    }
                }
            });
        self.remember_disclosure("full.installation", &installation);
        ui.small("Box parts use the selected construction method. Verify how the stack is fastened and installed before building.");
        // Keep run context intact while inspecting a physical member.
        self.run_id = rid;
        true
    }
}
