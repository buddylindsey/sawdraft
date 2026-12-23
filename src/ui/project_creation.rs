//! Shared named, owned creation form for Welcome and active editors.
use super::*;
use std::path::Path;

pub type FolderPicker = Box<dyn FnMut(&Path) -> Option<PathBuf>>;
pub type ProjectPublisher = Box<dyn FnMut(&Project, &Path) -> Result<(), String>>;

struct NewProject {
    name: String,
    folder: String,
    error: String,
}

pub(super) struct ProjectCreation {
    form: Option<NewProject>,
    pub folder_picker: FolderPicker,
    pub publisher: ProjectPublisher,
    pub widget_rects: BTreeMap<String, Rect>,
    pub activated_controls: std::collections::BTreeSet<String>,
}
impl Default for ProjectCreation {
    fn default() -> Self {
        Self {
            form: None,
            folder_picker: Box::new(|folder| {
                rfd::FileDialog::new()
                    .set_title("Choose project folder")
                    .set_directory(folder)
                    .pick_folder()
            }),
            publisher: Box::new(crate::persistence::save_project),
            widget_rects: Default::default(),
            activated_controls: Default::default(),
        }
    }
}
impl ProjectCreation {
    pub fn start(&mut self) {
        self.form = Some(NewProject {
            name: String::new(),
            folder: crate::persistence::new_project_folder()
                .display()
                .to_string(),
            error: String::new(),
        });
    }
    pub fn is_open(&self) -> bool {
        self.form.is_some()
    }
    pub fn cancel(&mut self) {
        self.form = None;
    }
    fn button(&mut self, ui: &mut egui::Ui, key: &str, label: &str, primary: bool) -> bool {
        let mut button = egui::Button::new(egui::RichText::new(label).color(if primary {
            Color32::WHITE
        } else {
            appearance::INK
        }));
        if primary {
            button = button
                .fill(appearance::GREEN)
                .stroke(Stroke::new(1., appearance::GREEN));
        }
        let response = ui.add(button);
        self.widget_rects.insert(key.into(), response.rect);
        if response.clicked() {
            self.activated_controls.insert(key.into());
        }
        response.clicked()
    }

    pub(super) fn show(&mut self, ctx: &egui::Context) -> Option<(Session, String)> {
        self.widget_rects.clear();
        self.activated_controls.clear();
        let mut form = self.form.take()?;
        let mut create = false;
        let mut cancel = false;
        egui::Window::new("New project")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(
                (ctx.content_rect().width() - 64.).min(560.),
                280.,
            ))
            .show(ctx, |ui| {
                ui.label("Project name");
                let name =
                    ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(f32::INFINITY));
                self.widget_rects.insert("new.name".into(), name.rect);
                if name.changed() {
                    form.error.clear();
                }
                ui.add_space(10.);
                ui.label("Project folder");
                ui.horizontal(|ui| {
                    let folder = ui.add(
                        egui::TextEdit::singleline(&mut form.folder)
                            .desired_width((ui.available_width() - 100.).max(160.)),
                    );
                    self.widget_rects.insert("new.folder".into(), folder.rect);
                    if folder.changed() {
                        form.error.clear();
                    }
                    if self.button(ui, "new.browse", "Browse…", false)
                        && let Some(folder) = (self.folder_picker)(Path::new(&form.folder))
                    {
                        form.folder = folder.display().to_string();
                        form.error.clear();
                    }
                });
                ui.add(
                    egui::Label::new(format!("File: {}", files::project_filename(&form.name)))
                        .wrap(),
                );
                ui.add_space(10.);
                if !form.error.is_empty() {
                    ui.colored_label(appearance::RED, &form.error);
                }
                ui.horizontal(|ui| {
                    create = self.button(ui, "new.create", "Create project", true);
                    cancel = self.button(ui, "new.cancel", "Cancel", false);
                });
            });
        if cancel {
            ctx.request_repaint();
            return None;
        }
        if create {
            let result = if form.name.trim().is_empty() {
                Err("Enter a project name before creating the project.".into())
            } else if form.folder.trim().is_empty() {
                Err("Choose or enter a project folder.".into())
            } else {
                let folder = Path::new(&form.folder);
                std::fs::create_dir_all(folder)
                    .map_err(|e| {
                        format!("Could not create project folder: {e}. Choose another folder.")
                    })
                    .and_then(|()| {
                        Session::create_owned_with_publisher(
                            &form.name,
                            &folder.join(files::project_filename(&form.name)),
                            &mut self.publisher,
                        )
                    })
            };
            match result {
                Ok(session) => {
                    let folder = session
                        .path
                        .as_ref()
                        .unwrap()
                        .parent()
                        .unwrap()
                        .to_path_buf();
                    let preference = crate::persistence::remember_project_folder(&folder);
                    let mut message = "Created project.".to_owned();
                    if let Err(error) = preference {
                        message.push_str(&format!(" Could not remember project folder: {error}"));
                    }
                    ctx.request_repaint();
                    return Some((session, message));
                }
                Err(error) => form.error = format!("Could not create project: {error}"),
            }
            ctx.request_repaint();
        }
        self.form = Some(form);
        None
    }
}

impl DesignerApp {
    /// Replace only the chooser used by the shared named creation form.
    pub fn set_new_folder_picker(&mut self, picker: FolderPicker) {
        self.creation.folder_picker = picker;
    }

    /// Replace publication without bypassing Session validation and reservation.
    pub fn set_new_project_publisher(&mut self, publisher: ProjectPublisher) {
        self.creation.publisher = publisher;
    }

    pub(super) fn new_project_ready(&self) -> bool {
        use crate::application::{autosave::SaveStatus, transitions::TransitionOutcome};
        self.pending_new.is_some()
            && self.pending_new == self.pending_transition()
            && self.transition_outcome() == TransitionOutcome::Ready
            && self.input_submission_outcome() == input_fields::InputSubmission::Ready
            && self.autosave.status(&self.session) == SaveStatus::Saved
    }

    pub(super) fn new_project_dialog(&mut self, ctx: &egui::Context) {
        // Recheck the gate every frame, including the actual publication frame.
        // Keep both intent and fields on failure; no automatic target retries.
        if !self.new_project_ready() {
            return;
        }
        if !self.creation.is_open() {
            self.creation.start();
        }
        let created = self.creation.show(ctx);
        self.widget_rects.extend(self.creation.widget_rects.clone());
        self.activated_controls
            .extend(self.creation.activated_controls.clone());
        if let Some((session, message)) = created {
            self.activate_owned_session(session, &message, None);
        } else if !self.creation.is_open() {
            self.cancel_transition();
        }
    }
}
