//! Native desktop interface. Editable values always change the authoritative project.
mod base_editor;
mod drawer_inspection;
mod input_fields;
mod insert;
mod layout_editor;
mod layout_extras;
mod navigation;
mod shopping;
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
    Plan,
    Elevation,
    Cabinet,
    Cutting,
    Purchases,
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
    pub widget_rects: BTreeMap<String, Rect>,
    view: View,
    part_view: bool,
    dimensions: bool,
    face: u8,
    output_scope: OutputScope,
    output_target: String,
    purchase_basis: shopping::PurchaseBasis,
    detailed_output: bool,
    scope_reports_cache: Option<shopping::ReportCache>,
    project_reports_cache: Option<shopping::ReportCache>,
    snap_enabled: bool,
    layout_band_upper: bool,
    selected_gap: Option<crate::layout::Gap>,
    insert_draft: Option<insert::InsertDraft>,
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
            widget_rects: BTreeMap::new(),
            view: View::Front,
            part_view: false,
            dimensions: true,
            face: 0,
            output_scope: OutputScope::Project,
            output_target,
            purchase_basis: shopping::PurchaseBasis::Standalone,
            detailed_output: false,
            scope_reports_cache: None,
            project_reports_cache: None,
            snap_enabled: true,
            layout_band_upper: false,
            selected_gap: None,
            insert_draft: None,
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
            status: "Start with a room, then add a straight run or island.".into(),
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
            "plan" => self.workspace = Workspace::Plan,
            "elevation" => self.workspace = Workspace::Elevation,
            "cutting" => self.workspace = Workspace::Cutting,
            "costs" => self.workspace = Workspace::Purchases,
            "part" => {
                if let Some(id) = self
                    .session
                    .design
                    .parts
                    .iter()
                    .find(|p| Some(&p.cabinet_id) == self.cabinet_id.as_ref())
                    .map(|p| p.id.clone())
                {
                    self.select(id);
                }
            }
            _ => {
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
        let r = ui.button(label);
        self.remember(key, &r);
        r.clicked()
    }
    fn select(&mut self, id: String) {
        if self.selected != id {
            self.clear_input_drafts();
            self.insert_draft = None;
            if !id.starts_with("gap:") {
                self.selected_gap = None;
            }
        }
        if id.starts_with("gap:") {
            self.insert_draft = None;
            self.buffers.remove("insert.width");
            self.buffers.remove("insert.offset");
            self.field_errors.remove("insert.width");
            self.field_errors.remove("insert.offset");
            let found = self.session.project.rooms.iter().find_map(|room| {
                room.runs.iter().find_map(|run| {
                    let z = if self.layout_band_upper {
                        run.counter_height + run.upper_gap
                    } else {
                        Length::ZERO
                    };
                    let height = if self.layout_band_upper {
                        room.ceiling - z - run.ceiling_allowance
                    } else {
                        run.counter_height
                    };
                    [0, 1]
                        .into_iter()
                        .find_map(|row| {
                            crate::layout::gaps(&self.session.project, &run.id, row, z, height)
                                .into_iter()
                                .find(|g| crate::drawing::gap_id(g) == id)
                        })
                        .map(|gap| (room.id.clone(), run.id.clone(), gap))
                })
            });
            if let Some((room, run, gap)) = found {
                self.room_id = room;
                self.run_id = run;
                self.face = gap.row;
                self.selected_gap = Some(gap);
            }
            self.selected = id;
            self.cabinet_id = None;
            self.show_details = Some(true);
            return;
        }
        self.selected = id.clone();
        if let Some(p) = self.session.design.parts.iter().find(|p| p.id == id) {
            self.room_id = p.room_id.clone();
            self.run_id = p.run_id.clone();
            self.cabinet_id = Some(p.cabinet_id.clone());
            self.workspace = Workspace::Cabinet;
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
                        || cabinet
                            .sections
                            .iter()
                            .any(|s| s.id == id || s.fronts.iter().any(|f| f.id == id))
                        || cabinet.sinks.iter().any(|s| s.id == id)
                    {
                        self.room_id = room.id.clone();
                        self.run_id = run.id.clone();
                        self.cabinet_id = Some(cabinet.id.clone());
                        self.workspace = Workspace::Cabinet;
                        self.view = View::Front;
                        self.part_view = false;
                        self.pan = Vec2::ZERO;
                        self.zoom = 1.;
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
            && !self.advanced_open;
        if editing_enabled
            && !ctx.wants_keyboard_input()
            && self.cabinet_id.as_deref() == Some(self.selected.as_str())
            && ctx.input(|i| i.key_pressed(egui::Key::Delete))
        {
            self.status = "remove-request".into();
        }
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = Color32::from_rgb(246, 247, 245);
        visuals.window_fill = Color32::from_rgb(252, 252, 249);
        visuals.selection.bg_fill = Color32::from_rgb(30, 111, 106);
        visuals.selection.stroke = Stroke::new(1., Color32::WHITE);
        ctx.set_visuals(visuals);
        ctx.style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(7., 7.);
            s.spacing.button_padding = Vec2::new(10., 6.);
        });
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
        self.toolbar(ctx, editing_enabled);
        let mut draft = self.session.project.clone();
        let source_revision = draft.revision;
        self.issues_panel(ctx, editing_enabled);
        let compact = ctx.content_rect().width() < 1200.;
        let house_visible = self.show_house.unwrap_or(!compact);
        let shopping = matches!(self.workspace, Workspace::Purchases | Workspace::Cutting);
        if house_visible {
            egui::SidePanel::left("hierarchy")
                .resizable(true)
                .default_width(235.)
                .width_range(185.0..=370.0)
                .show(ctx, |ui| {
                    if !editing_enabled {
                        ui.disable();
                    }
                    ui.heading("Your house");
                    ui.small("Select a cabinet to inspect its assembly.");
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
                                                        "{} · {} · {}",
                                                        if opening.reserved_space {
                                                            "Reserved space"
                                                        } else {
                                                            "Opening"
                                                        },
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
                            ui.strong("Cabinet presets");
                            ui.small("Rectangular self-built wooden boxes");
                            for (key, label, kind, preset) in [
                                (
                                    "preset.three",
                                    "▤  Three equal drawers",
                                    CabinetKind::Base,
                                    0,
                                ),
                                (
                                    "preset.drawer_doors",
                                    "▥  Drawer above doors",
                                    CabinetKind::Base,
                                    1,
                                ),
                                ("preset.doors", "▥  Doors only", CabinetKind::Base, 2),
                                ("preset.sink", "▱  Sink base", CabinetKind::Sink, 0),
                                ("preset.upper", "▣  Upper cabinet", CabinetKind::Upper, 0),
                                ("preset.tall", "▯  Tall cabinet", CabinetKind::Tall, 0),
                            ] {
                                if self.preset_button(ui, key, label, kind, preset) {
                                    self.add_cabinet(
                                        &mut draft,
                                        kind,
                                        preset,
                                        label
                                            .trim_start_matches(['▤', '▥', '▱', '▣', '▯', ' '])
                                            .trim(),
                                    );
                                }
                            }
                            if self.button(ui, "preset.vanity", "▥ ▤ ▥  Double vanity") {
                                self.add_vanity(&mut draft);
                            }
                            if let Some(id) = self.cabinet_id.clone() {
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
                                        self.select(part.id.clone());
                                    }
                                }
                            }
                        });
                });
        }
        if self.show_details.unwrap_or(!shopping) {
            egui::SidePanel::right("properties")
                .resizable(true)
                .default_width(305.)
                .width_range(245.0..=420.0)
                .show(ctx, |ui| {
                    if !editing_enabled {
                        ui.disable();
                    }
                    ui.heading("Details");
                    ui.small("Inputs are editable. Calculated cuts stay linked to these inputs.");
                    egui::ScrollArea::vertical()
                        .id_salt("properties_scroll")
                        .show(ui, |ui| {
                            self.properties(ui, &mut draft);
                            ui.separator();
                            if self.button(ui, "advanced", "Advanced · source JSON") {
                                self.advanced_text =
                                    serde_json::to_string_pretty(&draft).unwrap_or_default();
                                self.advanced_open = true;
                            }
                        });
                });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if !editing_enabled {
                ui.disable();
            }
            ui.horizontal_wrapped(|ui| {
                for (w, label) in [
                    (Workspace::Plan, "Layout"),
                    (Workspace::Cabinet, "Cabinet"),
                    (Workspace::Purchases, "Shopping & Building"),
                ] {
                    let active = match w {
                        Workspace::Plan => {
                            matches!(self.workspace, Workspace::Plan | Workspace::Elevation)
                        }
                        Workspace::Purchases => {
                            matches!(self.workspace, Workspace::Purchases | Workspace::Cutting)
                        }
                        _ => self.workspace == w,
                    };
                    let r = ui.selectable_label(active, label);
                    self.remember(format!("workspace.{w:?}"), &r);
                    if r.clicked() && !active {
                        self.workspace = if w == Workspace::Plan {
                            Workspace::Elevation
                        } else {
                            w
                        };
                        self.pan = Vec2::ZERO;
                        self.zoom = 1.;
                    }
                }
            });
            ui.separator();
            if matches!(self.workspace, Workspace::Plan | Workspace::Elevation) {
                ui.horizontal(|ui| {
                    for (w, label) in [
                        (Workspace::Plan, "Plan"),
                        (Workspace::Elevation, "Elevation"),
                    ] {
                        let r = ui.selectable_label(self.workspace == w, label);
                        self.remember(format!("workspace.{w:?}"), &r);
                        if r.clicked() {
                            self.workspace = w;
                            self.pan = Vec2::ZERO;
                            self.zoom = 1.;
                        }
                    }
                });
            } else if matches!(self.workspace, Workspace::Purchases | Workspace::Cutting) {
                ui.horizontal(|ui| {
                    for (w, label) in [
                        (Workspace::Purchases, "Shopping list"),
                        (Workspace::Cutting, "Cutting plans"),
                    ] {
                        let r = ui.selectable_label(self.workspace == w, label);
                        self.remember(format!("workspace.{w:?}"), &r);
                        if r.clicked() {
                            self.workspace = w;
                        }
                    }
                });
            }
            match self.workspace {
                Workspace::Cutting => self.cutting(ui),
                Workspace::Purchases => self.purchases(ui),
                _ => self.drawing(ui, &mut draft),
            }
        });
        if source_revision != self.session.project.revision {
            draft.progress = self.session.project.progress.clone();
            draft.build_history = self.session.project.build_history.clone();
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
    fn preset_button(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        kind: CabinetKind,
        preset: u8,
    ) -> bool {
        let name = label
            .trim_start_matches(['▤', '▥', '▱', '▣', '▯', ' '])
            .trim();
        let response = ui.add_sized(
            [ui.available_width(), 43.],
            egui::Button::new(format!("       {name}")),
        );
        self.remember(key, &response);
        let panel = Rect::from_center_size(
            Pos2::new(response.rect.left() + 23., response.rect.center().y),
            Vec2::new(if kind == CabinetKind::Tall { 15. } else { 27. }, 31.),
        );
        let painter = ui.painter();
        let ink = Stroke::new(1., Color32::from_rgb(54, 92, 81));
        painter.rect_filled(panel, 1., Color32::from_rgb(227, 211, 177));
        painter.rect_stroke(panel, 1., ink, egui::StrokeKind::Inside);
        if kind == CabinetKind::Base && preset == 0 {
            for fraction in [1. / 3., 2. / 3.] {
                let y = panel.top() + panel.height() * fraction;
                painter.line_segment(
                    [Pos2::new(panel.left(), y), Pos2::new(panel.right(), y)],
                    ink,
                );
            }
            for fraction in [1. / 6., 0.5, 5. / 6.] {
                let y = panel.top() + panel.height() * fraction;
                painter.line_segment(
                    [
                        Pos2::new(panel.center().x - 3., y),
                        Pos2::new(panel.center().x + 3., y),
                    ],
                    ink,
                );
            }
        } else {
            let top = if (kind == CabinetKind::Base && preset == 1) || kind == CabinetKind::Sink {
                panel.top() + 8.
            } else {
                panel.top()
            };
            if top > panel.top() {
                painter.line_segment(
                    [Pos2::new(panel.left(), top), Pos2::new(panel.right(), top)],
                    ink,
                );
            }
            painter.line_segment(
                [
                    Pos2::new(panel.center().x, top),
                    Pos2::new(panel.center().x, panel.bottom()),
                ],
                ink,
            );
            if kind == CabinetKind::Sink {
                painter.rect_filled(
                    Rect::from_min_size(
                        panel.min + Vec2::new(4., 1.),
                        Vec2::new(panel.width() - 8., 5.),
                    ),
                    2.,
                    Color32::from_rgb(115, 168, 186),
                );
            }
        }
        response.clicked()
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
        self.selected = run.id.clone();
        self.cabinet_id = None;
        room.runs.push(run);
        self.buffers.clear();
    }
    fn add_cabinet(&mut self, project: &mut Project, kind: CabinetKind, preset: u8, name: &str) {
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
            return;
        }
        if !project
            .rooms
            .iter()
            .any(|r| r.runs.iter().any(|run| run.id == self.run_id))
        {
            self.add_run(project, RunKind::Wall);
        }
        let placement_source = project.clone();
        let run = project
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == self.run_id)
            .unwrap();
        let mut cab = Cabinet::preset(kind, name);
        if let Some(profile) = project.profiles.first() {
            cab.profile_id = profile.id.clone();
        }
        // Empty slide/hinge and None handle/pin deliberately inherit persisted project defaults.
        cab.slide_id.clear();
        cab.hinge_id.clear();
        cab.pull_id = None;
        cab.shelf_pin_id = None;
        let z = if kind == CabinetKind::Upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let band_height = if kind == CabinetKind::Upper && run.auto_upper_height {
            placement_source
                .rooms
                .iter()
                .find(|r| r.id == self.room_id)
                .map(|room| run.upper_height(room.ceiling))
                .unwrap_or(cab.height)
        } else {
            cab.height
        };
        let target = if let Some(gap) = self.selected_gap.as_ref().filter(|g| g.run_id == run.id) {
            if (kind == CabinetKind::Upper && gap.z != z)
                || (kind != CabinetKind::Upper && gap.z != Length::ZERO)
                || gap.end - gap.start < cab.width
            {
                self.status="The preset does not fit the selected empty area. Use Add here in Details to adjust its width; no other space was used.".into();
                return;
            }
            Some(gap.clone())
        } else {
            crate::layout::gaps(&placement_source, &run.id, self.face, z, band_height)
                .into_iter()
                .find(|g| g.end - g.start >= cab.width)
        };
        if let Some(gap) = target {
            cab.offset = gap.start;
            cab.row = gap.row;
        } else {
            self.status="No valid gap fits this cabinet. Select a wider gap, edit the run, or use a narrower/custom cabinet.".into();
            return;
        }
        if preset == 1 {
            cab.sections[0].fronts = vec![
                Front::new(FrontKind::Drawer),
                Front::new(FrontKind::DoorPair),
            ];
            cab.sections[0].fronts[0].height = Some(l("6"));
        }
        if preset == 2 {
            cab.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        }
        if kind == CabinetKind::Sink {
            cab.sinks.push(default_sink(cab.width));
        }
        if kind == CabinetKind::Upper {
            if run.auto_upper_height
                && let Some(room) = self
                    .session
                    .project
                    .rooms
                    .iter()
                    .find(|r| r.id == self.room_id)
            {
                let available = run.upper_height(room.ceiling);
                if available > Length::ZERO {
                    cab.height = available;
                } else {
                    self.status =
                        "Upper envelope is not positive; correct the installation references."
                            .into();
                }
            }
            cab.mount_height = run.counter_height + run.upper_gap;
            cab.sections[0].shelves.push(Shelf {
                id: new_id("shelf"),
                kind: ShelfKind::Adjustable,
                elevation: cab.height / 2,
                depth: (cab.depth - l("2")).max(l("1")),
            });
        }
        self.selected = cab.id.clone();
        self.cabinet_id = Some(cab.id.clone());
        run.cabinets.push(cab);
        self.selected_gap = None;
        self.insert_draft = None;
        self.workspace = Workspace::Cabinet;
        self.view = View::Front;
        self.part_view = false;
        self.buffers.clear();
    }
    fn add_vanity(&mut self, project: &mut Project) {
        self.add_cabinet(project, CabinetKind::Sink, 0, "Left basin");
        self.add_cabinet(project, CabinetKind::Base, 0, "Center drawers");
        self.add_cabinet(project, CabinetKind::Sink, 0, "Right basin");
    }
    fn properties(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.gap_properties(ui, project)
            || self.drawer_properties(ui, project)
            || self.layout_properties(ui, project)
        {
            return;
        }
        self.alignment_controls(ui, project);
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
            self.base_properties(ui, project, &id);
            if let Some(cab) = project.cabinet_mut(&id) {
                ui.horizontal(|ui| {
                    ui.strong(&cab.name);
                    if self.button(ui, "cabinet.inspect", "Inspect cabinet") {
                        self.workspace = Workspace::Cabinet;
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
                if cab.above_appliance.is_none() {
                    self.length(ui, "cabinet.offset", "Run position", &mut cab.offset);
                    self.length(
                        ui,
                        "cabinet.mount",
                        "Mount elevation",
                        &mut cab.mount_height,
                    );
                } else {
                    ui.label(format!(
                        "Linked position {} · mounting elevation {}. Use link alignment below.",
                        cab.offset, cab.mount_height
                    ));
                }
                self.length(
                    ui,
                    "cabinet.scribe_left",
                    "Left scribe allowance",
                    &mut cab.scribe_left,
                );
                self.length(
                    ui,
                    "cabinet.scribe_right",
                    "Right scribe allowance",
                    &mut cab.scribe_right,
                );
                ui.checkbox(&mut cab.width_locked, "Keep width fixed when fitting");
                ui.checkbox(&mut cab.height_locked, "Lock cabinet height");
                ui.checkbox(&mut cab.depth_locked, "Lock cabinet depth");
                ui.checkbox(&mut cab.position_locked, "Lock cabinet position");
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
                if !cab.width_locked {
                    self.length(ui, "cabinet.min_width", "Minimum width", &mut cab.min_width);
                    self.length(ui, "cabinet.max_width", "Maximum width", &mut cab.max_width);
                }
                egui::ComboBox::from_id_salt("cabinet_row")
                    .selected_text(format!("Island face {}", cab.row + 1))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut cab.row, 0, "Face 1");
                        ui.selectable_value(&mut cab.row, 1, "Opposing face 2");
                    });
                ui.horizontal(|ui| {
                    if self.button(ui, "cabinet.duplicate", "Duplicate") {
                        /* handled below without borrowing the run */
                        self.status = "duplicate-request".into();
                    }
                    if self.button(ui, "cabinet.earlier", "← Earlier") {
                        self.status = "earlier-request".into();
                    }
                    if self.button(ui, "cabinet.later", "Later →") {
                        self.status = "later-request".into();
                    }
                });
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
                    if let Some(n)=&mut cab.mounting_fasteners{ui.horizontal(|ui|{ui.label("Mounting fasteners");let r=ui.add(egui::DragValue::new(n).range(0..=200));self.remember("cabinet.mounting_quantity",&r);});}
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
                ui.strong("Fronts & interior");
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
                            ui.horizontal(|ui| {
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
                                    ui.horizontal(|ui| {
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
                                        ui.horizontal(|ui| {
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
                                    ui.horizontal(|ui| {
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
                if cab.kind == CabinetKind::Sink || !cab.sinks.is_empty() {
                    ui.separator();
                    ui.strong("Sink & plumbing");
                    if self.button(ui, "sink.add", "+ Basin") {
                        cab.sinks.push(default_sink(cab.width));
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
                        cab.sinks.remove(i);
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
                            let old_width = cab.width;
                            let old_depth = cab.depth;
                            let case_t = self
                                .session
                                .project
                                .material(&p.case_material)
                                .map(|m| m.thickness)
                                .unwrap_or(l("3/4"));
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
                            let centered_x =
                                cab.sinks.len() == 1 && cab.sinks[0].center_x == old_width / 2;
                            let centered_y =
                                cab.sinks.len() == 1 && cab.sinks[0].center_y == old_depth / 2;
                            let required = cab
                                .sinks
                                .iter()
                                .map(|s| {
                                    let clear_width =
                                        s.bowl_width.unwrap() + s.clearance * 2 + p.frame_width * 2;
                                    let positioned_right = if centered_x {
                                        clear_width
                                    } else {
                                        s.center_x
                                            + s.bowl_width.unwrap() / 2
                                            + s.clearance
                                            + case_t
                                    };
                                    s.minimum_cabinet
                                        .unwrap()
                                        .max(clear_width)
                                        .max(positioned_right)
                                })
                                .max()
                                .unwrap_or(cab.width);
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
                            if centered_x {
                                cab.sinks[0].center_x = cab.width / 2;
                            }
                            if centered_y {
                                cab.sinks[0].center_y = (inner_back + cab.depth - frame_t) / 2;
                            }
                            self.status = "sink-proposal-request".into();
                        }
                    }
                }
                ui.separator();
                self.progress_buttons(ui, &id);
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
                        for (i, step) in a.steps.iter().enumerate() {
                            ui.label(format!("{}. {step}", i + 1));
                        }
                    });
                }
                ui.collapsing("Notes", |ui| {
                    ui.text_edit_multiline(&mut cab.notes);
                });
            }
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
                let sink_summary=project.cabinet(&id).map(|(_,_,c)|c.sinks.iter().map(|s|format!("Basin {}: proposed center {} from left / {} from back; clearances {}, manufacturer minimum {}. Auto-centered initial single-basin positions follow the proposed box; custom positions are retained.",s.name,s.center_x.display(),s.center_y.display(),s.clearance.display(),s.minimum_cabinet.map(|v|v.display()).unwrap_or_else(||"unknown".into()))).collect::<Vec<_>>()).unwrap_or_default();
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
                        depth: l("24"),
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
            ui.horizontal(|ui| {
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
                "Fitting allowance",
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
                run.upper_height(ceiling)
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
        ui.horizontal(|ui| {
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
                    "Use inherited default"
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
                        "Use inherited default"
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
        ui.collapsing("Materials · actual thickness", |ui| {
            for m in &mut project.materials {
                ui.group(|ui| {
                    ui.strong(&m.name);
                    ui.label(&m.nominal);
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
                                .range(0.0..=100.0),
                        );
                    });
                });
            }
        });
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
    fn progress_buttons(&mut self, ui: &mut egui::Ui, id: &str) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Physical progress:");
            for state in [BuildState::Planned, BuildState::Cut, BuildState::Assembled] {
                if self.button(ui, &format!("progress.{state:?}"), &format!("{state:?}")) {
                    self.status = match self.session.mark_progress(id, state) {
                        Ok(()) => format!("Recorded {state:?}. Physical-work history is retained."),
                        Err(e) => e,
                    };
                }
            }
        });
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
            }
        }
        self.progress_buttons(ui, &p.id);
        if let Some(record) = self.session.project.progress.get(&p.id) {
            ui.label(format!("Recorded physical state: {:?}", record.state));
            if let Some(old) = &record.original {
                ui.label(format!(
                    "Previously cut: {} × {} × {}",
                    self.dimension(old.width),
                    self.dimension(old.length),
                    self.dimension(old.thickness)
                ));
            }
        }
    }
    fn drawing(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.setup_guidance(ui, project);
        if matches!(self.workspace, Workspace::Plan | Workspace::Elevation) {
            self.layout_tools(ui, project);
        }
        ui.horizontal_wrapped(|ui| {
            if self.workspace == Workspace::Cabinet {
                for (v, label) in [
                    (View::Front, "Front"),
                    (View::Back, "Back"),
                    (View::Left, "Left"),
                    (View::Right, "Right"),
                    (View::Top, "Top"),
                    (View::Bottom, "Bottom"),
                    (View::Section, "Section"),
                ] {
                    let r = ui.selectable_label(self.view == v && !self.part_view, label);
                    self.remember(format!("view.{label}"), &r);
                    if r.clicked() {
                        self.view = v;
                        self.part_view = false;
                        self.zoom = 1.;
                        self.pan = Vec2::ZERO;
                    }
                }
                if self
                    .session
                    .design
                    .parts
                    .iter()
                    .any(|p| p.id == self.selected)
                {
                    ui.selectable_value(&mut self.part_view, true, "Selected part");
                }
            }
            if self.workspace == Workspace::Elevation
                && crate::layout::run(project, &self.run_id)
                    .is_some_and(|(_, r)| r.kind == RunKind::Island)
            {
                ui.selectable_value(&mut self.face, 0, "Face 1");
                ui.selectable_value(&mut self.face, 1, "Opposing face 2");
            }
            ui.checkbox(&mut self.dimensions, "Dimensions");
            if self.button(ui, "drawing.fit", "Fit view") {
                self.zoom = 1.;
                self.pan = Vec2::ZERO;
            }
        });
        if self.workspace == Workspace::Cabinet && self.cabinet_id.is_none() {
            ui.label("Select a cabinet in the project tree, or add a preset.");
            return;
        }
        let scene = match self.workspace {
            Workspace::Plan => drawing::plan_scene_band(
                &self.session.project,
                &self.session.design,
                &self.room_id,
                Some(&self.selected),
                self.dimensions,
                self.layout_band_upper,
            ),
            Workspace::Elevation => drawing::elevation_scene_band(
                &self.session.project,
                &self.session.design,
                &self.run_id,
                self.face,
                Some(&self.selected),
                self.dimensions,
                self.layout_band_upper,
            ),
            _ => {
                if self.part_view {
                    drawing::part_scene(
                        &self.session.project,
                        &self.session.design,
                        &self.selected,
                        self.dimensions,
                    )
                } else {
                    drawing::cabinet_scene(
                        &self.session.project,
                        &self.session.design,
                        self.cabinet_id.as_deref().unwrap_or(""),
                        self.view,
                        Some(&self.selected),
                        self.dimensions,
                    )
                }
            }
        };
        ui.small("Drag to move · Shift: no snap · wheel: zoom · middle-drag: pan");
        self.paint_scene(ui, scene, project);
    }
    fn paint_scene(&mut self, ui: &mut egui::Ui, scene: Scene, project: &mut Project) {
        let scene = scene.present(self.units);
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::new(100., 100.)),
            Sense::click_and_drag(),
        );
        self.remember("drawing.canvas", &response);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6., Color32::from_rgb(235, 239, 235));
        let scale = ((rect.width() - 60.) / scene.width.max(1.) as f32)
            .min((rect.height() - 60.) / scene.height.max(1.) as f32)
            * self.zoom;
        let origin = rect.center()
            - Vec2::new(scene.width as f32, scene.height as f32) * scale / 2.
            + self.pan;
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                self.zoom = (self.zoom * (scroll * 0.002).exp()).clamp(0.15, 12.);
            }
        }
        if response.dragged_by(egui::PointerButton::Middle) {
            self.pan += response.drag_delta();
        }
        let point = |x: f64, y: f64| origin + Vec2::new(x as f32 * scale, y as f32 * scale);
        let mut hits = Vec::new();
        let mut text_bounds: Vec<Rect> = vec![];
        let mut hidden_labels = false;
        for shape in scene.shapes {
            match shape {
                Shape::Rect {
                    x,
                    y,
                    w,
                    h,
                    label,
                    id,
                    fill,
                    stroke,
                } => {
                    let r = Rect::from_min_size(
                        point(x, y),
                        Vec2::new(w as f32 * scale, h as f32 * scale),
                    );
                    painter.rect_filled(r, 1., color(&fill));
                    painter.rect_stroke(
                        r,
                        1.,
                        Stroke::new(
                            if id.as_deref() == Some(&self.selected) {
                                2.5
                            } else {
                                1.
                            },
                            color(&stroke),
                        ),
                        egui::StrokeKind::Inside,
                    );
                    let _ = label; // Shape labels are metadata; explicit Text shapes supply visible annotations.
                    if let Some(id) = id {
                        self.widget_rects
                            .entry(format!("drawing.{id}"))
                            .or_insert(r);
                        hits.push((
                            r,
                            vec![
                                r.left_top(),
                                r.right_top(),
                                r.right_bottom(),
                                r.left_bottom(),
                            ],
                            id,
                        ));
                    }
                }
                Shape::Polygon {
                    points,
                    label,
                    id,
                    fill,
                    stroke,
                } => {
                    let points: Vec<_> = points.into_iter().map(|p| point(p[0], p[1])).collect();
                    let r = Rect::from_points(&points);
                    painter.add(egui::Shape::convex_polygon(
                        points.clone(),
                        color(&fill),
                        Stroke::new(1., color(&stroke)),
                    ));
                    let _ = label; // Number/name text is emitted once by the shared drawing scene.
                    if let Some(id) = id {
                        self.widget_rects
                            .entry(format!("drawing.{id}"))
                            .or_insert(r);
                        hits.push((r, points, id));
                    }
                }
                Shape::Circle {
                    x,
                    y,
                    r,
                    fill,
                    stroke,
                } => {
                    painter.circle(
                        point(x, y),
                        (r as f32 * scale).max(1.5),
                        color(&fill),
                        Stroke::new(1., color(&stroke)),
                    );
                }
                Shape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    stroke,
                } => {
                    painter.line_segment(
                        [point(x1, y1), point(x2, y2)],
                        Stroke::new(1., color(&stroke)),
                    );
                }
                Shape::Text {
                    x,
                    y,
                    text,
                    size: _,
                    ..
                } => {
                    let pos = point(x, y);
                    let available = hits
                        .iter()
                        .rev()
                        .find(|(r, _, _)| r.contains(pos))
                        .map(|(r, _, _)| (r.right() - pos.x - 2.).max(24.))
                        .unwrap_or(rect.right() - pos.x - 4.)
                        .max(24.);
                    let mut job = egui::text::LayoutJob::simple(
                        text,
                        egui::FontId::proportional(11.),
                        Color32::from_rgb(42, 58, 51),
                        available,
                    );
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    job.wrap.overflow_character = Some('…');
                    let galley = painter.layout_job(job);
                    let bounds = Rect::from_min_size(pos, galley.size());
                    if text_bounds
                        .iter()
                        .any(|prior| prior.intersects(bounds.expand(1.)))
                    {
                        hidden_labels = true;
                    } else if rect.intersects(bounds) {
                        painter.galley(pos, galley, Color32::from_rgb(42, 58, 51));
                        text_bounds.push(bounds);
                    }
                }
            }
        }
        if hidden_labels {
            painter.text(
                rect.left_bottom() + Vec2::new(8., -16.),
                egui::Align2::LEFT_TOP,
                "Zoom in for more dimensions",
                egui::FontId::proportional(11.),
                Color32::from_rgb(42, 58, 51),
            );
        }
        if let Some(pos) = response.interact_pointer_pos() {
            let hit = hits
                .iter()
                .rev()
                .find(|(r, points, _)| r.contains(pos) && point_in_polygon(pos, points))
                .map(|(_, _, id)| id.clone());
            if response.clicked()
                && let Some(id) = hit.clone()
            {
                let prior_workspace = self.workspace;
                let cabinet_hit = project.cabinet(&id).is_some();
                self.select(id);
                if cabinet_hit && matches!(prior_workspace, Workspace::Plan | Workspace::Elevation)
                {
                    self.workspace = prior_workspace;
                }
            }
            let drag_cabinet = hit.and_then(|id| {
                project
                    .rooms
                    .iter()
                    .flat_map(|r| &r.runs)
                    .flat_map(|r| &r.cabinets)
                    .find(|c| {
                        c.id == id
                            || c.sections
                                .iter()
                                .any(|s| s.fronts.iter().any(|f| f.id == id))
                    })
                    .map(|c| c.id.clone())
            });
            if response.drag_started()
                && matches!(self.workspace, Workspace::Plan | Workspace::Elevation)
                && let Some(id) = drag_cabinet
                && let Some((_, _, c)) = project.cabinet(&id)
            {
                self.drag_start = Some((
                    id.clone(),
                    c.offset,
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pos),
                ));
                self.selected = id.clone();
                self.cabinet_id = Some(id);
                self.buffers.clear();
            }
            if (response.dragged() || response.drag_stopped())
                && let Some((id, start, pointer_start)) = self.drag_start.clone()
                && let Some((_, run, cabinet)) = project.cabinet(&id)
            {
                let delta = (pos - pointer_start) / scale;
                let angle = (run.rotation as f32).to_radians();
                let row_sign = if cabinet.row == 1 { -1. } else { 1. };
                let inches = if self.workspace == Workspace::Plan {
                    (delta.x * angle.cos() + delta.y * angle.sin()) * row_sign
                } else {
                    delta.x
                };
                let candidate = (start + Length::from_inches(inches as f64)).snap(l("1/8"));
                let (offset, target) = if self.snap_enabled && !ui.input(|i| i.modifiers.shift) {
                    crate::layout::snap_offset(
                        project,
                        &id,
                        candidate,
                        Length::from_inches((8. / scale) as f64),
                    )
                } else {
                    (candidate, None)
                };
                let proposed = crate::layout::move_cabinet(project, &id, offset);
                let valid = proposed.is_ok();
                if let Some(bounds) = self.widget_rects.get(&format!("drawing.{id}")) {
                    let distance = (offset - start).inches() as f32 * scale;
                    let shift = if self.workspace == Workspace::Plan {
                        Vec2::new(angle.cos(), angle.sin()) * distance * row_sign
                    } else {
                        Vec2::new(distance, 0.)
                    };
                    let preview = bounds.translate(shift);
                    let color = if valid {
                        Color32::from_rgb(20, 125, 110)
                    } else {
                        Color32::from_rgb(180, 55, 30)
                    };
                    painter.rect_stroke(
                        preview,
                        0.,
                        Stroke::new(2., color),
                        egui::StrokeKind::Outside,
                    );
                    painter.line_segment(
                        [preview.left_top(), preview.left_bottom()],
                        Stroke::new(2., color),
                    );
                    let label = match &proposed {
                        Err(error) => error.clone(),
                        Ok(_) => format!(
                            "{} · position {} · hold Shift to bypass snapping",
                            target.unwrap_or_else(|| "Move".into()),
                            offset
                        ),
                    };
                    painter.text(
                        rect.left_top() + Vec2::new(10., 10.),
                        egui::Align2::LEFT_TOP,
                        label,
                        egui::FontId::proportional(12.),
                        color,
                    );
                }
                if response.drag_stopped() {
                    self.drag_start = None;
                    match proposed {
                        Ok(next) => *project = next,
                        Err(error) => self.status = error,
                    }
                }
            }
        }
    }
    fn cutting(&mut self, ui: &mut egui::Ui) {
        if self.purchase_basis == shopping::PurchaseBasis::Allocation {
            ui.label("Allocation review has no standalone cutting plan. Use the scope shopping plan to calculate cuts.");
            if self.button(ui, "cutting.standalone", "Show standalone scope plan") {
                self.purchase_basis = shopping::PurchaseBasis::Standalone;
            }
            return;
        }
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let cut = report.cuts;
        ui.heading(format!(
            "Cutting plan · {} · {}",
            self.scope_kind(),
            self.scope_name()
        ));
        ui.label(format!(
            "Revision {} · {} sheet layouts · {} boards",
            self.session.project.revision,
            cut.sheets.len(),
            cut.boards.len()
        ));
        ui.small("Only validated parts are allocated. Straight rip and crosscut instructions follow each stock diagram.");
        egui::ScrollArea::vertical().show(ui, |ui| {
            for issue in &cut.issues {
                ui.colored_label(Color32::from_rgb(163, 69, 25), issue);
            }
            for stock in cut.sheets.iter().chain(&cut.boards) {
                ui.group(|ui| {
                    if self.selected == stock.id {
                        ui.colored_label(Color32::from_rgb(30, 125, 100), "Selected cutting map");
                        ui.scroll_to_cursor(Some(egui::Align::TOP));
                        self.selected.clear();
                    }
                    ui.strong(format!(
                        "{} · {} · {} × {} × {}{}",
                        stock.id,
                        stock.material_id,
                        stock.width,
                        stock.length,
                        stock.thickness,
                        if stock.existing {
                            " · already owned"
                        } else {
                            " · purchase"
                        }
                    ));
                    let width = ui.available_width().min(700.);
                    let scale = (width / stock.length.inches() as f32).min(4.);
                    let size = Vec2::new(
                        stock.length.inches() as f32 * scale,
                        stock.width.inches() as f32 * scale,
                    );
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0., Color32::from_rgb(216, 201, 164));
                    for p in &stock.placements {
                        let r = Rect::from_min_size(
                            rect.min + Vec2::new(p.y.inches() as f32, p.x.inches() as f32) * scale,
                            Vec2::new(p.length.inches() as f32, p.width.inches() as f32) * scale,
                        );
                        let response = ui.interact(
                            r,
                            ui.id().with((&stock.id, &p.part_id, p.instance)),
                            Sense::click(),
                        );
                        self.remember(format!("cutting.{}.{}", stock.id, p.part_id), &response);
                        painter.rect_filled(
                            r.shrink(1.),
                            0.,
                            if self.selected == p.part_id {
                                Color32::from_rgb(108, 179, 166)
                            } else {
                                Color32::from_rgb(241, 229, 200)
                            },
                        );
                        painter.rect_stroke(
                            r,
                            0.,
                            Stroke::new(1., Color32::from_rgb(110, 95, 65)),
                            egui::StrokeKind::Inside,
                        );
                        if r.width() > 40. && r.height() > 16. {
                            painter.text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{}{}", p.part_id, if p.rotated { " ↻" } else { "" }),
                                egui::FontId::proportional(10.),
                                Color32::BLACK,
                            );
                        }
                        if response.clicked() {
                            self.select(p.part_id.clone());
                        }
                    }
                    ui.label(format!("Unused area: {:.1} sq in", stock.waste_area));
                    egui::CollapsingHeader::new("Executable cutting sequence")
                        .id_salt((&stock.id, "sequence"))
                        .show(ui, |ui| {
                            for cut in &stock.cuts {
                                ui.label(format!(
                                    "{}. {:?} at {} · segment {} to {} · kerf {}. {}",
                                    cut.step,
                                    cut.axis,
                                    cut.position.display(),
                                    cut.start.display(),
                                    cut.end.display(),
                                    cut.kerf.display(),
                                    cut.note
                                ));
                                ui.small(format!(
                                    "Parent panel: {} × {}, reference x {}, y {}",
                                    cut.panel.width.display(),
                                    cut.panel.length.display(),
                                    cut.panel.x.display(),
                                    cut.panel.y.display()
                                ));
                            }
                        });
                    egui::CollapsingHeader::new("Reusable leftovers")
                        .id_salt((&stock.id, "leftovers"))
                        .show(ui, |ui| {
                            for remnant in &stock.leftovers {
                                ui.label(format!(
                                    "{} × {} · reference x {}, y {}",
                                    remnant.width.display(),
                                    remnant.length.display(),
                                    remnant.x.display(),
                                    remnant.y.display()
                                ));
                            }
                        });
                });
            }
            ui.collapsing("Excluded / unresolved parts", |ui| {
                for exclusion in &cut.exclusions {
                    let r = ui.button(format!(
                        "{} ×{} — {}",
                        exclusion.part_id, exclusion.quantity, exclusion.reason
                    ));
                    if r.clicked() {
                        self.select(exclusion.part_id.clone());
                    }
                }
            });
        });
    }
    fn purchases(&mut self, ui: &mut egui::Ui) {
        self.shopping_purchases(ui);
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
                            ui.strong(format!("{} · physically {:?}",impact.name,impact.state));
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
                    "Use inherited default"
                } else {
                    id
                }),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(id, String::new(), "Use inherited default");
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
