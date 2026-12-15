//! Appliance-first placement also works when the base band is completely occupied.
use super::*;
use crate::{
    appliances,
    layout::{self, Gap, GapItem},
};

pub(super) struct ApplianceDraft {
    run_id: String,
    revision: u64,
    opening: ApplianceOpening,
    surface: Length,
    just_opened: bool,
}

impl DesignerApp {
    pub(super) fn begin_appliance(&mut self, project: &Project, kind: ApplianceKind) {
        let Some((_, run)) = layout::run(project, &self.run_id) else {
            self.status = "Add a wall or island first.".into();
            return;
        };
        let cabinet = run.cabinets.iter().find(|c| c.id == self.selected);
        let appliance = run
            .appliance_openings
            .iter()
            .find(|o| o.id == self.selected);
        let offset = cabinet
            .map(|c| c.offset)
            .or_else(|| appliance.map(|o| o.offset))
            .or_else(|| self.selected_gap.as_ref().map(|g| g.start))
            .unwrap_or(run.filler_left);
        let surface = cabinet
            .filter(|c| matches!(c.kind, CabinetKind::Base | CabinetKind::Sink))
            .map(|c| c.height + run.external_top_thickness)
            .unwrap_or(run.counter_height);
        let row = cabinet
            .map(|c| c.row)
            .or_else(|| appliance.map(|o| o.row))
            .or_else(|| {
                self.selected_gap
                    .as_ref()
                    .filter(|g| g.run_id == run.id)
                    .map(|g| g.row)
            })
            .unwrap_or(self.face);
        let mut opening = appliances::preset(kind, run, row, offset);
        if kind == ApplianceKind::Cooktop {
            opening.mount_height = surface;
        }
        if matches!(kind, ApplianceKind::Cooktop | ApplianceKind::RangeHood)
            && let Some(width) = cabinet
                .map(|c| c.width)
                .or_else(|| appliance.map(|o| o.width))
        {
            opening.offset = offset + ((width - opening.width) / 2).max(Length::ZERO);
        }
        self.clear_appliance_fields();
        self.appliance_dialog = Some(ApplianceDraft {
            run_id: run.id.clone(),
            revision: self.session.project().revision,
            opening,
            surface,
            just_opened: true,
        });
    }

    fn clear_appliance_fields(&mut self) {
        self.buffers.retain(|k, _| !k.starts_with("appliance."));
        self.dirty_fields.retain(|k| !k.starts_with("appliance."));
        self.field_errors
            .retain(|k, _| !k.starts_with("appliance."));
        self.field_attempts
            .retain(|k, _| !k.starts_with("appliance."));
    }

    pub(super) fn appliance_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        let Some(mut draft) = self.appliance_dialog.take() else {
            return;
        };
        let misc = draft.opening.kind.is_misc_element();
        let opening_frame = draft.just_opened;
        draft.just_opened = false;
        let mut added = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::new("add_appliance")).show(ctx, |ui| {
            ui.set_width(460.);
            ui.heading(if misc { "Add miscellaneous element" } else { "Add appliance" });
            self.insertion_destination(ui, project, &draft.run_id, draft.opening.row);
            ui.style_mut().spacing.item_spacing = Vec2::new(8., 8.);
            ui.style_mut().text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.));
            ui.style_mut().text_styles.insert(egui::TextStyle::Button, appearance::bold(ctx, 14.));
            let height = (ctx.content_rect().height() - 190.).clamp(260., 620.);
            let mut candidate = None;
            let mut placement_error = None;
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                self.widget_rects.insert("appliance.viewport".into(), ui.clip_rect());
                let prior = draft.opening.kind;
                let kind = egui::ComboBox::from_id_salt("appliance_kind")
                    .selected_text(prior.label()).height(340.).show_ui(ui, |ui| {
                        ui.style_mut().spacing.interact_size.y = 20.;
                        ui.style_mut().spacing.button_padding.y = 3.;
                        ui.style_mut().spacing.item_spacing.y = 4.;
                        self.widget_rects.insert("appliance.choices_viewport".into(),ui.clip_rect());
                        for &kind in if misc { &ApplianceKind::MISC[..] } else { &ApplianceKind::ALL[..] } {
                            let r = ui.selectable_value(&mut draft.opening.kind, kind, kind.label());
                            self.remember(format!("appliance.kind.{kind:?}"), &r);
                        }
                    });
                self.remember("appliance.kind", &kind.response);
                if prior != draft.opening.kind && let Some((_, run)) = layout::run(project, &draft.run_id) {
                    let old = &draft.opening;
                    let mut next = appliances::preset(old.kind, run, old.row, old.offset);
                    next.id = old.id.clone();
                    if old.kind == ApplianceKind::Cooktop { next.mount_height = draft.surface; }
                    draft.opening = next;
                    self.clear_appliance_fields();
                }
                let o = &mut draft.opening;
                let r = ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(320.));
                self.remember("appliance.name", &r);
                self.length(ui, "appliance.width", if misc { "Width" } else { "Opening width" }, &mut o.width);
                self.length(ui, "appliance.height", if misc { "Height" } else { "Opening height" }, &mut o.height);
                self.length(ui, "appliance.depth", if misc { "Depth" } else { "Opening depth" }, &mut o.depth);
                self.length(ui, "appliance.offset", "From wall / island start", &mut o.offset);
                self.length(ui, "appliance.bottom", "Bottom above floor", &mut o.mount_height);
                if misc {
                    ui.small("Visual planning only. Reserves this space; no cabinet parts or purchase quantities are added.");
                    if o.kind == ApplianceKind::Fireplace {
                        ui.small("Include the fireplace manufacturer's heat, venting and combustible-clearance requirements in your reserved size before building nearby.");
                    }
                } else { ui.small("Editable planning sizes. Enter your appliance model and installation clearances in Details before building."); }
                if o.kind == ApplianceKind::Cooktop {
                    ui.small("Surface preview only. The actual body, cutout and clearance below the counter need the selected model's installation details.");
                } else if o.kind == ApplianceKind::RangeHood {
                    ui.small("Bottom height is a planning position, not an approved clearance above a range. Confirm the hood/cooking appliance and duct requirements.");
                }
                let target = appliances::target(project, &draft.run_id, o);
                if let Some((_, run)) = layout::run(project, &draft.run_id) {
                    let gap = target.clone().unwrap_or(Gap { run_id: run.id.clone(), row: o.row, z: o.mount_height, height: o.height, start: run.filler_left, end: run.length - run.filler_right - run.fitting_allowance });
                    self.insertion_preview(ui, project, &insert::InsertDraft::opening_preview(gap, o.clone(), draft.revision), false);
                }
                let proposed = if draft.revision != self.session.project().revision {
                    Err("The design changed. Cancel and reopen Add.".into())
                } else if o.name.trim().is_empty() {
                    Err("Enter a name for this item.".into())
                } else { target.and_then(|gap| layout::place_in_gap(project, &gap, &GapItem::opening(o.clone()))) };
                let proposed = proposed.and_then(|next| self.check_insertion(next,project));
                match proposed {
                    Ok(next) => { candidate = Some(next); }
                    Err(error) => { placement_error = Some(error); }
                }
            });
            ui.separator();
            if let Some(error) = placement_error { ui.colored_label(appearance::RED, error); }
            else if candidate.is_some() { ui.colored_label(appearance::GREEN, "Fits at this position and height."); }
            ui.horizontal(|ui| {
                let invalid_input = self.field_errors.keys().any(|k| k.starts_with("appliance."));
                let r = ui.add_enabled(candidate.is_some() && !invalid_input, egui::Button::new(egui::RichText::new(if misc { "Add element" } else { "Add appliance" }).color(Color32::WHITE)).fill(appearance::GREEN));
                self.remember("appliance.add", &r);
                if r.clicked() {
                    *project = candidate.take().expect("enabled candidate");
                    self.select(draft.opening.id.clone());
                    self.cabinet_id = None; self.show_details = Some(true);
                    self.status = if misc { "Element added. Edit its size and height above floor in Details." } else { "Appliance added. Dimensions and installation details remain editable." }.into();
                    added = true;
                }
                cancel |= self.button(ui, "appliance.cancel", "Cancel");
            });
        });
        if !opening_frame && !response.any_popup_open && !egui::Popup::is_any_open(ctx) {
            cancel |= response.backdrop_response.clicked()
                || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        }
        if added || cancel {
            self.clear_appliance_fields();
        } else {
            self.appliance_dialog = Some(draft);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contextual_appliances_follow_the_selected_island_row_instead_of_the_visible_face() {
        let mut p = defaults::empty_project();
        let mut run = Run::new("Island", RunKind::Island);
        run.length = l("96");
        run.fitting_allowance = Length::ZERO;
        let mut base = Cabinet::preset(CabinetKind::Base, "Back base");
        base.id = "back-base".into();
        base.row = 1;
        base.width = l("36");
        base.height = l("35");
        run.cabinets.push(base);
        let mut range = appliances::preset(ApplianceKind::Range, &run, 1, l("36"));
        range.id = "back-range".into();
        run.appliance_openings.push(range);
        p.rooms[0].runs = vec![run];
        let mut app = DesignerApp::new(
            p,
            Some(std::env::temp_dir().join(format!("island-appliances-{}.json", new_id("qa")))),
        );
        app.session.path = None;
        for (id, kind) in [
            ("back-base", ApplianceKind::Cooktop),
            ("back-range", ApplianceKind::RangeHood),
        ] {
            app.select(id.into());
            assert_eq!(app.face, 0);
            let p = app.session.project().clone();
            app.begin_appliance(&p, kind);
            let draft = app.appliance_dialog.take().unwrap();
            assert_eq!(draft.opening.row, 1);
            assert!(appliances::place(&p, &draft.run_id, &draft.opening).is_ok());
        }
    }
}
