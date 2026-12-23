//! Normal desktop launch has no document until an owned open succeeds.
use super::*;
use std::path::Path;

type FolderPicker = Box<dyn FnMut(&Path) -> Option<PathBuf>>;

struct NewProject {
    name: String,
    folder: String,
    error: String,
}

pub struct DesktopApp {
    editor: Option<DesignerApp>,
    recents: RecentProjects,
    missing_recent: Option<PathBuf>,
    open_picker: Box<dyn FnMut() -> Option<PathBuf>>,
    new_folder_picker: FolderPicker,
    new_project: Option<NewProject>,
    appearance_initialized: bool,
    status: String,
    ownership_conflict: Option<(PathBuf, String)>,
    pub widget_rects: BTreeMap<String, Rect>,
    pub activated_controls: std::collections::BTreeSet<String>,
}

impl Default for DesktopApp {
    fn default() -> Self {
        Self::new()
    }
}

impl DesktopApp {
    pub fn new() -> Self {
        let (recents, status) = match RecentProjects::load(
            crate::persistence::unsaved_project_path().with_file_name("recent-projects.json"),
        ) {
            Ok(store) => (store, String::new()),
            Err(error) => (RecentProjects::default(), error),
        };
        Self {
            editor: None,
            recents,
            missing_recent: None,
            open_picker: Box::new(|| files::open_project_dialog().pick_file()),
            new_folder_picker: Box::new(|folder| {
                rfd::FileDialog::new()
                    .set_title("Choose project folder")
                    .set_directory(folder)
                    .pick_folder()
            }),
            new_project: None,
            appearance_initialized: false,
            status,
            ownership_conflict: None,
            widget_rects: BTreeMap::new(),
            activated_controls: Default::default(),
        }
    }

    pub fn editor(&self) -> Option<&DesignerApp> {
        self.editor.as_ref()
    }

    pub fn editor_mut(&mut self) -> Option<&mut DesignerApp> {
        self.editor.as_mut()
    }

    fn finish_project_close(&mut self, ctx: &egui::Context) {
        if self
            .editor
            .as_mut()
            .is_some_and(DesignerApp::take_closed_project)
        {
            self.editor = None;
            self.widget_rects.clear();
            self.activated_controls.clear();
            self.status.clear();
            if let Err(error) = self.recents.refresh() {
                self.status = error;
            }
            ctx.request_repaint();
        }
    }

    /// Replace only the native chooser; loading and ownership still use Session.
    pub fn set_open_picker(&mut self, picker: Box<dyn FnMut() -> Option<PathBuf>>) {
        self.open_picker = picker;
    }

    /// Replace only the OS folder chooser; creation still uses the owned operation.
    pub fn set_new_folder_picker(&mut self, picker: FolderPicker) {
        self.new_folder_picker = picker;
    }

    pub fn report_work_pending(&self) -> bool {
        self.editor
            .as_ref()
            .is_some_and(DesignerApp::report_work_pending)
    }

    fn accept_open(&mut self, result: Result<Session, String>) {
        match result {
            Ok(session) => self.accept_session(session, "Opened saved project."),
            Err(error) => self.status = format!("Could not open project: {error}"),
        }
    }

    fn accept_session(&mut self, session: Session, message: &str) {
        let mut editor = DesignerApp::from_session(session, None);
        editor.welcome_host = true;
        editor.status = message.into();
        editor.enable_recent_projects(
            crate::persistence::unsaved_project_path().with_file_name("recent-projects.json"),
        );
        self.ownership_conflict = None;
        self.editor = Some(editor);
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

    pub fn show(&mut self, ctx: &egui::Context) {
        self.widget_rects.clear();
        self.activated_controls.clear();
        if let Some(editor) = &mut self.editor {
            editor.welcome_host = true;
            editor.show(ctx);
            self.widget_rects.clone_from(&editor.widget_rects);
            self.activated_controls
                .clone_from(&editor.activated_controls);
            self.finish_project_close(ctx);
            return;
        }
        if !self.appearance_initialized {
            appearance::install_fonts(ctx);
            self.appearance_initialized = true;
        }
        appearance::apply(ctx, true);
        let mut open = false;
        let mut recent_path = None;
        let mut remove_path = None;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(32.);
            ui.vertical_centered(|ui| {
                ui.set_max_width(720.);
                ui.label(egui::RichText::new("SawDraft").font(appearance::bold(ctx, 36.)));
                ui.add_space(12.);
                ui.heading("Welcome");
                ui.label("Create a project or open a saved project to continue designing.");
                ui.add_space(20.);
                ui.add_enabled_ui(
                    self.ownership_conflict.is_none() && self.new_project.is_none(),
                    |ui| {
                        if self.button(ui, "welcome.new", "New project…", true) {
                            self.status.clear();
                            self.new_project = Some(NewProject {
                                name: String::new(),
                                folder: crate::persistence::new_project_folder()
                                    .display()
                                    .to_string(),
                                error: String::new(),
                            });
                        }
                        open = self.button(ui, "welcome.open", "Open project…", false);
                    },
                );
                if !self.status.is_empty() {
                    ui.add_space(16.);
                    ui.add(
                        egui::Label::new(&self.status)
                            .wrap()
                            .halign(egui::Align::LEFT),
                    );
                }
                ui.add_space(20.);
                ui.strong("Recent projects");
                if self.recents.entries().is_empty() {
                    ui.label("Projects you open or create will appear here.");
                } else {
                    ui.add_enabled_ui(
                        self.ownership_conflict.is_none() && self.new_project.is_none(),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("welcome_recents")
                                .scroll_source(egui::scroll_area::ScrollSource {
                                    // Keep keyboard focus on the selectable rows.
                                    drag: false,
                                    ..Default::default()
                                })
                                .max_height((ui.available_height() - 16.).max(100.))
                                .show(ui, |ui| {
                                    for (i, entry) in self.recents.entries().iter().enumerate() {
                                        let (response, remove) =
                                            recent_projects::removable_row(ui, entry);
                                        self.widget_rects.insert(
                                            format!("welcome.recent.remove.{i}"),
                                            remove.rect,
                                        );
                                        if remove.clicked() {
                                            remove_path = Some(entry.path.clone());
                                        }
                                        let key = format!("welcome.recent.{i}");
                                        self.widget_rects.insert(key.clone(), response.rect);
                                        if response.clicked() {
                                            self.activated_controls.insert(key);
                                            recent_path = Some(entry.path.clone());
                                        }
                                    }
                                });
                        },
                    );
                }
            });
        });
        if let Some(path) = remove_path {
            recent_projects::remove_recent(&mut self.recents, &path, &mut self.status);
        }
        if open || recent_path.is_some() {
            self.missing_recent = None;
            let from_recent = recent_path.is_some();
            if let Some(path) = recent_path.or_else(|| (self.open_picker)()) {
                let result = Session::open_owned(&path);
                if let Err(error) = &result
                    && error.contains("already open")
                {
                    self.ownership_conflict = Some((path.clone(), error.clone()));
                }
                if from_recent && result.is_err() && recent_projects::is_missing(&path) {
                    self.missing_recent = Some(path.clone());
                }
                self.accept_open(result);
            } else {
                self.status = "Open cancelled. Choose Open project when you’re ready.".into();
            }
            ctx.request_repaint();
        }
        self.ownership_dialog(ctx);
        self.new_project_dialog(ctx);
        recent_projects::missing_dialog(
            ctx,
            &mut self.missing_recent,
            &mut self.recents,
            &mut self.status,
            &mut self.widget_rects,
        );
    }

    fn new_project_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut form) = self.new_project.take() else {
            return;
        };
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
                        && let Some(folder) = (self.new_folder_picker)(Path::new(&form.folder))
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
            return;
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
                        Session::create_owned(
                            &form.name,
                            &folder.join(files::project_filename(&form.name)),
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
                    self.accept_session(session, "Created project.");
                    if let Some(editor) = &mut self.editor
                        && let Err(error) = preference
                    {
                        editor
                            .status
                            .push_str(&format!(" Could not remember project folder: {error}"));
                    }
                    ctx.request_repaint();
                    return;
                }
                Err(error) => form.error = format!("Could not create project: {error}"),
            }
            ctx.request_repaint();
        }
        self.new_project = Some(form);
    }

    fn ownership_dialog(&mut self, ctx: &egui::Context) {
        let Some((source, error)) = self.ownership_conflict.clone() else {
            return;
        };
        let mut copy = false;
        let mut cancel = false;
        egui::Window::new("Project already open")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .max_width((ctx.content_rect().width() - 48.).min(560.))
            .show(ctx, |ui| {
                ui.add(egui::Label::new(error).wrap());
                ui.label("Open a separate copy of the last saved snapshot. Unsaved changes in the other window are not included.");
                ui.horizontal(|ui| {
                    copy = self.button(ui, "ownership.copy", "Open separate copy…", false);
                    cancel = self.button(ui, "ownership.cancel", "Cancel", false);
                });
            });
        if cancel {
            self.ownership_conflict = None;
            self.status.clear();
            ctx.request_repaint();
        }
        if copy
            && let Some(destination) = rfd::FileDialog::new()
                .set_title("Save separate project copy")
                .add_filter("SawDraft project", &["json"])
                .set_file_name("Project copy.cabinet.json")
                .save_file()
        {
            self.ownership_conflict = None;
            self.accept_open(Session::open_copy_owned(&source, &destination, true));
            ctx.request_repaint();
        }
    }
}

impl eframe::App for DesktopApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Some(editor) = &mut self.editor {
            editor.welcome_host = true;
            // The editor owns native Quit input submission and save settlement.
            editor.update(ctx, frame);
            self.widget_rects.clone_from(&editor.widget_rects);
            self.activated_controls
                .clone_from(&editor.activated_controls);
            self.finish_project_close(ctx);
        } else {
            self.show(ctx);
        }
    }
}
