//! File choices; Session owns document operations and legacy checkpoint helpers.
use super::*;
use std::path::Path;

pub(super) fn open_project_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title("Open SawDraft project")
        .add_filter("SawDraft project", &["cabinet", "json"])
}

pub(super) fn project_filename(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let name = [".cabinet.json", ".cabinet", ".json"]
        .into_iter()
        .find(|suffix| lower.ends_with(suffix))
        .map(|suffix| &name[..name.len() - suffix.len()])
        .unwrap_or(name);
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
        "{}{}.cabinet",
        if reserved { "SawDraft-" } else { "" },
        stem
    )
}
impl DesignerApp {
    /// Replace the native Open chooser while retaining guarded file dispatch.
    pub fn set_open_picker(&mut self, picker: Box<dyn FnMut() -> Option<PathBuf>>) {
        self.open_picker = Some(picker);
    }
    /// Replace the native Save chooser while retaining document save operations.
    pub fn set_save_picker(&mut self, picker: Box<dyn FnMut() -> Option<PathBuf>>) {
        self.save_picker = Some(picker);
    }
    pub(super) fn pick_open_project(&mut self) -> Option<PathBuf> {
        match self.open_picker.as_mut() {
            Some(picker) => picker(),
            None => self.open_dialog().pick_file(),
        }
    }

    /// Complete a native file choice through the same automatic-save transition
    /// and document replacement boundary as the Open menu.
    pub fn queue_open_project(&mut self, path: PathBuf) {
        self.missing_recent = None;
        self.requested_open = Some(path);
    }
    /// The completed native Save As choice; None represents cancellation.
    pub fn queue_save_as_choice(&mut self, choice: Option<PathBuf>) {
        self.save_as_choice = Some(choice);
    }
    pub(super) fn complete_save_as_choice(&mut self, choice: Option<PathBuf>) -> bool {
        self.begin_save_as(choice)
    }
    pub(super) fn publish_transition_copy(&mut self, path: PathBuf) -> bool {
        let result = self.session.save_as(&path);
        let saved = self.report_save(result, true);
        if saved {
            self.remember_project_file();
        }
        saved
    }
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
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "File: {}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ))
                    .strong(),
                )
                .truncate()
                .halign(egui::Align::Min),
            )
            .on_hover_text(path.display().to_string());
            let folder = path.parent().unwrap_or(Path::new("."));
            ui.add(
                egui::Label::new(format!(
                    "In {}",
                    folder
                        .file_name()
                        .unwrap_or(folder.as_os_str())
                        .to_string_lossy()
                ))
                .truncate(),
            )
            .on_hover_text(folder.display().to_string());
            if self.button(ui, "file.copy_path", "Copy file location") {
                ui.ctx().copy_text(path.display().to_string());
            }
        } else {
            ui.label("This project has no saved file yet.");
            ui.small("Save As will ask you for a file name and folder.");
        }
    }
    fn save_dialog(&self) -> rfd::FileDialog {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Save SawDraft project")
            .add_filter("SawDraft project", &["cabinet"]);
        if let Some(path) = self.file_location() {
            dialog = dialog.set_file_name(project_filename(
                &path.file_name().unwrap_or_default().to_string_lossy(),
            ));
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
        let mut dialog = open_project_dialog();
        if let Some(path) = self.file_location()
            && let Some(parent) = path.parent()
        {
            dialog = dialog.set_directory(parent);
        }
        dialog
    }
    pub(super) fn save(&mut self, as_new: bool) -> bool {
        if as_new || self.session.path.is_none() {
            if self.input_submission_outcome() != input_fields::InputSubmission::Ready {
                self.request_transition(crate::application::transitions::TransitionCommand::SaveAs);
                self.resolve_transition_inputs();
                return false;
            }
            let choice = match self.save_picker.as_mut() {
                Some(picker) => picker(),
                None => self.save_dialog().save_file(),
            };
            return self.complete_save_as_choice(choice);
        }
        if self.pending.is_some() {
            self.status = "Review or cancel the proposed change before saving.".into();
            return false;
        }
        let result = self.session.save();
        self.report_save(result, false)
    }
    fn report_save(&mut self, result: Result<(), String>, switched: bool) -> bool {
        let unaccepted_text = !self.dirty_fields.is_empty() || !self.field_errors.is_empty();
        match result {
            Ok(()) => {
                let path = self.file_location().unwrap();
                let destination = if switched {
                    format!(
                        "Now editing {}\nFolder: {}",
                        path.file_name().unwrap_or_default().to_string_lossy(),
                        path.parent().unwrap_or(Path::new(".")).display()
                    )
                } else {
                    format!("Saved to {}", path.display())
                };
                self.status = format!(
                    "{}{}",
                    destination,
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
        if matches!(action, ReplaceAction::New) {
            self.begin_new_transition();
            return;
        }
        if matches!(action, ReplaceAction::Quit) {
            self.begin_quit_transition();
            return;
        }
        if self.has_unsaved_changes() {
            self.replace = Some(action);
        } else {
            self.perform_replace(action, false);
        }
    }
    pub(super) fn perform_replace(&mut self, action: ReplaceAction, discard: bool) {
        if matches!(action, ReplaceAction::New) {
            self.begin_new_transition();
            return;
        }
        if matches!(action, ReplaceAction::Quit) {
            self.begin_quit_transition();
            return;
        }
        // Acquire and load before touching the outgoing document or checkpoint.
        let replacement = match &action {
            ReplaceAction::Open(path) => self.session.prepare_open(path).map(Some),
            ReplaceAction::Copy(source, destination) => self
                .session
                .prepare_copy(source, destination, true)
                .map(Some),
            ReplaceAction::New => unreachable!("New uses named owned creation"),
            ReplaceAction::Quit => Ok(None),
        };
        let replacement = match replacement {
            Ok(next) => next,
            Err(error) => {
                if error.contains("already open")
                    && let ReplaceAction::Open(path) = &action
                {
                    self.ownership_conflict = Some((path.clone(), error.clone()));
                }
                if let ReplaceAction::Open(path) = &action
                    && self
                        .recents
                        .entries()
                        .iter()
                        .any(|entry| entry.path == *path)
                    && recent_projects::is_missing(path)
                {
                    self.missing_recent = Some(path.clone());
                }
                self.status = format!("Could not open project: {error}");
                return;
            }
        };
        let cleanup = if discard {
            self.session.discard_changes().err()
        } else {
            None
        };
        if let Some(session) = replacement {
            self.activate_owned_session(session, "Opened saved project.", cleanup);
        }
    }

    pub(super) fn activate_owned_session(
        &mut self,
        session: Session,
        message: &str,
        cleanup: Option<String>,
    ) {
        let outgoing_session = self.session.instance_id();
        self.report_jobs.cancel_session(outgoing_session);
        let jobs = std::mem::replace(&mut self.report_jobs, report_jobs::ReportJobs::new());
        let mut next = Self::from_session(session, None);
        // Keep the window's single bounded report worker across document changes.
        next.report_jobs = jobs;
        next.welcome_host = self.welcome_host;
        next.status = message.into();
        if let Some(error) = cleanup {
            next.status
                .push_str(&format!(" Recovery copy kept: {error}"));
        }
        std::mem::swap(&mut next.open_picker, &mut self.open_picker);
        std::mem::swap(&mut next.save_picker, &mut self.save_picker);
        next.recents = self.recents.clone();
        next.remember_project_file();
        // The save driver and worker mailbox belong to the window, not the
        // document. Consume old completions without losing reservations.
        std::mem::swap(&mut next.autosave, &mut self.autosave);
        std::mem::swap(&mut next.autosave_clock, &mut self.autosave_clock);
        std::mem::swap(&mut next.autosave_writer, &mut self.autosave_writer);
        std::mem::swap(&mut next.autosave_completed, &mut self.autosave_completed);
        std::mem::swap(&mut next.autosave_sender, &mut self.autosave_sender);
        self.creation.cancel();
        std::mem::swap(&mut next.creation, &mut self.creation);
        *self = next;
    }
    pub(super) fn ownership_dialog(&mut self, ctx: &egui::Context) {
        let Some((source, error)) = self.ownership_conflict.clone() else {
            return;
        };
        let mut cancel = false;
        let mut copy = false;
        let title = if error.contains("already open") {
            "Project already open"
        } else {
            "Could not open project"
        };
        egui::Window::new(title)
            .collapsible(false).resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .max_width((ctx.content_rect().width() - 48.).min(560.))
            .show(ctx, |ui| {
                ui.add(egui::Label::new(error).wrap());
                ui.label("Open a separate copy of the last saved snapshot. Unsaved changes in the other window are not included.");
                ui.horizontal(|ui| {
                    copy = self.button(ui, "ownership.copy", "Open separate copy…");
                    cancel = self.button(ui, "ownership.cancel", "Cancel");
                });
            });
        if cancel {
            self.ownership_conflict = None;
        }
        if copy {
            let choice = self
                .save_dialog()
                .set_title("Save separate project copy")
                .set_file_name("Project copy.cabinet")
                .save_file();
            if let Some(destination) = choice {
                self.ownership_conflict = None;
                self.request_replace(ReplaceAction::Copy(source, destination));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::project_filename;
    #[test]
    fn failed_open_keeps_work_and_discard_open_preserves_legacy_checkpoint() {
        use super::{DesignerApp, ReplaceAction};
        use crate::{defaults, persistence};
        let dir = std::env::temp_dir().join(crate::model::new_id("file-open"));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("House.cabinet");
        let saved = defaults::empty_project();
        persistence::save_project(&saved, &path).unwrap();
        let mut app = DesignerApp::new(saved.clone(), Some(path.clone()));
        let mut draft = app.session.project().clone();
        draft.name = "Unsaved".into();
        app.session
            .apply(app.session.preview_project(draft))
            .unwrap();
        app.session.save_recovery().unwrap();
        let recovery_path = persistence::recovery_path(&path);
        let recovery_bytes = std::fs::read(&recovery_path).unwrap();
        let before = app.session.project().clone();
        app.perform_replace(ReplaceAction::Open(dir.join("missing.json")), true);
        assert_eq!(app.session.project(), &before);
        assert!(app.session.dirty && persistence::recovery_path(&path).exists());
        assert_eq!(std::fs::read(&recovery_path).unwrap(), recovery_bytes);
        app.perform_replace(ReplaceAction::Open(path.clone()), true);
        assert_eq!(app.session.project(), &saved);
        assert!(!app.session.dirty);
        // Normal reopening preserves the legacy copy without discovering it.
        // Explicit helpers still inspect and discard it for compatibility.
        assert_eq!(app.session.discover_recovery().unwrap(), Some(before));
        assert_eq!(std::fs::read(&recovery_path).unwrap(), recovery_bytes);
        assert_eq!(persistence::load_project(&path).unwrap(), saved);
        // Deliberate legacy-helper deletion remains available.
        app.session.discard_recovery().unwrap();
        assert!(!recovery_path.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn typed_quit_uses_gate_even_through_perform_replace() {
        use super::{DesignerApp, ReplaceAction};
        use crate::application::transitions::TransitionCommand;
        for perform in [false, true] {
            let mut app = DesignerApp::new(crate::defaults::empty_project(), None);
            if perform {
                app.perform_replace(ReplaceAction::Quit, true);
            } else {
                app.request_replace(ReplaceAction::Quit);
            }
            let intent = app.pending_transition().unwrap();
            assert_eq!(intent.command, TransitionCommand::Leave);
            assert_eq!(app.pending_quit.as_ref(), Some(&intent));
            assert!(!app.allow_close);
            assert!(app.replace.is_none());
            app.request_replace(ReplaceAction::Quit);
            assert_eq!(app.pending_transition(), Some(intent));
        }
    }

    #[test]
    fn suggestions_are_portable_file_names() {
        assert_eq!(
            project_filename("Library cabinets"),
            "Library cabinets.cabinet"
        );
        assert_eq!(
            project_filename("Kitchen / sink: west"),
            "Kitchen - sink- west.cabinet"
        );
        assert_eq!(project_filename("... "), "House.cabinet");
        assert_eq!(project_filename("CON"), "SawDraft-CON.cabinet");
        for name in [
            "House.cabinet.json",
            "House.cabinet",
            "House.json",
            "House.CABINET.JSON",
        ] {
            assert_eq!(project_filename(name), "House.cabinet");
        }
    }
}
