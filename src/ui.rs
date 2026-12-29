//! Native desktop interface. Editable values always change the authoritative project.
#[cfg(test)]
mod action_tests;
mod appearance;
mod appliance_face;
mod appliance_insert;
mod autosave;
mod base_editor;
mod bookcase_editor;
mod cabinet_finish;
mod cabinet_plywood;
mod cabinet_settings;
mod catalog;
mod clearance_editor;
mod crown_editor;
mod cutting_data;
mod cutting_maps;
mod cutting_view;
mod desktop;
mod drawer_inspection;
mod elevation_view;
mod files;
mod finish_review;
mod full_height_editor;
mod guide_data;
mod input_fields;
mod insert;
mod island_view;
mod layout_editor;
mod layout_extras;
mod multi_selection;
mod navigation;
mod planning_controls;
mod plywood_catalog;
mod plywood_selection;
mod progress_view;
mod project_creation;
mod project_setup;
mod recent_projects;
#[cfg(test)]
mod report_job_tests;
mod report_jobs;
mod shopping;
mod shopping_art;
mod shopping_bom;
mod shopping_view;
mod simple_design;
mod sink_installation;
mod transitions;
mod upper_settings;
mod workshop_view;
use crate::{
    application::{ChangePreview, Session, fit_run},
    defaults,
    drawing::{self, Scene, Shape, View},
    measure::Length,
    model::*,
};
pub use desktop::DesktopApp;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
pub use recent_projects::{RecentProject, RecentProjects};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Workspace {
    Elevation,
    Cabinet,
    Cutting,
    Purchases,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destination {
    Design,
    Shopping,
    Plans,
    Progress,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkshopTab {
    Cutting,
    Assembly,
}
struct DetailReturn {
    destination: Destination,
    workspace: Workspace,
    part_view: bool,
    zoom: f32,
    pan: Vec2,
    show_details: Option<bool>,
    show_house: Option<bool>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OutputScope {
    Project,
    Room,
    Run,
    Cabinet,
    BuiltIn,
}
enum ReplaceAction {
    Copy(PathBuf, PathBuf),
    New,
    Open(PathBuf),
    Quit,
}
#[derive(Clone, Debug)]
pub(super) enum UiActionKind {
    AddRoom,
    AddRun { room_id: String, kind: RunKind },
    CopyIslandBack { run_id: String },
    ResizeUppers { run_id: String },
    SplitUppers { run_id: String },
    OpenFittingSettings { run_id: String },
}
#[derive(Clone, Debug)]
struct UiAction {
    session_id: uuid::Uuid,
    revision: u64,
    kind: UiActionKind,
}
/// Public selection and widget rectangles support accessibility and real-input workflow tests.
pub struct DesignerApp {
    pub session: Session,
    pub selected: String,
    multi: multi_selection::MultiSelection,
    pub room_id: String,
    pub run_id: String,
    pub cabinet_id: Option<String>,
    pub workspace: Workspace,
    pub destination: Destination,
    pub workshop_tab: WorkshopTab,
    workshop_cabinet_id: Option<String>,
    workshop_section: String,
    guide_part_id: Option<String>,
    guide_cache: Option<std::rc::Rc<guide_data::GuideData>>,
    show_checks: bool,
    show_fit_details: bool,
    detail_return: Option<DetailReturn>,
    pub widget_rects: BTreeMap<String, Rect>,
    /// Actual widget click receipts for native/UI audits; cleared every frame.
    pub activated_controls: std::collections::BTreeSet<String>,
    view: View,
    part_view: bool,
    dimensions: bool,
    elevation_preview: bool,
    face: u8,
    island_view: Option<drawing::IslandView>,
    output_scope: OutputScope,
    output_target: String,
    purchase_basis: shopping::PurchaseBasis,
    advanced_shopping: bool,
    supply_records_open: bool,
    shopping_bom_detail: Option<String>,
    shopping_focus_row: Option<String>,
    shopping_catalog_open: bool,
    recents: recent_projects::RecentProjects,
    missing_recent: Option<PathBuf>,
    project_setup_open: bool,
    hardware_focus: Option<String>,
    catalog: catalog::CatalogUi,
    cabinet_plywood_draft: cabinet_plywood::CabinetPlywoodDraft,
    cabinet_finish_draft: cabinet_finish::CabinetFinishDraft,
    project_setup_tab: usize,
    shopping_review_open: bool,
    detailed_output: bool,
    cutting_tab: cutting_view::Tab,
    cutting_material: String,
    cutting_data: Option<std::rc::Rc<cutting_data::CuttingData>>,
    cutting_page: usize,
    cutting_page_key: String,
    cutting_map: String,
    scope_reports_cache: Option<std::rc::Rc<shopping::ReportCache>>,
    project_reports_cache: Option<std::rc::Rc<shopping::ReportCache>>,
    warm_report_bases: std::collections::VecDeque<(
        crate::application::ReportSource,
        std::rc::Rc<shopping::ReportCache>,
    )>,
    report_jobs: report_jobs::ReportJobs,
    report_source_cache: Option<crate::application::ReportSource>,
    project_report_source_cache: Option<crate::application::ReportSource>,
    report_requested: Option<(crate::application::ReportKey, u64)>,
    project_report_requested: Option<(crate::application::ReportKey, u64)>,
    report_failure: Option<(crate::application::ReportKey, String)>,
    export_feedback: Option<shopping::ExportFeedback>,
    report_generation: u64,
    snap_enabled: bool,
    layout_band_upper: bool,
    selected_gap: Option<crate::layout::Gap>,
    width_dialog: Option<insert::InsertDraft>,
    wall_dialog: Option<simple_design::WallDraft>,
    appliance_dialog: Option<appliance_insert::ApplianceDraft>,
    crown_error: Option<(String, String)>,
    shelf_add_error: Option<(String, String)>,
    show_countertop_options: bool,
    walnut_texture: Option<egui::TextureHandle>,
    shopping_texture: Option<egui::TextureHandle>,
    appearance_initialized: bool,
    alignment_target: String,
    buffers: BTreeMap<String, String>,
    units: crate::measure::DisplayUnits,
    field_errors: BTreeMap<String, String>,
    dirty_fields: std::collections::BTreeSet<String>,
    field_attempts: BTreeMap<String, (String, String)>,
    submit_active_inputs: bool,
    transition: crate::application::transitions::TransitionCoordinator,
    field_ids: std::collections::BTreeMap<String, egui::Id>,
    field_disclosures: BTreeMap<(String, String), Vec<egui::Id>>,
    input_entity: String,
    input_revision: u64,
    show_house: Option<bool>,
    show_details: Option<bool>,
    pending: Option<ChangePreview>,
    finish_review: Option<finish_review::FinishReview>,
    sink_checks: Vec<crate::application::SinkCheckRequest>,
    pending_actions: std::collections::VecDeque<UiAction>,
    insertion_cache: Option<insert::InsertionCache>,
    insertion_preparations: u64,
    save_requested: Option<bool>,
    requested_open: Option<PathBuf>,
    welcome_host: bool,
    creation: project_creation::ProjectCreation,
    pending_new: Option<crate::application::transitions::TransitionIntent>,
    pending_close: Option<crate::application::transitions::TransitionIntent>,
    pending_quit: Option<crate::application::transitions::TransitionIntent>,
    pending_open: Option<(crate::application::transitions::TransitionIntent, PathBuf)>,
    open_picker: Option<Box<dyn FnMut() -> Option<PathBuf>>>,
    save_picker: Option<Box<dyn FnMut() -> Option<PathBuf>>>,
    save_as_choice: Option<Option<PathBuf>>,
    ownership_conflict: Option<(PathBuf, String)>,
    replace: Option<ReplaceAction>,
    allow_close: bool,
    import_open: bool,
    json_error: Option<String>,
    import_text: String,
    advanced_open: bool,
    advanced_text: String,
    status: String,
    zoom: f32,
    pan: Vec2,
    drag_start: Option<(String, Length, Pos2)>,
    autosave: crate::application::autosave::Autosave,
    autosave_clock: Box<dyn Fn() -> Duration + Send + Sync>,
    autosave_writer: std::sync::Arc<autosave::Writer>,
    autosave_completed: std::sync::mpsc::Receiver<autosave::Completion>,
    autosave_sender: std::sync::mpsc::Sender<autosave::Completion>,
}
impl DesignerApp {
    pub fn new(project: Project, path: Option<PathBuf>) -> Self {
        let mut session = Session::new(project);
        let mut startup_conflict = None;
        if let Some(path) = path
            && let Err(error) = session.bind_startup_path(&path)
        {
            session = Session::new(defaults::empty_project());
            startup_conflict = Some((path, error));
        }
        Self::from_session(session, startup_conflict)
    }

    fn from_session(session: Session, startup_conflict: Option<(PathBuf, String)>) -> Self {
        let epoch = Instant::now();
        let (autosave_sender, autosave_completed) = std::sync::mpsc::channel();
        let project = session.project();
        let room_id = project
            .rooms
            .first()
            .map(|r| r.id.clone())
            .unwrap_or_default();
        let run_id = project
            .rooms
            .first()
            .and_then(|r| r.runs.first())
            .map(|r| r.id.clone())
            .unwrap_or_default();
        let input_revision = project.revision;
        let input_entity = room_id.clone();
        let output_target = project.id.clone();
        Self {
            session,
            selected: room_id.clone(),
            multi: multi_selection::MultiSelection::default(),
            room_id,
            run_id,
            cabinet_id: None,
            workspace: Workspace::Elevation,
            destination: Destination::Design,
            workshop_tab: WorkshopTab::Assembly,
            workshop_cabinet_id: None,
            workshop_section: "Carcass".into(),
            guide_part_id: None,
            guide_cache: None,
            show_checks: false,
            show_fit_details: false,
            detail_return: None,
            widget_rects: BTreeMap::new(),
            activated_controls: Default::default(),
            view: View::Front,
            part_view: false,
            dimensions: true,
            elevation_preview: false,
            face: 0,
            island_view: None,
            output_scope: OutputScope::Project,
            output_target,
            purchase_basis: shopping::PurchaseBasis::Standalone,
            advanced_shopping: false,
            supply_records_open: false,
            shopping_bom_detail: None,
            shopping_focus_row: None,
            shopping_catalog_open: false,
            recents: recent_projects::RecentProjects::default(),
            missing_recent: None,
            project_setup_open: false,
            hardware_focus: None,
            catalog: catalog::CatalogUi::default(),
            cabinet_plywood_draft: Default::default(),
            cabinet_finish_draft: Default::default(),
            project_setup_tab: 0,
            shopping_review_open: false,
            detailed_output: false,
            cutting_tab: cutting_view::Tab::Blanks,
            cutting_material: String::new(),
            cutting_data: None,
            cutting_page: 0,
            cutting_page_key: String::new(),
            cutting_map: String::new(),
            scope_reports_cache: None,
            project_reports_cache: None,
            warm_report_bases: Default::default(),
            report_jobs: report_jobs::ReportJobs::new(),
            report_source_cache: None,
            project_report_source_cache: None,
            report_requested: None,
            project_report_requested: None,
            report_failure: None,
            export_feedback: None,
            report_generation: 0,
            snap_enabled: true,
            layout_band_upper: false,
            selected_gap: None,
            width_dialog: None,
            wall_dialog: None,
            appliance_dialog: None,
            crown_error: None,
            shelf_add_error: None,
            show_countertop_options: false,
            walnut_texture: None,
            shopping_texture: None,
            appearance_initialized: false,
            alignment_target: String::new(),
            buffers: BTreeMap::new(),
            units: crate::measure::DisplayUnits::Inches,
            field_errors: BTreeMap::new(),
            dirty_fields: std::collections::BTreeSet::new(),
            field_attempts: BTreeMap::new(),
            submit_active_inputs: false,
            transition: Default::default(),
            field_ids: Default::default(),
            field_disclosures: Default::default(),
            input_entity,
            input_revision,
            show_house: None,
            show_details: None,
            pending: None,
            finish_review: None,
            sink_checks: vec![],
            pending_actions: Default::default(),
            insertion_cache: None,
            insertion_preparations: 0,
            save_requested: None,
            requested_open: None,
            welcome_host: false,
            creation: Default::default(),
            pending_new: None,
            pending_close: None,
            pending_quit: None,
            pending_open: None,
            open_picker: None,
            save_picker: None,
            save_as_choice: None,
            ownership_conflict: startup_conflict,
            replace: None,
            allow_close: false,
            import_open: false,
            json_error: None,
            import_text: String::new(),
            advanced_open: false,
            advanced_text: String::new(),
            status: String::new(),
            zoom: 1.,
            pan: Vec2::ZERO,
            drag_start: None,
            autosave: crate::application::autosave::Autosave::new(),
            autosave_clock: Box::new(move || epoch.elapsed()),
            autosave_writer: std::sync::Arc::new(crate::persistence::save_project),
            autosave_completed,
            autosave_sender,
        }
    }
    /// Complete the native reusable-cabinet destination choice using shared ownership.
    pub fn export_cabinet(&mut self, id: &str, destination: &std::path::Path) {
        self.status =
            match crate::persistence::export_cabinet(self.session.project(), id, destination) {
                Ok(()) => "Reusable cabinet exported.".into(),
                Err(error) if error.contains("already open") => {
                    "That file is already open in SawDraft. Export to a different file.".into()
                }
                Err(error) => error,
            };
    }

    /// Select a representative real object for native screenshot verification.
    pub fn set_view_for_capture(&mut self, name: &str) {
        let id = self
            .session
            .project()
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .find(|c| c.kind == CabinetKind::Base)
            .map(|c| c.id.clone());
        if let Some(id) = id {
            self.select(id);
        }
        match name {
            "plan" => self.workspace = Workspace::Elevation,
            "elevation" => self.workspace = Workspace::Elevation,
            "cutting" => {
                self.workspace = Workspace::Cutting;
                self.destination = Destination::Plans;
            }
            "costs" => {
                self.workspace = Workspace::Purchases;
                self.destination = Destination::Shopping;
            }
            "part" => {
                if let Some(id) = self
                    .session
                    .design()
                    .parts
                    .iter()
                    .find(|p| Some(&p.cabinet_id) == self.cabinet_id.as_ref())
                    .map(|p| p.id.clone())
                {
                    self.open_detail(id);
                }
            }
            _ => {
                if let Some(id) = self.cabinet_id.clone() {
                    self.open_detail(id);
                }
                self.workspace = Workspace::Cabinet;
                self.view = match name {
                    "front" => View::Front,
                    "back" => View::Back,
                    "left" => View::Left,
                    "right" => View::Right,
                    "top" => View::Top,
                    "bottom" => View::Bottom,
                    "section" => View::Section,
                    _ => View::Front,
                };
            }
        }
    }
    fn remember(&mut self, key: impl Into<String>, response: &egui::Response) {
        let key = key.into();
        if response.clicked() {
            self.activated_controls.insert(key.clone());
        }
        let ancestors = response.ctx.data(|data| {
            data.get_temp::<Vec<egui::Id>>(editor_disclosure_stack())
                .unwrap_or_default()
        });
        self.field_disclosures
            .insert((self.input_entity.clone(), key.clone()), ancestors);
        self.field_ids.insert(key.clone(), response.id);
        self.widget_rects.insert(key, response.rect);
    }
    /// Aggregate validation belongs to an editable field, including every
    /// disclosure needed to reveal that field before requesting focus.
    fn alias_input_field(&mut self, alias: String, field: &str) {
        if let Some(id) = self.field_ids.get(field) {
            self.field_ids.insert(alias.clone(), *id);
        }
        if let Some(ancestors) = self
            .field_disclosures
            .get(&(self.input_entity.clone(), field.to_owned()))
            .cloned()
        {
            self.field_disclosures
                .insert((self.input_entity.clone(), alias), ancestors);
        }
    }
    /// Reopen only the ancestors of rejected inputs, then protect disclosure
    /// visibility without disabling the body containing the repair fields.
    fn editor_disclosure(
        &self,
        ui: &egui::Ui,
        label: impl Into<egui::WidgetText>,
        salt: impl std::hash::Hash,
        default_open: bool,
    ) -> EditorDisclosure {
        // egui 0.33 shows the header inside a stable vertical child scope.
        let id = ui
            .make_persistent_id(egui::Id::new("child"))
            .with(egui::Id::new(&salt));
        let open = self.transition_input_pending().then(|| {
            self.transition.unresolved_inputs.iter().any(|key| {
                self.field_disclosures
                    .get(key)
                    .is_some_and(|ancestors| ancestors.contains(&id))
            }) || egui::collapsing_header::CollapsingState::load(ui.ctx(), id)
                .map_or(default_open, |state| state.is_open())
        });
        EditorDisclosure {
            id,
            header: egui::CollapsingHeader::new(label)
                .id_salt(salt)
                .default_open(default_open)
                .open(open),
        }
    }

    /// Reveal a newly opened inspector section in its owning scroll area.
    fn remember_disclosure<R>(
        &mut self,
        key: impl Into<String>,
        response: &egui::CollapsingResponse<R>,
    ) {
        let header = &response.header_response;
        if header.clicked()
            && egui::collapsing_header::CollapsingState::load(&header.ctx, header.id)
                .is_some_and(|state| state.is_open())
        {
            header.scroll_to_me_animation(
                Some(egui::Align::TOP),
                egui::style::ScrollAnimation::none(),
            );
        }
        self.remember(key, header);
    }
    fn button(&mut self, ui: &mut egui::Ui, key: &str, label: &str) -> bool {
        let primary = matches!(
            key,
            "save" | "design.add" | "insert.add" | "wall.add" | "plywood.apply" | "preview.apply"
        );
        let destructive = key.contains("delete") || key.ends_with("remove");
        let duplicate = matches!(
            key,
            "cabinet.duplicate"
                | "selection.duplicate"
                | "layout.opening.duplicate"
                | "upper.apply_room"
                | "upper.apply_project"
        );
        let mut button = egui::Button::new(egui::RichText::new(label).color(if primary {
            Color32::WHITE
        } else if destructive {
            appearance::RED
        } else if duplicate {
            appearance::GREEN
        } else {
            appearance::INK
        }));
        if primary {
            button = button
                .fill(appearance::GREEN)
                .stroke(Stroke::new(1., appearance::GREEN));
        }
        if destructive {
            button = button
                .fill(Color32::from_rgb(255, 247, 244))
                .stroke(Stroke::new(1.2, appearance::RED));
        }
        if duplicate {
            button = button
                .fill(Color32::from_rgb(242, 247, 238))
                .stroke(Stroke::new(1.2, appearance::GREEN));
        }
        if key == "design.add" {
            button = button.min_size(Vec2::new(156., 40.));
        }
        if matches!(
            key,
            "cabinet.delete"
                | "cabinet.duplicate"
                | "layout.opening.duplicate"
                | "layout.opening.delete"
        ) {
            button = button.min_size(Vec2::new(112., 40.));
        }
        // Keep navigation/structural handlers blocked, but allow the affected
        // quantity editor to validate its correction through its ordinary handler.
        let repairs_quantity = key.starts_with("workshop.progress.")
            && key
                .strip_suffix(".record")
                .or_else(|| key.strip_suffix(".correct"))
                .is_some_and(|prefix| self.field_errors.contains_key(&format!("{prefix}.status")));
        let enabled = !self.transition_input_pending()
            || repairs_quantity
            || key.starts_with("transition.")
            || matches!(key, "save_as" | "preview.apply" | "preview.cancel");
        let response = ui.add_enabled(enabled, button);
        self.remember(key, &response);
        response.clicked()
    }
    fn select(&mut self, id: String) {
        if self.transition_input_pending() {
            return;
        }
        let id = crate::full_height::group(self.session.project(), &id)
            .filter(|(_, _, g, _)| g.id == id)
            .map(|(_, _, _, root)| root.id.clone())
            .unwrap_or(id);
        self.multi.ids.clear();
        self.multi.error = None;
        if self.selected != id {
            self.cabinet_finish_draft = Default::default();
            self.clear_input_drafts();
            self.width_dialog = None;
            if !id.starts_with("gap:") {
                self.selected_gap = None;
            }
        }
        if id.starts_with("gap:") {
            self.buffers.remove("insert.width");
            self.buffers.remove("insert.offset");
            self.field_errors.remove("insert.width");
            self.field_errors.remove("insert.offset");
            let found = self.session.project().rooms.iter().find_map(|room| {
                room.runs.iter().find_map(|run| {
                    [false, true]
                        .into_iter()
                        .find_map(|upper| {
                            let z = if upper {
                                run.counter_height + run.upper_gap
                            } else {
                                Length::ZERO
                            };
                            let height = if upper {
                                run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
                            } else {
                                run.base_cabinet_height()
                            };
                            [0, 1].into_iter().find_map(|row| {
                                crate::layout::gaps(self.session.project(), &run.id, row, z, height)
                                    .into_iter()
                                    .find(|g| crate::drawing::gap_id(g) == id)
                            })
                        })
                        .map(|gap| (room.id.clone(), run.id.clone(), gap))
                })
            });
            if let Some((room, run, gap)) = found {
                self.room_id = room;
                self.run_id = run;
                self.face = gap.row;
                self.layout_band_upper = gap.z > Length::ZERO;
                self.selected_gap = Some(gap);
            }
            self.selected = id;
            self.cabinet_id = None;
            self.show_details = Some(false);
            let project = self.session.project().clone();
            self.begin_add(&project);
            return;
        }
        self.selected = id.clone();
        self.show_details = Some(true);
        if id == self.session.project().id {
            self.cabinet_id = None;
            return;
        }
        if let Some(p) = self.session.design().parts.iter().find(|p| p.id == id) {
            self.room_id = p.room_id.clone();
            self.run_id = p.run_id.clone();
            self.cabinet_id = Some(p.cabinet_id.clone());
            self.part_view = true;
            return;
        }
        for room in &self.session.project().rooms {
            if room.id == id {
                self.room_id = id;
                self.cabinet_id = None;
                if !room.runs.iter().any(|r| r.id == self.run_id) {
                    self.run_id = room.runs.first().map(|r| r.id.clone()).unwrap_or_default();
                }
                return;
            }
            if let Some(o) = room.obstacles.iter().find(|o| o.id == id) {
                self.room_id = room.id.clone();
                if let Some(face) = &o.wall_face {
                    self.run_id = face.run_id.clone();
                    self.face = face.row;
                }
                self.cabinet_id = None;
                return;
            }
            for run in &room.runs {
                if run.appliance_openings.iter().any(|o| o.id == id)
                    || run.built_ins.iter().any(|g| g.id == id)
                {
                    self.room_id = room.id.clone();
                    self.run_id = run.id.clone();
                    self.cabinet_id = None;
                    self.part_view = false;
                    return;
                }
                if run.id == id {
                    self.room_id = room.id.clone();
                    self.run_id = id;
                    self.cabinet_id = None;
                    return;
                }
                for cabinet in &run.cabinets {
                    if cabinet.id == id
                        || cabinet.sections.iter().any(|s| {
                            s.id == id
                                || s.fronts.iter().any(|f| f.id == id)
                                || s.shelves.iter().any(|sh| sh.id == id)
                        })
                        || cabinet.sinks.iter().any(|s| s.id == id)
                    {
                        self.room_id = room.id.clone();
                        self.run_id = run.id.clone();
                        self.cabinet_id = Some(cabinet.id.clone());
                        self.layout_band_upper = cabinet.kind == CabinetKind::Upper;
                        self.part_view = false;
                        return;
                    }
                }
            }
        }
    }
    fn proposal(&mut self, project: Project, always: bool) {
        let checks = std::mem::take(&mut self.sink_checks);
        let preview = self
            .session
            .preview_project_with_sink_checks(project, &checks);
        if always || !preview.impacts().is_empty() {
            self.pending = Some(preview);
            if self.transition_input_pending() {
                self.clear_resolved_input_drafts();
            } else {
                self.buffers.clear();
                self.dirty_fields.clear();
            }
        } else {
            match self.session.apply(preview) {
                Ok(()) => {
                    self.status = "Design updated. Parts and estimates recalculated.".into();
                    self.buffers.clear();
                    self.dirty_fields.clear();
                }
                Err(error) => self.reject_edit(&error),
            }
        }
    }
    /// Render one egui frame. Tests call this through Context::run with real pointer/key events.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.poll_report_jobs();
        if self.report_jobs.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
        // Undoing room creation must not leave navigation/editor on a removed room.
        if !self.room_id.is_empty()
            && !self
                .session
                .project()
                .rooms
                .iter()
                .any(|r| r.id == self.room_id)
            && let Some(id) = self.session.project().rooms.first().map(|r| r.id.clone())
        {
            self.select(id);
        }
        // Undoing a newly added wall must return to an existing elevation.
        if !self.run_id.is_empty()
            && crate::layout::run(self.session.project(), &self.run_id).is_none()
            && let Some(id) = self
                .session
                .project()
                .rooms
                .iter()
                .find(|r| r.id == self.room_id)
                .and_then(|r| r.runs.first())
                .map(|r| r.id.clone())
        {
            self.select(id);
        }
        if self.width_dialog.is_none()
            && self
                .cabinet_id
                .as_ref()
                .is_some_and(|id| self.session.project().cabinet(id).is_none())
        {
            let target = if crate::layout::run(self.session.project(), &self.run_id).is_some() {
                self.run_id.clone()
            } else {
                self.session
                    .project()
                    .rooms
                    .first()
                    .map(|r| r.id.clone())
                    .unwrap_or_else(|| self.session.project().id.clone())
            };
            self.cabinet_id = None;
            self.select(target);
            if self.detail_return.is_some() {
                self.close_detail();
            }
        }
        if !self.appearance_initialized {
            self.appearance_initialized = true;
            appearance::install_fonts(ctx);
            if let Ok(image) = image::load_from_memory(include_bytes!("../assets/walnut.png")) {
                let rgba = image.grayscale().brighten(100).to_rgba8();
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                self.walnut_texture =
                    Some(ctx.load_texture("walnut", color, egui::TextureOptions::LINEAR_REPEAT));
            }
        }
        self.widget_rects.clear();
        self.activated_controls.clear();
        self.field_attempts.clear();
        if self.input_entity != self.selected {
            self.clear_input_drafts();
            self.input_entity = self.selected.clone();
        } else if self.input_revision != self.session.project().revision {
            if self.transition_input_pending() {
                self.clear_resolved_input_drafts();
            } else {
                self.buffers.clear();
                self.dirty_fields.clear();
            }
        }
        self.input_revision = self.session.project().revision;
        self.transition.synchronize(&self.session);
        self.poll_autosave(ctx);
        ctx.request_repaint_after(Duration::from_secs(1));
        let editing_enabled = !(self.creation.is_open() && self.new_project_ready())
            && self.pending.is_none()
            && self.replace.is_none()
            && self.ownership_conflict.is_none()
            && !self.import_open
            && !self.advanced_open
            && !self.project_setup_open
            && !self.show_countertop_options
            && self.width_dialog.is_none()
            && self.wall_dialog.is_none()
            && self.appliance_dialog.is_none();
        let keyboard_remove = !self.transition_input_pending()
            && editing_enabled
            && self.destination == Destination::Design
            && !self.clean_elevation_preview()
            && !ctx.wants_keyboard_input()
            && !self.project_setup_open
            && !self.show_countertop_options
            && !egui::Popup::is_any_open(ctx)
            && self.cabinet_id.as_deref() == Some(self.selected.as_str())
            && ctx
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace));
        appearance::apply(
            ctx,
            self.destination == Destination::Design
                && self.workspace == Workspace::Elevation
                && self.detail_return.is_none()
                && !self.import_open
                && !self.advanced_open
                && self.pending.is_none(),
        );
        // Match the key event's modifiers, and consume it before focused fields.
        let save_shortcut = editing_enabled
            .then(|| {
                ctx.input_mut(|i| {
                    if i.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                        egui::Key::S,
                    )) {
                        Some(true)
                    } else if i.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        egui::Key::S,
                    )) {
                        Some(false)
                    } else {
                        None
                    }
                })
            })
            .flatten();
        if let Some(as_new) = save_shortcut {
            if !as_new {
                ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
            }
            self.save_requested = Some(as_new);
        }
        if editing_enabled
            && !self.transition_input_pending()
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z))
        {
            self.session.undo();
            self.clear_input_drafts();
        }
        if editing_enabled
            && !self.transition_input_pending()
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y))
        {
            self.session.redo();
            self.clear_input_drafts();
        }
        self.sink_checks.clear();
        let source_session = self.session.instance_id();
        let mut draft = self.session.project().clone();
        let source_revision = draft.revision;
        if keyboard_remove {
            if self.multi.ids.len() > 1 {
                self.multi.action = Some(multi_selection::Action::Delete(
                    self.multi.ids.iter().cloned().collect(),
                ));
            } else {
                self.remove_selected_cabinet(&mut draft);
            }
        }
        // Submit through the rendered editors before validating the frame candidate.
        self.submit_active_inputs = editing_enabled
            && (self.transition.submit
                || self.save_requested == Some(true)
                || self.save_as_choice.is_some());
        self.transition.submit = false;
        self.toolbar(ctx, editing_enabled, &mut draft);
        if editing_enabled && let Some(path) = self.requested_open.take() {
            self.begin_open_transition(path);
        }
        // Legacy New can replace the Session inside the toolbar. Its outgoing
        // frame draft must never be applied to the new document. Open waits
        // until after this frame candidate has been submitted and settled.
        if self.session.instance_id() != source_session {
            ctx.request_repaint();
            return;
        }
        if (self.destination != Destination::Shopping || self.detail_return.is_some())
            && (self.destination != Destination::Plans || self.detail_return.is_some())
            && (self.destination != Destination::Design || self.show_checks)
            && !self.clean_elevation_preview()
        {
            self.issues_panel(ctx, editing_enabled && !self.transition_input_pending());
        }
        let compact = ctx.content_rect().width() < 1200.;
        let house_visible = self.show_house.unwrap_or(false) && !self.clean_elevation_preview();
        let shopping = self.destination != Destination::Design;
        if !shopping && house_visible {
            egui::SidePanel::left("hierarchy")
                .resizable(true)
                .default_width(195.)
                .width_range(185.0..=370.0)
                .show(ctx, |ui| {
                    if !editing_enabled || self.transition_input_pending() {
                        ui.disable();
                    }
                    ui.heading("Rooms & runs");
                    ui.small("Choose where you are designing.");
                    if self.button(ui, "project.settings", "Materials & hardware") {
                        self.project_setup_open = true;
                    }
                    if self.button(ui, "add_room", "+ Room") {
                        self.queue_ui_action(UiActionKind::AddRoom);
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("tree_scroll")
                        .show(ui, |ui| {
                            let rooms = draft.rooms.clone();
                            for room in rooms {
                                let r = ui.selectable_label(
                                    self.selected == room.id,
                                    format!("▣  {}", room.name),
                                );
                                self.remember(format!("tree.{}", room.id), &r);
                                if r.clicked() {
                                    self.select(room.id.clone());
                                }
                                ui.indent(&room.id, |ui| {
                                    for run in room.runs {
                                        let r = ui.selectable_label(
                                            self.selected == run.id,
                                            format!(
                                                "{}  {}",
                                                if run.kind == RunKind::Island {
                                                    "◈"
                                                } else {
                                                    "━"
                                                },
                                                run.name
                                            ),
                                        );
                                        self.remember(format!("tree.{}", run.id), &r);
                                        if r.clicked() {
                                            self.select(run.id.clone());
                                        }
                                        ui.indent(&run.id, |ui| {
                                            for opening in &run.appliance_openings {
                                                let response = ui.selectable_label(
                                                    self.selected == opening.id,
                                                    format!(
                                                        "{} · {}",
                                                        opening.name,
                                                        self.dimension(opening.width)
                                                    ),
                                                );
                                                self.remember(
                                                    format!("tree.{}", opening.id),
                                                    &response,
                                                );
                                                if response.clicked() {
                                                    self.select(opening.id.clone());
                                                }
                                            }
                                            for group in &run.built_ins {
                                                let response = ui.selectable_label(
                                                    self.selected == group.id,
                                                    format!("Built-in · {}", group.name),
                                                );
                                                self.remember(
                                                    format!("tree.{}", group.id),
                                                    &response,
                                                );
                                                if response.clicked() {
                                                    self.select(group.id.clone());
                                                }
                                            }
                                            for cab in &run.cabinets {
                                                let r = ui.selectable_label(
                                                    self.selected == cab.id,
                                                    format!("▤  {} · {}", cab.name, cab.width),
                                                );
                                                self.remember(format!("tree.{}", cab.id), &r);
                                                if r.clicked() {
                                                    self.select(cab.id.clone());
                                                }
                                            }
                                        });
                                    }
                                });
                            }
                            ui.separator();
                            ui.strong("Add to this room");
                            ui.horizontal(|ui| {
                                if self.button(ui, "add_run", "+ Add wall") {
                                    self.queue_ui_action(UiActionKind::AddRun {
                                        room_id: self.room_id.clone(),
                                        kind: RunKind::Wall,
                                    });
                                }
                                if self.button(ui, "add_island", "+ Island") {
                                    self.queue_ui_action(UiActionKind::AddRun {
                                        room_id: self.room_id.clone(),
                                        kind: RunKind::Island,
                                    });
                                }
                            });
                            ui.separator();
                            if self.workspace == Workspace::Cabinet
                                && let Some(id) = self.cabinet_id.clone()
                            {
                                ui.separator();
                                ui.strong("Cabinet parts");
                                let parts: Vec<_> = self
                                    .session
                                    .design()
                                    .parts
                                    .iter()
                                    .filter(|p| p.cabinet_id == id || p.shared_with.contains(&id))
                                    .cloned()
                                    .collect();
                                for part in parts {
                                    let r = ui.selectable_label(
                                        self.selected == part.id,
                                        format!(
                                            "{:02}  {} ×{}",
                                            part.assembly_step, part.name, part.quantity
                                        ),
                                    );
                                    self.remember(format!("part.{}", part.id), &r);
                                    if r.clicked() {
                                        self.open_detail(part.id.clone());
                                    }
                                }
                            }
                        });
                });
        }
        self.normalize_multi_selection();
        let has_object = self.cabinet_id.is_some()
            || draft.rooms.iter().any(|room| {
                room.obstacles.iter().any(|o| o.id == self.selected)
                    || room
                        .runs
                        .iter()
                        .any(|run| run.appliance_openings.iter().any(|o| o.id == self.selected))
            });
        if self.show_details.unwrap_or(!shopping && has_object)
            && !self.clean_elevation_preview()
            && (self.destination != Destination::Plans || self.detail_return.is_some())
            && (self.destination != Destination::Shopping
                || self.detail_return.is_some()
                || self.advanced_shopping)
        {
            egui::SidePanel::right("properties")
                .resizable(true)
                .default_width(if compact { 280. } else { 320. })
                .width_range(280.0..=420.0)
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(253, 252, 249))
                        .inner_margin(
                            if self.destination == Destination::Design
                                && self.workspace == Workspace::Elevation
                                && self.detail_return.is_none()
                            {
                                egui::Margin::symmetric(22, 16)
                            } else {
                                egui::Margin::symmetric(8, 8)
                            },
                        )
                        .stroke(Stroke::new(1., Color32::from_rgb(183, 190, 179))),
                )
                .show(ctx, |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    if !editing_enabled {
                        ui.disable();
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(if self.multi.ids.len() > 1 {
                                "SELECTED CABINETS"
                            } else if self
                                .cabinet_id
                                .as_deref()
                                .is_some_and(|id| crate::bookcase::group(&draft, id).is_some())
                            {
                                "BOOKCASE DETAILS"
                            } else if self.cabinet_id.is_some() {
                                "CABINET DETAILS"
                            } else {
                                "DETAILS"
                            })
                            .size(11.)
                            .color(Color32::from_rgb(105, 116, 103)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.button(ui, "details.close", "Close") {
                                self.show_details = Some(false);
                            }
                        });
                    });
                    ui.add_space(8.);
                    if (self.cabinet_id.is_some()
                        || crate::layout::appliance(&draft, &self.selected)
                            .is_some_and(|(_, _, o)| !o.reserved_space))
                        && ((self.destination == Destination::Design
                            && self.detail_return.is_none())
                            || (self.detail_return.is_some()
                                && self.cabinet_id.as_deref() == Some(self.selected.as_str())))
                    {
                        egui::TopBottomPanel::bottom("selected_cabinet_actions")
                            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 10)))
                            .show_inside(ui, |ui| self.simple_cabinet_actions(ui, &mut draft));
                    }
                    egui::ScrollArea::vertical()
                        // Detailed inspection has a different header and field layout.
                        // Keep its scroll position independent of Design Details.
                        .id_salt((
                            "properties_scroll",
                            &self.selected,
                            self.detail_return.is_some(),
                        ))
                        // Mouse clicks in a growing inspector must not become
                        // background drags. Keep drag scrolling for touch input;
                        // mouse users retain the wheel and scrollbar.
                        .scroll_source(egui::scroll_area::ScrollSource {
                            drag: ctx.input(|input| input.any_touches()),
                            ..Default::default()
                        })
                        .show(ui, |ui| {
                            if self.destination == Destination::Design
                                && self.detail_return.is_none()
                            {
                                self.simple_inspector(ui, &mut draft);
                            } else {
                                self.inspector_contents(ui, &mut draft);
                            }
                        });
                });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let visible_failure = self
                .report_failure
                .as_ref()
                .filter(|(key, _)| {
                    key.session_id == self.session.instance_id()
                        && key.project_id == self.session.project().id
                        && key.revision == self.session.project().revision
                        && if key.purchase_basis == crate::application::PurchaseBasis::WholeProject
                        {
                            self.destination == Destination::Shopping
                                && self.purchase_basis == shopping::PurchaseBasis::Allocation
                        } else {
                            key.scope_kind == self.scope_kind()
                                && key.scope_id == self.output_target
                        }
                })
                .cloned();
            if let Some((key, message)) = visible_failure {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        appearance::RED,
                        format!(
                            "Report calculation failed · revision {} · {} {}: {message}",
                            key.revision, key.scope_kind, key.scope_id
                        ),
                    );
                    if self.button(ui, "report.retry", "Retry report") {
                        self.retry_report();
                    }
                });
            }
            self.export_feedback_banner(ui);
            if self.report_jobs.export_busy() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        "Preparing a complete report packet from the captured project snapshot.",
                    );
                    if self.button(ui, "report.cancel_export", "Cancel export") {
                        self.report_jobs.cancel_export();
                    }
                });
            }
            if !editing_enabled
                || (self.destination == Destination::Design && self.transition_input_pending())
            {
                ui.disable();
            }
            if self.destination != Destination::Design
                && (self.destination != Destination::Shopping || self.advanced_shopping)
                && (self.destination != Destination::Plans || self.detail_return.is_some())
            {
                self.contextual_target(ui);
            }
            if self.detail_return.is_some() && self.workspace == Workspace::Cabinet {
                ui.horizontal_wrapped(|ui| {
                    if self.button(ui, "detail.back", "← Back to task") {
                        self.close_detail();
                    }
                    if let Some(id) = &self.cabinet_id
                        && let Some((_, _, c)) = self.session.project().cabinet(id)
                    {
                        ui.strong(&c.name);
                    }
                });
                self.drawing(ui, &mut draft);
            } else {
                match self.destination {
                    Destination::Design => self.drawing(ui, &mut draft),
                    Destination::Shopping => self.simple_shopping(ui, &mut draft),
                    Destination::Plans => self.workshop(ui, &mut draft),
                    Destination::Progress => self.progress(ui),
                }
            }
        });
        self.cabinet_width_dialog(ctx, &mut draft);
        self.appliance_dialog(ctx, &mut draft);
        self.wall_opening_dialog(ctx, &mut draft);
        self.project_setup_dialog(ctx, &mut draft);
        if !self.clean_elevation_preview() {
            self.countertop_dialog(ctx, &mut draft);
        }
        self.submit_active_inputs = false;
        self.dispatch_ui_actions(&mut draft);
        if source_revision != self.session.project().revision {
            draft.progress = self.session.project().progress.clone();
            draft.build_history = self.session.project().build_history.clone();
            draft.material_records = self.session.project().material_records.clone();
            draft.workshop_handoff = self.session.project().workshop_handoff.clone();
            draft.revision = self.session.project().revision;
        }
        let selection_draft = self.multi.action.as_ref().map(|_| draft.clone());
        let catalog_draft = self.catalog.removal.as_ref().map(|_| draft.clone());
        if (draft != *self.session.project() || !self.sink_checks.is_empty())
            && self.pending.is_none()
        {
            self.proposal(draft, false);
        }
        self.finish_catalog_removal(catalog_draft);
        self.finish_selection_action(selection_draft);
        self.dialogs(ctx);
        self.finish_family_acceptance();
        if let Some(choice) = self.save_as_choice.take() {
            self.complete_save_as_choice(choice);
        }
        if let Some(as_new) = self.save_requested.take() {
            if as_new || self.pending.is_none() {
                self.save(as_new);
            } else {
                self.status = "Review or cancel the proposed change before saving.".into();
            }
        }
        self.advance_transition(ctx);
        self.ownership_dialog(ctx);
        recent_projects::missing_dialog(
            ctx,
            &mut self.missing_recent,
            &mut self.recents,
            &mut self.status,
            &mut self.widget_rects,
        );
        self.transition_controls(ctx);
        self.new_project_dialog(ctx);
    }
    fn inspector_contents(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.widget_rects
            .insert("details.viewport".into(), input_fields::scroll_viewport(ui));
        if let Some(part) = self
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.id == self.selected)
            .cloned()
        {
            self.part_properties(ui, &part);
        } else if self.cabinet_id.is_some() {
            self.simple_inspector(ui, project);
        } else {
            self.properties(ui, project);
        }
    }

    pub(super) fn queue_ui_action(&mut self, kind: UiActionKind) {
        if self.transition_input_pending() {
            return;
        }
        self.pending_actions.push_back(UiAction {
            session_id: self.session.instance_id(),
            revision: self.session.project().revision,
            kind,
        });
    }

    fn dispatch_ui_actions(&mut self, project: &mut Project) {
        while let Some(action) = self.pending_actions.pop_front() {
            // Recheck at dispatch: an action may have been queued before preflight.
            if self.transition_input_pending() {
                continue;
            }
            if action.session_id != self.session.instance_id()
                || action.revision != self.session.project().revision
            {
                self.status = "That action belonged to an earlier project view. Nothing was changed; repeat it on the current project.".into();
                continue;
            }
            match action.kind {
                UiActionKind::AddRoom => {
                    let room = Room::new("New room");
                    self.room_id = room.id.clone();
                    self.selected = room.id.clone();
                    self.cabinet_id = None;
                    self.run_id.clear();
                    project.rooms.push(room);
                    self.show_details = Some(true);
                    self.status = "Room added.".into();
                }
                UiActionKind::AddRun { room_id, kind } => {
                    match self.add_run_to_room(project, &room_id, kind) {
                        Ok(()) => {
                            self.show_details = Some(true);
                            self.status = format!("{} added.", navigation::area_kind(kind));
                        }
                        Err(error) => self.status = error,
                    }
                }
                UiActionKind::CopyIslandBack { run_id } => {
                    if crate::layout::run(project, &run_id)
                        .is_none_or(|(_, run)| run.kind != RunKind::Island)
                    {
                        self.status =
                            "The selected island is no longer available. Nothing was copied."
                                .into();
                        continue;
                    }
                    match crate::layout::match_island_back(project, &run_id) {
                        Ok(next) => {
                            *project = next;
                            self.run_id = run_id.clone();
                            self.face = 1;
                            self.select(run_id);
                            self.show_details = Some(false);
                            self.status = "Back cabinets now match the front's physical positions. Edit either side independently.".into();
                        }
                        Err(error) => self.status = error,
                    }
                }
                UiActionKind::ResizeUppers { run_id } => {
                    if crate::layout::run(project, &run_id).is_none() {
                        self.status =
                            "The selected wall is no longer available. Nothing was changed.".into();
                        continue;
                    }
                    self.status = match crate::upper_layout::resize_uppers(project, &run_id) {
                        Ok(()) => "Upper columns follow the available envelope; stack height shares and local shelf positions are preserved.".into(),
                        Err(error) => error,
                    };
                    self.buffers.clear();
                }
                UiActionKind::SplitUppers { run_id } => {
                    if crate::layout::run(project, &run_id).is_none() {
                        self.status =
                            "The selected wall is no longer available. Nothing was changed.".into();
                        continue;
                    }
                    self.status = match crate::upper_layout::split_uppers(project, &run_id) {
                        Ok(()) => "Upper columns split. Shelves stay in their correct box; a shelf at the split becomes the new box boundary.".into(),
                        Err(error) => error,
                    };
                    self.buffers.clear();
                }
                UiActionKind::OpenFittingSettings { run_id } => {
                    let Some((room, _)) = crate::layout::run(project, &run_id) else {
                        self.width_dialog = None;
                        self.status =
                            "The wall for fitting settings no longer exists. Nothing was changed."
                                .into();
                        continue;
                    };
                    self.width_dialog = None;
                    self.room_id = room.id.clone();
                    self.run_id = run_id.clone();
                    self.selected = run_id;
                    self.cabinet_id = None;
                    self.selected_gap = None;
                    self.show_details = Some(true);
                    self.status =
                        "Edit the right-end fitting allowance, then click the empty space to add."
                            .into();
                }
            }
        }
    }

    fn add_run(&mut self, project: &mut Project, kind: RunKind) {
        if project.rooms.is_empty() {
            let room = Room::new("New room");
            self.room_id = room.id.clone();
            project.rooms.push(room);
        }
        let room_id = project
            .rooms
            .iter()
            .find(|r| r.id == self.room_id)
            .map(|r| r.id.clone())
            .unwrap_or_else(|| project.rooms[0].id.clone());
        if let Err(error) = self.add_run_to_room(project, &room_id, kind) {
            self.status = error;
        }
    }

    fn add_run_to_room(
        &mut self,
        project: &mut Project,
        room_id: &str,
        kind: RunKind,
    ) -> Result<(), String> {
        let idx = project
            .rooms
            .iter()
            .position(|r| r.id == room_id)
            .ok_or_else(|| "That room no longer exists. Nothing was changed.".to_owned())?;
        self.room_id = room_id.to_owned();
        crate::layout::pin_unambiguous_site_records(project, room_id);
        let room = &mut project.rooms[idx];
        let mut number = 1;
        let name = loop {
            let name = format!("{} {number}", navigation::area_kind(kind));
            if !room.runs.iter().any(|run| run.name == name) {
                break name;
            }
            number += 1;
        };
        let mut run = Run::new(&name, kind);
        if kind == RunKind::Wall {
            run.x = Length::ZERO;
            run.length = room.width;
        }
        self.run_id = run.id.clone();
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
        self.face = 0;
        self.layout_band_upper = false;
        self.island_view = None;
        self.drag_start = None;
        self.selected = run.id.clone();
        self.cabinet_id = None;
        room.runs.push(run);
        self.buffers.clear();
        Ok(())
    }
    fn add_cabinet(
        &mut self,
        project: &mut Project,
        kind: CabinetKind,
        preset: u8,
        name: &str,
    ) -> bool {
        if self.selected.starts_with("gap:")
            && !self.selected_gap.as_ref().is_some_and(|gap| {
                gap.run_id == self.run_id
                    && gap.row == self.face
                    && crate::layout::gaps(project, &gap.run_id, gap.row, gap.z, gap.height)
                        .contains(gap)
            })
        {
            self.status =
                "The selected empty area changed. Select an empty area again; nothing was added."
                    .into();
            return false;
        }
        if crate::layout::run(project, &self.run_id).is_none() {
            self.add_run(project, RunKind::Wall);
        }
        let (room, run) = crate::layout::run(project, &self.run_id).unwrap();
        let mut cab = Cabinet::preset(kind, name);
        if let Some(profile) = project.profiles.first() {
            cab.profile_id = profile.id.clone();
        }
        cab.slide_id.clear();
        cab.hinge_id.clear();
        cab.pull_id = None;
        cab.shelf_pin_id = None;
        cab.row = self.face;
        if preset == 1 {
            cab.sections[0].fronts = vec![
                Front::new(FrontKind::Drawer),
                Front::new(FrontKind::DoorPair),
            ];
            cab.sections[0].fronts[0].height = Some(l("6"));
        } else if preset == 2 {
            cab.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        }
        if kind == CabinetKind::Sink {
            cab.sinks.push(default_sink(cab.width));
        }
        let z = if kind == CabinetKind::Upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        if kind == CabinetKind::Upper {
            cab.mount_height = z;
            if run.auto_upper_height {
                cab.height = run.upper_height(run.effective_ceiling(room.ceiling));
            }
            if cab.height <= Length::ZERO {
                self.status =
                    "Upper envelope is not positive; correct installation references.".into();
                return false;
            }
            cab.sections[0].shelves.push(Shelf {
                id: new_id("shelf"),
                kind: ShelfKind::Adjustable,
                elevation: cab.height / 2,
                depth: (cab.depth - l("2")).max(l("1")),
            });
        }
        let gaps = if let Some(gap) = self.selected_gap.as_ref() {
            if gap.z != z {
                self.status="Select empty space in the upper area for an upper, or the lower area for a base cabinet.".into();
                return false;
            }
            vec![gap.clone()]
        } else {
            crate::layout::gaps(project, &run.id, self.face, z, cab.height)
        };
        let mut fitting = Vec::new();
        let mut reason =
            "No empty area is available for this cabinet in the selected row and height band."
                .to_owned();
        for gap in gaps {
            match crate::layout::fit_cabinet_to_gap(project, &gap, &cab) {
                Ok(fitted) => fitting.push((gap, fitted)),
                Err(error) => reason = error,
            }
        }
        let choice = fitting
            .iter()
            .position(|(_, fit)| fit.width >= cab.width)
            .or_else(|| {
                fitting
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, (_, fit))| fit.width)
                    .map(|(index, _)| index)
            });
        let Some(index) = choice else {
            self.status = reason;
            return false;
        };
        let (gap, fitted) = fitting.swap_remove(index);
        if fitted.width < cab.width {
            self.clear_input_drafts();
            self.width_dialog = Some(insert::InsertDraft::sized_cabinet(
                gap,
                self.session.project().revision,
                cab.width,
                fitted,
            ));
            return false;
        }
        cab.offset = fitted.offset;
        cab.row = fitted.row;
        let id = cab.id.clone();
        match crate::layout::place_in_gap(project, &gap, &crate::layout::GapItem::cabinet(cab)) {
            Ok(next) => *project = next,
            Err(error) => {
                self.status = error;
                return false;
            }
        }
        self.selected = id.clone();
        self.cabinet_id = Some(id);
        self.selected_gap = None;
        self.workspace = Workspace::Cabinet;
        self.view = View::Front;
        self.part_view = false;
        self.clear_input_drafts();
        true
    }
    fn add_vanity(&mut self, project: &mut Project) {
        let before = project.clone();
        let selected = self.selected.clone();
        let cabinet = self.cabinet_id.clone();
        let workspace = self.workspace;
        let gap = self.selected_gap.clone();
        let view = self.view;
        let part_view = self.part_view;
        let target = self.selected_gap.clone();
        for (kind, name) in [
            (CabinetKind::Sink, "Left basin"),
            (CabinetKind::Base, "Center drawers"),
            (CabinetKind::Sink, "Right basin"),
        ] {
            if let Some(target) = &target {
                self.selected_gap = crate::layout::gaps(
                    project,
                    &target.run_id,
                    target.row,
                    target.z,
                    target.height,
                )
                .into_iter()
                .find(|g| g.start >= target.start && g.end <= target.end);
            }
            if target.is_some() && self.selected_gap.is_none()
                || !self.add_cabinet(project, kind, 0, name)
            {
                *project = before;
                self.selected = selected;
                self.cabinet_id = cabinet;
                self.workspace = workspace;
                self.selected_gap = gap;
                self.view = view;
                self.part_view = part_view;
                self.width_dialog = None;
                self.status="Not enough space for the complete three-cabinet vanity. Add and size the individual cabinets instead; nothing was added.".into();
                return;
            }
        }
    }
    fn properties(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.gap_properties(ui, project)
            || self.drawer_properties(ui, project)
            || self.layout_properties(ui, project)
        {
            return;
        }
        if let Some(part) = self
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.id == self.selected)
            .cloned()
        {
            self.part_properties(ui, &part);
            return;
        }
        if self.cabinet_id.is_some() {
            self.simple_inspector(ui, project);
            return;
        }
        if let Some(o) = project
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.obstacles)
            .find(|o| o.id == self.selected)
        {
            ui.strong(format!("{:?} reservation", o.kind));
            ui.text_edit_singleline(&mut o.name);
            for (label, v) in [
                ("X", &mut o.x),
                ("Y", &mut o.y),
                ("Width", &mut o.width),
                ("Depth", &mut o.depth),
                ("Bottom height", &mut o.z),
                ("Height", &mut o.height),
                ("Clearance", &mut o.clearance),
            ] {
                self.length(ui, &format!("obstacle.selected.{label}"), label, v);
            }
            ui.small("Use the room properties to remove this opening.");
            return;
        }
        if let Some(room) = project.rooms.iter_mut().find(|r| r.id == self.selected) {
            ui.strong("Room measurements");
            ui.text_edit_singleline(&mut room.name);
            self.length(ui, "room.width", "Width", &mut room.width);
            self.length(ui, "room.depth", "Depth", &mut room.depth);
            self.length(ui, "room.ceiling", "Ceiling height", &mut room.ceiling);
            ui.small(
                "Tape-measure input: 24, 24 1/2, 3/4 in. Millimeters such as 533 mm remain exact.",
            );
            ui.separator();
            ui.strong("Room openings & obstacles");
            ui.small("Add doors, windows and appliances directly on the elevation using Add opening. Existing room-coordinate records are shown below.");
            ui.small(
                "Starting room dimensions are defaults. Replace them with your site measurements.",
            );
            for kind in [
                ObstacleKind::Door,
                ObstacleKind::PassThrough,
                ObstacleKind::Window,
                ObstacleKind::Plumbing,
            ] {
                if self.button(
                    ui,
                    &format!("obstacle.add.{kind:?}"),
                    &format!("+ {kind:?}"),
                ) {
                    room.obstacles.push(Obstacle {
                        wall_face: None,
                        id: new_id("obstacle"),
                        name: format!("{kind:?}"),
                        kind,
                        x: l("0"),
                        y: l("0"),
                        width: l("36"),
                        depth: if kind == ObstacleKind::PassThrough {
                            Length::ZERO
                        } else {
                            l("24")
                        },
                        z: l("0"),
                        height: l("84"),
                        clearance: l("0"),
                    });
                }
            }
            let mut remove = None;
            for (i, o) in room.obstacles.iter_mut().enumerate() {
                self.editor_disclosure(
                    ui,
                    format!("{} · {:?}", o.name, o.kind),
                    format!("{} · {:?}", o.name, o.kind),
                    false,
                )
                .show(ui, |ui| {
                    ui.text_edit_singleline(&mut o.name);
                    for (label, v) in [
                        ("X", &mut o.x),
                        ("Y", &mut o.y),
                        ("Width", &mut o.width),
                        ("Depth", &mut o.depth),
                        ("Bottom height", &mut o.z),
                        ("Height", &mut o.height),
                        ("Clearance", &mut o.clearance),
                    ] {
                        self.length(ui, &format!("obstacle.{i}.{label}"), label, v);
                    }
                    if self.button(ui, &format!("obstacle.{i}.remove"), "Remove opening") {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                room.obstacles.remove(i);
            }
            return;
        }
        if let Some((ceiling, room_width, room_depth, run)) =
            project.rooms.iter_mut().find_map(|r| {
                let ceiling = r.ceiling;
                let (width, depth) = (r.width, r.depth);
                r.runs
                    .iter_mut()
                    .find(|run| run.id == self.selected)
                    .map(|run| (ceiling, width, depth, run))
            })
        {
            let island = run.kind == RunKind::Island;
            ui.heading(if island {
                "Island settings"
            } else {
                "Wall settings"
            });
            ui.label(if island { "Island name" } else { "Wall name" });
            let name = ui.text_edit_singleline(&mut run.name);
            self.remember("run.name", &name);
            self.length(
                ui,
                "run.length",
                if island {
                    "Island length"
                } else {
                    "Measured wall length"
                },
                &mut run.length,
            );
            if !island {
                ui.horizontal_wrapped(|ui| {
                    for (key, label, value) in [
                        ("width", "Use room width", room_width),
                        ("depth", "Use room depth", room_depth),
                    ] {
                        if self.button(
                            ui,
                            &format!("run.use_room_{key}"),
                            &format!("{label} · {}", self.dimension(value)),
                        ) {
                            run.length = value;
                            self.buffers.remove("run.length");
                            self.buffers.remove("design.run_length");
                        }
                    }
                });
                ui.small(
                    "Starting sizes from Room settings. Each wall stays independently editable.",
                );
            }
            let fitting=self.editor_disclosure(ui, "Width & fitting space", "Width & fitting space", true).show(ui,|ui| {
            self.length(ui, "run.filler_left", "Left filler", &mut run.filler_left);
            self.length(
                ui,
                "run.filler_right",
                "Right filler",
                &mut run.filler_right,
            );
            self.length(
                ui,
                "run.allowance",
                "Right-end fitting allowance",
                &mut run.fitting_allowance,
            );
            ui.small("The fitting allowance is reserved space, not a filler board or a universal door-opening clearance.");
            if run.kind == RunKind::Island {
                self.length(ui, "run.row_gap", "Space between cabinet backs", &mut run.row_gap);
                ui.small("Front and Back are the two opposing sides of this island.");
            }
            });
            self.remember("wall.fitting", &fitting.header_response);
            let heights=self.editor_disclosure(ui, "Counter & upper heights", "Counter & upper heights", false).show(ui,|ui| {
            self.length(
                ui,
                "run.counter",
                "Top of countertop above floor",
                &mut run.counter_height,
            );
            self.length(
                ui,
                "run.top",
                "Countertop thickness",
                &mut run.external_top_thickness,
            );
            self.length(ui, "run.upper_gap", "Counter-to-upper gap", &mut run.upper_gap);
            self.length(
                ui,
                "run.ceiling_allowance",
                "Extra gap at ceiling",
                &mut run.ceiling_allowance,
            );
            ui.label(format!("Space for upper boxes & crown: {}",self.dimension(run.upper_height(run.effective_ceiling(ceiling)))));
            ui.small("Uses this wall's ceiling height. Selected crown occupies part of this space.");
            let automatic = ui.checkbox(
                &mut run.auto_upper_height,
                "Size uppers automatically from these heights",
            );
            self.remember("run.auto_upper_height", &automatic);
            if automatic.changed() && run.auto_upper_height {
                self.queue_ui_action(UiActionKind::ResizeUppers { run_id: run.id.clone() });
            }
            if self.button(ui, "run.upper_auto", "Fill upper height from ceiling") {
                run.auto_upper_height = true;
                self.queue_ui_action(UiActionKind::ResizeUppers { run_id: run.id.clone() });
            }
            let sizing=self.editor_disclosure(ui, "Tall upper construction", "Tall upper construction", false).show(ui,|ui| {
                ui.small("Split existing tall cases for construction. For square-door top cabinets, use Add cabinet → Uppers.");
            if self.button(ui, "run.upper_stack", "Split existing upper cases into boxes") {
                self.queue_ui_action(UiActionKind::SplitUppers { run_id: run.id.clone() });
            }
            });
            self.remember("wall.upper_construction",&sizing.header_response);
            ui.small("Automatic sizing treats a stacked column as one envelope. Individual uppers can keep a manual height while the other uppers continue to follow the ceiling.");
            });
            self.remember("wall.heights", &heights.header_response);
            let bases=self.editor_disclosure(ui, "Default kick plates", "Default kick plates", false).show(ui,|ui| {
            ui.checkbox(&mut run.platform.enabled, "Use independent kick plates by default");
            ui.small("New cabinets and bases using wall defaults follow these sizes. Customized kick plates keep their own settings.");
            self.length(
                ui,
                "run.platform_height",
                "Default kick-plate height",
                &mut run.platform.height,
            );
            self.length(ui, "run.toe", "Toe-kick setback", &mut run.platform.setback);
            self.length(
                ui,
                "run.support_spacing",
                "Platform support spacing",
                &mut run.platform.support_spacing,
            );
            ui.small("The app uses countertop thickness only as an external height reference.");
            });
            self.remember("wall.bases", &bases.header_response);
            if self.button(ui, "run.fit", "Preview cabinet fit") {
                match fit_run(project, &self.run_id) {
                    Ok(p) => self.proposal(p, true),
                    Err(e) => self.status = e,
                }
            }
            return;
        }
        ui.strong("Project inputs");
        ui.text_edit_singleline(&mut project.name);
        ui.horizontal_wrapped(|ui| {
            ui.label("Currency");
            ui.text_edit_singleline(&mut project.currency);
        });
        ui.label("Select a cabinet in Design to change its individual settings.");
        if !self.project_setup_open {
            self.catalog(ui, project);
        }
    }
    // The selector needs identity, scope semantics and the hardware catalog together.
    #[allow(clippy::too_many_arguments)]
    fn optional_hardware(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Option<String>,
        hardware: &[Hardware],
        kind: HardwareKind,
        inherit: bool,
    ) {
        ui.label(label);
        let text = match value.as_deref() {
            None => {
                if inherit {
                    "Use project default"
                } else {
                    "No project default"
                }
            }
            Some("") => "No hardware",
            Some(id) => hardware
                .iter()
                .find(|h| h.id == id)
                .map(|h| h.name.as_str())
                .unwrap_or(id),
        }
        .to_string();
        let menu = egui::ComboBox::from_id_salt(key)
            .height(360.)
            .width((ui.available_width() - 8.).max(100.))
            .truncate()
            .selected_text(text)
            .show_ui(ui, |ui| {
                let r = ui.selectable_value(
                    value,
                    None,
                    if inherit {
                        "Use project default"
                    } else {
                        "No project default"
                    },
                );
                self.remember(format!("{key}.inherit"), &r);
                if inherit {
                    let r = ui.selectable_value(value, Some(String::new()), "No hardware");
                    self.remember(format!("{key}.none"), &r);
                }
                for product in hardware.iter().filter(|h| {
                    h.kind == kind || (kind == HardwareKind::Pull && h.kind == HardwareKind::Knob)
                }) {
                    let r = ui.selectable_value(value, Some(product.id.clone()), &product.name);
                    self.remember(format!("{key}.option.{}", product.id), &r);
                }
            });
        self.remember(key, &menu.response);
    }
    fn catalog(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.project_hardware_defaults(ui, project);
        self.project_construction_defaults(ui, project);
        self.project_materials(ui, project);
        self.project_stock(ui, project);
        self.project_hardware_products(ui, project);
        self.project_cutting_defaults(ui, project);
    }
    pub(super) fn project_hardware_defaults(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        ui.heading("Hardware used by this project");
        ui.small("Used unless a cabinet or front has its own hardware choice.");
        self.optional_hardware(
            ui,
            "defaults.slide",
            "Drawer slides",
            &mut project.hardware_defaults.slide_id,
            &project.hardware,
            HardwareKind::Slide,
            false,
        );
        self.optional_hardware(
            ui,
            "defaults.hinge",
            "Door hinges",
            &mut project.hardware_defaults.hinge_id,
            &project.hardware,
            HardwareKind::Hinge,
            false,
        );
        self.optional_hardware(
            ui,
            "defaults.pull",
            "Handles / knobs",
            &mut project.hardware_defaults.pull_id,
            &project.hardware,
            HardwareKind::Pull,
            false,
        );
        self.optional_hardware(
            ui,
            "defaults.shelf_pin",
            "Shelf supports",
            &mut project.hardware_defaults.shelf_pin_id,
            &project.hardware,
            HardwareKind::ShelfPin,
            false,
        );
    }
    pub(super) fn project_construction_defaults(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
    ) {
        ui.heading("Frame sizes & overlay");
        let selected = self.settings_profile_choice(ui, project);
        for profile in project
            .profiles
            .iter_mut()
            .filter(|p| selected.as_ref() == Some(&p.id))
        {
            ui.push_id(&profile.id,|ui|{
                    ui.strong(&profile.name);
                    self.length(ui,&format!("profile.{}.inset_left",profile.id),"Left carcass inset",&mut profile.case_inset_left);
                    self.length(ui,&format!("profile.{}.inset_right",profile.id),"Right carcass inset",&mut profile.case_inset_right);
                    self.length(ui,&format!("profile.{}.frame",profile.id),"Frame member width",&mut profile.frame_width);
                    self.length(ui,&format!("profile.{}.overlay",profile.id),"Front overlay",&mut profile.overlay);
                    ui.small("Changing shared construction parameters recalculates inheriting cabinets and previews effects on started work.");
                });
        }
    }
    pub(super) fn project_materials(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.plywood_catalog(ui, project);
        ui.heading("Material details");
        let mut selected = self
            .catalog
            .material_selected
            .clone()
            .filter(|id| project.material(id).is_some())
            .or_else(|| project.profiles.first().map(|p| p.case_material.clone()))
            .or_else(|| project.materials.first().map(|m| m.id.clone()));
        let picker = egui::ComboBox::from_id_salt("material.select")
            .width((ui.available_width() - 12.).min(620.))
            .truncate()
            .selected_text(
                selected
                    .as_ref()
                    .and_then(|id| project.material(id))
                    .map_or("Choose a material", |m| m.name.as_str()),
            )
            .show_ui(ui, |ui| {
                self.widget_rects.insert(
                    "settings.material.details.options".into(),
                    input_fields::scroll_viewport(ui),
                );
                for m in &project.materials {
                    let r = ui.selectable_value(&mut selected, Some(m.id.clone()), &m.name);
                    self.remember(format!("material.select.{}", m.id), &r);
                }
            });
        self.remember("material.select", &picker.response);
        self.catalog.material_selected = selected.clone();
        let effective_offers: BTreeMap<_, _> = project
            .materials
            .iter()
            .filter(|m| m.kind == MaterialKind::Hardwood)
            .map(|m| {
                let offer = project
                    .hardwood_purchasing
                    .get(&m.id)
                    .cloned()
                    .unwrap_or_else(|| HardwoodPurchasing {
                        mode: if project.bulk_hardwood(&m.id).is_some() {
                            HardwoodMode::BulkBoardFeet
                        } else {
                            HardwoodMode::MeasuredBoards
                        },
                        ..Default::default()
                    });
                (m.id.clone(), offer)
            })
            .collect();
        for m in project
            .materials
            .iter_mut()
            .filter(|m| selected.as_ref() == Some(&m.id))
        {
            ui.group(|ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label("Material name / species");
                    let r=ui.text_edit_singleline(&mut m.name);self.remember(format!("material.{}.name",m.id),&r);
                    ui.small(&m.nominal);
                    if matches!(m.kind, MaterialKind::Sheet | MaterialKind::Hardwood) {
                    let key = format!("material.{}.appearance", m.id);
                    let mut entry = self.catalog.material_colors.remove(&m.id).unwrap_or_else(|| (m.appearance.clone(), m.appearance.as_ref().map_or(String::new(), |a| a.color.clone())));
                    if entry.0 != m.appearance { entry = (m.appearance.clone(), m.appearance.as_ref().map_or(String::new(), |a| a.color.clone())); }
                    ui.label("Illustrative color (#RRGGBB, blank for default)");
                    self.appearance_input(ui, &key, &mut entry.1);
                    let color = entry.1.trim().to_owned();
                    self.catalog.material_colors.insert(m.id.clone(), entry);
                    ui.horizontal(|ui| {
                        if self.button(ui, &format!("{key}.apply"), "Apply color") {
                            m.appearance = (!color.is_empty()).then_some(PlywoodAppearance { color });
                            self.catalog.material_colors.remove(&m.id);
                        }
                        if self.button(ui, &format!("{key}.cancel"), "Cancel color edits") {
                            self.catalog.material_colors.remove(&m.id);
                        }
                    });
                    }
                    if m.kind == MaterialKind::Hardwood {
                        let mut offer=effective_offers[&m.id].clone();
                        let before=offer.clone();
                        egui::ComboBox::from_id_salt(("hardwood_mode",&m.id)).selected_text(match offer.mode{HardwoodMode::BulkBoardFeet=>"Buy board feet",HardwoodMode::MeasuredBoards=>"Measured boards"}).show_ui(ui,|ui|{
                            ui.selectable_value(&mut offer.mode,HardwoodMode::BulkBoardFeet,"Buy board feet (no board shapes)");
                            ui.selectable_value(&mut offer.mode,HardwoodMode::MeasuredBoards,"Measured boards / exact maps");
                        });
                        if offer.mode==HardwoodMode::BulkBoardFeet {
                            let mut known=offer.price_per_board_foot_cents.is_some();
                            if ui.checkbox(&mut known,"Price per board foot known").changed(){offer.price_per_board_foot_cents=known.then_some(0);}
                            if let Some(price)=&mut offer.price_per_board_foot_cents {ui.horizontal(|ui|{ui.label(format!("{} / board ft",crate::money::symbol(&project.currency)));let mut amount=*price as f64/100.;if ui.add(egui::DragValue::new(&mut amount).speed(0.1).range(0.0..=10_000_000.0).fixed_decimals(2)).changed(){*price=(amount*100.).round() as i64;}});}
                            ui.label("Supplier");ui.text_edit_singleline(&mut offer.supplier);ui.label("Price source / reference");ui.text_edit_singleline(&mut offer.source);
                            ui.small("Usable volume estimate. Minimum blank dimensions remain required; no exact board layout is implied.");
                        }
                        if offer!=before{project.hardwood_purchasing.insert(m.id.clone(),offer);}
                    }
                    self.length(
                        ui,
                        &format!("material.{}.thickness", m.id),
                        "Actual thickness",
                        &mut m.thickness,
                    );
                    ui.separator();
                    ui.strong("Buying & milling");
                    self.length(
                        ui,
                        &format!("material.{}.rough", m.id),
                        "Purchase thickness",
                        &mut m.rough_thickness,
                    );
                    ui.horizontal(|ui| {
                        ui.label("Milling allowance %");
                        ui.add(
                            egui::DragValue::new(&mut m.purchase_allowance_percent)
                                .range(0.0..=1000.0),
                        );
                    });
                });
        }
    }
    pub(super) fn project_cutting_defaults(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        ui.heading("Saw & cutting settings");
        self.length(ui, "cutting.kerf", "Saw kerf", &mut project.cutting.kerf);
        self.length(
            ui,
            "cutting.trim",
            "Sheet-edge trim",
            &mut project.cutting.trim,
        );
        self.length(
            ui,
            "cutting.panel_width",
            "Manageable panel width",
            &mut project.cutting.max_panel_width,
        );
        self.length(
            ui,
            "cutting.panel_length",
            "Manageable panel length",
            &mut project.cutting.max_panel_length,
        );
        self.length(
            ui,
            "cutting.lumber_trim",
            "Board-end trim",
            &mut project.cutting.lumber_trim,
        );
        ui.checkbox(
            &mut project.cutting.prefer_low_cost,
            "Favor lower stock cost",
        );
        ui.checkbox(
            &mut project.cutting.use_offcuts,
            "Use available offcuts first",
        );
    }
    pub(super) fn progress_buttons(&mut self, ui: &mut egui::Ui, id: &str) {
        let parts: Vec<_> = self
            .session
            .design()
            .parts
            .iter()
            .filter(|p| {
                p.id == id
                    || p.cabinet_id == id
                    || p.run_id == id
                    || p.shared_with.iter().any(|c| c == id)
            })
            .collect();
        let quantity = parts.iter().map(|p| u64::from(p.quantity)).sum::<u64>();
        let name = self
            .session
            .project()
            .cabinet(id)
            .map(|(_, _, c)| c.name.clone())
            .or_else(|| crate::layout::run(self.session.project(), id).map(|(_, r)| r.name.clone()))
            .unwrap_or_else(|| "selected part".into());
        ui.label(format!(
            "Record ALL {quantity} physical pieces · {name}. Assembled includes cut."
        ));
        ui.horizontal_wrapped(|ui| {
            for (state,label) in [(BuildState::Cut,"Record all cut"),(BuildState::Assembled,"Record all assembled")] {
                if self.button(ui, &format!("progress.{state:?}.{id}"), label) {
                    self.status = match self.session.mark_progress(id, state) {
                        Ok(()) => format!("Recorded {state:?} for {quantity} pieces in {name}. Physical-work history is retained."),
                        Err(e) => e,
                    };
                }
            }
        });
        ui.small("Use Workshop part quantities for partial work or explicit corrections.");
    }
    fn part_properties(&mut self, ui: &mut egui::Ui, p: &Part) {
        if let Some(parent) = self.cabinet_id.clone()
            && self.button(ui, "details.parent", "← Whole cabinet")
        {
            self.select(parent);
            self.part_view = false;
        }
        ui.heading(&p.name);
        let aliases =
            crate::build_packet::AliasMap::new(self.session.project(), self.session.design());
        ui.strong(format!(
            "Part reference: {}",
            aliases.part(&p.id, 1).unwrap_or("See cut list")
        ));
        ui.label(format!("Quantity: {}", p.quantity));
        ui.colored_label(
            if p.ready {
                Color32::from_rgb(25, 115, 84)
            } else {
                Color32::from_rgb(172, 94, 19)
            },
            if p.ready {
                "Ready dimensions"
            } else {
                "Provisional · resolve related issues before cutting"
            },
        );
        if !p.ready {
            ui.strong("Before cutting this part");
            let issues = navigation::part_issues(self.session.project(), self.session.design(), p);
            for issue in &issues {
                ui.colored_label(appearance::AMBER_INK, &issue.message);
            }
            if p.role == "shelf" && issues.iter().any(|i| i.field == "shelf_pin_id") {
                ui.small("Choose the actual supports and enter the maker's drilling dimensions. This shelf stays out of the cut list until those details are valid.");
                if self.button(
                    ui,
                    "part.shelf_supports",
                    "Edit shelf-support product & drilling",
                ) {
                    self.hardware_focus = self
                        .session
                        .project()
                        .cabinet(&p.cabinet_id)
                        .and_then(|(_, _, c)| {
                            self.session
                                .project()
                                .effective_hardware_id(c, HardwareKind::ShelfPin)
                        })
                        .map(str::to_owned)
                        .or_else(|| {
                            self.session
                                .project()
                                .hardware
                                .iter()
                                .find(|h| h.kind == HardwareKind::ShelfPin)
                                .map(|h| h.id.clone())
                        });
                    self.project_setup_tab = 1;
                    self.project_setup_open = true;
                }
            }
            if issues.is_empty() {
                ui.label("Check this cabinet's construction and selected material before cutting.");
            }
        }
        ui.separator();
        ui.collapsing("Exact fabrication dimensions (inches)", |ui| {
            ui.label(format!(
                "Raw {} × {} × {}; finished {} × {} × {}",
                p.width, p.length, p.thickness, p.finished_width, p.finished_length, p.thickness
            ));
        });
        ui.strong("Calculated raw blank");
        ui.label(format!(
            "{} × {} × {}",
            self.dimension(p.width),
            self.dimension(p.length),
            self.dimension(p.thickness)
        ));
        ui.strong("Finished piece");
        ui.label(format!(
            "{} × {} × {}",
            self.dimension(p.finished_width),
            self.dimension(p.finished_length),
            self.dimension(p.thickness)
        ));
        ui.label(format!(
            "Material: {}",
            self.session
                .project()
                .material(&p.material_id)
                .map(|m| m.name.as_str())
                .unwrap_or("Material unavailable")
        ));
        ui.small(crate::workshop::grain_label(p.grain, p.allow_rotation));
        for note in &p.notes {
            ui.label(note);
        }
        ui.collapsing("Machining · reference face and coordinates", |ui| {
            for m in &p.machining {
                ui.label(format!(
                    "{} · {} face · x {}, y {} · {} × {} · depth {} — {}",
                    m.kind, m.face, m.x, m.y, m.width, m.length, m.depth, m.note
                ));
            }
        });
        let cabinet = self
            .session
            .project()
            .cabinet(&p.cabinet_id)
            .map(|(_, _, c)| c.clone());
        if let Some(c) = cabinet {
            if let Some(o) = self.session.design().openings.iter().find(|o| {
                o.cabinet_id == c.id
                    && p.id.contains(&o.front_id)
                    && o.drawer_outside_width.is_some()
            }) {
                ui.separator();
                ui.strong("Why this drawer size?");
                let front = c
                    .sections
                    .iter()
                    .flat_map(|s| &s.fronts)
                    .find(|f| f.id == o.front_id);
                let slide_id = front
                    .and_then(|f| f.slide_id.as_deref())
                    .unwrap_or(&c.slide_id);
                ui.label(format!("Opening: {} wide × {} high. Slide profile {} sets clearances and drawer length.",self.dimension(o.width),self.dimension(o.height),slide_id));
                if let Some(slide) = self
                    .session
                    .project()
                    .hardware_item(slide_id)
                    .and_then(|h| h.slide.as_ref())
                {
                    ui.label(format!(
                        "Inside width = opening {} − hardware deduction {} = {}.",
                        self.dimension(o.width),
                        self.dimension(slide.inside_width_deduction),
                        self.dimension(o.drawer_inside_width.unwrap())
                    ));
                    if let Some(t) = self
                        .session
                        .project()
                        .construction(&c)
                        .and_then(|v| v.material(crate::construction::MaterialRole::Drawer))
                        .map(|m| m.thickness)
                    {
                        ui.label(format!(
                            "Outside box width = inside width + 2 × actual side thickness {} = {}.",
                            self.dimension(t),
                            self.dimension(o.drawer_outside_width.unwrap())
                        ));
                    }
                }
                if let Some(w) = o.drawer_outside_width {
                    ui.label(format!(
                        "Calculated assembled drawer outside width: {}.",
                        self.dimension(w)
                    ));
                }
                if let Some(w) = o.drawer_inside_width {
                    ui.label(format!(
                        "Usable inside width: {}, after actual wooden side thickness.",
                        self.dimension(w)
                    ));
                }
            }
            if self.button(ui, "part.edit_cabinet", "Edit controlling cabinet inputs") {
                self.select(c.id);
                self.part_view = false;
                self.view = View::Front;
            }
        }
        if self.destination == Destination::Progress {
            self.progress_buttons(ui, &p.id);
        }
        if let Some(record) = self.session.project().progress.get(&p.id) {
            let (cut, assembled) = record.quantities(p.quantity);
            ui.label(format!("Recorded physical work: {cut} cut (including {assembled} assembled), of {} on the recorded basis",record.original.as_ref().map_or(p.quantity,|p|p.quantity)));
            if let Some(old) = &record.original {
                ui.label(format!(
                    "Recorded dimensions: {} × {} × {}",
                    self.dimension(old.width),
                    self.dimension(old.length),
                    self.dimension(old.thickness)
                ));
            }
        }
    }
    fn export(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Choose a folder for the scoped PDF packet and CSV lists")
            .pick_folder()
        {
            self.status = match self.enqueue_export_current(&path) {
                Ok((key, scope_name)) => format!(
                    "Exporting captured project revision {} · {} {}. Navigation remains available while the packet is prepared.",
                    key.revision, key.scope_kind, scope_name
                ),
                Err(error) => error,
            };
        }
    }
    /// Queue the same captured-snapshot export used by the native Shopping action.
    pub fn request_export_to(
        &mut self,
        destination: &std::path::Path,
    ) -> Result<(crate::application::ReportKey, String), String> {
        self.enqueue_export_current(destination)
    }
    /// Test/audit observation for pending report or export work.
    pub fn report_work_pending(&self) -> bool {
        self.report_jobs.is_busy()
    }
    /// Number of report/export jobs submitted to the existing scheduler.
    pub fn report_job_submissions(&self) -> u64 {
        self.report_jobs.submissions()
    }
    /// Test/audit observation of user-visible job feedback.
    pub fn report_status(&self) -> &str {
        &self.status
    }
    /// Delivered export feedback, retained across navigation until dismissed.
    pub fn report_export_feedback(&self) -> Option<(&crate::application::ReportKey, &str, bool)> {
        self.export_feedback.as_ref().map(|feedback| {
            (
                &feedback.key,
                feedback.message.as_str(),
                feedback.outcome == shopping::ExportOutcome::Completed,
            )
        })
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut preview) = self.pending.take() {
            let mut review = self.finish_review.take();
            let mut changed = false;
            let mut apply = false;
            let mut cancel = false;
            let validation = match &mut review {
                Some(review) => review.display_validation(&self.session, &preview),
                None => self.session.validate_change(&preview),
            };
            let window = if review.is_some() {
                egui::Window::new("Review exposed surfaces")
                    .id(egui::Id::new("finish_coverage_review"))
                    .resizable(false)
                    .fixed_size(Vec2::new(710., ctx.content_rect().height() - 100.))
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            } else {
                egui::Window::new("Review proposed change")
                    .resizable(true)
                    .default_width(710.)
            };
            window.collapsible(false).show(ctx,|ui|{
                ui.label("Inspect the consequences before applying this design.");
                if !self.session.preview_is_current(&preview) {
                    ui.colored_label(Color32::RED,"This review is out of date. Cancel and generate a fresh review of the current project.");
                }
                let height = if review.is_some() { (ui.available_height()-45.).max(160.) } else { (ctx.content_rect().height()*0.65).min(500.) };
                let scroll = egui::ScrollArea::vertical().id_salt("change_review_body").max_height(height).auto_shrink([false,review.is_none()]).show(ui,|ui|{
                    if let Some(review) = &mut review {
                        changed = self.finish_review_rows(ui, review, &preview);
                    }
                    for summary in preview.summary(){ui.label(summary);}
                    if review.is_some() {self.finish_review_impacts(ui, &preview);} else {
                    for impact in preview.impacts(){
                        ui.group(|ui|{
                            let(cut,assembled)=self.session.project().progress.get(&impact.part_id).map_or((0,0),|r|r.quantities(impact.before.quantity));
                            ui.strong(format!("{} · recorded {cut} cut / {assembled} assembled",impact.name));
                            let before=&impact.before;ui.label(format!("Before: {} × {} × {} · {}",before.width,before.length,before.thickness,before.material_id));
                            match &impact.after{Some(after)=>{ui.label(format!("After: {} × {} × {} · {}",after.width,after.length,after.thickness,after.material_id));if before.machining!=after.machining{ui.label("Machining changes — inspect the new part drawing before rework.");}},None=>{ui.label("After: removed from this design.");}}
                            egui::CollapsingHeader::new("Full old/new part details").id_salt((&impact.part_id,"physical_review")).show(ui,|ui|{ui.monospace(serde_json::to_string_pretty(&(before,&impact.after)).unwrap_or_default());});
                        });
                    }
                    }
                    let errors = ui.vertical(|ui| {
                    let mut grouped=std::collections::BTreeMap::new();
                    for issue in &preview.design().issues{
                        let rank=match issue.severity{Severity::Error=>0,Severity::Provisional=>1,Severity::Warning=>2};
                        grouped.entry((rank,navigation::issue_owner_for(preview.project(),&issue.entity_id),issue.message.clone())).or_insert_with(Vec::new).push(issue.entity_id.clone());
                    }
                    for ((rank,id,message),members) in grouped{
                        let count=members.len();
                        let name=preview.project().cabinet(&id).map(|(_,_,c)|c.name.clone()).or_else(||preview.project().rooms.iter().flat_map(|r|&r.runs).flat_map(|r|r.built_ins.iter().map(|g|(&g.id,&g.name)).chain(r.appliance_openings.iter().map(|o|(&o.id,&o.name)))).find(|(key,_)|**key==id).map(|(_,name)|name.clone())).unwrap_or_else(||"Project / wall / island".into());
                        ui.label(format!("{} · {name}: {message}{}",match rank{0=>"Fix",1=>"Verify",_=>"Note"},if count>1{format!(" ({count} occurrences)")}else{String::new()}));
                        if count>1 {egui::CollapsingHeader::new("Affected drawers / parts").id_salt((&id,&message)).show(ui,|ui|{
                            for item in &members {
                                let label=preview.project().rooms.iter().flat_map(|r|&r.runs).flat_map(|r|&r.cabinets).find_map(|c|c.sections.iter().flat_map(|s|&s.fronts).enumerate().find(|(_,f)|&f.id==item).map(|(index,_)|format!("{} · drawer/front {}",c.name,index+1))).unwrap_or_else(||item.clone());ui.label(label);
                            }
                        });}
                    }
                    if review.is_some() {
                        for error in preview.blocking_errors() { ui.colored_label(appearance::RED,error); }
                        if let Some(error) = review.as_ref().and_then(|r| r.error.as_ref()) {ui.colored_label(appearance::RED,error);}
                        if let Err(error) = &validation {ui.colored_label(appearance::RED,error);}
                    }
                    });
                    if review.is_some() {self.widget_rects.insert("finish.review.errors".into(), errors.response.rect);}
                });
                if review.is_some() {self.widget_rects.insert("finish.review.viewport".into(), scroll.inner_rect);} else {
                    for error in preview.blocking_errors() {ui.colored_label(appearance::RED,error);}
                }
                let valid=!changed && review.as_ref().is_none_or(|r| r.error.is_none()) && validation.is_ok();
                ui.horizontal(|ui|{ui.add_enabled_ui(valid,|ui|{apply=self.button(ui,"preview.apply","Apply proposed change");});cancel=self.button(ui,"preview.cancel","Cancel");});
            });
            if changed && let Some(review) = &mut review {
                match self
                    .session
                    .preview_finish_coverage_review(&review.replacements)
                {
                    Ok(next) => {
                        review.error = None;
                        review.refresh(self.session.project(), &next);
                        preview = next;
                    }
                    Err(error) => review.error = Some(error),
                }
            }
            if apply {
                self.status = match self.session.apply(preview) {
                    Ok(()) => {
                        self.apply_selection_result();
                        "Applied. Previous physical dimensions remain in build history.".into()
                    }
                    Err(e) => e,
                };
                self.clear_resolved_input_drafts();
                self.normalize_selection();
            } else if !cancel {
                self.pending = Some(preview);
                self.finish_review = review;
            }
            if cancel {
                if self.transition.intent.is_some() {
                    self.cancel_transition();
                }
                self.multi.after_review = None;
                self.pending = None;
                self.clear_input_drafts();
                self.normalize_selection();
                self.status = "Proposal cancelled. Original design retained.".into();
            }
        }
        if self.import_open {
            let mut open = true;
            let mut preview = false;
            egui::Window::new("Import a generated cabinet or project").open(&mut open).resizable(true).default_width(720.).show(ctx,|ui|{
                ui.label("Paste a supported JSON document. Validation and change preview happen before application.");
                egui::ScrollArea::vertical().max_height(400.).show(ui,|ui|{let r=ui.add(egui::TextEdit::multiline(&mut self.import_text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(15));self.remember("import.text",&r);if r.changed(){self.json_error=None;}});
                if self.button(ui,"import.file","Read JSON file")&& let Some(path)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){match std::fs::read_to_string(path){Ok(s)=>self.import_text=s,Err(e)=>self.status=e.to_string()}}
                if let Some(error)=&self.json_error { let r=ui.colored_label(appearance::RED,error);self.remember("import.error",&r); }
                preview=self.button(ui,"import.preview","Validate & preview");
            });
            self.import_open = open;
            if preview {
                match self
                    .session
                    .preview_import(&self.import_text, &self.room_id, &self.run_id)
                {
                    Ok(p) => {
                        self.pending = Some(p);
                        self.import_open = false;
                    }
                    Err(e) => {
                        self.json_error = Some(e.clone());
                        self.status = e;
                    }
                }
            }
        }
        if self.advanced_open {
            let mut open = true;
            let mut preview = false;
            egui::Window::new("Advanced source inputs · JSON").open(&mut open).resizable(true).default_width(800.).show(ctx,|ui|{
                ui.label("Edit supported design inputs, construction profiles, materials, stock, hardware, prices and reservations. Derived cuts are recalculated.");
                egui::ScrollArea::vertical().max_height(500.).show(ui,|ui|{let r=ui.add(egui::TextEdit::multiline(&mut self.advanced_text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(22));self.remember("advanced.text",&r);if r.changed(){self.json_error=None;}});
                if let Some(error)=&self.json_error { let r=ui.colored_label(appearance::RED,error);self.remember("advanced.error",&r); }
                preview=self.button(ui,"advanced.preview","Validate & preview changes");
                if let Some(id)=self.cabinet_id.clone()
                    && self.button(ui,"advanced.export_cabinet","Export selected reusable cabinet JSON")
                        && let Some(path)=rfd::FileDialog::new().set_file_name("Cabinet.cabinet.json").save_file(){
                            self.export_cabinet(&id, &path);
                        }
            });
            self.advanced_open = open;
            if preview {
                match crate::persistence::parse_project(&self.advanced_text) {
                    Ok(p) => {
                        self.proposal(p, true);
                        self.advanced_open = false;
                    }
                    Err(e) => {
                        self.json_error = Some(e.clone());
                        self.status = e;
                    }
                }
            }
        }
        if self.replace.is_some() {
            let mut save = false;
            let mut discard = false;
            let mut cancel = false;
            egui::Window::new("Save your design?")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("This project has unsaved edits. Save them before continuing?");
                    ui.horizontal(|ui| {
                        save = self.button(ui, "unsaved.save", "Save & continue");
                        discard = self.button(ui, "unsaved.discard", "Discard edits");
                        cancel = self.button(ui, "unsaved.cancel", "Keep editing");
                    });
                });
            if cancel {
                self.replace = None;
            }
            let save_ready = self.dirty_fields.is_empty()
                && self.field_errors.is_empty()
                && self.pending.is_none();
            if save && !save_ready {
                self.status =
                    "Keep editing to correct or confirm the marked inputs before Save & continue."
                        .into();
            }
            if (discard || (save && save_ready && self.save(false)))
                && let Some(action) = self.replace.take()
            {
                self.perform_replace(action, discard);
            }
        }
    }
}
impl eframe::App for DesignerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request_replace(ReplaceAction::Quit);
        }
        self.show(ctx);
    }
}
fn point_in_polygon(point: Pos2, vertices: &[Pos2]) -> bool {
    if vertices.len() < 3 {
        return false;
    }
    let mut positive = false;
    let mut negative = false;
    for i in 0..vertices.len() {
        let a = vertices[i];
        let b = vertices[(i + 1) % vertices.len()];
        let cross = (b.x - a.x) * (point.y - a.y) - (b.y - a.y) * (point.x - a.x);
        positive |= cross > 0.001;
        negative |= cross < -0.001;
    }
    !(positive && negative)
}
fn color(value: &str) -> Color32 {
    if value == "none" {
        return Color32::TRANSPARENT;
    }
    let s = value.trim_start_matches('#');
    if s.len() == 6
        && let Ok(n) = u32::from_str_radix(s, 16)
    {
        return Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
    }
    match value {
        "white" => Color32::WHITE,
        "black" => Color32::BLACK,
        "none" => Color32::TRANSPARENT,
        _ => Color32::from_rgb(110, 139, 125),
    }
}
fn choose_hardware(
    ui: &mut egui::Ui,
    key: &str,
    label: &str,
    id: &mut String,
    hardware: &[Hardware],
    kind: HardwareKind,
) {
    ui.label(label);
    egui::ComboBox::from_id_salt(key)
        .width((ui.available_width() - 8.).max(100.))
        .truncate()
        .selected_text(
            hardware
                .iter()
                .find(|h| h.id == *id)
                .map(|h| h.name.as_str())
                .unwrap_or(if id.is_empty() {
                    "Use project default"
                } else {
                    id
                }),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(id, String::new(), "Use project default");
            for h in hardware.iter().filter(|h| {
                h.kind == kind || (kind == HardwareKind::Pull && h.kind == HardwareKind::Knob)
            }) {
                ui.selectable_value(id, h.id.clone(), &h.name);
            }
        });
}
fn surface(ui: &mut egui::Ui, key: &str, label: &str, value: &mut Surface) {
    ui.horizontal(|ui| {
        ui.label(label);
        egui::ComboBox::from_id_salt(key)
            .selected_text(surface_name(*value))
            .show_ui(ui, |ui| {
                for s in [
                    Surface::Unfinished,
                    Surface::FinishedCarcass,
                    Surface::PlainPanel,
                    Surface::DecorativePanel,
                ] {
                    ui.selectable_value(value, s, surface_name(s));
                }
            });
    });
}
fn price(
    ui: &mut egui::Ui,
    key: &str,
    cents: &mut Option<i64>,
    unit: &mut PriceUnit,
    quantity: &mut u32,
    currency: &str,
    hardware: bool,
) -> (egui::Response, Vec<(String, egui::Response)>) {
    let mut inputs = vec![];
    ui.label(format!("Currency: {currency}"));
    let mut known = cents.is_some();
    let r = ui.checkbox(&mut known, "Price entered");
    inputs.push((format!("price.{key}.known"), r.clone()));
    if r.changed() {
        *cents = if known { Some(0) } else { None };
    }
    if let Some(v) = cents {
        let mut dollars = *v as f64 / 100.;
        let r = ui.add(
            egui::DragValue::new(&mut dollars)
                .speed(0.1)
                .range(0.0..=1000000.)
                .prefix(format!("{} ", crate::money::symbol(currency))),
        );
        inputs.push((format!("price.{key}.amount"), r.clone()));
        if r.changed() {
            *v = (dollars * 100.).round() as i64;
        }
    }
    if hardware && matches!(*unit, PriceUnit::BoardFoot | PriceUnit::LinearFoot) {
        ui.colored_label(appearance::AMBER_INK,"This saved hardware price uses a wood-length/volume unit. Choose each, pair, set or package; opening this screen does not change it.");
    }
    let chooser = egui::ComboBox::from_id_salt(format!("price.{key}"))
        .selected_text(shopping_view::price_unit(*unit))
        .show_ui(ui, |ui| {
            for p in [
                PriceUnit::Each,
                PriceUnit::Pair,
                PriceUnit::Set,
                PriceUnit::Package,
                PriceUnit::BoardFoot,
                PriceUnit::LinearFoot,
            ] {
                if !hardware || !matches!(p, PriceUnit::BoardFoot | PriceUnit::LinearFoot) {
                    let r = ui.selectable_value(unit, p, shopping_view::price_unit(p));
                    inputs.push((
                        format!(
                            "price.{key}.unit.option.{}",
                            format!("{p:?}").to_lowercase()
                        ),
                        r,
                    ));
                }
            }
        });
    ui.horizontal(|ui| {
        ui.label("Items per selling unit");
        let r = ui.add(egui::DragValue::new(quantity).range(1..=100000));
        inputs.push((format!("price.{key}.quantity"), r));
    });
    (chooser.response, inputs)
}
fn default_sink(width: Length) -> Sink {
    Sink {
        id: new_id("sink"),
        name: "Enter sink model".into(),
        mount: SinkMount::Undermount,
        shape: SinkShape::Rectangular,
        faucet_count: 1,
        faucet_style: FaucetStyle::Compact,
        width: l("30"),
        depth: l("20"),
        bowl_width: None,
        bowl_front_back: None,
        bowl_depth: None,
        minimum_cabinet: None,
        center_x: width / 2,
        center_y: l("12"),
        clearance: l("1/2"),
        source: String::new(),
        installation_verified: false,
        support: None,
        plumbing: vec![],
        apron: None,
    }
}

fn surface_name(surface: Surface) -> &'static str {
    match surface {
        Surface::Unfinished => "Unfinished side",
        Surface::FinishedCarcass => "Finish cabinet side",
        Surface::PlainPanel => "Plain cover panel",
        Surface::DecorativePanel => "Decorative cover panel",
    }
}

// Track actual nesting while rendering, including headers without widget receipts.
// The scoped stack lives only for the synchronous body call; field ancestry is
// retained by DesignerApp even when a section is subsequently collapsed.
fn editor_disclosure_stack() -> egui::Id {
    egui::Id::new("sawdraft.editor_disclosure_stack")
}
struct EditorDisclosure {
    id: egui::Id,
    header: egui::CollapsingHeader,
}
impl EditorDisclosure {
    fn show<R>(
        self,
        ui: &mut egui::Ui,
        body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::CollapsingResponse<R> {
        self.header.show(ui, |ui| {
            let previous = ui.ctx().data_mut(|data| {
                let previous = data
                    .get_temp::<Vec<egui::Id>>(editor_disclosure_stack())
                    .unwrap_or_default();
                let mut ancestors = previous.clone();
                ancestors.push(self.id);
                data.insert_temp(editor_disclosure_stack(), ancestors);
                previous
            });
            let result = body(ui);
            ui.ctx()
                .data_mut(|data| data.insert_temp(editor_disclosure_stack(), previous));
            result
        })
    }
}
