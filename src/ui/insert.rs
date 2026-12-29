use super::*;
use crate::layout::{Gap, GapItem};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum InsertChoice {
    ThreeDrawers,
    OneDrawer,
    TwoDrawers,
    StackedUpperWood,
    StackedUpperGlass,
    DrawerDoors,
    Doors,
    Sink,
    Upper,
    MicrowaveUpper,
    Tall,
    FullHeight,
    Range,
    Dishwasher,
    Washer,
    Dryer,
    RangeHood,
    Cooktop,
    WallOven,
    Microwave,
    CustomAppliance,
    IceMachine,
    Refrigerator,
    Freezer,
    WineCooler,
    UndercounterFridge,
    UndercounterAppliance,
    Bookcase,
    Reserved,
}
impl InsertChoice {
    fn label(self) -> &'static str {
        match self {
            Self::ThreeDrawers => "Three-drawer cabinet",
            Self::OneDrawer => "One-drawer trash pullout",
            Self::TwoDrawers => "Two-drawer cabinet",
            Self::StackedUpperWood => "Two-piece upper · wood top",
            Self::StackedUpperGlass => "Two-piece upper · glass top",
            Self::DrawerDoors => "Drawer above doors",
            Self::Doors => "Doors-only cabinet",
            Self::Sink => "Sink cabinet",
            Self::Upper => "Upper cabinet",
            Self::MicrowaveUpper => "Upper with microwave opening",
            Self::Tall => "Tall cabinet",
            Self::FullHeight => "Full-height drawers + doors",
            Self::Range => "Range / stove",
            Self::Dishwasher => "Dishwasher",
            Self::Washer => "Washer",
            Self::Dryer => "Dryer",
            Self::RangeHood => "Range hood / vent",
            Self::Cooktop => "Cooktop",
            Self::WallOven => "Wall oven",
            Self::Microwave => "Microwave",
            Self::CustomAppliance => "Custom appliance",
            Self::IceMachine => "Ice machine",
            Self::Refrigerator => "Refrigerator",
            Self::Freezer => "Upright freezer",
            Self::WineCooler => "Wine / beverage cooler",
            Self::UndercounterFridge => "Undercounter refrigerator",
            Self::UndercounterAppliance => "Undercounter appliance (custom label)",
            Self::Bookcase => "Open bookcase",
            Self::Reserved => "Reserved empty space",
        }
    }
}
#[derive(Clone, PartialEq)]
struct AssemblyKey {
    source: (uuid::Uuid, u64),
    project: Project,
    target: Gap,
    choice: Option<InsertChoice>,
    cabinet: Option<Cabinet>,
    full: crate::full_height::Options,
    base: Option<String>,
    width: Length,
    on_base: bool,
    error: Option<String>,
    draft_revision: u64,
}
#[derive(Clone)]
struct AssemblyCache {
    key: AssemblyKey,
    result: Result<(Project, String), String>,
}
#[derive(Clone)]
pub(super) struct InsertDraft {
    target: Gap,
    revision: u64,
    choice: Option<InsertChoice>,
    item: Option<GapItem>,
    requested_width: Option<Length>,
    just_opened: bool,
    category: usize,
    choices_open: bool,
    target_error: Option<String>,
    bookcase_base: Option<String>,
    bookcase_width: Length,
    bookcase_on_base: bool,
    full_height: crate::full_height::Options,
    assembly_cache: Option<AssemblyCache>,
}
impl InsertDraft {
    pub(super) fn opening_preview(target: Gap, opening: ApplianceOpening, revision: u64) -> Self {
        let bookcase_width = target.end - target.start;
        let bookcase_on_base = target.z > Length::ZERO;
        Self {
            target,
            revision,
            choice: None,
            item: Some(GapItem::opening(opening)),
            requested_width: None,
            just_opened: false,
            category: 0,
            choices_open: false,
            target_error: None,
            bookcase_base: None,
            bookcase_width,
            bookcase_on_base,
            full_height: crate::full_height::Options::default(),
            assembly_cache: None,
        }
    }
    pub(super) fn sized_cabinet(
        target: Gap,
        revision: u64,
        requested_width: Length,
        cabinet: Cabinet,
    ) -> Self {
        let bookcase_on_base = target.z > Length::ZERO;
        Self {
            target,
            revision,
            choice: None,
            item: Some(GapItem::cabinet(cabinet)),
            requested_width: Some(requested_width),
            just_opened: true,
            category: 0,
            choices_open: false,
            target_error: None,
            bookcase_base: None,
            bookcase_width: requested_width,
            bookcase_on_base,
            full_height: crate::full_height::Options::default(),
            assembly_cache: None,
        }
    }
}
pub(super) struct InsertionCache {
    source: (uuid::Uuid, u64),
    input: Project,
    context: Project,
    preview: ChangePreview,
    validation: Result<(), String>,
}
impl DesignerApp {
    /// Audit counter: preparations, not redraws or cache hits.
    pub fn insertion_preparation_count(&self) -> u64 {
        self.insertion_preparations
    }
    pub(super) fn insertion_destination(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        run_id: &str,
        row: u8,
    ) {
        if let Some((room, run)) = crate::layout::run(project, run_id) {
            let r = ui.label(format!(
                "{} / {}{}",
                room.name,
                run.name,
                if run.kind == RunKind::Island {
                    if row == 0 { " · Front" } else { " · Back" }
                } else {
                    ""
                }
            ));
            self.remember("insert.destination", &r);
        }
    }
    pub(super) fn check_insertion(
        &mut self,
        project: Project,
        context: &Project,
    ) -> Result<Project, String> {
        let source = (self.session.instance_id(), self.session.project().revision);
        if !self
            .insertion_cache
            .as_ref()
            .is_some_and(|c| c.source == source && c.input == project && c.context == *context)
        {
            self.insertion_preparations += 1;
            let preview = self.session.preview_project(project.clone());
            let validation = self.session.validate_change(&preview);
            self.insertion_cache = Some(InsertionCache {
                source,
                input: project,
                context: context.clone(),
                preview,
                validation,
            });
        }
        let cache = self.insertion_cache.as_ref().unwrap();
        cache.validation.clone()?;
        let preview = &cache.preview;
        Ok(preview.project().clone())
    }
    pub(super) fn begin_add(&mut self, project: &Project) {
        let Some((room, run)) = crate::layout::run(project, &self.run_id) else {
            self.status = "Add a wall or island before adding cabinets.".into();
            return;
        };
        let z = if self.layout_band_upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let height = if self.layout_band_upper {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        let gaps = crate::layout::gaps(project, &run.id, self.face, z, height);
        let gap = if let Some(selected) = self.selected_gap.clone() {
            if !gaps.contains(&selected) {
                self.status = "The selected space changed. Select an empty area again.".into();
                return;
            }
            selected
        } else if gaps.len() == 1 {
            gaps[0].clone()
        } else {
            self.status = "Click the empty area where you want to add an item.".into();
            return;
        };
        self.clear_insertion_fields();
        let bookcase_width = gap.end - gap.start;
        let bookcase_on_base = gap.z > Length::ZERO;
        self.width_dialog = Some(InsertDraft {
            target: gap,
            revision: self.session.project().revision,
            choice: None,
            item: None,
            requested_width: None,
            just_opened: true,
            category: 0,
            choices_open: false,
            target_error: None,
            bookcase_base: None,
            bookcase_width,
            bookcase_on_base,
            full_height: crate::full_height::Options::default(),
            assembly_cache: None,
        });
    }
    pub(super) fn begin_reserved_space(&mut self, project: &Project) {
        self.begin_add(project);
        if let Some(draft) = &mut self.width_dialog {
            draft.choice = Some(InsertChoice::Reserved);
            draft.item = Some(make_item(project, &draft.target, InsertChoice::Reserved));
        }
    }
    pub(super) fn gap_properties(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        if !self.selected.starts_with("gap:") {
            return false;
        }
        ui.heading("Empty space");
        if let Some(gap) = self.selected_gap.clone() {
            self.insertion_target(ui, project, &gap);
            if self.width_dialog.is_none() && self.button(ui, "layout.add_here", "Add here") {
                self.begin_add(project);
            }
        } else {
            ui.label("This area changed. Select an empty area again.");
        }
        true
    }
    pub(super) fn cabinet_width_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        let Some(mut draft) = self.width_dialog.take() else {
            return;
        };
        let opening = draft.just_opened;
        draft.just_opened = false;
        let mut added = false;
        let mut cancel = false;
        let mut bookcase_candidate: Option<Result<(Project, String), String>> = None;
        let response = egui::Modal::new(egui::Id::new("cabinet_width_dialog")).show(ctx, |ui| {
            // Keep detailed insertion forms compact while Design uses the larger visual hierarchy.
            ui.style_mut().spacing.item_spacing=Vec2::new(8.,8.);
            ui.style_mut().spacing.button_padding=Vec2::new(10.,6.);
            ui.style_mut().spacing.interact_size=Vec2::new(40.,18.);
            ui.style_mut().text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(14.));
            ui.style_mut().text_styles.insert(egui::TextStyle::Button,appearance::bold(ctx,14.));
            ui.style_mut().text_styles.insert(egui::TextStyle::Heading,appearance::bold(ctx,20.));
            ui.style_mut().text_styles.insert(egui::TextStyle::Small,egui::FontId::proportional(12.));
            ui.set_width(470.);
            let height = (ctx.content_rect().height() - 120.)
                .min(if matches!(draft.item, Some(GapItem::Cabinet(_))) {
                    600.
                } else if draft.item.is_some() {
                    660.
                } else {
                    580.
                })
                .max(260.);
            ui.set_height(height);
            ui.heading("Add to this space");
            self.insertion_destination(ui, project, &draft.target.run_id, draft.target.row);
            let mut candidate = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(height - 160.)
                .show(ui, |ui| {
                    self.widget_rects.insert("insert.viewport".into(),input_fields::scroll_viewport(ui));
                    let prior_upper = self.layout_band_upper;
                    let mut band_clicked=false;
                    ui.horizontal(|ui| {
                        let r = ui.selectable_value(
                            &mut self.layout_band_upper,
                            false,
                            "Bases & appliances",
                        );
                        band_clicked|=r.clicked();self.remember("insert.band.lower", &r);
                        let r = ui.selectable_value(&mut self.layout_band_upper, true, "Uppers");
                        band_clicked|=r.clicked();self.remember("insert.band.upper", &r);
                    });
                    if band_clicked && prior_upper==self.layout_band_upper {draft.target_error=None;}
                    if prior_upper != self.layout_band_upper
                        && let Some((room, run)) = crate::layout::run(project, &self.run_id)
                    {
                        let z = if self.layout_band_upper {
                            run.counter_height + run.upper_gap
                        } else {
                            Length::ZERO
                        };
                        let height = if self.layout_band_upper {
                            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
                        } else {
                            run.base_cabinet_height()
                        };
                        let gaps = crate::layout::gaps(project, &run.id, self.face, z, height);
                        if let Some(gap) = gaps
                            .iter()
                            .find(|g| g.start <= draft.target.start && g.end > draft.target.start)
                            // A band switch can move from an empty upper span above an
                            // occupied base. A sole lower gap is unambiguous.
                            .or_else(|| (gaps.len() == 1).then(|| &gaps[0]))
                        {
                            draft.target_error=None;
                            draft.target = gap.clone();
                            draft.category = 0;
                            draft.choice = None;
                            draft.item = None;
                            draft.requested_width = None;
                            self.selected_gap = Some(gap.clone());
                            self.selected = crate::drawing::gap_id(gap);
                            self.clear_insertion_fields();
                        } else {
                            self.layout_band_upper = prior_upper;
                            draft.target_error=Some("No empty space in that band at this location. Choose the original band, or cancel and select another empty area.".into());
                        }
                    }
                    ui.strong(format!("Available space: {}", self.dimension(draft.target.end - draft.target.start)));
                    if let Some((_, run)) = crate::layout::run(project, &draft.target.run_id)
                        && run.fitting_allowance > Length::ZERO {
                        ui.small(format!("Right-end fitting allowance: {} (already excluded from available width).", self.dimension(run.fitting_allowance)));
                    }
                    let fitting = self.editor_disclosure(ui, "Fitting details", "Fitting details", false).show(ui, |ui| self.insertion_target(ui, project, &draft.target));
                    self.remember("insert.fitting", &fitting.header_response);
                    let gaps = crate::layout::gaps(
                        project,
                        &draft.target.run_id,
                        draft.target.row,
                        draft.target.z,
                        draft.target.height,
                    );
                    if gaps.len() > 1 {
                        egui::ComboBox::from_id_salt("insert_target")
                            .selected_text("Change empty area")
                            .show_ui(ui, |ui| {
                                for gap in gaps {
                                    if ui
                                        .button(format!(
                                            "{} wide at {}",
                                            self.dimension(gap.end - gap.start),
                                            self.dimension(gap.start)
                                        ))
                                        .clicked()
                                    {
                                        draft.target_error=None;
                                        draft.target = gap.clone();
                                        draft.choice = None;
                                        draft.item = None;
                                        draft.requested_width = None;
                                        self.selected_gap = Some(gap);
                                        self.clear_insertion_fields();
                                    }
                                }
                            });
                    }
                    let prior = draft.choice;
                    if let Some(choice) = draft.choice {
                        if self.button(ui, "insert.choice", &format!("{} · change", choice.label())) {
                            draft.choices_open = !draft.choices_open;
                        }
                    } else {
                        let heading = ui.strong("Choose what goes here");
                        self.remember("insert.choice", &heading);
                    }
                    if draft.choice.is_none() || draft.choices_open {
                        ui.horizontal_wrapped(|ui| {
                            for (category,label) in [(0,"Cabinets"),(1,"Appliances"),(2,"Other layouts")] {

                                let r=ui.selectable_value(&mut draft.category,category,label);
                                self.remember(format!("insert.category.{category}"),&r);
                            }
                        });
                        let choices: &[InsertChoice]=match (draft.category,draft.target.z==Length::ZERO) {
                            (0,true)=>&[InsertChoice::ThreeDrawers,InsertChoice::TwoDrawers,InsertChoice::OneDrawer,InsertChoice::DrawerDoors,InsertChoice::Doors,InsertChoice::Sink,InsertChoice::Tall,InsertChoice::FullHeight],
                            (0,false)=>&[InsertChoice::Upper,InsertChoice::MicrowaveUpper,InsertChoice::StackedUpperWood,InsertChoice::StackedUpperGlass],
                            (1,true)=>&[InsertChoice::Range,InsertChoice::Dishwasher,InsertChoice::Washer,InsertChoice::Dryer,InsertChoice::Refrigerator,InsertChoice::Freezer,InsertChoice::IceMachine,InsertChoice::WineCooler,InsertChoice::UndercounterFridge,InsertChoice::UndercounterAppliance,InsertChoice::Cooktop,InsertChoice::WallOven,InsertChoice::CustomAppliance],
                            (1,false)=>&[InsertChoice::RangeHood,InsertChoice::Microwave,InsertChoice::CustomAppliance],
                            _=>&[InsertChoice::Bookcase,InsertChoice::Reserved],
                        };
                        self.widget_rects.insert("insert.choices_viewport".into(), input_fields::scroll_viewport(ui));
                        for row in choices.chunks(2) {
                            ui.horizontal(|ui| {
                                for &choice in row {
                                    let r=choice_tile(ui,choice,draft.choice==Some(choice));
                                    self.remember(format!("insert.choice.{choice:?}"),&r);
                                    if r.clicked() {draft.choice=Some(choice); draft.choices_open=false;}
                                }
                            });
                        }
                    }
                    if prior != draft.choice {
                        draft.target_error=None;
                        draft.item = draft
                            .choice
                            .filter(|choice| !matches!(choice, InsertChoice::Bookcase | InsertChoice::FullHeight))
                            .map(|choice| make_item(project, &draft.target, choice));
                        if draft.choice == Some(InsertChoice::Bookcase) {
                            draft.bookcase_width = draft.target.end - draft.target.start;
                            draft.bookcase_base = None;
                        }
                        draft.requested_width = None;
                        if draft.choice == Some(InsertChoice::FullHeight) {
                            draft.full_height = crate::full_height::Options { width: (draft.target.end-draft.target.start).min(l("30")), ..Default::default() };
                        }
                        if let Some(GapItem::Cabinet(c)) = &mut draft.item
                            && let Ok(fit) =
                                crate::layout::fit_cabinet_to_gap(project, &draft.target, c)
                        {
                            if c.width > fit.width {
                                draft.requested_width = Some(c.width);
                                c.width = fit.width;
                            }
                            c.offset = fit.offset;
                        }
                        self.clear_insertion_fields();
                    }
                    if let Some(requested) = draft.requested_width {
                        ui.label(format!(
                            "The {} preset was sized to fit. Adjust the width below.",
                            self.dimension(requested)
                        ));
                    }
                    if draft.choice == Some(InsertChoice::FullHeight) {
                        self.full_height_insert_form(ui, &mut draft.full_height);
                        bookcase_candidate = self.cached_assembly_candidate(project,&mut draft);
                        if let Some(Ok((next,_))) = &bookcase_candidate {
                            self.insertion_preview(ui, next, &draft, true);
                        }
                    } else if draft.choice == Some(InsertChoice::Bookcase) {
                        self.bookcase_insert_form(ui, project, &mut draft);
                        bookcase_candidate = self.cached_assembly_candidate(project,&mut draft);
                        if let Some(Ok((next,_))) = &bookcase_candidate {
                            self.insertion_preview(ui, next, &draft, true);
                        }
                        match &bookcase_candidate {
                            Some(Ok(_)) => { ui.label("Fits here. Adjust shelves and other details after adding."); },
                            Some(Err(_)) => {}, // Placement errors stay beside Add / Cancel.
                            None => { ui.label("Choose a placement to preview the bookcase."); },
                        }
                    }
                    if !matches!(draft.choice, Some(InsertChoice::Bookcase | InsertChoice::FullHeight)) {
                        candidate = self.insertion_form(ui, project, &mut draft);
                        if matches!(draft.choice, Some(InsertChoice::StackedUpperWood | InsertChoice::StackedUpperGlass))
                            && let Some(Ok(next)) = &candidate {
                            self.insertion_preview(ui, next, &draft, true);
                        } else if draft.item.is_some() {
                            self.insertion_preview(ui, project, &draft, false);
                        }
                    }
                    if draft.item.is_none() && draft.category == 2 && (draft.choice.is_none() || draft.choices_open) {
                        ui.strong("Misc elements");
                        ui.horizontal_wrapped(|ui| {
                            for kind in ApplianceKind::MISC {
                                if self.button(ui, &format!("insert.misc.{kind:?}"), kind.label()) {
                                    self.begin_appliance(project, kind);
                                    cancel = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            for (key,label,kind) in [("door","Room door",ObstacleKind::Door),("pass_through","Pass-through doorway",ObstacleKind::PassThrough),("window","Window",ObstacleKind::Window)] {
                                if self.button(ui,&format!("insert.wall.{key}"),label) { self.start_wall_opening(kind); cancel=true; }
                            }
                        });
                    }
                    if draft.item.is_none() && draft.target.z == Length::ZERO && draft.category == 2 && (draft.choice.is_none() || draft.choices_open)
                            && self.button(
                                ui,
                                "preset.vanity",
                                "Double vanity · two sinks & center drawers · 108 in",
                            ) {
                                if draft.revision != self.session.project().revision {
                                    draft.target_error = Some("The design changed. Cancel and reopen Add to this space.".into());
                                } else {
                                    let before = project.clone();
                                    self.selected = crate::drawing::gap_id(&draft.target);
                                    self.selected_gap = Some(draft.target.clone());
                                    self.add_vanity(project);
                                    if *project != before {
                                        match self.check_insertion(project.clone(), &before) {
                                            Ok(next) => {
                                                *project = next;
                                                self.workspace = Workspace::Elevation;
                                                self.show_details = Some(true);
                                                self.status = "Double vanity added: two sink cabinets and center drawers.".into();
                                                added = true;
                                            }
                                            Err(error) => {
                                                *project = before;
                                                self.selected = crate::drawing::gap_id(&draft.target);
                                                self.selected_gap = Some(draft.target.clone());
                                                self.cabinet_id = None;
                                                self.workspace = Workspace::Elevation;
                                                draft.target_error = Some(error);
                                            }
                                        }
                                    } else {
                                        draft.target_error = Some(self.status.clone());
                                    }
                                }
                    }
                });
            ui.separator();
            let failure = if matches!(draft.choice, Some(InsertChoice::Bookcase | InsertChoice::FullHeight)) {
                bookcase_candidate.as_ref().and_then(|r| r.as_ref().err())
            } else { candidate.as_ref().and_then(|r| r.as_ref().err()) };
            let failure = failure.or(draft.target_error.as_ref());
            if let Some(error) = failure {
                let wall = crate::layout::run(project,&draft.target.run_id).map(|(_,r)|r.name.as_str()).unwrap_or("selected wall");
                let r = ui.colored_label(appearance::RED, format!("Not added to {wall}: {error}"));
                self.remember("insert.feedback", &r);

            } else if self.field_errors.keys().any(|key| key.starts_with("insert.") || (key.starts_with("bookcase.insert.") || key.starts_with("full.insert."))) {
                let r = ui.colored_label(appearance::RED, "Correct the highlighted measurement before adding."); self.remember("insert.feedback", &r);
            }
            ui.horizontal(|ui| {
                let has_error = self.field_errors.keys().any(|key|key.starts_with("insert.") || (key.starts_with("bookcase.insert.") || key.starts_with("full.insert.")));
                let ready = if matches!(draft.choice, Some(InsertChoice::Bookcase | InsertChoice::FullHeight)) {
                    bookcase_candidate.as_ref().is_some_and(Result::is_ok)
                } else {
                    candidate.as_ref().is_some_and(Result::is_ok)
                };
                let r=ui.add_enabled(ready && !has_error,
                    egui::Button::new(egui::RichText::new("Add here").color(Color32::WHITE)).fill(appearance::GREEN));
                self.remember("insert.add",&r);
                if r.clicked() && matches!(draft.choice, Some(InsertChoice::Bookcase | InsertChoice::FullHeight)) && let Some(Ok((next,id)))=bookcase_candidate.take() {
                    *project=next;
                    self.cabinet_id=Some(id.clone());self.selected=id;self.selected_gap=None;self.part_view=false;self.show_details=Some(true);
                    self.clear_insertion_fields();added=true;
                    self.status=if draft.choice == Some(InsertChoice::FullHeight) { "Full-height unit added. Edit its drawers and door boxes in Details." } else { "Bookcase added in the selected space." }.into();
                } else if r.clicked() && let Some(Ok(next))=candidate.take() && let Some(item)=&draft.item {
                        self.cabinet_id=match item {GapItem::Cabinet(c)=>Some(c.id.clone()),GapItem::Opening(_)=>None};
                        self.selected=item.id().to_owned();self.selected_gap=None;self.part_view=false;self.show_details=Some(true);
                        self.clear_insertion_fields();*project=next;added=true;
                        self.status="Added in the selected empty space. Select the item to edit its details.".into();
                }
                cancel |= self.button(ui,"insert.cancel","Cancel");
            });
        });
        // A ComboBox closes its popup with a UI close command; that must not close this dialog.
        if !opening && !response.any_popup_open && !egui::Popup::is_any_open(ctx) {
            cancel |= response.backdrop_response.clicked()
                || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        }
        if cancel {
            self.clear_insertion_fields();
            if self.selected.starts_with("gap:") {
                self.selected = self.run_id.clone();
                self.selected_gap = None;
                self.cabinet_id = None;
            }
        }
        if !added && !cancel {
            self.width_dialog = Some(draft);
        }
    }
    pub(super) fn insertion_preview(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        draft: &InsertDraft,
        prepared_assembly: bool,
    ) {
        let Some((room, run)) = crate::layout::run(project, &draft.target.run_id) else {
            return;
        };
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 130.), Sense::hover());
        let painter = ui.painter_at(r);
        painter.rect_filled(r, 5., Color32::from_rgb(233, 238, 233));
        let item = draft.item.as_ref().filter(|_| !prepared_assembly);
        let proposed_top = item
            .map(|item| match item {
                GapItem::Cabinet(c) => {
                    if c.kind == CabinetKind::Upper {
                        c.mount_height + c.height
                    } else {
                        c.height
                    }
                }
                GapItem::Opening(o) => o.mount_height + o.height,
            })
            .unwrap_or(run.effective_ceiling(room.ceiling));
        let top = run
            .cabinets
            .iter()
            .filter(|c| c.row == draft.target.row)
            .map(|c| {
                if c.kind == CabinetKind::Upper {
                    c.mount_height + c.height
                } else {
                    c.height
                }
            })
            .max()
            .unwrap_or(Length::ZERO)
            .max(
                run.appliance_openings
                    .iter()
                    .filter(|o| o.row == draft.target.row)
                    .map(|o| o.mount_height + o.height)
                    .max()
                    .unwrap_or(Length::ZERO),
            )
            .max(proposed_top)
            .max(l("1"));
        let scale = ((r.width() - 30.) / run.length.inches() as f32)
            .min((r.height() - 42.) / top.inches() as f32)
            .max(0.01);
        let origin = Pos2::new(
            r.center().x - run.length.inches() as f32 * scale / 2.,
            r.bottom() - 12.,
        );
        let rect = |x: Length, z: Length, w: Length, h: Length| {
            Rect::from_min_size(
                Pos2::new(
                    origin.x + x.inches() as f32 * scale,
                    origin.y - (z + h).inches() as f32 * scale,
                ),
                Vec2::new(w.inches() as f32 * scale, h.inches() as f32 * scale),
            )
        };
        let source = (self.session.instance_id(), self.session.project().revision);
        let cached = self.insertion_cache.as_ref().filter(|cache| {
            cache.source == source
                && (cache.context == *project || cache.preview.project() == project)
        });
        let cached_item = cached.is_some_and(|cache| match item {
            Some(GapItem::Cabinet(c)) => cache
                .input
                .cabinet(&c.id)
                .is_some_and(|(_, r, item)| r.id == draft.target.run_id && item == c.as_ref()),
            Some(GapItem::Opening(o)) => crate::layout::appliance(&cache.input, &o.id)
                .is_some_and(|(_, r, item)| r.id == draft.target.run_id && item == o.as_ref()),
            None => cache.preview.project() == project,
        });
        let preview_design = if cached_item {
            std::borrow::Cow::Borrowed(cached.unwrap().preview.design())
        } else if let Some(GapItem::Cabinet(c)) = item {
            let mut local = project.clone();
            local
                .rooms
                .retain(|room| room.runs.iter().any(|r| r.id == draft.target.run_id));
            for room in &mut local.rooms {
                room.runs.retain(|r| r.id == draft.target.run_id);
                for run in &mut room.runs {
                    run.cabinets = vec![c.as_ref().clone()];
                    run.built_ins.clear();
                    run.appliance_openings.clear();
                    run.platform_spans = None;
                }
            }
            std::borrow::Cow::Owned(crate::engine::calculate(&local))
        } else {
            std::borrow::Cow::Borrowed(self.session.design())
        };
        for c in run.cabinets.iter().filter(|c| c.row == draft.target.row) {
            let bounds = rect(
                c.offset,
                if c.kind == CabinetKind::Upper {
                    c.mount_height
                } else {
                    Length::ZERO
                },
                c.width,
                c.height,
            );
            super::elevation_view::paint_cabinet_face(
                &painter,
                bounds,
                c,
                project,
                if item.is_none() {
                    &preview_design
                } else {
                    self.session.design()
                },
                false,
                self.walnut_texture.as_ref(),
            );
            if prepared_assembly && self.session.project().cabinet(&c.id).is_none() {
                self.widget_rects
                    .insert(format!("insert.preview.{}", c.id), bounds);
                if draft.choice == Some(InsertChoice::Bookcase) && c.bookcase.is_some() {
                    self.widget_rects
                        .insert("bookcase.insert.preview".into(), bounds);
                }
                painter.rect_stroke(
                    bounds,
                    1.,
                    Stroke::new(2., appearance::GREEN),
                    egui::StrokeKind::Inside,
                );
            }
            painter.rect_stroke(
                bounds,
                0.,
                Stroke::new(1., Color32::GRAY),
                egui::StrokeKind::Inside,
            );
        }
        for o in run
            .appliance_openings
            .iter()
            .filter(|o| o.row == draft.target.row)
        {
            let bounds = rect(o.offset, o.mount_height, o.width, o.height);
            painter.rect_filled(bounds, 0., Color32::from_rgb(207, 222, 228));
            painter.rect_stroke(
                bounds,
                0.,
                Stroke::new(1., Color32::GRAY),
                egui::StrokeKind::Inside,
            );
        }
        if let Some(item) = item {
            let (x, z, w, h) = match item {
                GapItem::Cabinet(c) => (
                    c.offset,
                    if c.kind == CabinetKind::Upper {
                        c.mount_height
                    } else {
                        Length::ZERO
                    },
                    c.width,
                    c.height,
                ),
                GapItem::Opening(o) => (o.offset, o.mount_height, o.width, o.height),
            };
            let valid = if cached_item {
                cached.unwrap().validation.is_ok()
            } else {
                match item {
                    GapItem::Opening(o) if !o.reserved_space => {
                        crate::appliances::place(project, &draft.target.run_id, o).is_ok()
                            && o.offset >= draft.target.start
                            && o.offset + o.width <= draft.target.end
                    }
                    _ => crate::layout::place_in_gap(project, &draft.target, item).is_ok(),
                }
            };
            let bounds = rect(x, z, w, h);
            let color = if valid {
                Color32::from_rgb(30, 111, 106)
            } else {
                Color32::from_rgb(170, 45, 25)
            };
            if let GapItem::Cabinet(c) = item {
                super::elevation_view::paint_cabinet_face(
                    &painter,
                    bounds,
                    c,
                    project,
                    &preview_design,
                    false,
                    self.walnut_texture.as_ref(),
                );
            } else {
                painter.rect_filled(bounds, 1., color.gamma_multiply(0.18));
            }
            painter.rect_stroke(bounds, 1., Stroke::new(2., color), egui::StrokeKind::Inside);
            painter.text(
                r.left_top() + Vec2::new(7., 5.),
                egui::Align2::LEFT_TOP,
                if valid {
                    "Preview · not added"
                } else {
                    "Preview · does not fit"
                },
                egui::FontId::proportional(12.),
                color,
            );
        }
        if prepared_assembly {
            painter.text(
                r.left_top() + Vec2::new(7., 5.),
                egui::Align2::LEFT_TOP,
                "Preview · not added",
                egui::FontId::proportional(12.),
                appearance::GREEN,
            );
        }
    }
    fn insertion_target(&mut self, ui: &mut egui::Ui, project: &Project, gap: &Gap) {
        ui.strong(format!(
            "Available space: {}",
            self.dimension(gap.end - gap.start)
        ));
        ui.small(format!(
            "Starts {} from the wall's left end{}",
            self.dimension(gap.start),
            if gap.row == 1 { " · island back" } else { "" }
        ));
        if let Some((_, run)) = crate::layout::run(project, &gap.run_id)
            && run.fitting_allowance > Length::ZERO
        {
            ui.small(format!(
                "{} wall − {} right-end fitting allowance = {} before fillers and occupied space.",
                self.dimension(run.length),
                self.dimension(run.fitting_allowance),
                self.dimension(run.length - run.fitting_allowance)
            ));
            if self.button(ui, "insert.edit_fitting", "Change fitting allowance…") {
                // Close the insertion dialog after this frame; return to the same gap to add.
                self.queue_ui_action(UiActionKind::OpenFittingSettings {
                    run_id: run.id.clone(),
                });
            }
        }
    }
    fn bookcase_insert_form(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        draft: &mut InsertDraft,
    ) {
        let Some((_, run)) = crate::layout::run(project, &draft.target.run_id) else {
            return;
        };
        let bases = run
            .cabinets
            .iter()
            .filter(|c| {
                c.row == draft.target.row
                    && c.kind == CabinetKind::Base
                    && c.offset >= draft.target.start
                    && c.offset + c.width <= draft.target.end
            })
            .collect::<Vec<_>>();
        let mut on_base = draft.bookcase_on_base;
        ui.horizontal(|ui| {
            for (value, label, key) in [
                (false, "Floor-standing", "floor"),
                (true, "On a base", "base"),
            ] {
                let response = ui.selectable_value(&mut on_base, value, label);
                self.remember(format!("bookcase.insert.placement.{key}"), &response);
            }
        });
        draft.bookcase_on_base = on_base;
        if on_base {
            if bases.is_empty() {
                ui.colored_label(
                    Color32::from_rgb(170, 45, 25),
                    "Select empty space above a complete base cabinet to add its bookcase.",
                );
                draft.bookcase_base = None;
            } else {
                let had_base = draft.bookcase_base.is_some();
                let selected = draft
                    .bookcase_base
                    .as_deref()
                    .filter(|id| bases.iter().any(|c| c.id == *id))
                    .unwrap_or_else(|| {
                        bases
                            .iter()
                            .find(|c| {
                                c.offset < draft.target.end
                                    && c.offset + c.width > draft.target.start
                            })
                            .unwrap_or(&bases[0])
                            .id
                            .as_str()
                    })
                    .to_owned();
                draft.bookcase_base = Some(selected);
                if !had_base
                    && let Some(base) = bases
                        .iter()
                        .find(|c| Some(c.id.as_str()) == draft.bookcase_base.as_deref())
                {
                    draft.bookcase_width = base.width;
                }
                let selected_name = bases
                    .iter()
                    .find(|c| Some(c.id.as_str()) == draft.bookcase_base.as_deref())
                    .map(|c| c.name.as_str())
                    .unwrap_or("Choose base cabinet");
                let response = egui::ComboBox::from_id_salt("bookcase.insert.base")
                    .selected_text(selected_name)
                    .show_ui(ui, |ui| {
                        for base in &bases {
                            let response = ui.selectable_label(
                                draft.bookcase_base.as_deref() == Some(base.id.as_str()),
                                format!("{} · {} wide", base.name, self.dimension(base.width)),
                            );
                            self.remember(format!("bookcase.insert.base.{}", base.id), &response);
                            if response.clicked() {
                                draft.bookcase_base = Some(base.id.clone());
                                draft.bookcase_width = base.width;
                            }
                        }
                    });
                self.remember("bookcase.insert.base", &response.response);
                if let Some(base) = bases
                    .iter()
                    .find(|c| Some(c.id.as_str()) == draft.bookcase_base.as_deref())
                {
                    ui.small(format!(
                        "Starts above {} at {}.",
                        base.name,
                        self.dimension(base.height + run.external_top_thickness)
                    ));
                }
            }
        } else {
            draft.bookcase_base = None;
            ui.small("A floor-standing bookcase includes its own plinth.");
        }
        if draft.bookcase_on_base {
            ui.label(format!(
                "Bookcase width: {} · follows base",
                self.dimension(draft.bookcase_width)
            ));
            ui.small("Uncheck Match base width in Details after adding to narrow the bookcase.");
        } else {
            self.length(
                ui,
                "bookcase.insert.width",
                "Bookcase width",
                &mut draft.bookcase_width,
            );
        }
        ui.small(format!(
            "Selected space: {} wide, from {}.",
            self.dimension(draft.target.end - draft.target.start),
            self.dimension(draft.target.start)
        ));
    }
    fn cached_assembly_candidate(
        &mut self,
        project: &Project,
        draft: &mut InsertDraft,
    ) -> Option<Result<(Project, String), String>> {
        let key = AssemblyKey {
            source: (self.session.instance_id(), self.session.project().revision),
            project: project.clone(),
            target: draft.target.clone(),
            choice: draft.choice,
            cabinet: draft.item.as_ref().and_then(|item| match item {
                GapItem::Cabinet(c) => Some(c.as_ref().clone()),
                GapItem::Opening(_) => None,
            }),
            full: draft.full_height.clone(),
            base: draft.bookcase_base.clone(),
            width: draft.bookcase_width,
            on_base: draft.bookcase_on_base,
            error: draft.target_error.clone(),
            draft_revision: draft.revision,
        };
        if let Some(cache) = &draft.assembly_cache
            && cache.key == key
        {
            return Some(cache.result.clone());
        }
        let proposed = if let Some(error) = &draft.target_error {
            Some(Err(error.clone()))
        } else if draft.revision != self.session.project().revision {
            Some(Err(
                "The design changed. Cancel and reopen Add to this space.".into(),
            ))
        } else {
            match draft.choice {
                Some(InsertChoice::FullHeight) => Some(crate::full_height::add(
                    project,
                    &draft.target,
                    &draft.full_height,
                )),
                Some(
                    choice @ (InsertChoice::StackedUpperWood | InsertChoice::StackedUpperGlass),
                ) => draft.item.as_ref().map(|item| {
                    crate::layout::place_in_gap(project, &draft.target, item)
                        .and_then(|next| {
                            crate::planning::stack_upper(
                                &next,
                                item.id(),
                                if choice == InsertChoice::StackedUpperGlass {
                                    DoorInfill::Glass
                                } else {
                                    DoorInfill::Wood
                                },
                            )
                        })
                        .map(|next| (next, item.id().to_owned()))
                }),
                _ => self.bookcase_insert_candidate(project, draft),
            }
        };
        proposed.map(|result| {
            let result = result
                .and_then(|(next, id)| self.check_insertion(next, project).map(|next| (next, id)));
            draft.assembly_cache = Some(AssemblyCache {
                key,
                result: result.clone(),
            });
            result
        })
    }
    fn bookcase_insert_candidate(
        &self,
        project: &Project,
        draft: &InsertDraft,
    ) -> Option<Result<(Project, String), String>> {
        if let Some(error) = &draft.target_error {
            return Some(Err(error.clone()));
        }
        if draft.revision != self.session.project().revision {
            return Some(Err(
                "The design changed. Reselect empty space before adding.".into(),
            ));
        }
        if draft.bookcase_width <= Length::ZERO {
            return Some(Err("Bookcase width must be greater than zero.".into()));
        }
        if draft.bookcase_on_base && draft.bookcase_base.is_none() {
            return Some(Err("Choose a base cabinet for this bookcase.".into()));
        }
        let Some((_, run)) = crate::layout::run(project, &draft.target.run_id) else {
            return Some(Err("Selected wall or island no longer exists.".into()));
        };
        if let Some(base) = draft
            .bookcase_base
            .as_deref()
            .and_then(|id| run.cabinets.iter().find(|c| c.id == id))
            && (base.row != draft.target.row
                || base.offset < draft.target.start
                || base.offset + base.width > draft.target.end)
        {
            return Some(Err("The selected base is outside this opening. Select the space above that base first.".into()));
        }

        let max = draft.target.end - draft.target.start;
        let base_max = draft
            .bookcase_base
            .as_deref()
            .and_then(|id| run.cabinets.iter().find(|c| c.id == id))
            .map(|c| c.width);
        let suggested = base_max.map_or(max, |w| w.min(max));
        if draft.bookcase_width > suggested {
            return Some(Err(format!(
                "Bookcase does not fit this opening. Suggested maximum width: {}.",
                self.dimension(suggested)
            )));
        }
        Some(crate::bookcase::add(
            project,
            &run.id,
            draft.target.row,
            draft.target.start,
            draft.bookcase_width,
            draft.bookcase_base.as_deref(),
        ))
    }
    fn clear_insertion_fields(&mut self) {
        self.buffers.retain(|key, _| {
            !(key.starts_with("insert.")
                || key.starts_with("bookcase.insert.")
                || key.starts_with("full.insert."))
        });
        self.dirty_fields.retain(|key| {
            !(key.starts_with("insert.")
                || key.starts_with("bookcase.insert.")
                || key.starts_with("full.insert."))
        });
        self.field_errors.retain(|key, _| {
            !(key.starts_with("insert.")
                || key.starts_with("bookcase.insert.")
                || key.starts_with("full.insert."))
        });
        self.field_attempts.retain(|key, _| {
            !(key.starts_with("insert.")
                || key.starts_with("bookcase.insert.")
                || key.starts_with("full.insert."))
        });
    }
    fn insertion_form(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
        draft: &mut InsertDraft,
    ) -> Option<Result<Project, String>> {
        let item = draft.item.as_mut()?;
        match item {
            GapItem::Cabinet(c) => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Cabinet name");
                    let r = ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(230.));
                    self.remember("insert.name", &r);
                });
                if draft.choice == Some(InsertChoice::MicrowaveUpper) {
                    self.length(ui, "insert.cabinet_height", "Cabinet height", &mut c.height);
                    let previous_depth = c.depth;
                    self.length(ui, "insert.cabinet_depth", "Cabinet depth", &mut c.depth);
                    if let Some(profile) = project.profile(c)
                        && let Some((_, divider)) =
                            crate::planning::lower_open_compartment(c, profile.frame_width)
                    {
                        c.sections[0].shelves[divider].depth =
                            c.sections[0].shelves[divider].depth + c.depth - previous_depth;
                    }
                    self.lower_open_compartment_controls(ui, project, c, "insert.open_compartment");
                } else {
                    ui.label(format!(
                        "Height {} · depth {}",
                        self.dimension(c.height),
                        self.dimension(c.depth)
                    ));
                }
                let before = (**c).clone();
                self.length(ui, "insert.width", "Cabinet width", &mut c.width);
                self.length(
                    ui,
                    "insert.offset",
                    "Position from wall / island start",
                    &mut c.offset,
                );
                crate::planning::sync_sink_positions(c, &before);
                if c.kind == CabinetKind::Sink {
                    self.sink_layout_controls(ui, c, "insert.sinks");
                    let minimum = crate::planning::sink_cabinet_width(project, c);
                    ui.small(format!("Planning cabinet width: {}. Manufacturer minimum and actual bowl clearance still control.", self.dimension(minimum)));
                    if minimum > c.width
                        && self.button(
                            ui,
                            "insert.sink_size",
                            &format!("Use {} cabinet", self.dimension(minimum)),
                        )
                    {
                        let before = (**c).clone();
                        c.width = minimum;
                        crate::planning::sync_sink_positions(c, &before);
                        self.clear_insertion_fields();
                    }
                }
                if let Ok(fit) = crate::layout::fit_cabinet_to_gap(project, &draft.target, c) {
                    ui.label(format!("Maximum width that fits: {} after panels and scribe allowances. Choose the cabinet width you need.",self.dimension(fit.width)));
                    if (c.width != fit.width || c.offset != fit.offset)
                        && self.button(
                            ui,
                            "insert.use_suggested",
                            &format!("Fill this space ({})", self.dimension(fit.width)),
                        )
                    {
                        **c = fit;
                        self.clear_insertion_fields();
                    }
                }
            }
            GapItem::Opening(o) => {
                ui.horizontal(|ui| {
                    ui.label(if o.reserved_space {
                        "Label"
                    } else {
                        "Appliance label"
                    });
                    let r = ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(180.));
                    self.remember("insert.name", &r);
                });
                self.length(
                    ui,
                    "insert.width",
                    if o.reserved_space {
                        "Reserved width"
                    } else {
                        "Clear opening width"
                    },
                    &mut o.width,
                );
                self.length(ui, "insert.height", "Clear opening height", &mut o.height);
                self.length(ui, "insert.depth", "Clear opening depth", &mut o.depth);
                if !o.reserved_space {
                    self.length(
                        ui,
                        "insert.bottom",
                        "Bottom above floor",
                        &mut o.mount_height,
                    );
                }
                self.length(
                    ui,
                    "insert.offset",
                    "Position from wall / island start",
                    &mut o.offset,
                );
                if !o.reserved_space {
                    ui.small("Planning dimensions only. Confirm the selected appliance and required clearances before building.");
                }
            }
        }
        if matches!(
            draft.choice,
            Some(InsertChoice::StackedUpperWood | InsertChoice::StackedUpperGlass)
        ) {
            return self
                .cached_assembly_candidate(project, draft)
                .map(|result| result.map(|(next, _)| next));
        }
        let proposed = if let Some(error) = &draft.target_error {
            Err(error.clone())
        } else if draft.revision != self.session.project().revision {
            Err("The design changed. Reselect empty space before adding.".into())
        } else if matches!(item,GapItem::Opening(o) if o.name.trim().is_empty()) {
            Err("Enter a label for this opening.".into())
        } else {
            match item {
                GapItem::Opening(o) if !o.reserved_space => {
                    if o.offset < draft.target.start || o.offset + o.width > draft.target.end {
                        Err("Keep this appliance inside the selected space, or select a different empty area.".into())
                    } else {
                        crate::appliances::place(project, &draft.target.run_id, o)
                    }
                }
                _ => crate::layout::place_in_gap(project, &draft.target, item),
            }
        };
        let proposed = proposed.and_then(|next| self.check_insertion(next, project));
        Some(proposed)
    }
}
fn make_item(p: &Project, gap: &Gap, choice: InsertChoice) -> GapItem {
    let (_, run) = crate::layout::run(p, &gap.run_id).unwrap();
    if matches!(
        choice,
        InsertChoice::ThreeDrawers
            | InsertChoice::OneDrawer
            | InsertChoice::TwoDrawers
            | InsertChoice::StackedUpperWood
            | InsertChoice::StackedUpperGlass
            | InsertChoice::DrawerDoors
            | InsertChoice::Doors
            | InsertChoice::Sink
            | InsertChoice::Upper
            | InsertChoice::MicrowaveUpper
            | InsertChoice::Tall
    ) {
        let kind = match choice {
            InsertChoice::Sink => CabinetKind::Sink,
            InsertChoice::Upper
            | InsertChoice::MicrowaveUpper
            | InsertChoice::StackedUpperWood
            | InsertChoice::StackedUpperGlass => CabinetKind::Upper,
            InsertChoice::Tall => CabinetKind::Tall,
            _ => CabinetKind::Base,
        };
        let mut c = Cabinet::preset(kind, choice.label());
        c.offset = gap.start;
        c.row = gap.row;
        if let Some(profile) = p.profiles.first() {
            c.profile_id = profile.id.clone();
        }
        c.slide_id.clear();
        c.hinge_id.clear();
        c.pull_id = None;
        c.shelf_pin_id = None;
        if kind == CabinetKind::Upper {
            c.mount_height = gap.z;
            c.height = gap.height;
            c.depth = l("12");
            if let Some(profile) = p.profile(&c) {
                let count = conservative_hinge_count(
                    c.height - profile.frame_width * 2 + profile.overlay * 2,
                );
                for front in c.sections.iter_mut().flat_map(|s| &mut s.fronts) {
                    front.hinges_per_door = count;
                }
            }
            c.sections[0].shelves.push(Shelf {
                id: new_id("shelf"),
                kind: ShelfKind::Adjustable,
                elevation: c.height / 2,
                depth: (c.depth - l("2")).max(l("1")),
            });
        } else if kind != CabinetKind::Tall {
            c.height = run.base_cabinet_height();
        }
        if choice == InsertChoice::MicrowaveUpper {
            let frame = p
                .profile(&c)
                .map(|profile| profile.frame_width)
                .unwrap_or(l("1 1/2"));
            crate::planning::microwave_upper(&mut c, frame);
        }
        use crate::planning::BaseFrontLayout as Layout;
        let layout = match choice {
            InsertChoice::ThreeDrawers => Some(Layout::ThreeDrawers),
            InsertChoice::OneDrawer => Some(Layout::Trash),
            InsertChoice::TwoDrawers => Some(Layout::TwoDrawers),
            InsertChoice::DrawerDoors => Some(Layout::DrawerDoors),
            InsertChoice::Doors => Some(Layout::Doors),
            _ => None,
        };
        if let Some(layout) = layout {
            layout.apply(&mut c);
        }
        if choice == InsertChoice::Sink {
            let mut sink = default_sink(c.width);
            let kitchen = crate::layout::run(p, &gap.run_id)
                .is_some_and(|(room, _)| room.name.to_lowercase().contains("kitchen"));
            sink.faucet_style = if kitchen {
                FaucetStyle::Gooseneck
            } else {
                FaucetStyle::Compact
            };
            c.sinks.push(sink);
        }
        GapItem::cabinet(c)
    } else {
        let preset_kind = match choice {
            InsertChoice::Range => Some(ApplianceKind::Range),
            InsertChoice::RangeHood => Some(ApplianceKind::RangeHood),
            InsertChoice::Cooktop => Some(ApplianceKind::Cooktop),
            InsertChoice::WallOven => Some(ApplianceKind::WallOven),
            InsertChoice::Microwave => Some(ApplianceKind::Microwave),
            InsertChoice::CustomAppliance => Some(ApplianceKind::Other),
            InsertChoice::Dishwasher => Some(ApplianceKind::Dishwasher),
            InsertChoice::Washer => Some(ApplianceKind::Washer),
            InsertChoice::Dryer => Some(ApplianceKind::Dryer),
            InsertChoice::IceMachine => Some(ApplianceKind::IceMachine),
            InsertChoice::Refrigerator => Some(ApplianceKind::Refrigerator),
            InsertChoice::Freezer => Some(ApplianceKind::Freezer),
            InsertChoice::WineCooler => Some(ApplianceKind::WineCooler),
            _ => None,
        };
        if let Some(kind) = preset_kind {
            let mut o = crate::appliances::preset(kind, run, gap.row, gap.start);
            if choice == InsertChoice::CustomAppliance {
                o.mount_height = gap.z;
                o.height = gap.height;
            }
            return GapItem::opening(o);
        }
        let (kind, width, height, depth) = match choice {
            InsertChoice::UndercounterFridge | InsertChoice::UndercounterAppliance => (
                ApplianceKind::Other,
                l("24"),
                run.counter_height - run.external_top_thickness,
                l("24"),
            ),
            _ => (
                ApplianceKind::Other,
                gap.end - gap.start,
                gap.height,
                l("24"),
            ),
        };
        GapItem::opening(ApplianceOpening {
            id: new_id("opening"),
            name: choice.label().into(),
            kind,
            row: gap.row,
            offset: gap.start,
            width,
            height,
            depth,
            mount_height: gap.z,
            body_width: None,
            body_depth: None,
            body_height: None,
            clearance_left: None,
            clearance_right: None,
            clearance_top: None,
            clearance_back: None,
            model: String::new(),
            source: String::new(),
            clearances_verified: false,
            reserved_space: choice == InsertChoice::Reserved,
            service_zones: vec![],
            door_swing_zones: vec![],
            enclosure_panels: vec![],
        })
    }
}

/// Small schematic choice icons; geometry here is illustrative, never construction data.
fn choice_tile(ui: &mut egui::Ui, choice: InsertChoice, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(220., 62.), Sense::click());
    let p = ui.painter_at(rect);
    let fill = if selected || response.hovered() {
        appearance::SAGE
    } else {
        appearance::CONTROL
    };
    p.rect(
        rect,
        5.,
        fill,
        Stroke::new(1., appearance::BORDER),
        egui::StrokeKind::Inside,
    );
    let icon = Rect::from_min_size(rect.min + Vec2::new(9., 9.), Vec2::new(33., 44.));
    let appliance = matches!(
        choice,
        InsertChoice::Range
            | InsertChoice::Dishwasher
            | InsertChoice::Washer
            | InsertChoice::Dryer
            | InsertChoice::Refrigerator
            | InsertChoice::Freezer
            | InsertChoice::IceMachine
            | InsertChoice::WineCooler
            | InsertChoice::UndercounterFridge
            | InsertChoice::UndercounterAppliance
            | InsertChoice::RangeHood
            | InsertChoice::Cooktop
            | InsertChoice::WallOven
            | InsertChoice::Microwave
            | InsertChoice::CustomAppliance
    );
    let empty = choice == InsertChoice::Reserved;
    p.rect(
        icon,
        1.,
        if empty {
            appearance::PAPER
        } else if appliance {
            appearance::GLASS
        } else {
            Color32::from_rgb(145, 101, 64)
        },
        Stroke::new(1.5, appearance::INK),
        egui::StrokeKind::Inside,
    );
    let count = match choice {
        InsertChoice::ThreeDrawers => 3,
        InsertChoice::TwoDrawers => 2,
        InsertChoice::Bookcase | InsertChoice::FullHeight => 4,
        _ => 1,
    };
    for n in 1..count {
        let y = icon.top() + icon.height() * n as f32 / count as f32;
        p.line_segment(
            [
                Pos2::new(icon.left() + 2., y),
                Pos2::new(icon.right() - 2., y),
            ],
            Stroke::new(1.3, appearance::INK),
        );
    }
    if matches!(
        choice,
        InsertChoice::Doors
            | InsertChoice::Upper
            | InsertChoice::MicrowaveUpper
            | InsertChoice::Tall
            | InsertChoice::Sink
            | InsertChoice::StackedUpperWood
            | InsertChoice::StackedUpperGlass
    ) {
        p.line_segment(
            [icon.center_top(), icon.center_bottom()],
            Stroke::new(1., appearance::INK),
        );
    }
    if matches!(
        choice,
        InsertChoice::DrawerDoors
            | InsertChoice::StackedUpperWood
            | InsertChoice::StackedUpperGlass
            | InsertChoice::Refrigerator
            | InsertChoice::Freezer
            | InsertChoice::Dishwasher
    ) {
        let y = icon.top() + 11.;
        p.line_segment(
            [Pos2::new(icon.left(), y), Pos2::new(icon.right(), y)],
            Stroke::new(1.3, appearance::INK),
        );
    }
    if choice == InsertChoice::MicrowaveUpper {
        let lower = Rect::from_min_max(icon.min + Vec2::new(3., 24.), icon.max - Vec2::splat(3.));
        p.rect_filled(lower, 1., Color32::from_rgb(76, 57, 43));
        p.line_segment(
            [
                Pos2::new(icon.left(), lower.top() - 2.),
                Pos2::new(icon.right(), lower.top() - 2.),
            ],
            Stroke::new(2., appearance::INK),
        );
    }
    if choice == InsertChoice::StackedUpperGlass {
        p.rect_filled(
            Rect::from_min_size(icon.min + Vec2::splat(3.), Vec2::new(27., 7.)),
            0.,
            appearance::GLASS,
        );
    }
    if empty {
        p.line_segment(
            [
                icon.center() - Vec2::new(7., 0.),
                icon.center() + Vec2::new(7., 0.),
            ],
            Stroke::new(1., appearance::BORDER),
        );
    }
    let galley = p.layout(
        choice.label().into(),
        appearance::bold(ui.ctx(), 14.),
        appearance::INK,
        161.,
    );
    p.galley(
        Pos2::new(icon.right() + 10., rect.center().y - galley.size().y / 2.),
        galley,
        appearance::INK,
    );
    response
}

#[cfg(test)]
mod insertion_cache_tests {
    use super::*;
    fn assembly_fixture() -> (DesignerApp, Project, InsertDraft) {
        let mut p = defaults::legacy_project();
        let mut run = Run::new("West wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = l("120");
        p.rooms[0].runs = vec![run];
        let mut app = DesignerApp::new(
            p.clone(),
            Some(std::env::temp_dir().join(format!("assembly-{}.json", new_id("qa")))),
        );
        app.session.path = None;
        app.begin_add(&p);
        let mut draft = app.width_dialog.take().unwrap();
        draft.target = crate::layout::gaps(&p, "wall", 0, l("54"), l("54"))[0].clone();
        draft.choice = Some(InsertChoice::StackedUpperWood);
        draft.item = Some(make_item(&p, &draft.target, InsertChoice::StackedUpperWood));
        (app, p, draft)
    }

    #[test]
    fn assembly_cache_preserves_identities_and_invalidates_every_cabinet_input_and_context() {
        let (mut app, p, mut draft) = assembly_fixture();
        let first = app
            .cached_assembly_candidate(&p, &mut draft)
            .unwrap()
            .unwrap();
        for _ in 0..5 {
            assert_eq!(
                app.cached_assembly_candidate(&p, &mut draft)
                    .unwrap()
                    .unwrap(),
                first
            );
        }
        assert_eq!(app.insertion_preparation_count(), 1);
        for field in ["width", "depth", "offset", "front"] {
            let Some(GapItem::Cabinet(c)) = &mut draft.item else {
                unreachable!()
            };
            match field {
                "width" => c.width = l("27"),
                "depth" => c.depth = l("11"),
                "offset" => c.offset = l("3"),
                _ => c.sections[0].fronts[0].infill = DoorInfill::Glass,
            }
            let count = app.insertion_preparation_count();
            let result = app
                .cached_assembly_candidate(&p, &mut draft)
                .unwrap()
                .unwrap();
            assert_eq!(app.insertion_preparation_count(), count + 1, "{field}");
            assert_eq!(
                app.cached_assembly_candidate(&p, &mut draft)
                    .unwrap()
                    .unwrap(),
                result
            );
        }
        draft.choice = Some(InsertChoice::StackedUpperGlass);
        let glass = app
            .cached_assembly_candidate(&p, &mut draft)
            .unwrap()
            .unwrap()
            .0;
        assert!(
            glass.rooms[0].runs[0]
                .cabinets
                .iter()
                .find(|c| c.square_top_doors)
                .unwrap()
                .sections[0]
                .fronts
                .iter()
                .all(|f| f.infill == DoorInfill::Glass)
        );
        let count = app.insertion_preparation_count();
        let mut context = p.clone();
        context.rooms[0].runs[0].name = "Different surrounding draft".into();
        app.cached_assembly_candidate(&context, &mut draft)
            .unwrap()
            .unwrap();
        assert_eq!(app.insertion_preparation_count(), count + 1);
        draft.target.end = draft.target.end - l("1");
        for _ in 0..2 {
            assert!(
                app.cached_assembly_candidate(&context, &mut draft)
                    .unwrap()
                    .unwrap_err()
                    .contains("gap changed")
            );
        }
        draft.target.end = draft.target.end + l("1");
        app.session = Session::new(p.clone());
        let count = app.insertion_preparation_count();
        app.cached_assembly_candidate(&context, &mut draft)
            .unwrap()
            .unwrap();
        assert_eq!(app.insertion_preparation_count(), count + 1);
        draft.target_error = Some("Space changed".into());
        assert_eq!(
            app.cached_assembly_candidate(&p, &mut draft)
                .unwrap()
                .unwrap_err(),
            "Space changed"
        );
        assert_eq!(
            app.cached_assembly_candidate(&p, &mut draft)
                .unwrap()
                .unwrap_err(),
            "Space changed"
        );
        draft.target_error = None;
        app.session
            .apply(app.session.preview_project(glass))
            .unwrap();
        assert!(
            app.cached_assembly_candidate(&p, &mut draft)
                .unwrap()
                .unwrap_err()
                .contains("design changed")
        );
    }

    #[test]
    fn assembly_artwork_and_acceptance_use_the_same_prepared_boxes() {
        for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
            let (mut app, p, mut draft) = assembly_fixture();
            let prepared = app
                .cached_assembly_candidate(&p, &mut draft)
                .unwrap()
                .unwrap()
                .0;
            let before = app.session.project().clone();
            let count = app.insertion_preparation_count();
            let ctx = egui::Context::default();
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| app.insertion_preview(ui, &prepared, &draft, true));
                },
            );
            let boxes = &prepared.rooms[0].runs[0].cabinets;
            let lower = boxes.iter().find(|c| !c.square_top_doors).unwrap();
            let top = boxes.iter().find(|c| c.square_top_doors).unwrap();
            let a = app.widget_rects[&format!("insert.preview.{}", lower.id)];
            let b = app.widget_rects[&format!("insert.preview.{}", top.id)];
            assert!((a.top() - b.bottom()).abs() < 0.01);
            assert!(
                (a.height() / b.height() - (lower.height.inches() / top.height.inches()) as f32)
                    .abs()
                    < 0.01
            );
            assert_eq!(app.session.project(), &before);
            assert_eq!(app.insertion_preparation_count(), count);
            app.session
                .apply(app.session.preview_project(prepared.clone()))
                .unwrap();
            assert_eq!(app.session.project().rooms, prepared.rooms);
        }
    }

    #[test]
    fn prepared_insertion_cache_keys_session_revision_and_exact_input() {
        let mut p = defaults::legacy_project();
        let mut run = Run::new("Wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = l("120");
        p.rooms[0].runs = vec![run];
        let mut app = DesignerApp::new(
            p.clone(),
            Some(std::env::temp_dir().join(format!("cache-{}.json", new_id("qa")))),
        );
        app.session.path = None;
        let gap = crate::layout::gaps(&p, "wall", 0, Length::ZERO, l("35"))[0].clone();
        let mut cab = Cabinet::preset(CabinetKind::Base, "New");
        cab.width = l("30");
        let id = cab.id.clone();
        let candidate = crate::layout::place_in_gap(&p, &gap, &GapItem::cabinet(cab)).unwrap();
        let expected = app.session.preview_project(candidate.clone());
        let prepared = app.check_insertion(candidate.clone(), &p).unwrap();
        assert_eq!(&prepared, expected.project());
        for _ in 0..20 {
            assert_eq!(
                app.check_insertion(candidate.clone(), &p).unwrap(),
                prepared
            );
        }
        assert_eq!(app.insertion_preparation_count(), 1);
        let mut changed = candidate.clone();
        changed.cabinet_mut(&id).unwrap().width = l("27");
        app.check_insertion(changed, &p).unwrap();
        assert_eq!(app.insertion_preparation_count(), 2);
        app.session = Session::new(p.clone());
        app.check_insertion(candidate.clone(), &p).unwrap();
        assert_eq!(app.insertion_preparation_count(), 3);
        let mut edited = p.clone();
        edited.name = "New accepted revision".into();
        app.session
            .apply(app.session.preview_project(edited))
            .unwrap();
        app.check_insertion(candidate, &p).unwrap();
        assert_eq!(app.insertion_preparation_count(), 4);
    }
}
