//! File choices and recovery decisions; Session owns document/checkpoint operations.
use super::*;
use std::path::Path;

fn project_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .take(120)
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let stem = cleaned.trim().trim_end_matches(['.', ' ']);
    let stem = if stem.is_empty() { "House" } else { stem };
    let base = stem.split('.').next().unwrap_or(stem).to_ascii_uppercase();
    let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix)
                .is_some_and(|s| s.len() == 1 && matches!(s.as_bytes()[0], b'1'..=b'9'))
        });
    format!(
        "{}{}.cabinet.json",
        if reserved { "SawDraft-" } else { "" },
        stem
    )
}
impl DesignerApp {
    pub(super) fn has_unsaved_changes(&self) -> bool {
        self.session.dirty || !self.dirty_fields.is_empty() || !self.field_errors.is_empty()
    }
    fn file_location(&self) -> Option<PathBuf> {
        self.session
            .path
            .as_ref()
            .map(|p| std::path::absolute(p).unwrap_or_else(|_| p.clone()))
    }
    pub(super) fn file_details(&mut self, ui: &mut egui::Ui) {
        if let Some(path) = self.file_location() {
            ui.strong(format!(
                "File: {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            ));
            ui.add(
                egui::Label::new(format!(
                    "Folder: {}",
                    path.parent().unwrap_or(Path::new(".")).display()
                ))
                .wrap(),
            );
            if self.button(ui, "file.copy_path", "Copy file location") {
                ui.ctx().copy_text(path.display().to_string());
            }
        } else {
            ui.label("This project has no saved file yet.");
            ui.small("Save will ask you for a file name and folder.");
        }
    }
    fn save_dialog(&self) -> rfd::FileDialog {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Save SawDraft project")
            .add_filter("SawDraft project", &["json"]);
        if let Some(path) = self.file_location() {
            dialog = dialog.set_file_name(path.file_name().unwrap_or_default().to_string_lossy());
            if let Some(parent) = path.parent() {
                dialog = dialog.set_directory(parent);
            }
        } else {
            dialog = dialog.set_file_name(project_filename(&self.session.project().name));
            if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
                let documents = home.join("Documents");
                dialog = dialog.set_directory(if documents.is_dir() { documents } else { home });
            }
        }
        dialog
    }
    pub(super) fn open_dialog(&self) -> rfd::FileDialog {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Open SawDraft project")
            .add_filter("SawDraft project", &["json"]);
        if let Some(path) = self.file_location()
            && let Some(parent) = path.parent()
        {
            dialog = dialog.set_directory(parent);
        }
        dialog
    }
    pub(super) fn save(&mut self, as_new: bool) -> bool {
        if self.pending.is_some() {
            self.status = "Review or cancel the proposed change before saving.".into();
            return false;
        }
        let unaccepted_text = !self.dirty_fields.is_empty() || !self.field_errors.is_empty();
        let result = if as_new || self.session.path.is_none() {
            match self.save_dialog().save_file() {
                Some(path) => self.session.save_as(&path),
                None => {
                    self.status = "Save cancelled. Your design is still open.".into();
                    return false;
                }
            }
        } else {
            self.session.save()
        };
        match result {
            Ok(()) => {
                let path = self.file_location().unwrap();
                self.status = format!(
                    "Saved to {}{}",
                    path.display(),
                    self.session
                        .save_warning()
                        .map(|w| format!(". Recovery copy kept: {w}"))
                        .unwrap_or_default()
                );
                if unaccepted_text {
                    self.status.push_str(". Unapplied or rejected field text is not included; review the marked inputs.");
                }
                true
            }
            Err(e) => {
                self.status = format!("Could not save: {e}. Your design is still open.");
                false
            }
        }
    }
    pub(super) fn request_replace(&mut self, action: ReplaceAction) {
        if self.has_unsaved_changes() {
            self.replace = Some(action);
        } else {
            self.perform_replace(action, false);
        }
    }
    pub(super) fn perform_replace(&mut self, action: ReplaceAction, discard: bool) {
        // Load first: cancelled or failed Open must retain the outgoing checkpoint.
        let replacement = match &action {
            ReplaceAction::Open(path) => match crate::persistence::load_project(path) {
                Ok(project) => Some((project, Some(path.clone()), true)),
                Err(e) => {
                    self.status = e;
                    return;
                }
            },
            ReplaceAction::New => Some((defaults::empty_project(), None, false)),
            ReplaceAction::Quit => None,
        };
        let cleanup = if discard {
            self.session.discard_changes().err()
        } else {
            None
        };
        if let Some((project, path, discover)) = replacement {
            let mut next = Self::new_with_recovery(project, path, discover);
            next.status = if matches!(action, ReplaceAction::New) {
                "New project. Choose Save to name its file and folder.".into()
            } else {
                "Opened saved project.".into()
            };
            if let Some(error) = cleanup {
                next.status
                    .push_str(&format!(" Recovery copy kept: {error}"));
            }
            *self = next;
        } else {
            self.allow_close = true;
        }
    }
    pub(super) fn recovery_dialog(&mut self, ctx: &egui::Context) {
        if let Some(error) = self.recovery_problem.clone() {
            let mut dismiss = false;
            egui::Window::new("Recovery could not be opened")
                .collapsible(false)
                .max_width((ctx.content_rect().width() - 48.).min(580.))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height((ctx.content_rect().height() - 260.).max(120.))
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(error).wrap());
                        });
                    ui.label(
                        "The recovery file was kept. Your saved project has not been changed.",
                    );
                    dismiss = self.button(
                        ui,
                        "recovery.error_dismiss",
                        "Continue with current project",
                    );
                });
            if dismiss {
                self.recovery_problem = None;
            }
        }
        let Some(snapshot) = self.recovery.as_ref() else {
            return;
        };
        let name = snapshot.name.clone();
        let rooms = snapshot.rooms.len();
        let count: usize = snapshot
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .map(|r| r.cabinets.len())
            .sum();
        let mut restore = false;
        let mut discard = false;
        let mut later = false;
        egui::Window::new("Restore unsaved changes?").collapsible(false).resizable(false)
            .max_width((ctx.content_rect().width()-48.).min(580.)).show(ctx, |ui| {
                ui.heading(&name);
                ui.label(format!("Recovery copy: {count} cabinet{} in {rooms} room{}.", if count == 1 { "" } else { "s" }, if rooms == 1 { "" } else { "s" }));
                if let Some(path) = self.file_location() {
                    ui.add(egui::Label::new(format!("Saved file: {}", path.display())).wrap());
                } else { ui.label("This recovered project has not been saved to a chosen file yet."); }
                ui.label("Restore opens the recovered changes for editing. Your saved file stays unchanged until you Save.");
                ui.horizontal_wrapped(|ui| {
                    restore = self.button(ui, "recovery.restore", "Restore changes");
                    discard = self.button(ui, "recovery.ignore", if self.session.path.is_some() { "Keep saved project" } else { "Discard recovery" });
                    later = self.button(ui, "recovery.later", "Not now");
                });
            });
        if restore {
            match self.session.restore_recovery() {
                Ok(()) => {
                    self.recovery = None;
                    self.room_id = self
                        .session
                        .project()
                        .rooms
                        .first()
                        .map(|r| r.id.clone())
                        .unwrap_or_default();
                    self.run_id = self
                        .session
                        .project()
                        .rooms
                        .first()
                        .and_then(|r| r.runs.first())
                        .map(|r| r.id.clone())
                        .unwrap_or_default();
                    self.selected = self.room_id.clone();
                    self.cabinet_id = None;
                    self.destination = Destination::Design;
                    self.workspace = Workspace::Elevation;
                    self.clear_input_drafts();
                    self.status = "Recovered changes opened. Choose Save to update your project file, or Save As for a separate file.".into();
                }
                Err(e) => self.status = e,
            }
        } else if discard {
            match self.session.discard_recovery() {
                Ok(()) => {
                    self.recovery = None;
                    self.status = "Recovery discarded. Current project kept.".into();
                }
                Err(e) => self.status = e,
            }
        } else if later {
            self.recovery = None;
            self.session.defer_recovery();
            self.status =
                "Recovery kept for later. Save As can keep your current design separately.".into();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::project_filename;
    #[test]
    fn failed_open_keeps_work_and_discard_open_does_not_offer_the_discarded_checkpoint() {
        use super::{DesignerApp, ReplaceAction};
        use crate::{defaults, persistence};
        let dir = std::env::temp_dir().join(crate::model::new_id("file-open"));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("House.cabinet.json");
        let saved = defaults::empty_project();
        persistence::save_project(&saved, &path).unwrap();
        let mut app = DesignerApp::new(saved.clone(), Some(path.clone()));
        let mut draft = app.session.project().clone();
        draft.name = "Unsaved".into();
        app.session
            .apply(app.session.preview_project(draft))
            .unwrap();
        app.session.save_recovery().unwrap();
        let before = app.session.project().clone();
        app.perform_replace(ReplaceAction::Open(dir.join("missing.json")), true);
        assert_eq!(app.session.project(), &before);
        assert!(app.session.dirty && persistence::recovery_path(&path).exists());
        app.perform_replace(ReplaceAction::Open(path.clone()), true);
        assert_eq!(app.session.project(), &saved);
        assert!(app.recovery.is_none());
        assert!(!persistence::recovery_path(&path).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn suggestions_are_portable_file_names() {
        assert_eq!(
            project_filename("Library cabinets"),
            "Library cabinets.cabinet.json"
        );
        assert_eq!(
            project_filename("Kitchen / sink: west"),
            "Kitchen - sink- west.cabinet.json"
        );
        assert_eq!(project_filename("... "), "House.cabinet.json");
        assert_eq!(project_filename("CON"), "SawDraft-CON.cabinet.json");
    }
}
