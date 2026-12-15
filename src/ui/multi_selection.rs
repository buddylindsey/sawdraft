//! Transient whole-cabinet selection, separate from component inspection and saved project data.
use super::*;
use std::collections::BTreeSet;
#[derive(Default)]
pub(super) struct MultiSelection {
    pub ids: BTreeSet<String>,
    pub action: Option<Action>,
    pub after_review: Option<Vec<String>>,
    pub error: Option<String>,
}
pub(super) enum Action {
    Duplicate(Vec<String>),
    Delete(Vec<String>),
    DuplicateAppliance(String),
}
impl DesignerApp {
    pub(super) fn normalize_multi_selection(&mut self) {
        if self.destination != Destination::Design
            || self.workspace != Workspace::Elevation
            || self.detail_return.is_some()
        {
            self.multi.ids.clear();
            return;
        }
        let had_selection = !self.multi.ids.is_empty();
        let p = self.session.project();
        self.multi.ids.retain(|id| {
            p.cabinet(id)
                .is_some_and(|(_, r, c)| r.id == self.run_id && c.row == self.face)
        });
        if had_selection && self.multi.ids.is_empty() {
            self.select(self.run_id.clone());
            self.show_details = Some(false);
        }
    }
    pub(super) fn toggle_cabinet_selection(&mut self, project: &Project, id: &str) {
        let id = crate::bookcase::group(project, id)
            .map_or_else(|| id.to_owned(), |(_, _, _, root)| root.id.clone());
        let Some((_, run, cab)) = project.cabinet(&id) else {
            return;
        };
        if run.id != self.run_id || cab.row != self.face {
            return;
        }
        let mut ids = self.multi.ids.clone();
        if ids.is_empty() && self.cabinet_id.as_deref() == Some(self.selected.as_str()) {
            ids.insert(self.selected.clone());
        }
        if !ids.remove(&id) {
            ids.insert(id.clone());
        }
        if let Some(primary) = ids
            .iter()
            .find(|other| **other == id)
            .or_else(|| ids.iter().next())
            .cloned()
        {
            self.select(primary);
            self.multi.ids = ids;
            self.show_details = Some(true);
        } else {
            self.select(self.run_id.clone());
            self.show_details = Some(false);
        }
        self.drag_start = None;
    }
    pub(super) fn multiple_inspector(&mut self, ui: &mut egui::Ui, project: &Project) {
        ui.label(
            egui::RichText::new(format!("{} cabinets selected", self.multi.ids.len()))
                .font(appearance::bold(ui.ctx(), 21.)),
        );
        ui.label("Ctrl/⌘+click to toggle. Click one normally to edit or drag.");
        if let Some(error) = &self.multi.error {
            ui.colored_label(appearance::AMBER_INK, error);
        }
        ui.add_space(8.);
        for id in self.multi.ids.clone() {
            if let Some((_, _, cab)) = project.cabinet(&id) {
                ui.group(|ui| {
                    if self.button(ui, &format!("selection.only.{id}"), &cab.name) {
                        self.select(id.clone());
                    }
                    ui.small(format!(
                        "{} wide · {} high",
                        self.dimension(cab.width),
                        self.dimension(cab.height)
                    ));
                });
            }
        }
        ui.add_space(8.);
        ui.small("Duplicate makes exact-size copies in available gaps. If every copy cannot fit, nothing is added. Linked assemblies keep their individual controls.");
    }
    pub(super) fn multiple_actions(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered_justified(|ui| {
            if self.button(ui, "selection.duplicate", "Duplicate selected") {
                self.multi.action =
                    Some(Action::Duplicate(self.multi.ids.iter().cloned().collect()));
            }
            if self.button(ui, "selection.delete", "Delete selected") {
                self.multi.action = Some(Action::Delete(self.multi.ids.iter().cloned().collect()));
            }
            if self.button(ui, "selection.clear", "Clear selection") {
                self.select(self.run_id.clone());
                self.show_details = Some(false);
            }
        });
    }
    pub(super) fn finish_selection_action(&mut self, desired: Option<Project>) {
        let Some(action) = self.multi.action.take() else {
            return;
        };
        let mut desired = desired.unwrap_or_else(|| self.session.project().clone());
        desired.revision = self.session.project().revision;
        if self.pending.is_some()
            || desired != *self.session.project()
            || !self.field_errors.is_empty()
            || !self.dirty_fields.is_empty()
        {
            self.status="Finish or correct the current edits/review before duplicating or deleting items. Nothing was changed by this action.".into();
            return;
        }
        let result = match action {
            Action::DuplicateAppliance(id) => self
                .session
                .preview_duplicate_appliance(&id)
                .map(|(p, id)| (p, vec![id])),
            Action::Duplicate(ids) => self.session.preview_duplicate_cabinets(&ids),
            Action::Delete(ids) => self
                .session
                .preview_delete_cabinets(&ids)
                .map(|p| (p, vec![])),
        };
        match result {
            Ok((preview, ids)) => {
                self.multi.after_review = Some(ids);
                if !preview.impacts().is_empty() {
                    self.pending = Some(preview);
                } else {
                    match self.session.apply(preview) {
                        Ok(()) => self.apply_selection_result(),
                        Err(e) => {
                            self.status = e;
                            self.multi.after_review = None;
                        }
                    }
                }
            }
            Err(error) => {
                self.status = error.clone();
                self.multi.error = Some(error);
            }
        }
    }
    pub(super) fn apply_selection_result(&mut self) {
        let Some(ids) = self.multi.after_review.take() else {
            return;
        };
        if let Some(id) = ids.first() {
            self.select(id.clone());
            let appliance = crate::layout::appliance(self.session.project(), id).is_some();
            if !appliance {
                self.multi.ids = ids.into_iter().collect();
            }
            self.show_details = Some(true);
            self.status = if appliance {
                "Appliance duplicated. Undo restores the previous design."
            } else {
                "Cabinets duplicated into available spaces. Undo restores the previous design."
            }
            .into();
        } else {
            self.select(self.run_id.clone());
            self.show_details = Some(false);
            self.status =
                "Selected cabinets deleted. The empty spaces remain. Undo restores the cabinets."
                    .into();
        }
        self.clear_input_drafts();
        self.drag_start = None;
    }
}
