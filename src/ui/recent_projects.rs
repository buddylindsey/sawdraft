//! Local file navigation preferences, separate from cabinet documents and recovery.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    path::Path,
};

/// Local navigation preferences. Every mutation starts from disk, never the cache.
#[derive(Clone, Default)]
pub struct RecentProjects {
    path: Option<PathBuf>,
    entries: Vec<RecentProject>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RecentProject {
    pub path: PathBuf,
    pub name: String,
    pub opened: u64,
}

// Lock a stable sidecar, not the history inode replaced by atomic publication.
// Keep the sidecar permanently so concurrent waiters always lock the same file.
struct HistoryLock(File);
impl Drop for HistoryLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl RecentProjects {
    /// Read compatible history without recording an activation or rewriting it.
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let entries = Self::read(&path)?;
        Ok(Self {
            path: Some(path),
            entries,
        })
    }

    pub fn entries(&self) -> &[RecentProject] {
        &self.entries
    }

    fn read(path: &Path) -> Result<Vec<RecentProject>, String> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("Read recent-project list: {e}")),
        };
        let entries: Vec<RecentProject> =
            serde_json::from_slice(&bytes).map_err(|e| format!("Read recent-project list: {e}"))?;
        let mut unique: Vec<RecentProject> = Vec::new();
        for mut entry in entries {
            entry.path = history_identity(&entry.path);
            if !unique.iter().any(|e| e.path == entry.path) {
                unique.push(entry);
            }
        }
        unique.truncate(12);
        Ok(unique)
    }

    /// Refresh only the cached view; this cannot restore removed entries.
    pub fn refresh(&mut self) -> Result<(), String> {
        if let Some(path) = &self.path {
            let entries = Self::read(path)?;
            self.entries = entries;
        }
        Ok(())
    }

    /// An explicit open/creation/Save As may restore a previously removed entry.
    pub fn record_activation(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let path = history_identity(path);
        self.update(|entries| {
            entries.retain(|e| e.path != path);
            entries.insert(
                0,
                RecentProject {
                    path,
                    name: name.to_owned(),
                    opened: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                },
            );
            entries.truncate(12);
        })
    }

    /// Remove navigation metadata only, leaving the project file untouched.
    pub fn remove(&mut self, path: &Path) -> Result<(), String> {
        let path = history_identity(path);
        self.update(|entries| entries.retain(|e| e.path != path))
    }

    fn update(&mut self, change: impl FnOnce(&mut Vec<RecentProject>)) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        crate::persistence::check_document_destination(path)?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Create recent-project folder: {e}"))?;
        // Resolve file and folder aliases before selecting the transaction lock.
        let target = match path.canonicalize() {
            Ok(target) => target,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // Do not replace a dangling preference link with an empty list.
                if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err(format!("Resolve recent-project list: {e}"));
                }
                parent.canonicalize().map_err(|e| e.to_string())?.join(
                    path.file_name()
                        .ok_or("Choose a recent-project file name")?,
                )
            }
            Err(e) => return Err(format!("Resolve recent-project list: {e}")),
        };
        crate::persistence::check_document_destination(&target)?;
        let mut lock_path = target.as_os_str().to_owned();
        lock_path.push(".sawdraft-lock");
        let lock = HistoryLock(
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(PathBuf::from(lock_path))
                .map_err(|e| format!("Protect recent-project list: {e}"))?,
        );
        lock.0
            .lock()
            .map_err(|e| format!("Lock recent-project list: {e}"))?;
        let mut entries = Self::read(&target)?;
        change(&mut entries);
        let data = serde_json::to_vec_pretty(&entries).map_err(|e| e.to_string())?;
        crate::persistence::atomic_write(&target, &data, false)?;
        // Both the published history and cached snapshot advance only on success.
        self.entries = entries;
        Ok(())
    }
}

fn history_identity(path: &Path) -> PathBuf {
    // Existing paths support dot segments and platform file/folder links. Keep
    // missing shortcuts available for the later missing-file removal workflow.
    path.canonicalize()
        .unwrap_or_else(|_| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()))
}

/// One visible, keyboard-selectable presentation for both navigation surfaces.
pub(super) fn recent_project_row(ui: &mut egui::Ui, entry: &RecentProject) -> egui::Response {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .saturating_sub(entry.opened);
    let when = match elapsed {
        0..60 => "just now".to_owned(),
        60..3600 => format!("{} min ago", elapsed / 60),
        3600..86400 => format!("{} hr ago", elapsed / 3600),
        _ => format!("{} days ago", elapsed / 86400),
    };
    let folder = entry.path.parent().unwrap_or(Path::new("."));
    let filename = entry.path.file_name().unwrap_or_default().to_string_lossy();
    let response = ui.add_sized(
        [ui.available_width(), 0.],
        egui::Button::new(format!(
            "{}\n{filename} · {}\nLast opened {when}",
            entry.name,
            folder
                .file_name()
                .unwrap_or(folder.as_os_str())
                .to_string_lossy(),
        ))
        .wrap(),
    );
    // Reveal keyboard selection immediately, without moving already-visible rows.
    if response.gained_focus() {
        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    response.on_hover_text(entry.path.display().to_string())
}

/// A missing shortcut is distinct from permission and format failures.
pub(super) fn is_missing(path: &Path) -> bool {
    std::fs::metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

pub(super) fn removable_row(
    ui: &mut egui::Ui,
    entry: &RecentProject,
) -> (egui::Response, egui::Response) {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 80.).max(120.);
        let open = ui
            .allocate_ui_with_layout(
                Vec2::new(width, 0.),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| recent_project_row(ui, entry),
            )
            .inner;
        let remove = ui
            .button("Remove")
            .on_hover_text("Remove from recent projects. The project file is kept.");
        (open, remove)
    })
    .inner
}

pub(super) fn remove_recent(store: &mut RecentProjects, path: &Path, status: &mut String) -> bool {
    match store.remove(path) {
        Ok(()) => {
            *status = "Removed from recent projects. The project file was not changed.".into();
            true
        }
        Err(error) => {
            *status = format!("Could not remove from recent projects: {error}");
            false
        }
    }
}

pub(super) fn missing_dialog(
    ctx: &egui::Context,
    missing: &mut Option<PathBuf>,
    store: &mut RecentProjects,
    status: &mut String,
    rects: &mut BTreeMap<String, Rect>,
) {
    let Some(path) = missing.as_ref() else { return };
    let mut remove = false;
    let mut dismiss = false;
    egui::Window::new("Missing recent project")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::splat(-16.))
        .show(ctx, |ui| {
            ui.set_max_width((ctx.content_rect().width() - 64.).min(560.));
            ui.heading("Project file not found");
            ui.add(
                egui::Label::new(format!("The project file is missing: {}", path.display())).wrap(),
            );
            ui.label("Remove this shortcut from recent projects, or dismiss to keep it.");
            ui.horizontal(|ui| {
                let r = ui.button("Remove from recent projects");
                rects.insert("recent.missing.remove".into(), r.rect);
                remove = r.clicked();
                let r = ui.button("Dismiss");
                rects.insert("recent.missing.dismiss".into(), r.rect);
                dismiss = r.clicked();
            });
        });
    if dismiss || (remove && remove_recent(store, path, status)) {
        *missing = None;
        if dismiss {
            status.clear();
        }
        ctx.request_repaint();
    }
}

impl DesignerApp {
    /// Opt in at the desktop boundary; tests/captures do not touch user history.
    pub fn enable_recent_projects(&mut self, path: PathBuf) {
        match RecentProjects::load(path.clone()) {
            Ok(store) => self.recents = store,
            Err(error) => {
                // Keep the last valid view and allow a later activation to retry.
                self.recents.path = Some(path);
                self.status.push_str(&format!(
                    " Recent-project list could not be loaded: {error}"
                ));
                return;
            }
        }
        self.remember_project_file();
    }
    pub(super) fn remember_project_file(&mut self) {
        let Some(path) = self.session.path.as_ref().filter(|p| p.is_file()) else {
            return;
        };
        if let Err(error) = self
            .recents
            .record_activation(path, &self.session.project().name)
        {
            self.status
                .push_str(&format!(" Recent-project list could not be saved: {error}"));
        }
    }
    pub(super) fn recent_project_list(&mut self, ui: &mut egui::Ui) {
        ui.strong("Recent projects");
        if self.recents.entries.is_empty() {
            ui.small("Projects you open or save will appear here.");
            return;
        }
        ui.set_width(380_f32.min(ui.ctx().content_rect().width() - 64.));
        egui::ScrollArea::vertical()
            .id_salt("recent_projects")
            .scroll_source(egui::scroll_area::ScrollSource {
                // Tab should select rows, not the background drag surface.
                drag: false,
                ..Default::default()
            })
            .max_height(230.)
            .show(ui, |ui| {
                for (i, entry) in self.recents.entries.clone().iter().enumerate() {
                    let (r, remove) = removable_row(ui, entry);
                    self.remember(format!("file.recent.remove.{i}"), &remove);
                    if remove.clicked() {
                        remove_recent(&mut self.recents, &entry.path, &mut self.status);
                    }
                    self.remember(format!("file.recent.{i}"), &r);
                    let clicked = r.clicked();
                    if clicked {
                        self.queue_open_project(entry.path.clone());
                        ui.close_kind(egui::UiKind::Menu);
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_save_does_not_restore_removed_history_but_reopen_does() {
        let dir = std::env::temp_dir().join(format!("recent-save-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let history = dir.join("history.json");
        let project = dir.join("Kitchen.json");
        let mut app = DesignerApp::new(crate::defaults::empty_project(), None);
        app.enable_recent_projects(history.clone());
        assert!(app.complete_save_as_choice(Some(project.clone())));
        let mut other = RecentProjects::load(history.clone()).unwrap();
        other.remove(&project).unwrap();
        let removed = std::fs::read(&history).unwrap();
        let bytes = std::fs::read(&project).unwrap();
        assert!(app.save(false));
        assert_eq!(std::fs::read(&history).unwrap(), removed);
        assert_eq!(std::fs::read(&project).unwrap(), bytes);
        app.perform_replace(ReplaceAction::Open(project.clone()), false);
        let restored = RecentProjects::load(history).unwrap();
        assert_eq!(restored.entries().len(), 1);
        assert_eq!(restored.entries()[0].path, project);
        assert_eq!(std::fs::read(&project).unwrap(), bytes);
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn recent_history_is_local_bounded_and_survives_open_failures_and_replacements() {
        let dir = std::env::temp_dir().join(format!("recent-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = DesignerApp::new(
            crate::defaults::empty_project(),
            Some(dir.join("initial.json")),
        );
        app.enable_recent_projects(dir.join("preferences/history.json"));
        let ctx = egui::Context::default();
        let render = |app: &mut DesignerApp| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            );
        };
        assert!(app.recents.entries.is_empty());
        for i in 0..14 {
            let path = dir.join(format!("{i}.cabinet.json"));
            app.session.save_as(&path).unwrap();
            app.remember_project_file();
        }
        assert_eq!(app.recents.entries.len(), 12);
        app.remember_project_file();
        assert_eq!(app.recents.entries.len(), 12);
        let original = app.session.project().clone();
        let history = std::fs::read(dir.join("preferences/history.json")).unwrap();
        app.queue_open_project(dir.join("missing.json"));
        render(&mut app);
        assert_eq!(*app.session.project(), original);
        assert_eq!(
            std::fs::read(dir.join("preferences/history.json")).unwrap(),
            history
        );
        let mut edited = original.clone();
        edited.name = "Unsaved changes".into();
        app.session
            .apply(app.session.preview_project(edited))
            .unwrap();
        let outgoing = app.session.project().clone();
        app.queue_open_project(dir.join("0.cabinet.json"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while app.session.path.as_ref() != Some(&dir.join("0.cabinet.json")) {
            render(&mut app);
            assert!(app.replace.is_none(), "Open must not ask to discard work");
            assert!(std::time::Instant::now() < deadline, "Open did not settle");
            std::thread::yield_now();
        }
        assert_eq!(
            crate::persistence::load_project(&dir.join("13.cabinet.json")).unwrap(),
            outgoing
        );
        assert_eq!(app.recents.entries[0].path, dir.join("0.cabinet.json"));
        assert_eq!(app.recents.entries.len(), 12);
        assert_eq!(*app.session.project(), original);
        app.perform_replace(ReplaceAction::New, false);
        assert_eq!(app.recents.entries.len(), 12);
        render(&mut app);
        assert!(app.creation.is_open());
        assert_eq!(app.session.path.as_ref(), Some(&dir.join("0.cabinet.json")));
        assert_eq!(*app.session.project(), original);
        app.cancel_transition();
        assert!(!app.creation.is_open());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
