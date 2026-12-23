//! File choices and recovery decisions; Session owns document/checkpoint operations.
use super::*;
use std::path::Path;

pub(super) fn open_project_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title("Open SawDraft project")
        .add_filter("SawDraft project", &["json"])
}

pub(super) fn project_filename(name: &str) -> String {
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
fn recovery_summary(project: &Project) -> String {
    let rooms = project.rooms.len();
    let cabinets: usize = project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .map(|r| r.cabinets.len())
        .sum();
    format!(
        "{} · {rooms} room{} · {cabinets} cabinet{}",
        project.name,
        if rooms == 1 { "" } else { "s" },
        if cabinets == 1 { "" } else { "s" }
    )
}

/// Presentation only: never prepare or modify either recovery candidate.
fn recovery_highlights(saved: &Project, copy: &Project) -> Vec<String> {
    let mut rows = vec![];
    if saved.name != copy.name {
        rows.push(format!("Project name: {} → {}", saved.name, copy.name));
    }
    for room in &copy.rooms {
        let previous = saved.rooms.iter().find(|r| r.id == room.id);
        if previous.is_none() {
            rows.push(format!("Added room: {}", room.name));
        } else if previous.is_some_and(|r| {
            r.width != room.width || r.depth != room.depth || r.ceiling != room.ceiling
        }) {
            rows.push(format!("Room size or ceiling changed: {}", room.name));
        }
        for area in &room.runs {
            let previous = previous.and_then(|r| r.runs.iter().find(|a| a.id == area.id));
            if let Some(old) = previous {
                if old.length != area.length {
                    rows.push(format!(
                        "{} length: {} → {}",
                        area.name, old.length, area.length
                    ));
                } else if old != area && old.cabinets == area.cabinets {
                    rows.push(format!("Layout or settings changed: {}", area.name));
                }
            } else {
                rows.push(format!(
                    "Added {}: {}",
                    navigation::area_kind(area.kind).to_lowercase(),
                    area.name
                ));
            }
            for cabinet in &area.cabinets {
                match saved.cabinet(&cabinet.id) {
                    None => rows.push(format!("Added cabinet: {}", cabinet.name)),
                    Some((_, old_area, old)) => {
                        if old_area.id != area.id {
                            rows.push(format!("Moved {} to {}", cabinet.name, area.name));
                        }
                        if (old.width, old.height, old.depth)
                            != (cabinet.width, cabinet.height, cabinet.depth)
                        {
                            rows.push(format!(
                                "{} (width × height × depth): {} × {} × {} → {} × {} × {}",
                                cabinet.name,
                                old.width,
                                old.height,
                                old.depth,
                                cabinet.width,
                                cabinet.height,
                                cabinet.depth
                            ));
                        } else if old != cabinet {
                            rows.push(format!(
                                "Cabinet layout or settings changed: {}",
                                cabinet.name
                            ));
                        }
                    }
                }
            }
        }
    }
    for room in &saved.rooms {
        if !copy.rooms.iter().any(|r| r.id == room.id) {
            rows.push(format!("Removed room: {}", room.name));
        }
        for area in &room.runs {
            if !copy
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .any(|r| r.id == area.id)
            {
                rows.push(format!(
                    "Removed {}: {}",
                    navigation::area_kind(area.kind).to_lowercase(),
                    area.name
                ));
            }
            for cabinet in &area.cabinets {
                if copy.cabinet(&cabinet.id).is_none() {
                    rows.push(format!("Removed cabinet: {}", cabinet.name));
                }
            }
        }
    }
    if saved.progress != copy.progress
        || saved.build_history != copy.build_history
        || saved.material_records != copy.material_records
        || saved.workshop_handoff != copy.workshop_handoff
    {
        rows.push("Recorded cutting, assembly or purchasing work changed.".into());
    }
    if saved.materials != copy.materials
        || saved.stocks != copy.stocks
        || saved.profiles != copy.profiles
        || saved.hardware != copy.hardware
    {
        rows.push("Materials, hardware, prices or construction settings changed.".into());
    }
    if rows.is_empty() {
        rows.push("Other project settings or layout details differ.".into());
    }
    rows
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

    /// Complete a native file choice in the UI update, with the same unsaved-work
    /// prompt and document replacement boundary as the Open menu.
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
        let saved = self.report_save(result);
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
            ui.small("Save As will ask you for a file name and folder.");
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
        self.report_save(result)
    }
    fn report_save(&mut self, result: Result<(), String>) -> bool {
        let unaccepted_text = !self.dirty_fields.is_empty() || !self.field_errors.is_empty();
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
        // Acquire and load before touching the outgoing document or checkpoint.
        let replacement = match &action {
            ReplaceAction::Open(path) => self.session.prepare_open(path).map(Some),
            ReplaceAction::Copy(source, destination) => self
                .session
                .prepare_copy(source, destination, true)
                .map(Some),
            ReplaceAction::New => Ok(Some(Session::new(defaults::empty_project()))),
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
            let outgoing_session = self.session.instance_id();
            self.report_jobs.cancel_session(outgoing_session);
            let jobs = std::mem::replace(&mut self.report_jobs, report_jobs::ReportJobs::new());
            let discover = matches!(action, ReplaceAction::Open(_));
            let mut next = Self::from_session(session, discover, None);
            // Keep the window's single bounded report worker across document changes.
            next.report_jobs = jobs;
            next.status = if matches!(action, ReplaceAction::New) {
                "New project. Choose Project → Save As to name its file and folder.".into()
            } else {
                "Opened saved project.".into()
            };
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
            *self = next;
        } else {
            self.allow_close = true;
        }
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
                .set_file_name("Project copy.cabinet.json")
                .save_file();
            if let Some(destination) = choice {
                self.ownership_conflict = None;
                self.request_replace(ReplaceAction::Copy(source, destination));
            }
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
        let saved_path = self.file_location();
        let saved = self.session.project();
        let saved_summary = recovery_summary(saved);
        let automatic_summary = recovery_summary(snapshot);
        let highlights = if saved_path.is_some() {
            recovery_highlights(saved, snapshot)
        } else {
            vec![]
        };
        let mut restore = false;
        let mut discard = false;
        let mut later = false;
        egui::Window::new("Automatic copy found").collapsible(false).resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .default_width(560.).max_width((ctx.content_rect().width()-48.).min(560.))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height()-220.).max(180.)).show(ui, |ui| {
                    if let Some(path) = &saved_path {
                        ui.label("Why this appeared: when you opened this project, SawDraft found an automatic copy that differs from the saved file.");
                        ui.small("Named projects save automatically about every second; untitled work gets an automatic copy about every 30 seconds.");
                        ui.separator();
                        ui.strong(format!("Saved file: {}", path.file_name().unwrap_or_default().to_string_lossy()));
                        ui.small(&saved_summary);
                    } else {
                        ui.strong("Why this appeared");
                        ui.label("On starting SawDraft, an automatic copy was found from a project with no chosen saved file.");
                        ui.small("SawDraft kept it while changes were unsaved. It may be work from a previous session.");
                    }
                    ui.separator();
                    ui.strong("Automatic copy");
                    ui.small(&automatic_summary);
                    if saved_path.is_some() {
                        ui.strong("Changes in the automatic copy");
                        for row in highlights.iter().take(3) { ui.label(format!("• {row}")); }
                        if highlights.len() > 3 { ui.collapsing(format!("{} more differences", highlights.len()-3), |ui| { for row in highlights.iter().skip(3) { ui.label(format!("• {row}")); } }); }
                    }
                    ui.collapsing("File locations", |ui| {
                        if let Some(path) = &saved_path { ui.add(egui::Label::new(format!("Saved: {}", path.display())).wrap()); }
                        ui.add(egui::Label::new(format!("Automatic copy: {}", crate::persistence::recovery_path(&self.session.recovery_base()).display())).wrap());
                    });
                    ui.separator();
                });
                ui.separator();
                ui.small(if saved_path.is_some() { "Open automatic copy automatically updates your saved file." } else { "Open automatic copy opens the recovered project. Save will ask for a file name and folder." });
                ui.small(if saved_path.is_some() { "To keep the saved version too, copy the saved file elsewhere before opening the automatic copy. Use saved file deletes the automatic copy; Decide later keeps it." } else { "Discard removes this automatic copy. Decide later keeps it while you start a new project." });
                ui.horizontal_wrapped(|ui| {
                    restore = self.button(ui, "recovery.restore", "Open automatic copy");
                    discard = self.button(ui, "recovery.ignore", if saved_path.is_some() { "Use saved file" } else { "Discard automatic copy" });
                    later = self.button(ui, "recovery.later", "Decide later");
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
                    self.status = if self.session.path.is_some() {
                        "Recovered changes opened; saving automatically to your project file."
                    } else {
                        "Recovered changes opened. Choose Save As for a file name and folder."
                    }
                    .into();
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
    fn failed_open_keeps_work_and_discard_open_preserves_legacy_checkpoint() {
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
        // Issue #30 supersedes automatic deletion on discard: reopening still
        // discovers the retained legacy copy without promoting it to primary.
        assert_eq!(app.recovery.as_ref(), Some(&before));
        assert_eq!(std::fs::read(&recovery_path).unwrap(), recovery_bytes);
        assert_eq!(persistence::load_project(&path).unwrap(), saved);
        // Deliberate legacy-helper deletion remains available.
        app.session.discard_recovery().unwrap();
        assert!(!recovery_path.exists());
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
