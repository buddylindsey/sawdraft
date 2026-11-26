//! Native desktop interface. Editable values always change the authoritative project.
mod appearance;
mod appliance_face;
mod appliance_insert;
mod base_editor;
mod bookcase_editor;
mod clearance_editor;
mod crown_editor;
mod cutting_maps;
mod cutting_view;
mod drawer_inspection;
mod elevation_view;
mod input_fields;
mod insert;
mod layout_editor;
mod layout_extras;
mod navigation;
mod planning_controls;
mod progress_view;
mod shopping;
mod shopping_art;
mod shopping_bom;
mod shopping_view;
mod simple_design;
mod workshop_view;
use crate::{
    application::{ChangePreview, Session, fit_run},
    defaults,
    drawing::{self, Scene, Shape, View},
    measure::Length,
    model::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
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
    New,
    Open(PathBuf),
    Quit,
}
/// Public selection and widget rectangles support accessibility and real-input workflow tests.
pub struct DesignerApp {
    pub session: Session,
    pub selected: String,
    pub room_id: String,
    pub run_id: String,
    pub cabinet_id: Option<String>,
    pub workspace: Workspace,
    pub destination: Destination,
    pub workshop_tab: WorkshopTab,
    workshop_cabinet_id: Option<String>,
    workshop_section: String,
    show_checks: bool,
    show_fit_details: bool,
    detail_return: Option<DetailReturn>,
    pub widget_rects: BTreeMap<String, Rect>,
    view: View,
    part_view: bool,
    dimensions: bool,
    elevation_preview: bool,
    face: u8,
    output_scope: OutputScope,
    output_target: String,
    purchase_basis: shopping::PurchaseBasis,
    advanced_shopping: bool,
    shopping_bom_detail: Option<String>,
    shopping_focus_row: Option<String>,
    shopping_catalog_open: bool,
    shopping_review_open: bool,
    detailed_output: bool,
    cutting_tab: cutting_view::Tab,
    cutting_material: String,
    scope_reports_cache: Option<shopping::ReportCache>,
    project_reports_cache: Option<shopping::ReportCache>,
    snap_enabled: bool,
    layout_band_upper: bool,
    selected_gap: Option<crate::layout::Gap>,
    width_dialog: Option<insert::InsertDraft>,
    wall_dialog: Option<simple_design::WallDraft>,
    appliance_dialog: Option<appliance_insert::ApplianceDraft>,
    show_countertop_options: bool,
    walnut_texture: Option<egui::TextureHandle>,
    shopping_texture: Option<egui::TextureHandle>,
    appearance_initialized: bool,
    layout_gaps: Vec<crate::layout::Gap>,
    alignment_target: String,
    buffers: BTreeMap<String, String>,
    units: crate::measure::DisplayUnits,
    field_errors: BTreeMap<String, String>,
    dirty_fields: std::collections::BTreeSet<String>,
    field_attempts: BTreeMap<String, (String, String)>,
    input_entity: String,
    input_revision: u64,
    show_house: Option<bool>,
    show_details: Option<bool>,
    pending: Option<ChangePreview>,
    save_requested: Option<bool>,
    pending_recovery: bool,
    replace: Option<ReplaceAction>,
    allow_close: bool,
    import_open: bool,
    import_text: String,
    advanced_open: bool,
    advanced_text: String,
    status: String,
    zoom: f32,
    pan: Vec2,
    drag_start: Option<(String, Length, Pos2)>,
    last_recovery: Instant,
    recovery: Option<Project>,
}
impl DesignerApp {
    pub fn new(project: Project, path: Option<PathBuf>) -> Self {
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
        let mut session = Session::new(project);
        session.path = path.clone();
        let recovery_base = path.clone().unwrap_or_else(|| {
            std::env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
                .unwrap_or_else(std::env::temp_dir)
                .join("cabinet-designer/unsaved.cabinet.json")
        });
        let recovery = crate::persistence::read_recovery(&recovery_base)
            .ok()
            .flatten();
        Self {
            session,
            selected: room_id.clone(),
            room_id,
            run_id,
            cabinet_id: None,
            workspace: Workspace::Elevation,
            destination: Destination::Design,
            workshop_tab: WorkshopTab::Assembly,
            workshop_cabinet_id: None,
            workshop_section: "Carcass".into(),
            show_checks: false,
            show_fit_details: false,
            detail_return: None,
            widget_rects: BTreeMap::new(),
            view: View::Front,
            part_view: false,
            dimensions: true,
            elevation_preview: false,
            face: 0,
            output_scope: OutputScope::Project,
            output_target,
            purchase_basis: shopping::PurchaseBasis::Standalone,
            advanced_shopping: false,
            shopping_bom_detail: None,
            shopping_focus_row: None,
            shopping_catalog_open: false,
            shopping_review_open: false,
            detailed_output: false,
            cutting_tab: cutting_view::Tab::Blanks,
            cutting_material: String::new(),
            scope_reports_cache: None,
            project_reports_cache: None,
            snap_enabled: true,
            layout_band_upper: false,
            selected_gap: None,
            width_dialog: None,
            wall_dialog: None,
            appliance_dialog: None,
            show_countertop_options: false,
            walnut_texture: None,
            shopping_texture: None,
            appearance_initialized: false,
            layout_gaps: vec![],
            alignment_target: String::new(),
            buffers: BTreeMap::new(),
            units: crate::measure::DisplayUnits::Inches,
            field_errors: BTreeMap::new(),
            dirty_fields: std::collections::BTreeSet::new(),
            field_attempts: BTreeMap::new(),
            input_entity,
            input_revision,
            show_house: None,
            show_details: None,
            pending: None,
            save_requested: None,
            pending_recovery: false,
            replace: None,
            allow_close: false,
            import_open: false,
            import_text: String::new(),
            advanced_open: false,
            advanced_text: String::new(),
            status: String::new(),
            zoom: 1.,
            pan: Vec2::ZERO,
            drag_start: None,
            last_recovery: Instant::now(),
            recovery,
        }
    }
    /// Select a representative real object for native screenshot verification.
    pub fn set_view_for_capture(&mut self, name: &str) {
        let id = self
            .session
            .project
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
                    .design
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
        self.widget_rects.insert(key.into(), response.rect);
    }
    fn button(&mut self, ui: &mut egui::Ui, key: &str, label: &str) -> bool {
        let primary = matches!(key, "save" | "design.add" | "insert.add" | "wall.add");
        let destructive = key.contains("delete") || key.ends_with("remove");
        let duplicate = key == "cabinet.duplicate";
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
        if matches!(key, "cabinet.delete" | "cabinet.duplicate") {
            button = button.min_size(Vec2::new(112., 40.));
        }
        let response = ui.add(button);
        self.remember(key, &response);
        response.clicked()
    }
    fn select(&mut self, id: String) {
        if self.selected != id {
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
            let found = self.session.project.rooms.iter().find_map(|room| {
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
                                crate::layout::gaps(&self.session.project, &run.id, row, z, height)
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
            let project = self.session.project.clone();
            self.begin_add(&project);
            return;
        }
        self.selected = id.clone();
        self.show_details = Some(true);
        if id == self.session.project.id {
            self.cabinet_id = None;
            return;
        }
        if let Some(p) = self.session.design.parts.iter().find(|p| p.id == id) {
            self.room_id = p.room_id.clone();
            self.run_id = p.run_id.clone();
            self.cabinet_id = Some(p.cabinet_id.clone());
            self.part_view = true;
            return;
        }
        for room in &self.session.project.rooms {
            if room.id == id {
                self.room_id = id;
                self.cabinet_id = None;
                self.run_id = room.runs.first().map(|r| r.id.clone()).unwrap_or_default();
                return;
            }
            if room.obstacles.iter().any(|o| o.id == id) {
                self.room_id = room.id.clone();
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
        let preview = self.session.preview_project(project);
        if always || !preview.impacts.is_empty() {
            self.pending = Some(preview);
            self.buffers.clear();
            self.dirty_fields.clear();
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
    fn save(&mut self, as_new: bool) -> bool {
        let result = if as_new || self.session.path.is_none() {
            match rfd::FileDialog::new()
                .add_filter("Cabinet project", &["json"])
                .set_file_name("House.cabinet.json")
                .save_file()
            {
                Some(path) => self.session.save_as(&path),
                None => return false,
            }
        } else {
            self.session.save()
        };
        match result {
            Ok(()) => {
                self.status = if self.dirty_fields.is_empty() && self.field_errors.is_empty() {
                    "Project saved; previous deliberate save kept as a backup.".into()
                } else {
                    "Accepted design saved; unapplied or rejected field text is not included."
                        .into()
                };
                true
            }
            Err(e) => {
                self.status = e;
                false
            }
        }
    }
    fn request_replace(&mut self, action: ReplaceAction) {
        if self.session.dirty {
            self.replace = Some(action);
        } else {
            self.perform_replace(action);
        }
    }
    fn perform_replace(&mut self, action: ReplaceAction) {
        match action {
            ReplaceAction::Quit => {
                self.allow_close = true;
            }
            ReplaceAction::New => {
                *self = Self::new(defaults::empty_project(), None);
            }
            ReplaceAction::Open(path) => match crate::persistence::load_project(&path) {
                Ok(project) => {
                    *self = Self::new(project, Some(path));
                    self.status = "Opened saved project.".into();
                }
                Err(e) => self.status = e,
            },
        }
    }
    /// Render one egui frame. Tests call this through Context::run with real pointer/key events.
    pub fn show(&mut self, ctx: &egui::Context) {
        if self.width_dialog.is_none()
            && self
                .cabinet_id
                .as_ref()
                .is_some_and(|id| self.session.project.cabinet(id).is_none())
        {
            let target = if crate::layout::run(&self.session.project, &self.run_id).is_some() {
                self.run_id.clone()
            } else {
                self.session
                    .project
                    .rooms
                    .first()
                    .map(|r| r.id.clone())
                    .unwrap_or_else(|| self.session.project.id.clone())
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
                let rgba = image.to_rgba8();
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                self.walnut_texture =
                    Some(ctx.load_texture("walnut", color, egui::TextureOptions::LINEAR_REPEAT));
            }
        }
        self.widget_rects.clear();
        self.field_attempts.clear();
        if self.input_entity != self.selected {
            self.clear_input_drafts();
            self.input_entity = self.selected.clone();
        } else if self.input_revision != self.session.project.revision {
            self.buffers.clear();
            self.dirty_fields.clear();
        }
        self.input_revision = self.session.project.revision;
        ctx.request_repaint_after(Duration::from_secs(1));
        let editing_enabled = self.pending.is_none()
            && self.replace.is_none()
            && self.recovery.is_none()
            && !self.import_open
            && !self.advanced_open
            && self.width_dialog.is_none()
            && self.wall_dialog.is_none()
            && self.appliance_dialog.is_none();
        let keyboard_remove = editing_enabled
            && self.destination == Destination::Design
            && !self.clean_elevation_preview()
            && !ctx.wants_keyboard_input()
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
        if editing_enabled && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save_requested = Some(false);
        }
        if editing_enabled && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) {
            self.session.undo();
            self.clear_input_drafts();
        }
        if editing_enabled && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y)) {
            self.session.redo();
            self.clear_input_drafts();
        }
        let mut draft = self.session.project.clone();
        let source_revision = draft.revision;
        if keyboard_remove {
            self.remove_selected_cabinet(&mut draft);
        }
        self.toolbar(ctx, editing_enabled, &mut draft);
        if (self.destination != Destination::Shopping || self.detail_return.is_some())
            && (self.destination != Destination::Plans || self.detail_return.is_some())
            && (self.destination != Destination::Design || self.show_checks)
            && !self.clean_elevation_preview()
        {
            self.issues_panel(ctx, editing_enabled);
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
                    if !editing_enabled {
                        ui.disable();
                    }
                    ui.heading("Rooms & runs");
                    ui.small("Choose where you are designing.");
                    if self.button(ui, "project.settings", "Project · materials & prices") {
                        self.selected = draft.id.clone();
                        self.cabinet_id = None;
                        self.buffers.clear();
                    }
                    if self.button(ui, "add_room", "+ Room") {
                        let room = Room::new("New room");
                        self.room_id = room.id.clone();
                        self.selected = room.id.clone();
                        draft.rooms.push(room);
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
                                if self.button(ui, "add_run", "+ Straight run") {
                                    self.add_run(&mut draft, RunKind::Wall);
                                }
                                if self.button(ui, "add_island", "+ Island") {
                                    self.add_run(&mut draft, RunKind::Island);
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
                                    .design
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
                    if !editing_enabled {
                        ui.disable();
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(
                                if self
                                    .cabinet_id
                                    .as_deref()
                                    .is_some_and(|id| crate::bookcase::group(&draft, id).is_some())
                                {
                                    "BOOKCASE DETAILS"
                                } else if self.cabinet_id.is_some() {
                                    "CABINET DETAILS"
                                } else {
                                    "DETAILS"
                                },
                            )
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
                    if self.destination == Destination::Design
                        && self.detail_return.is_none()
                        && self.cabinet_id.is_some()
                    {
                        egui::TopBottomPanel::bottom("selected_cabinet_actions")
                            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 10)))
                            .show_inside(ui, |ui| self.simple_cabinet_actions(ui, &mut draft));
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("properties_scroll")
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
            if !editing_enabled {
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
                        && let Some((_, _, c)) = self.session.project.cabinet(id)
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
        if self.status == "add-room-request" {
            let room = Room::new("New room");
            self.room_id = room.id.clone();
            self.selected = room.id.clone();
            self.cabinet_id = None;
            self.run_id.clear();
            draft.rooms.push(room);
            self.show_details = Some(true);
            self.status.clear();
        } else if self.status == "add-run-request" || self.status == "add-island-request" {
            let kind = if self.status == "add-island-request" {
                RunKind::Island
            } else {
                RunKind::Wall
            };
            self.add_run(&mut draft, kind);
            self.show_details = Some(true);
            self.status.clear();
        }
        self.cabinet_width_dialog(ctx, &mut draft);
        self.appliance_dialog(ctx, &mut draft);
        self.wall_opening_dialog(ctx, &mut draft);
        if !self.clean_elevation_preview() {
            self.countertop_dialog(ctx, &mut draft);
        }
        if source_revision != self.session.project.revision {
            draft.progress = self.session.project.progress.clone();
            draft.build_history = self.session.project.build_history.clone();
            draft.material_records = self.session.project.material_records.clone();
            draft.workshop_handoff = self.session.project.workshop_handoff.clone();
            draft.revision = self.session.project.revision;
        }
        if draft != self.session.project && self.pending.is_none() {
            self.proposal(draft, false);
        }
        self.dialogs(ctx);
        if let Some(as_new) = self.save_requested.take() {
            if self.pending.is_none() {
                self.save(as_new);
            } else {
                self.status = "Review or cancel the proposed change before saving.".into();
            }
        }
        if self.last_recovery.elapsed() > Duration::from_secs(30) && self.session.dirty {
            if let Err(e) = self.session.save_recovery() {
                self.status = format!("Recovery write failed: {e}");
            }
            self.last_recovery = Instant::now();
        }
        if self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn inspector_contents(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.widget_rects
            .insert("details.viewport".into(), ui.clip_rect());
        if let Some(parent) = self.cabinet_id.clone()
            && self.selected != parent
        {
            let name = project
                .cabinet(&parent)
                .map(|(_, _, c)| c.name.clone())
                .unwrap_or_else(|| "Cabinet".into());
            if self.button(ui, "details.parent", &format!("← {name}")) {
                self.select(parent);
                self.part_view = false;
            }
        }
        self.properties(ui, project);
        self.operating_clearance_editor(ui, project);
        ui.separator();
        if self.button(ui, "advanced", "Source specification…") {
            self.advanced_text = serde_json::to_string_pretty(project).unwrap_or_default();
            self.advanced_open = true;
        }
    }
    fn add_run(&mut self, project: &mut Project, kind: RunKind) {
        if project.rooms.is_empty() {
            let room = Room::new("New room");
            self.room_id = room.id.clone();
            project.rooms.push(room);
        }
        let idx = project
            .rooms
            .iter()
            .position(|r| r.id == self.room_id)
            .unwrap_or(0);
        let room = &mut project.rooms[idx];
        let run = Run::new(
            if kind == RunKind::Island {
                "Island"
            } else {
                "Straight run"
            },
            kind,
        );
        self.run_id = run.id.clone();
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
        self.selected = run.id.clone();
        self.cabinet_id = None;
        room.runs.push(run);
        self.buffers.clear();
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
                self.session.project.revision,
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
            .design
            .parts
            .iter()
            .find(|p| p.id == self.selected)
            .cloned()
        {
            self.part_properties(ui, &part);
            return;
        }
        let cab_id = self.cabinet_id.clone();
        if let Some(id) = cab_id {
            let profiles = project.profiles.clone();
            let hardware = project.hardware.clone();
            let materials = project.materials.clone();
            let upper_auto = project.cabinet(&id).is_some_and(|(_, run, c)| {
                c.kind == CabinetKind::Upper
                    && run.auto_upper_height
                    && c.above_appliance.is_none()
                    && !run
                        .built_ins
                        .iter()
                        .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
            });
            let profile = project
                .cabinet(&id)
                .and_then(|(_, _, c)| project.profile(c))
                .cloned();
            let island = project
                .cabinet(&id)
                .is_some_and(|(_, run, _)| run.kind == RunKind::Island);
            if let Some(cab) = project.cabinet_mut(&id) {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&cab.name);
                    if self.button(ui, "cabinet.duplicate", "Duplicate") {
                        self.status = "duplicate-request".into();
                    }
                    if self.button(ui, "cabinet.inspect", "Inspect cabinet") {
                        self.open_detail(id.clone());
                        self.part_view = false;
                    }
                    if self.button(ui, "cabinet.delete", "Delete cabinet") {
                        self.status = "remove-request".into();
                    }
                });
                let name = ui.text_edit_singleline(&mut cab.name);
                self.remember("cabinet.name", &name);
                self.length(ui, "cabinet.width", "Width", &mut cab.width);
                if upper_auto {
                    ui.small("This upper follows the run's ceiling envelope. Switch to manual height to edit this box.");
                    if self.button(
                        ui,
                        "cabinet.manual_height",
                        "Switch run to manual upper heights",
                    ) {
                        self.status = "manual-upper-request".into();
                    }
                } else if cab
                    .above_appliance
                    .as_ref()
                    .is_some_and(|link| link.auto_height)
                    && !cab.height_locked
                {
                    ui.label(format!("Calculated height: {}. Change the refrigerator link's top reference or disable automatic height below.",cab.height));
                } else {
                    self.length(ui, "cabinet.height", "Installed height", &mut cab.height);
                }
                self.length(ui, "cabinet.depth", "Depth to frame", &mut cab.depth);
                ui.strong("Position");
                if cab.above_appliance.is_none() {
                    self.length(ui, "cabinet.offset", "From run start", &mut cab.offset);
                } else {
                    ui.label(format!("Linked to refrigerator at {}", cab.offset));
                }
                let fitting = ui.collapsing("Fitting & installation", |ui| {
                    if cab.kind == CabinetKind::Upper && cab.above_appliance.is_none() {self.length(ui,"cabinet.mount","Height above floor",&mut cab.mount_height);}
                    self.length(ui,"cabinet.scribe_left","Left scribe allowance",&mut cab.scribe_left);
                    self.length(ui,"cabinet.scribe_right","Right scribe allowance",&mut cab.scribe_right);
                    ui.checkbox(&mut cab.width_locked,"Keep width fixed when fitting");
                    ui.checkbox(&mut cab.height_locked,"Lock cabinet height");
                    ui.checkbox(&mut cab.depth_locked,"Lock cabinet depth");
                    ui.checkbox(&mut cab.position_locked,"Lock cabinet position");
                    if !cab.width_locked {
                        self.length(ui,"cabinet.min_width","Minimum width",&mut cab.min_width);
                        self.length(ui,"cabinet.max_width","Maximum width",&mut cab.max_width);
                    }
                    if island {
                        egui::ComboBox::from_id_salt("cabinet_row").selected_text(format!("Island face {}",cab.row+1)).show_ui(ui,|ui| {
                            ui.selectable_value(&mut cab.row,0,"Face 1");ui.selectable_value(&mut cab.row,1,"Opposing face 2");
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        if self.button(ui,"cabinet.earlier","← Earlier") {self.status="earlier-request".into();}
                        if self.button(ui,"cabinet.later","Later →") {self.status="later-request".into();}
                    });
                if let Some(link) = &mut cab.above_appliance {
                    ui.strong("Refrigerator upper link");
                    ui.horizontal_wrapped(|ui| {
                        for (alignment, label) in [
                            (Alignment::Left, "Left"),
                            (Alignment::Center, "Center"),
                            (Alignment::Right, "Right"),
                        ] {
                            let response =
                                ui.selectable_value(&mut link.alignment, alignment, label);
                            self.remember(format!("fridge.align.{alignment:?}"), &response);
                        }
                    });
                    let response = ui.checkbox(
                        &mut link.auto_height,
                        "Calculate height above clear opening",
                    );
                    self.remember("fridge.auto_height", &response);
                    self.optional_length(
                        ui,
                        "fridge.top_height",
                        "Top alignment elevation (blank = ceiling)",
                        &mut link.top_height,
                    );
                    self.length(
                        ui,
                        "fridge.ceiling_allowance",
                        "Trim / installation allowance below top",
                        &mut link.ceiling_allowance,
                    );
                    ui.small("Linked to a refrigerator opening. Automatic height and alignment follow its clear opening.");
                    if self.button(ui, "cabinet.detach_fridge", "Detach refrigerator link") {
                        cab.above_appliance = None;
                    }
                }
                });
                self.remember("cabinet.fitting", &fitting.header_response);
                ui.strong("Drawers & doors");
                let drawers: Vec<_> = cab
                    .sections
                    .iter()
                    .flat_map(|s| &s.fronts)
                    .filter(|f| f.kind == FrontKind::Drawer)
                    .map(|f| f.id.clone())
                    .collect();
                for (index, front_id) in drawers.iter().enumerate() {
                    if self.button(
                        ui,
                        &format!("cabinet.drawer.{index}"),
                        &format!("Inspect drawer {}", index + 1),
                    ) {
                        self.selected = front_id.clone();
                    }
                }
                let arrangement=ui.collapsing("Edit drawer and door arrangement",|ui| {
                ui.small("Blank height = share the remaining height equally. Box dimensions are separate from the visible front.");
                if self.button(ui, "section.add", "+ Side-by-side section") {
                    cab.sections.push(Section {
                        id: new_id("section"),
                        width: None,
                        fronts: vec![Front::new(FrontKind::DoorPair)],
                        shelves: vec![],
                    });
                }
                let mut remove_section = None;
                for (si, section) in cab.sections.iter_mut().enumerate() {
                    egui::CollapsingHeader::new(format!("Section {}", si + 1))
                        .id_salt(&section.id)
                        .default_open(si == 0)
                        .show(ui, |ui| {
                            self.optional_length(
                                ui,
                                &format!("section.{si}.width"),
                                "Clear section opening",
                                &mut section.width,
                            );
                            if self.button(ui, &format!("section.{si}.select"), "Select section") {
                                self.selected = section.id.clone();
                            }
                            ui.horizontal_wrapped(|ui| {
                                if self.button(ui, &format!("section.{si}.drawer"), "+ Drawer") {
                                    section.fronts.push(Front::new(FrontKind::Drawer));
                                }
                                if self.button(ui, &format!("section.{si}.door"), "+ Doors") {
                                    section.fronts.push(Front::new(FrontKind::DoorPair));
                                }
                            });
                            let mut remove_front = None;
                            for (fi, front) in section.fronts.iter_mut().enumerate() {
                                let prefix = format!("front.{si}.{fi}");
                                ui.group(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong(format!("Front {}", fi + 1));
                                        egui::ComboBox::from_id_salt(&prefix)
                                            .selected_text(format!("{:?}", front.kind))
                                            .show_ui(ui, |ui| {
                                                for kind in [
                                                    FrontKind::Drawer,
                                                    FrontKind::Door,
                                                    FrontKind::DoorPair,
                                                    FrontKind::FalseFront,
                                                    FrontKind::Apron,
                                                    FrontKind::Open,
                                                ] {
                                                    ui.selectable_value(
                                                        &mut front.kind,
                                                        kind,
                                                        format!("{kind:?}"),
                                                    );
                                                }
                                            });
                                        if ui.small_button("×").clicked() {
                                            remove_front = Some(fi);
                                        }
                                    });
                                    let before = front.height;
                                    self.optional_length(
                                        ui,
                                        &format!("{prefix}.height"),
                                        "Lock visible front height",
                                        &mut front.height,
                                    );
                                    if before != front.height && front.height.is_some() {
                                        front.opening_height = None;
                                        self.buffers.remove(&format!("{prefix}.opening_height"));
                                    }
                                    let before = front.opening_height;
                                    self.optional_length(
                                        ui,
                                        &format!("{prefix}.opening_height"),
                                        "Lock clear opening height",
                                        &mut front.opening_height,
                                    );
                                    if before != front.opening_height
                                        && front.opening_height.is_some()
                                    {
                                        front.height = None;
                                        self.buffers.remove(&format!("{prefix}.height"));
                                    }
                                    if front.kind == FrontKind::Drawer {
                                        self.optional_length(
                                            ui,
                                            &format!("{prefix}.box_height"),
                                            "Box height override",
                                            &mut front.drawer_height,
                                        );
                                        self.optional_length(
                                            ui,
                                            &format!("{prefix}.box_depth"),
                                            "Box depth override",
                                            &mut front.drawer_depth,
                                        );
                                    }
                                    if matches!(front.kind, FrontKind::Door | FrontKind::DoorPair) {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label("Hinges per door");
                                            ui.add(
                                                egui::DragValue::new(&mut front.hinges_per_door)
                                                    .range(1..=8),
                                            );
                                        });
                                    }
                                    egui::CollapsingHeader::new("Front hardware override")
                                        .id_salt(format!("{prefix}.hardware_override"))
                                        .show(ui, |ui| {
                                            let mut slide =
                                                front.slide_id.clone().unwrap_or_default();
                                            choose_hardware(
                                                ui,
                                                &format!("{prefix}.slide"),
                                                "Slide",
                                                &mut slide,
                                                &hardware,
                                                HardwareKind::Slide,
                                            );
                                            front.slide_id =
                                                if slide.is_empty() { None } else { Some(slide) };
                                            let mut hinge =
                                                front.hinge_id.clone().unwrap_or_default();
                                            choose_hardware(
                                                ui,
                                                &format!("{prefix}.hinge"),
                                                "Hinge",
                                                &mut hinge,
                                                &hardware,
                                                HardwareKind::Hinge,
                                            );
                                            front.hinge_id =
                                                if hinge.is_empty() { None } else { Some(hinge) };
                                            self.optional_hardware(
                                                ui,
                                                &format!("{prefix}.pull"),
                                                "Front handle override",
                                                &mut front.pull_id,
                                                &hardware,
                                                HardwareKind::Pull,
                                                true,
                                            );
                                        });
                                });
                            }
                            if let Some(i) = remove_front {
                                section.fronts.remove(i);
                            }
                            if self.button(ui, &format!("section.{si}.shelf"), "+ Shelf") {
                                section.shelves.push(Shelf {
                                    id: new_id("shelf"),
                                    kind: ShelfKind::Adjustable,
                                    elevation: l("12"),
                                    depth: (cab.depth - l("2")).max(l("1")),
                                });
                            }
                            let mut remove_shelf = None;
                            for (hi, shelf) in section.shelves.iter_mut().enumerate() {
                                ui.group(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(format!("Shelf {}", hi + 1));
                                        egui::ComboBox::from_id_salt(format!("shelf.{si}.{hi}"))
                                            .selected_text(format!("{:?}", shelf.kind))
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut shelf.kind,
                                                    ShelfKind::Adjustable,
                                                    "Adjustable · pins",
                                                );
                                                ui.selectable_value(
                                                    &mut shelf.kind,
                                                    ShelfKind::Fixed,
                                                    "Fixed · jointed",
                                                );
                                            });
                                        if ui.small_button("×").clicked() {
                                            remove_shelf = Some(hi);
                                        }
                                    });
                                    self.length(
                                        ui,
                                        &format!("shelf.{si}.{hi}.z"),
                                        "Elevation",
                                        &mut shelf.elevation,
                                    );
                                    self.length(
                                        ui,
                                        &format!("shelf.{si}.{hi}.depth"),
                                        "Depth",
                                        &mut shelf.depth,
                                    );
                                });
                            }
                            if let Some(i) = remove_shelf {
                                section.shelves.remove(i);
                            }
                            if self.button(ui, &format!("section.{si}.remove"), "Remove section") {
                                remove_section = Some(si);
                            }
                        });
                }
                if let Some(i) = remove_section {
                    cab.sections.remove(i);
                }
                });
                self.remember("cabinet.arrangement", &arrangement.header_response);
                if cab.kind == CabinetKind::Sink || !cab.sinks.is_empty() {
                    ui.separator();
                    ui.strong("Sink & plumbing");
                    if self.button(ui, "sink.add", "+ Basin") {
                        let sink = cab
                            .sinks
                            .last()
                            .cloned()
                            .unwrap_or_else(|| default_sink(cab.width));
                        crate::planning::add_sink(cab, sink);
                    }
                    let mut propose = false;
                    let mut remove_sink = None;
                    for (i, sink) in cab.sinks.iter_mut().enumerate() {
                        egui::CollapsingHeader::new(format!("Basin {} · {}",i+1,sink.name)).id_salt(&sink.id).default_open(true).show(ui,|ui|{
                            ui.text_edit_singleline(&mut sink.name);
                            egui::ComboBox::from_id_salt(format!("sink.{i}.mount")).selected_text(format!("{:?}",sink.mount)).show_ui(ui,|ui|{for k in [SinkMount::DropIn,SinkMount::Undermount,SinkMount::Apron]{ui.selectable_value(&mut sink.mount,k,format!("{k:?}"));}});
                            self.length(ui,&format!("sink.{i}.width"),"Outside width",&mut sink.width);self.length(ui,&format!("sink.{i}.depth"),"Outside depth",&mut sink.depth);
                            self.optional_length(ui,&format!("sink.{i}.minimum"),"Manufacturer minimum",&mut sink.minimum_cabinet);
                            self.optional_length(ui,&format!("sink.{i}.bowl_width"),"Bowl width",&mut sink.bowl_width);
                            self.optional_length(ui,&format!("sink.{i}.bowl_depth"),"Bowl front to back",&mut sink.bowl_front_back);
                            self.optional_length(ui,&format!("sink.{i}.drop"),"Bowl drop",&mut sink.bowl_depth);
                            self.length(ui,&format!("sink.{i}.center_x"),"Center from left",&mut sink.center_x);
                            self.length(ui,&format!("sink.{i}.center_y"),"Center from back",&mut sink.center_y);
                            self.length(ui,&format!("sink.{i}.clearance"),"Required clearance",&mut sink.clearance);
                            ui.label("Manufacturer installation source");ui.text_edit_singleline(&mut sink.source);
                            ui.checkbox(&mut sink.installation_verified,"Installation data checked");
                            if sink.mount==SinkMount::Apron{
                                let mut defined=sink.apron.is_some();
                                let r=ui.checkbox(&mut defined,"Apron front opening specified");self.remember(format!("sink.{i}.apron.enabled"),&r);
                                if r.changed(){sink.apron=if defined{Some(ApronSpec{opening_width:sink.width,opening_height:l("9"),remove_front_stretcher:false,verified:false})}else{None};}
                                if let Some(apron)=&mut sink.apron{
                                    self.length(ui,&format!("sink.{i}.apron.width"),"Apron opening width",&mut apron.opening_width);
                                    self.length(ui,&format!("sink.{i}.apron.height"),"Apron opening height",&mut apron.opening_height);
                                    ui.checkbox(&mut apron.remove_front_stretcher,"Manufacturer requires front stretcher omission");
                                    ui.checkbox(&mut apron.verified,"Apron opening / support instructions checked");
                                }
                            }
                            let mut support_defined=sink.support.is_some();
                            let r=ui.checkbox(&mut support_defined,"Sink support arrangement specified");self.remember(format!("sink.{i}.support.enabled"),&r);
                            if r.changed(){
                                sink.support=if support_defined{
                                    materials.iter().find(|m|m.kind==MaterialKind::Sheet).map(|m|SinkSupport{material_id:m.id.clone(),width:l("3"),thickness:m.thickness,elevation:l("24"),verified:false,notes:String::new()})
                                }else{None};
                            }
                            if let Some(support)=&mut sink.support{
                                ui.label("Support stock");
                                egui::ComboBox::from_id_salt(format!("sink.{i}.support.material")).selected_text(&support.material_id).show_ui(ui,|ui|{
                                    for material in &materials{if ui.selectable_value(&mut support.material_id,material.id.clone(),&material.name).changed(){support.thickness=material.thickness;}}
                                });
                                self.length(ui,&format!("sink.{i}.support.width"),"Support member width",&mut support.width);
                                self.length(ui,&format!("sink.{i}.support.thickness"),"Actual support thickness",&mut support.thickness);
                                self.length(ui,&format!("sink.{i}.support.elevation"),"Support elevation",&mut support.elevation);
                                ui.label("Mounting / load / installation reference");ui.text_edit_multiline(&mut support.notes);
                                ui.checkbox(&mut support.verified,"Manufacturer-approved support arrangement checked");
                                ui.small("This records supplied construction instructions; it does not certify a load rating.");
                            }
                            ui.small("Outside width alone does not establish cabinet fit. Enter the manufacturer's minimum and actual bowl envelope.");
                            if self.button(ui,&format!("sink.{i}.plumbing"),"+ Plumbing reservation"){sink.plumbing.push(Zone{name:"Drain / supply".into(),x:l("12"),y:l("0"),z:l("0"),width:l("8"),depth:l("12"),height:l("24")});}
                            for (zi,z) in sink.plumbing.iter_mut().enumerate(){
                                ui.collapsing(format!("Plumbing zone {}",zi+1),|ui|{
                                    ui.text_edit_singleline(&mut z.name);
                                    for (label,v) in [("x",&mut z.x),("y",&mut z.y),("z",&mut z.z),("Width",&mut z.width),("Depth",&mut z.depth),("Height",&mut z.height)]{self.length(ui,&format!("sink.{i}.zone.{zi}.{label}"),label,v);}
                                });
                            }
                            if self.button(ui,&format!("sink.{i}.remove"),"Remove basin"){remove_sink=Some(i);}
                        });
                    }
                    if let Some(i) = remove_sink {
                        let id = cab.sinks[i].id.clone();
                        crate::planning::remove_sink(cab, &id);
                    }
                    if self.button(ui, "sink.propose", "Preview cabinet size for sinks") {
                        propose = true;
                    }
                    if propose {
                        if cab.sinks.iter().any(|s| {
                            s.minimum_cabinet.is_none()
                                || s.bowl_width.is_none()
                                || s.bowl_front_back.is_none()
                                || s.bowl_depth.is_none()
                        }) {
                            self.status="Enter manufacturer minimum and bowl width, front-to-back and drop before requesting a sink proposal.".into();
                        } else if let Some(p) = &profile {
                            let before_sizing = cab.clone();
                            let old_depth = cab.depth;
                            let back_t = self
                                .session
                                .project
                                .material(&p.back_material)
                                .map(|m| m.thickness)
                                .unwrap_or(l("1/4"));
                            let frame_t = self
                                .session
                                .project
                                .material(&p.frame_material)
                                .map(|m| m.thickness)
                                .unwrap_or(l("3/4"));
                            let inner_back = p.back_setback + back_t;
                            let centered_y =
                                cab.sinks.len() == 1 && cab.sinks[0].center_y == old_depth / 2;
                            let required =
                                crate::planning::sink_cabinet_width(&self.session.project, cab);
                            cab.width = cab.width.max(required);
                            let depth = cab
                                .sinks
                                .iter()
                                .map(|s| {
                                    let clear_depth = inner_back
                                        + s.bowl_front_back.unwrap()
                                        + s.clearance * 2
                                        + frame_t;
                                    let positioned_front = if centered_y {
                                        clear_depth
                                    } else {
                                        s.center_y
                                            + s.bowl_front_back.unwrap() / 2
                                            + s.clearance
                                            + frame_t
                                    };
                                    clear_depth.max(positioned_front)
                                })
                                .max()
                                .unwrap_or(cab.depth);
                            cab.depth = cab.depth.max(depth);
                            crate::planning::sync_sink_positions(cab, &before_sizing);
                            if centered_y {
                                cab.sinks[0].center_y = (inner_back + cab.depth - frame_t) / 2;
                            }
                            self.status = "sink-proposal-request".into();
                        }
                    }
                }
                ui.separator();
                let construction=ui.collapsing("Construction & hardware", |ui| {
                    egui::ComboBox::from_id_salt("profile")
                        .selected_text(&cab.profile_id)
                        .show_ui(ui, |ui| {
                            for p in &profiles {
                                ui.selectable_value(&mut cab.profile_id, p.id.clone(), &p.name);
                            }
                        });
                    choose_hardware(
                        ui,
                        "slide",
                        "Drawer slide",
                        &mut cab.slide_id,
                        &hardware,
                        HardwareKind::Slide,
                    );
                    choose_hardware(
                        ui,
                        "hinge",
                        "Door hinge",
                        &mut cab.hinge_id,
                        &hardware,
                        HardwareKind::Hinge,
                    );
                    self.optional_hardware(ui,"cabinet.pull","Front handle",&mut cab.pull_id,&hardware,HardwareKind::Pull,true);
                    self.optional_hardware(ui,"cabinet.shelf_pin","Shelf support product",&mut cab.shelf_pin_id,&hardware,HardwareKind::ShelfPin,true);
                    let mut supplied=cab.mounting_fasteners.is_some();
                    let r=ui.checkbox(&mut supplied,"Mounting fastener quantity supplied");self.remember("cabinet.mounting_supplied",&r);
                    if r.changed(){cab.mounting_fasteners=if supplied{Some(4)}else{None};}
                    if let Some(n)=&mut cab.mounting_fasteners{ui.horizontal_wrapped(|ui|{ui.label("Mounting fasteners");let r=ui.add(egui::DragValue::new(n).range(0..=200));self.remember("cabinet.mounting_quantity",&r);});}
                    ui.small("Mounting quantity is site-specific; verify fastener product, substrate and support instructions.");
                    if let Some(p) = &profile {
                        ui.small(format!(
                            "{} · rev {} · {}",
                            p.name,
                            p.revision,
                            if p.verified {
                                "verified parameters"
                            } else {
                                "provisional construction"
                            }
                        ));
                    }

                    if self.button(ui, "profile.override", "Create cabinet profile override")
                        && cab.profile_override.is_none()
                    {
                        cab.profile_override = profile.clone();
                    }
                    if let Some(p) = &mut cab.profile_override {
                        self.length(
                            ui,
                            "override.frame",
                            "Frame member width",
                            &mut p.frame_width,
                        );
                        self.length(ui, "override.overlay", "Front overlay", &mut p.overlay);
                        self.length(ui, "override.gap", "Paired door gap", &mut p.door_gap);
                        self.length(ui,"override.case_inset_left","Left carcass inset",&mut p.case_inset_left);
                        self.length(ui,"override.case_inset_right","Right carcass inset",&mut p.case_inset_right);
                        ui.small("Carcass insets are measured inside the frame envelope; scribe extensions remain separate.");
                        ui.small("All override parameters are available in source JSON.");
                    }
                });
                self.remember("cabinet.construction", &construction.header_response);
                ui.collapsing("Finished surfaces", |ui| {
                    surface(ui, "surface_left", "Left", &mut cab.surfaces.left);
                    surface(ui, "surface_right", "Right", &mut cab.surfaces.right);
                    surface(ui, "surface_back", "Back", &mut cab.surfaces.back);
                });
                ui.separator();
                if self.destination == Destination::Plans {
                    self.progress_buttons(ui, &id);
                }
                if let Some(a) = self
                    .session
                    .design
                    .assemblies
                    .iter()
                    .find(|a| a.cabinet_id == id)
                {
                    ui.strong("Calculated assembly");
                    ui.label(format!(
                        "Carcass {} high · {} deep",
                        a.carcass_height, a.depth
                    ));
                    ui.small("Installed base height includes its separate platform; the carcass excludes it.");
                    ui.collapsing("Assembly sequence", |ui| {
                        for (i, step) in a.steps.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
                            ui.label(format!("{}. {step}", i + 1));
                        }
                    });
                }
                ui.collapsing("Notes", |ui| {
                    ui.text_edit_multiline(&mut cab.notes);
                });
            }
            self.alignment_controls(ui, project);
            self.base_properties(ui, project, &id);
            if self.status == "manual-upper-request" {
                if let Some(run) = project
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .find(|r| r.id == self.run_id)
                {
                    run.auto_upper_height = false;
                }
                self.status="Run upper heights are now manual; Fill upper height reenables automatic sizing.".into();
                self.buffers.clear();
            }
            if self.status == "duplicate-request" {
                if let Some((_, _, c)) = project.cabinet(&id) {
                    let mut c = c.clone();
                    renew_cabinet(&mut c);
                    c.stack_group = None;
                    c.stack_order = 0;
                    c.above_appliance = None;
                    c.name.push_str(" copy");
                    c.offset = c.offset + c.width;
                    self.selected = c.id.clone();
                    self.cabinet_id = Some(c.id.clone());
                    if let Some(run) = project
                        .rooms
                        .iter_mut()
                        .flat_map(|r| &mut r.runs)
                        .find(|r| r.id == self.run_id)
                    {
                        run.cabinets.push(c);
                    }
                }
                self.status = "Cabinet duplicated with new physical identities.".into();
            }
            if self.status == "earlier-request" || self.status == "later-request" {
                let earlier = self.status == "earlier-request";
                if let Some(run) = project
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .find(|r| r.id == self.run_id)
                    && let Some(i) = run.cabinets.iter().position(|c| c.id == id)
                {
                    let row = run.cabinets[i].row;
                    let mount = run.cabinets[i].mount_height;
                    let neighbor = if earlier {
                        (0..i).rev().find(|j| {
                            run.cabinets[*j].row == row && run.cabinets[*j].mount_height == mount
                        })
                    } else {
                        (i + 1..run.cabinets.len()).find(|j| {
                            run.cabinets[*j].row == row && run.cabinets[*j].mount_height == mount
                        })
                    };
                    if let Some(j) = neighbor {
                        let left = i.min(j);
                        let right = i.max(j);
                        let start = run.cabinets[left].offset;
                        run.cabinets.swap(i, j);
                        run.cabinets[left].offset = start;
                        run.cabinets[right].offset = start + run.cabinets[left].width;
                    }
                }
                self.status = "Cabinet order updated. Review fit after reordering.".into();
                self.buffers.clear();
            }
            if self.status == "remove-request" {
                match crate::layout::delete_cabinet(project, &id) {
                    Ok(next) => {
                        *project = next;
                        self.cabinet_id = None;
                        self.selected = self.run_id.clone();
                        self.status =
                            "Cabinet deleted. The gap and neighboring positions are preserved."
                                .into();
                    }
                    Err(error) => self.status = error,
                }
            }
            if self.status == "sink-proposal-request" {
                let sink_summary=project.cabinet(&id).map(|(_,_,c)|c.sinks.iter().map(|s|format!("Basin {}: proposed center {} from left / {} from back; clearances {}, manufacturer minimum {}. Evenly centered sinks follow the proposed width; custom positions are retained.",s.name,s.center_x.display(),s.center_y.display(),s.clearance.display(),s.minimum_cabinet.map(|v|v.display()).unwrap_or_else(||"unknown".into()))).collect::<Vec<_>>()).unwrap_or_default();
                self.proposal(project.clone(), true);
                if let Some(preview) = &mut self.pending {
                    preview.summary.extend(sink_summary);
                }
                self.status="Review proposed sink dimensions, basin positions and remaining fit/support/plumbing issues.".into();
            }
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
            ui.small("Reserve ranges, dishwashers and refrigerators using Add appliance opening in Layout for the selected run. Room obstacles below do not provide refrigerator-upper links.");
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
                ui.collapsing(format!("{} · {:?}", o.name, o.kind), |ui| {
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
        if let Some((ceiling, run)) = project.rooms.iter_mut().find_map(|r| {
            let ceiling = r.ceiling;
            r.runs
                .iter_mut()
                .find(|run| run.id == self.selected)
                .map(|run| (ceiling, run))
        }) {
            ui.strong("Run measurements");
            ui.text_edit_singleline(&mut run.name);
            self.length(ui, "run.length", "Usable length", &mut run.length);
            self.length(ui, "run.x", "Room X", &mut run.x);
            self.length(ui, "run.y", "Room Y", &mut run.y);
            ui.horizontal_wrapped(|ui| {
                ui.label("Rotation");
                ui.add(
                    egui::DragValue::new(&mut run.rotation)
                        .speed(90.)
                        .range(0..=270)
                        .suffix("°"),
                );
            });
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
                "Total right-end fitting reserve",
                &mut run.fitting_allowance,
            );
            if run.kind == RunKind::Island {
                self.length(ui, "run.row_gap", "Opposing-row gap", &mut run.row_gap);
                ui.small("Assign cabinets to face 1 or face 2 in their properties.");
                if self.button(ui, "run.opposing", "Add opposing storage row") {
                    let mut row: Vec<_> = run
                        .cabinets
                        .iter()
                        .filter(|c| c.row == 0 && c.kind != CabinetKind::Upper)
                        .cloned()
                        .collect();
                    for c in &mut row {
                        renew_cabinet(c);
                        c.row = 1;
                        c.surfaces.back = Surface::FinishedCarcass;
                    }
                    run.cabinets.extend(row);
                }
            }
            ui.separator();
            ui.strong("Installation references");
            self.length(
                ui,
                "run.counter",
                "Desired finished height",
                &mut run.counter_height,
            );
            self.length(
                ui,
                "run.top",
                "External countertop thickness",
                &mut run.external_top_thickness,
            );
            self.length(ui, "run.upper_gap", "Gap below upper", &mut run.upper_gap);
            self.length(
                ui,
                "run.ceiling_allowance",
                "Ceiling trim / clearance",
                &mut run.ceiling_allowance,
            );
            ui.label(format!(
                "Upper envelope = {} − {} − {} − {} = {}",
                ceiling,
                run.counter_height,
                run.upper_gap,
                run.ceiling_allowance,
                run.upper_height(run.effective_ceiling(ceiling))
            ));
            let automatic = ui.checkbox(
                &mut run.auto_upper_height,
                "Automatically follow ceiling / installation references",
            );
            self.remember("run.auto_upper_height", &automatic);
            if automatic.changed() && run.auto_upper_height {
                self.status = "resize-uppers-request".into();
            }
            if self.button(ui, "run.upper_auto", "Fill upper height from ceiling") {
                run.auto_upper_height = true;
                self.status = "resize-uppers-request".into();
            }
            if self.button(ui, "run.upper_stack", "Split uppers into two stacked boxes") {
                self.status = "split-uppers-request".into();
            }
            ui.small("Automatic sizing treats a stacked column as one envelope. Manual cabinet height edits require switching this run to manual.");
            ui.checkbox(&mut run.platform.enabled, "Default independent kick plates");
            ui.small("Defaults supply bases still using run settings and newly added cabinets. Saved cabinet base settings stay unchanged.");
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
            if self.status == "resize-uppers-request" || self.status == "split-uppers-request" {
                let splitting = self.status == "split-uppers-request";
                let result = if splitting {
                    crate::upper_layout::split_uppers(project, &self.run_id)
                } else {
                    crate::upper_layout::resize_uppers(project, &self.run_id)
                };
                self.status=match result{Ok(())=>if splitting{"Upper columns split. Shelves stay in their correct box; a shelf at the split becomes the new box boundary."}else{"Upper columns follow the available envelope; stack height shares and local shelf positions are preserved."}.into(),Err(e)=>e};
                self.buffers.clear();
            }
            if self.button(ui, "run.fit", "Preview fit to run") {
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
        ui.label("Choose a room, run, cabinet or part in the tree.");
        self.catalog(ui, project);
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
        egui::CollapsingHeader::new("Project hardware defaults").default_open(true).show(ui,|ui|{
            ui.small("Inherited assignments follow these saved project defaults. Explicit cabinet/front overrides stay unchanged.");
            self.optional_hardware(ui,"defaults.slide","Drawer slides",&mut project.hardware_defaults.slide_id,&project.hardware,HardwareKind::Slide,false);
            self.optional_hardware(ui,"defaults.hinge","Door hinges",&mut project.hardware_defaults.hinge_id,&project.hardware,HardwareKind::Hinge,false);
            self.optional_hardware(ui,"defaults.pull","Handles / knobs",&mut project.hardware_defaults.pull_id,&project.hardware,HardwareKind::Pull,false);
            self.optional_hardware(ui,"defaults.shelf_pin","Shelf supports",&mut project.hardware_defaults.shelf_pin_id,&project.hardware,HardwareKind::ShelfPin,false);
        });
        ui.collapsing("Construction defaults",|ui|{
            for profile in &mut project.profiles{
                ui.push_id(&profile.id,|ui|{
                    ui.strong(&profile.name);
                    self.length(ui,&format!("profile.{}.inset_left",profile.id),"Left carcass inset",&mut profile.case_inset_left);
                    self.length(ui,&format!("profile.{}.inset_right",profile.id),"Right carcass inset",&mut profile.case_inset_right);
                    self.length(ui,&format!("profile.{}.frame",profile.id),"Frame member width",&mut profile.frame_width);
                    self.length(ui,&format!("profile.{}.overlay",profile.id),"Front overlay",&mut profile.overlay);
                    ui.small("Changing shared construction parameters recalculates inheriting cabinets and previews effects on started work.");
                });
            }
        });
        let materials=ui.collapsing("Materials · actual thickness", |ui| {
            let effective_offers:BTreeMap<_,_>=project.materials.iter().filter(|m|m.kind==MaterialKind::Hardwood).map(|m|{let offer=project.hardwood_purchasing.get(&m.id).cloned().unwrap_or_else(||HardwoodPurchasing{mode:if project.bulk_hardwood(&m.id).is_some(){HardwoodMode::BulkBoardFeet}else{HardwoodMode::MeasuredBoards},..Default::default()});(m.id.clone(),offer)}).collect();
            for m in &mut project.materials {
                ui.group(|ui| {
                    ui.strong(&m.name);
                    ui.label(&m.nominal);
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
                            if let Some(price)=&mut offer.price_per_board_foot_cents {ui.horizontal(|ui|{ui.label(format!("{} / board ft",project.currency));let mut amount=*price as f64/100.;if ui.add(egui::DragValue::new(&mut amount).speed(0.1).range(0.0..=10_000_000.0).fixed_decimals(2)).changed(){*price=(amount*100.).round() as i64;}});}
                            ui.label("Supplier / price source");ui.text_edit_singleline(&mut offer.supplier);ui.text_edit_singleline(&mut offer.source);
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
        });
        self.remember("project.materials", &materials.header_response);
        ui.collapsing("Stock · prices & existing offcuts", |ui| {
            if self.button(ui, "stock.add", "+ Stock / offcut")
                && let Some(m) = project.materials.first()
            {
                project.stocks.push(Stock {
                    id: new_id("stock"),
                    name: "New stock".into(),
                    material_id: m.id.clone(),
                    kind: StockKind::Sheet,
                    width: l("48"),
                    length: l("96"),
                    available: None,
                    price_cents: None,
                    price_unit: PriceUnit::Each,
                    package_quantity: 1,
                    existing: false,
                    supplier: String::new(),
                    source: String::new(),
                });
            }
            for s in &mut project.stocks {
                ui.group(|ui| {
                    ui.text_edit_singleline(&mut s.name);
                    egui::ComboBox::from_id_salt(format!("stock.{}.material", s.id))
                        .selected_text(&s.material_id)
                        .show_ui(ui, |ui| {
                            for m in &project.materials {
                                ui.selectable_value(&mut s.material_id, m.id.clone(), &m.name);
                            }
                        });
                    egui::ComboBox::from_id_salt(format!("stock.{}.kind", s.id))
                        .selected_text(format!("{:?}", s.kind))
                        .show_ui(ui, |ui| {
                            for k in [StockKind::Sheet, StockKind::Board, StockKind::Offcut] {
                                ui.selectable_value(&mut s.kind, k, format!("{k:?}"));
                            }
                        });
                    self.length(ui, &format!("stock.{}.width", s.id), "Width", &mut s.width);
                    self.length(
                        ui,
                        &format!("stock.{}.length", s.id),
                        "Length",
                        &mut s.length,
                    );
                    ui.checkbox(&mut s.existing, "Already owned / offcut");
                    let mut limited = s.available.is_some();
                    if ui.checkbox(&mut limited, "Limited quantity").changed() {
                        s.available = if limited { Some(1) } else { None };
                    }
                    if let Some(n) = &mut s.available {
                        ui.add(egui::DragValue::new(n).range(0..=10000));
                    }
                    price(
                        ui,
                        &s.id,
                        &mut s.price_cents,
                        &mut s.price_unit,
                        &mut s.package_quantity,
                    );
                });
            }
        });
        ui.collapsing("Hardware · products & package prices",|ui|{
            if self.button(ui,"hardware.add_pin","+ Shelf-support product"){
                project.hardware.push(Hardware{id:new_id("shelf-pin"),name:"New shelf support — enter product".into(),sku:String::new(),kind:HardwareKind::ShelfPin,revision:1,source:String::new(),verified:false,price_cents:None,price_unit:PriceUnit::Each,package_quantity:1,supplier:String::new(),slide:None,hinge:None,accessories:vec![],pin:Some(PinRules{diameter:Length::mm(5,1),depth:Length::mm(8,1),front_offset:l("2"),rear_offset:l("2")})});
            }
            for h in &mut project.hardware{
                ui.push_id(&h.id,|ui|{ui.group(|ui|{
                    ui.text_edit_singleline(&mut h.name);
                    ui.horizontal(|ui|{ui.label("SKU");ui.text_edit_singleline(&mut h.sku);});
                    ui.horizontal(|ui|{ui.label("Revision");ui.add(egui::DragValue::new(&mut h.revision).range(1..=10000));});
                    ui.label("Manufacturer specification / installation source");ui.text_edit_singleline(&mut h.source);
                    ui.checkbox(&mut h.verified,"Manufacturer dimensional rules checked");
                    if h.kind==HardwareKind::ShelfPin{
                        if h.pin.is_none()&&self.button(ui,&format!("pin.{}.add_rules",h.id),"Enter support drilling rules"){h.pin=Some(PinRules{diameter:Length::mm(5,1),depth:Length::mm(8,1),front_offset:l("2"),rear_offset:l("2")});}
                        if let Some(pin)=&mut h.pin{
                            for (field,label,value) in [("diameter","Bore diameter",&mut pin.diameter),("depth","Bore depth",&mut pin.depth),("front_offset","Front-edge offset",&mut pin.front_offset),("rear_offset","Rear-edge offset",&mut pin.rear_offset)]{
                                self.length(ui,&format!("pin.{}.{field}",h.id),label,value);
                            }
                            ui.small("Use the selected support maker's diameter, depth and setbacks. A generic 5 mm name alone does not establish these rules.");
                        }
                    }
                    price(ui,&h.id,&mut h.price_cents,&mut h.price_unit,&mut h.package_quantity);
                    ui.small("Slide/hinge rule parameters and accessories remain available in source JSON.");
                });});
            }
        });
        ui.collapsing("Cutting constraints", |ui| {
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
        });
    }
    pub(super) fn progress_buttons(&mut self, ui: &mut egui::Ui, id: &str) {
        let parts: Vec<_> = self
            .session
            .design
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
            .project
            .cabinet(id)
            .map(|(_, _, c)| c.name.clone())
            .or_else(|| crate::layout::run(&self.session.project, id).map(|(_, r)| r.name.clone()))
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
        ui.heading(&p.name);
        ui.monospace(&p.id);
        ui.label(format!(
            "Assembly step {} · {} piece(s)",
            p.assembly_step, p.quantity
        ));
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
        ui.label(format!("Material: {} · grain {:?}", p.material_id, p.grain));
        ui.label(format!("Reference axes: {:?}", p.axes));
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
            .project
            .cabinet(&p.cabinet_id)
            .map(|(_, _, c)| c.clone());
        if let Some(c) = cabinet {
            if let Some(o) = self.session.design.openings.iter().find(|o| {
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
                    .project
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
                        .project
                        .profile(&c)
                        .and_then(|profile| self.session.project.material(&profile.drawer_material))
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
        if let Some(record) = self.session.project.progress.get(&p.id) {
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
            .set_title("Export selected scope")
            .pick_folder()
        {
            self.status = match self.export_current(&path) {
                Ok(paths) => format!(
                    "Exported {} files for {} · {} to {}.",
                    paths.len(),
                    self.scope_kind(),
                    self.scope_name(),
                    path.display()
                ),
                Err(error) => error,
            };
        }
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new("Review proposed change").collapsible(false).resizable(true).default_width(710.).show(ctx,|ui|{
                let preview=self.pending.as_ref().unwrap();
                ui.label("Inspect the consequences before applying this design.");
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height()*0.65).min(500.)).show(ui,|ui|{
                    for summary in &preview.summary{ui.label(summary);}
                    for impact in &preview.impacts{
                        ui.group(|ui|{
                            let(cut,assembled)=self.session.project.progress.get(&impact.part_id).map_or((0,0),|r|r.quantities(impact.before.quantity));
                            ui.strong(format!("{} · recorded {cut} cut / {assembled} assembled",impact.name));
                            let before=&impact.before;ui.label(format!("Before: {} × {} × {} · {}",before.width,before.length,before.thickness,before.material_id));
                            match &impact.after{Some(after)=>{ui.label(format!("After: {} × {} × {} · {}",after.width,after.length,after.thickness,after.material_id));if before.machining!=after.machining{ui.label("Machining changes — inspect the new part drawing before rework.");}},None=>{ui.label("After: removed from this design.");}}
                            ui.collapsing("Full old/new part details",|ui|{ui.monospace(serde_json::to_string_pretty(&(before,&impact.after)).unwrap_or_default());});
                        });
                    }
                    let mut grouped=std::collections::BTreeMap::new();
                    for issue in &preview.design.issues{
                        let rank=match issue.severity{Severity::Error=>0,Severity::Provisional=>1,Severity::Warning=>2};
                        grouped.entry((rank,navigation::issue_owner_for(&preview.project,&issue.entity_id),issue.message.clone())).or_insert_with(Vec::new).push(issue.entity_id.clone());
                    }
                    for ((rank,id,message),members) in grouped{
                        let count=members.len();
                        let name=preview.project.cabinet(&id).map(|(_,_,c)|c.name.clone()).or_else(||preview.project.rooms.iter().flat_map(|r|&r.runs).flat_map(|r|r.built_ins.iter().map(|g|(&g.id,&g.name)).chain(r.appliance_openings.iter().map(|o|(&o.id,&o.name)))).find(|(key,_)|**key==id).map(|(_,name)|name.clone())).unwrap_or_else(||"Project / run".into());
                        ui.label(format!("{} · {name}: {message}{}",match rank{0=>"Fix",1=>"Verify",_=>"Note"},if count>1{format!(" ({count} occurrences)")}else{String::new()}));
                        if count>1 {egui::CollapsingHeader::new("Affected drawers / parts").id_salt((&id,&message)).show(ui,|ui|{
                            for item in &members {
                                let label=preview.project.rooms.iter().flat_map(|r|&r.runs).flat_map(|r|&r.cabinets).find_map(|c|c.sections.iter().flat_map(|s|&s.fronts).enumerate().find(|(_,f)|&f.id==item).map(|(index,_)|format!("{} · drawer/front {}",c.name,index+1))).unwrap_or_else(||item.clone());ui.label(label);
                            }
                        });}
                    }
                });
                for error in &preview.blocking_errors { ui.colored_label(Color32::RED,error); }
                let valid=self.session.validate_change(preview).is_ok();
                ui.horizontal(|ui|{ui.add_enabled_ui(valid,|ui|{apply=self.button(ui,"preview.apply","Apply proposed change");});cancel=self.button(ui,"preview.cancel","Cancel");});
            });
            if apply && let Some(p) = self.pending.take() {
                if self.pending_recovery {
                    let path = self.session.path.clone();
                    self.session = Session::new(p.project);
                    self.session.path = path;
                    self.session.dirty = true;
                    self.pending_recovery = false;
                    self.room_id = self
                        .session
                        .project
                        .rooms
                        .first()
                        .map(|r| r.id.clone())
                        .unwrap_or_default();
                    self.run_id = self
                        .session
                        .project
                        .rooms
                        .first()
                        .and_then(|r| r.runs.first())
                        .map(|r| r.id.clone())
                        .unwrap_or_default();
                    self.selected = self.room_id.clone();
                    self.cabinet_id = None;
                    self.workspace = Workspace::Elevation;
                    self.status="Recovered snapshot opened with its physical progress/history. Deliberate save is unchanged until you Save.".into();
                } else {
                    self.status = match self.session.apply(p) {
                        Ok(()) => {
                            "Applied. Previous physical dimensions remain in build history.".into()
                        }
                        Err(e) => e,
                    };
                }
                self.clear_input_drafts();
                self.normalize_selection();
            }
            if cancel {
                self.pending = None;
                self.pending_recovery = false;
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
                egui::ScrollArea::vertical().max_height(400.).show(ui,|ui|{let r=ui.add(egui::TextEdit::multiline(&mut self.import_text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(15));self.remember("import.text",&r);});
                if self.button(ui,"import.file","Read JSON file")&& let Some(path)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){match std::fs::read_to_string(path){Ok(s)=>self.import_text=s,Err(e)=>self.status=e.to_string()}}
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
                    Err(e) => self.status = e,
                }
            }
        }
        if self.advanced_open {
            let mut open = true;
            let mut preview = false;
            egui::Window::new("Advanced source inputs · JSON").open(&mut open).resizable(true).default_width(800.).show(ctx,|ui|{
                ui.label("Edit supported design inputs, construction profiles, materials, stock, hardware, prices and reservations. Derived cuts are recalculated.");
                egui::ScrollArea::vertical().max_height(500.).show(ui,|ui|{let r=ui.add(egui::TextEdit::multiline(&mut self.advanced_text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(22));self.remember("advanced.text",&r);});
                preview=self.button(ui,"advanced.preview","Validate & preview changes");
                if let Some(id)=&self.cabinet_id
                    && ui.button("Export selected reusable cabinet JSON").clicked()
                        && let Some(path)=rfd::FileDialog::new().set_file_name("Cabinet.cabinet.json").save_file(){
                            self.status=match crate::persistence::cabinet_document(&self.session.project,id).and_then(|d|serde_json::to_string_pretty(&d).map_err(|e|e.to_string())).and_then(|s|std::fs::write(path,s).map_err(|e|e.to_string())){Ok(())=>"Reusable cabinet exported.".into(),Err(e)=>e};
                        }
            });
            self.advanced_open = open;
            if preview {
                match crate::persistence::parse_project(&self.advanced_text) {
                    Ok(p) => {
                        self.proposal(p, true);
                        self.advanced_open = false;
                    }
                    Err(e) => self.status = e,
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
            if (discard || (save && self.save(false)))
                && let Some(action) = self.replace.take()
            {
                self.perform_replace(action);
            }
        }
        if self.recovery.is_some() {
            let mut recover = false;
            let mut ignore = false;
            egui::Window::new("Recovery available").collapsible(false).show(ctx,|ui|{
                let p=self.recovery.as_ref().unwrap();ui.label(format!("A recovery snapshot exists for {} at revision {}. Your deliberate save will remain intact.",p.name,p.revision));
                ui.horizontal(|ui|{recover=self.button(ui,"recovery.restore","Review recovered design");ignore=self.button(ui,"recovery.ignore","Keep saved version");});
            });
            if recover && let Some(p) = self.recovery.take() {
                self.pending_recovery = true;
                self.proposal(p, true);
            }
            if ignore {
                self.recovery = None;
            }
        }
    }
}
impl eframe::App for DesignerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && self.session.dirty && !self.allow_close
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.replace = Some(ReplaceAction::Quit);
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
            .selected_text(format!("{value:?}"))
            .show_ui(ui, |ui| {
                for s in [
                    Surface::Unfinished,
                    Surface::FinishedCarcass,
                    Surface::PlainPanel,
                    Surface::DecorativePanel,
                ] {
                    ui.selectable_value(value, s, format!("{s:?}"));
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
) {
    let mut known = cents.is_some();
    if ui.checkbox(&mut known, "Price entered").changed() {
        *cents = if known { Some(0) } else { None };
    }
    if let Some(v) = cents {
        let mut dollars = *v as f64 / 100.;
        if ui
            .add(
                egui::DragValue::new(&mut dollars)
                    .speed(0.1)
                    .range(0.0..=1000000.)
                    .prefix("$"),
            )
            .changed()
        {
            *v = (dollars * 100.).round() as i64;
        }
    }
    egui::ComboBox::from_id_salt(format!("price.{key}"))
        .selected_text(format!("{unit:?}"))
        .show_ui(ui, |ui| {
            for p in [
                PriceUnit::Each,
                PriceUnit::Pair,
                PriceUnit::Set,
                PriceUnit::Package,
                PriceUnit::BoardFoot,
                PriceUnit::LinearFoot,
            ] {
                ui.selectable_value(unit, p, format!("{p:?}"));
            }
        });
    ui.horizontal(|ui| {
        ui.label("Items per selling unit");
        ui.add(egui::DragValue::new(quantity).range(1..=100000));
    });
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
fn renew_cabinet(c: &mut Cabinet) {
    if c.square_top_doors {
        c.height_locked = false;
    }
    c.square_top_doors = false;
    c.stack_group = None;
    c.stack_order = 0;
    c.id = new_id("cab");
    for s in &mut c.sections {
        s.id = new_id("section");
        for f in &mut s.fronts {
            f.id = new_id("front");
        }
        for h in &mut s.shelves {
            h.id = new_id("shelf");
        }
    }
    for s in &mut c.sinks {
        s.id = new_id("sink");
    }
}
