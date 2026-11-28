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
    Tall,
    Range,
    Dishwasher,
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
            Self::Tall => "Tall cabinet",
            Self::Range => "Range / stove",
            Self::Dishwasher => "Dishwasher",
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
#[derive(Clone)]
pub(super) struct InsertDraft {
    target: Gap,
    revision: u64,
    choice: Option<InsertChoice>,
    item: Option<GapItem>,
    requested_width: Option<Length>,
    just_opened: bool,
    category: usize,
    target_error: Option<String>,
    bookcase_base: Option<String>,
    bookcase_width: Length,
    bookcase_on_base: bool,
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
            target_error: None,
            bookcase_base: None,
            bookcase_width,
            bookcase_on_base,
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
            target_error: None,
            bookcase_base: None,
            bookcase_width: requested_width,
            bookcase_on_base,
        }
    }
}
impl DesignerApp {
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
            target_error: None,
            bookcase_base: None,
            bookcase_width,
            bookcase_on_base,
        });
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
                    350.
                })
                .max(260.);
            ui.set_height(height);
            ui.heading("Add to this space");
            let mut candidate = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(height - 100.)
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
                    if let Some(error)=&draft.target_error {ui.colored_label(Color32::from_rgb(170,45,25),error);}
                    self.insertion_target(ui, project, &draft.target);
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
                    let label=draft.choice.map(|c|c.label()).unwrap_or("Choose what goes here");
                    let (response,_) = egui::containers::menu::MenuButton::new(label)
                        .config(egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside))
                        .ui(ui, |ui| {
                            ui.set_width(458.);
                            ui.horizontal_wrapped(|ui| {
                                for (category,label) in [(0,"Cabinets"),(1,"Appliances"),(2,"Bookcase / space")] {
                                    if category==1 && draft.target.z>Length::ZERO {continue;}
                                    let r=ui.selectable_value(&mut draft.category,category,label);
                                    self.remember(format!("insert.category.{category}"),&r);
                                }
                            });
                            ui.separator();
                            let choices: &[InsertChoice]=match (draft.category,draft.target.z==Length::ZERO) {
                                (0,true)=>&[InsertChoice::ThreeDrawers,InsertChoice::TwoDrawers,InsertChoice::OneDrawer,InsertChoice::DrawerDoors,InsertChoice::Doors,InsertChoice::Sink,InsertChoice::Tall],
                                (0,false)=>&[InsertChoice::Upper,InsertChoice::StackedUpperWood,InsertChoice::StackedUpperGlass],
                                (1,true)=>&[InsertChoice::Range,InsertChoice::Dishwasher,InsertChoice::Refrigerator,InsertChoice::Freezer,InsertChoice::IceMachine,InsertChoice::WineCooler,InsertChoice::UndercounterFridge,InsertChoice::UndercounterAppliance],
                                _=>&[InsertChoice::Bookcase,InsertChoice::Reserved],
                            };
                            egui::ScrollArea::vertical().id_salt("insert_choice_tiles").max_height(330.).show(ui,|ui| {
                                self.widget_rects.insert("insert.choices_viewport".into(),input_fields::scroll_viewport(ui));
                                for row in choices.chunks(2) {
                                    ui.horizontal(|ui| {
                                        for &choice in row {
                                            let r=choice_tile(ui,choice,draft.choice==Some(choice));
                                            self.remember(format!("insert.choice.{choice:?}"),&r);
                                            if r.clicked() {draft.choice=Some(choice);ui.close();}
                                        }
                                    });
                                }
                            });
                        });
                    self.remember("insert.choice", &response);
                    if prior != draft.choice {
                        draft.target_error=None;
                        draft.item = draft
                            .choice
                            .filter(|choice| *choice != InsertChoice::Bookcase)
                            .map(|choice| make_item(project, &draft.target, choice));
                        if draft.choice == Some(InsertChoice::Bookcase) {
                            draft.bookcase_width = draft.target.end - draft.target.start;
                            draft.bookcase_base = None;
                        }
                        draft.requested_width = None;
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
                    if draft.choice == Some(InsertChoice::Bookcase) {
                        self.bookcase_insert_preview(ui, project, &draft);
                        self.bookcase_insert_form(ui, project, &mut draft);
                        bookcase_candidate = self.bookcase_insert_candidate(project, &draft);
                        match &bookcase_candidate {
                            Some(Ok(_)) => ui.label("Fits this selected space. The bookcase will be added as a linked assembly."),
                            Some(Err(error)) => ui.colored_label(Color32::from_rgb(170, 45, 25), error),
                            None => ui.label("Choose a placement to preview the bookcase."),
                        };
                    } else if draft.item.is_some() {
                        self.insertion_preview(ui, project, &draft);
                    }
                    if draft.choice != Some(InsertChoice::Bookcase) {
                        candidate = self.insertion_form(ui, project, &mut draft);
                    }
                    if draft.item.is_none() {
                        ui.horizontal(|ui| {
                            for (key,label,kind) in [("door","Room door",ObstacleKind::Door),("pass_through","Pass-through doorway",ObstacleKind::PassThrough),("window","Window",ObstacleKind::Window)] {
                                if self.button(ui,&format!("insert.wall.{key}"),label) { self.start_wall_opening(kind); cancel=true; }
                            }
                        });
                    }
                    if draft.item.is_none() && self.button(ui, "insert.more_appliances", "More appliances · hoods, cooktops, ovens…") {
                        self.begin_appliance(project, ApplianceKind::RangeHood);
                        cancel = true;
                    }
                    if draft.item.is_none() && draft.target.z == Length::ZERO {
                        let more = ui.collapsing("More layouts", |ui| {
                            if self.button(
                                ui,
                                "preset.vanity",
                                "Double vanity: two sinks and center drawers",
                            ) {
                                self.selected_gap = Some(draft.target.clone());
                                self.add_vanity(project);
                                added = *project != *self.session.project();
                                if added {
                                    self.proposal(project.clone(), true);
                                }
                            }
                        });
                        self.remember("insert.more_layouts", &more.header_response);
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                let has_error = self.field_errors.keys().any(|key|key.starts_with("insert.") || key.starts_with("bookcase.insert."));
                let ready = if draft.choice == Some(InsertChoice::Bookcase) {
                    bookcase_candidate.as_ref().is_some_and(Result::is_ok)
                } else {
                    candidate.as_ref().is_some_and(Result::is_ok)
                };
                let r=ui.add_enabled(ready && !has_error,
                    egui::Button::new(egui::RichText::new("Add here").color(Color32::WHITE)).fill(appearance::GREEN));
                self.remember("insert.add",&r);
                if r.clicked() && draft.choice == Some(InsertChoice::Bookcase) && let Some(Ok((next,id)))=bookcase_candidate.take() {
                    *project=next;
                    self.cabinet_id=Some(id.clone());self.selected=id;self.selected_gap=None;self.part_view=false;self.show_details=Some(true);
                    self.clear_insertion_fields();added=true;
                    self.status="Bookcase added in the selected space.".into();
                } else if r.clicked() && let Some(Ok(next))=candidate.take() && let Some(item)=&draft.item {
                        self.cabinet_id=match item {GapItem::Cabinet(c)=>Some(c.id.clone()),GapItem::Opening(_)=>None};
                        self.selected=item.id().to_owned();self.selected_gap=None;self.part_view=false;self.show_details=Some(true);
                        self.clear_insertion_fields();*project=next;added=true;
                        self.status="Added in the selected empty space. Select the item to edit its details.".into();
                }
                cancel |= self.button(ui,"insert.cancel","Cancel");
            });
        });
        if self.status == "edit-fitting-request" {
            cancel = true;
            self.status =
                "Edit the right-end fitting allowance, then click the empty space to add.".into();
        }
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
        &self,
        ui: &mut egui::Ui,
        project: &Project,
        draft: &InsertDraft,
    ) {
        let Some((room, run)) = crate::layout::run(project, &draft.target.run_id) else {
            return;
        };
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 130.), Sense::hover());
        let painter = ui.painter_at(r);
        painter.rect_filled(r, 5., Color32::from_rgb(233, 238, 233));
        let proposed_top = draft
            .item
            .as_ref()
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
            .min((r.height() - 24.) / top.inches() as f32)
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
            painter.rect_filled(bounds, 0., Color32::from_rgb(207, 202, 184));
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
        if let Some(item) = &draft.item {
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
            let valid = crate::layout::place_in_gap(project, &draft.target, item).is_ok();
            let bounds = rect(x, z, w, h);
            let color = if valid {
                Color32::from_rgb(30, 111, 106)
            } else {
                Color32::from_rgb(170, 45, 25)
            };
            painter.rect_filled(bounds, 1., color.gamma_multiply(0.18));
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
                self.selected = run.id.clone();
                self.cabinet_id = None;
                self.show_details = Some(true);
                // Close the insertion dialog after this frame; return to the same gap to add.
                self.status = "edit-fitting-request".into();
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
    fn bookcase_insert_preview(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        draft: &InsertDraft,
    ) {
        let Some((room, run)) = crate::layout::run(project, &draft.target.run_id) else {
            return;
        };
        let (area, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 125.), Sense::hover());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 5., Color32::from_rgb(233, 238, 233));
        let ceiling = run.effective_ceiling(room.ceiling);
        let bottom = draft
            .bookcase_base
            .as_deref()
            .and_then(|id| run.cabinets.iter().find(|c| c.id == id))
            .map(|base| base.height + run.external_top_thickness)
            .unwrap_or(Length::ZERO);
        let top = ceiling;
        let height = top - bottom;
        let scale = ((area.width() - 34.) / run.length.inches() as f32)
            .min((area.height() - 24.) / ceiling.inches() as f32)
            .max(0.01);
        let origin = Pos2::new(
            area.center().x - run.length.inches() as f32 * scale / 2.,
            area.bottom() - 12.,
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
        for cabinet in run.cabinets.iter().filter(|c| c.row == draft.target.row) {
            let bounds = rect(
                cabinet.offset,
                cabinet.mount_height,
                cabinet.width,
                cabinet.height,
            );
            painter.rect_filled(bounds, 0., Color32::from_rgb(207, 202, 184));
            painter.rect_stroke(
                bounds,
                0.,
                Stroke::new(1., Color32::GRAY),
                egui::StrokeKind::Inside,
            );
        }
        let offset = draft
            .bookcase_base
            .as_deref()
            .and_then(|id| run.cabinets.iter().find(|c| c.id == id))
            .map_or(draft.target.start, |c| c.offset);
        let bounds = rect(offset, bottom, draft.bookcase_width, height);
        self.widget_rects
            .insert("bookcase.insert.preview".into(), bounds);
        let valid = self
            .bookcase_insert_candidate(project, draft)
            .is_some_and(|candidate| candidate.is_ok());
        let color = if valid {
            appearance::GREEN
        } else {
            Color32::from_rgb(170, 45, 25)
        };
        painter.rect_filled(bounds, 1., color.gamma_multiply(0.18));
        painter.rect_stroke(bounds, 1., Stroke::new(2., color), egui::StrokeKind::Inside);
        painter.text(
            area.left_top() + Vec2::new(7., 5.),
            egui::Align2::LEFT_TOP,
            if valid {
                "Preview · fits"
            } else {
                "Preview · check placement"
            },
            egui::FontId::proportional(12.),
            color,
        );
    }
    fn clear_insertion_fields(&mut self) {
        self.buffers
            .retain(|key, _| !key.starts_with("insert.") && !key.starts_with("bookcase.insert."));
        self.dirty_fields
            .retain(|key| !key.starts_with("insert.") && !key.starts_with("bookcase.insert."));
        self.field_errors
            .retain(|key, _| !key.starts_with("insert.") && !key.starts_with("bookcase.insert."));
        self.field_attempts
            .retain(|key, _| !key.starts_with("insert.") && !key.starts_with("bookcase.insert."));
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
                ui.label(format!(
                    "Height {} · depth {}",
                    self.dimension(c.height),
                    self.dimension(c.depth)
                ));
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
        let proposed = if let Some(error) = &draft.target_error {
            Err(error.clone())
        } else if draft.revision != self.session.project().revision {
            Err("The design changed. Reselect empty space before adding.".into())
        } else if matches!(item,GapItem::Opening(o) if o.name.trim().is_empty()) {
            Err("Enter a label for this opening.".into())
        } else {
            crate::layout::place_in_gap(project, &draft.target, item).and_then(|next| {
                if let Some(
                    choice @ (InsertChoice::StackedUpperWood | InsertChoice::StackedUpperGlass),
                ) = draft.choice
                {
                    crate::planning::stack_upper(
                        &next,
                        item.id(),
                        if choice == InsertChoice::StackedUpperGlass {
                            DoorInfill::Glass
                        } else {
                            DoorInfill::Wood
                        },
                    )
                } else {
                    Ok(next)
                }
            })
        };
        match &proposed {
            Ok(_) => {
                ui.label("Fits this selected space. Neighboring items will stay in place.");
            }
            Err(error) => {
                ui.colored_label(Color32::from_rgb(170, 45, 25), error);
            }
        }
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
            | InsertChoice::Tall
    ) {
        let kind = match choice {
            InsertChoice::Sink => CabinetKind::Sink,
            InsertChoice::Upper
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
        if choice == InsertChoice::OneDrawer {
            c.sections[0].fronts = crate::planning::drawer_fronts(1);
        }
        if choice == InsertChoice::TwoDrawers {
            c.sections[0].fronts = crate::planning::drawer_fronts(2);
        }
        if choice == InsertChoice::DrawerDoors {
            c.sections[0].fronts = vec![
                Front::new(FrontKind::Drawer),
                Front::new(FrontKind::DoorPair),
            ];
            c.sections[0].fronts[0].height = Some(l("6"));
        }
        if choice == InsertChoice::Doors {
            c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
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
            InsertChoice::Dishwasher => Some(ApplianceKind::Dishwasher),
            InsertChoice::IceMachine => Some(ApplianceKind::IceMachine),
            InsertChoice::Refrigerator => Some(ApplianceKind::Refrigerator),
            InsertChoice::Freezer => Some(ApplianceKind::Freezer),
            InsertChoice::WineCooler => Some(ApplianceKind::WineCooler),
            _ => None,
        };
        if let Some(kind) = preset_kind {
            return GapItem::opening(crate::appliances::preset(kind, run, gap.row, gap.start));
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
            | InsertChoice::Refrigerator
            | InsertChoice::Freezer
            | InsertChoice::IceMachine
            | InsertChoice::WineCooler
            | InsertChoice::UndercounterFridge
            | InsertChoice::UndercounterAppliance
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
        InsertChoice::Bookcase => 4,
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
