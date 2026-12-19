//! Normal desktop launch has no document until an owned open succeeds.
use super::*;

pub struct DesktopApp {
    editor: Option<DesignerApp>,
    open_picker: Box<dyn FnMut() -> Option<PathBuf>>,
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
        Self {
            editor: None,
            open_picker: Box::new(|| files::open_project_dialog().pick_file()),
            appearance_initialized: false,
            status: String::new(),
            ownership_conflict: None,
            widget_rects: BTreeMap::new(),
            activated_controls: Default::default(),
        }
    }

    pub fn editor(&self) -> Option<&DesignerApp> {
        self.editor.as_ref()
    }

    /// Replace only the native chooser; loading and ownership still use Session.
    pub fn set_open_picker(&mut self, picker: Box<dyn FnMut() -> Option<PathBuf>>) {
        self.open_picker = picker;
    }

    pub fn report_work_pending(&self) -> bool {
        self.editor
            .as_ref()
            .is_some_and(DesignerApp::report_work_pending)
    }

    fn accept_open(&mut self, result: Result<Session, String>) {
        match result {
            Ok(session) => {
                let mut editor = DesignerApp::from_session(session, true, None);
                editor.status = "Opened saved project.".into();
                editor.enable_recent_projects(
                    crate::persistence::unsaved_project_path()
                        .with_file_name("recent-projects.json"),
                );
                self.ownership_conflict = None;
                self.editor = Some(editor);
            }
            Err(error) => self.status = format!("Could not open project: {error}"),
        }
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
            editor.show(ctx);
            self.widget_rects.clone_from(&editor.widget_rects);
            self.activated_controls
                .clone_from(&editor.activated_controls);
            return;
        }
        if !self.appearance_initialized {
            appearance::install_fonts(ctx);
            self.appearance_initialized = true;
        }
        appearance::apply(ctx, true);
        let mut open = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space((ui.available_height() * 0.28).max(32.));
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("SawDraft").font(appearance::bold(ctx, 36.)));
                ui.add_space(12.);
                ui.heading("Welcome");
                ui.label("Open a saved project to continue designing.");
                ui.add_space(20.);
                ui.add_enabled_ui(self.ownership_conflict.is_none(), |ui| {
                    open = self.button(ui, "welcome.open", "Open project…", true);
                });
                if !self.status.is_empty() {
                    ui.add_space(16.);
                    ui.add(egui::Label::new(&self.status).wrap());
                }
            });
        });
        if open {
            if let Some(path) = (self.open_picker)() {
                let result = Session::open_owned(&path);
                if let Err(error) = &result
                    && error.contains("already open")
                {
                    self.ownership_conflict = Some((path, error.clone()));
                }
                self.accept_open(result);
            } else {
                self.status = "Open cancelled. Choose Open project when you’re ready.".into();
            }
            ctx.request_repaint();
        }
        self.ownership_dialog(ctx);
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
            // Preserve the editor's unsaved-work close guard.
            editor.update(ctx, frame);
            self.widget_rects.clone_from(&editor.widget_rects);
            self.activated_controls
                .clone_from(&editor.activated_controls);
        } else {
            self.show(ctx);
        }
    }
}
