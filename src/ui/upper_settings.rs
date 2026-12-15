//! Everyday managed-top height controls; sizing and inheritance live in upper_layout.
use super::*;
use crate::upper_layout::{self, TopHeightScope};
impl DesignerApp {
    pub(super) fn top_height_controls(
        &mut self,
        ui: &mut egui::Ui,
        p: &Project,
        id: &str,
    ) -> Option<(Option<Length>, TopHeightScope)> {
        let top = upper_layout::small_top(p, id)?;
        let (room, _, _) = p.cabinet(&top.id)?;
        ui.separator();
        ui.strong("Small top cabinet height");
        let mut height = top.height;
        self.length(ui, "upper.top_height", "Box height", &mut height);
        let mut action = (height != top.height).then_some((Some(height), TopHeightScope::Cabinet));
        let source = if top.top_box_height.is_some() {
            "This cabinet"
        } else if room.top_box_height.is_some() {
            "Room setting"
        } else if p.top_box_height.is_some() {
            "Project setting"
        } else {
            "Automatic square-door height"
        };
        ui.small(format!("Using: {source}."));
        ui.scope(|ui| {
            let button_font = appearance::bold(ui.ctx(), 14.);
            ui.style_mut()
                .text_styles
                .insert(egui::TextStyle::Button, button_font);
            ui.horizontal_wrapped(|ui| {
                if self.button(ui, "upper.apply_room", "Apply to room") {
                    action = Some((Some(height), TopHeightScope::Room));
                }
                if self.button(ui, "upper.apply_project", "Apply to project") {
                    action = Some((Some(height), TopHeightScope::Project));
                }
            });
        });
        ui.small("Aligns existing and new wood/glass top boxes; replaces height overrides.");
        if top.top_box_height.is_some()
            && self.button(ui, "upper.inherit", "Use room / project height")
        {
            action = Some((None, TopHeightScope::Cabinet));
        }
        action
    }
}
