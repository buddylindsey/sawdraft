//! Local file navigation preferences, separate from cabinet documents and recovery.
use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Default)]
pub(super) struct RecentProjects {
    path: Option<PathBuf>,
    entries: Vec<Entry>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    path: PathBuf,
    name: String,
    opened: u64,
}
impl DesignerApp {
    /// Opt in at the desktop boundary; tests/captures do not touch user history.
    pub fn enable_recent_projects(&mut self, path: PathBuf) {
        let entries = std::fs::read(&path)
            .ok()
            .and_then(|v| serde_json::from_slice::<Vec<Entry>>(&v).ok())
            .unwrap_or_default();
        self.recents = RecentProjects {
            path: Some(path),
            entries: entries.into_iter().take(12).collect(),
        };
        self.remember_project_file();
    }
    pub(super) fn remember_project_file(&mut self) {
        let Some(store) = self.recents.path.clone() else {
            return;
        };
        let Some(path) = self.session.path.as_ref().filter(|p| p.is_file()) else {
            return;
        };
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.clone());
        self.recents.entries.retain(|e| e.path != path);
        self.recents.entries.insert(
            0,
            Entry {
                path,
                name: self.session.project().name.clone(),
                opened: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            },
        );
        self.recents.entries.truncate(12);
        let result = serde_json::to_vec_pretty(&self.recents.entries)
            .map_err(|e| e.to_string())
            .and_then(|data| {
                if let Some(parent) = store.parent().filter(|p| !p.as_os_str().is_empty()) {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Create recent-project folder: {e}"))?;
                }
                crate::persistence::atomic_write(&store, &data, false)
            });
        if let Err(error) = result {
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
        egui::ScrollArea::vertical()
            .id_salt("recent_projects")
            .max_height(230.)
            .show(ui, |ui| {
                for (i, entry) in self.recents.entries.clone().iter().enumerate() {
                    let filename = entry.path.file_name().unwrap_or_default().to_string_lossy();
                    let r = ui.add(
                        egui::Button::new(format!("{}\n{filename}", entry.name))
                            .wrap()
                            .min_size(Vec2::new(280., 40.)),
                    );
                    self.remember(format!("file.recent.{i}"), &r);
                    let clicked = r.clicked();
                    r.on_hover_text(entry.path.display().to_string());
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
        app.queue_open_project(dir.join("0.cabinet.json"));
        render(&mut app);
        assert!(app.replace.is_some());
        assert_eq!(app.session.project().name, "Unsaved changes");
        assert_eq!(
            std::fs::read(dir.join("preferences/history.json")).unwrap(),
            history
        );
        app.replace = None; // the same cancellation state as Keep editing
        app.perform_replace(ReplaceAction::Open(dir.join("0.cabinet.json")), true);
        assert_eq!(app.recents.entries[0].path, dir.join("0.cabinet.json"));
        assert_eq!(app.recents.entries.len(), 12);
        assert_eq!(*app.session.project(), original);
        app.perform_replace(ReplaceAction::New, false);
        assert_eq!(app.recents.entries.len(), 12);
        assert!(app.session.path.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
