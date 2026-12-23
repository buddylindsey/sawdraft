use super::*;

impl DesignerApp {
    pub(super) fn bookcase_inspector(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        let Some(id) = self.cabinet_id.clone() else {
            return false;
        };
        let Some((_, run, group, first)) = crate::bookcase::group(project, &id) else {
            return false;
        };
        let run_id = run.id.clone();
        let row = first.row;
        let run_cabinets = run.cabinets.clone();
        let group_name = group.name.clone();
        let original_width = group.width;
        let original_depth = group.depth;
        let original_height = group.height;
        let base_height = group.base_height;
        let original_auto_height = group.auto_height;
        let mut width = original_width;
        let mut depth = original_depth;
        let mut height = if first
            .bookcase
            .as_ref()
            .and_then(|s| s.base_cabinet_id.as_ref())
            .is_some()
        {
            original_height - base_height
        } else {
            original_height
        };
        let mut auto_height = original_auto_height;
        let mut base_id = first
            .bookcase
            .as_ref()
            .and_then(|spec| spec.base_cabinet_id.clone());
        let match_width = first
            .bookcase
            .as_ref()
            .map(|s| s.match_base_width)
            .unwrap_or(base_id.is_some());
        let (module_ids, source, verified) = (
            group
                .columns
                .iter()
                .flat_map(|c| c.modules.iter())
                .cloned()
                .collect::<Vec<_>>(),
            group.source.clone(),
            group.construction_verified,
        );
        let _ = group;
        let shelf_list = crate::bookcase::shelves(project, &id);
        if let Some((index, (shelf_id, old_height, old_kind))) = shelf_list
            .iter()
            .enumerate()
            .find(|(_, s)| s.0 == self.selected)
        {
            ui.heading(format!("Shelf {}", index + 1));
            if self.button(ui, "bookcase.whole", "← Whole bookcase") {
                self.select(id.clone());
            }
            let mut elevation = *old_height;
            let mut kind = *old_kind;
            self.length(
                ui,
                &format!("bookcase.shelf.{shelf_id}.elevation"),
                "Above box bottom",
                &mut elevation,
            );
            ui.small("Measured above the bookcase bottom panel, excluding its plinth/support.");
            ui.horizontal_wrapped(|ui| {
                for (value, label) in [
                    (ShelfKind::Fixed, "Fixed"),
                    (ShelfKind::Adjustable, "Adjustable"),
                ] {
                    let r = ui.selectable_value(&mut kind, value, label);
                    self.remember(format!("bookcase.shelf.{shelf_id}.{value:?}"), &r);
                }
            });
            if elevation != *old_height || kind != *old_kind {
                match crate::bookcase::edit_shelf(project, &id, shelf_id, elevation, kind) {
                    Ok(next) => *project = next,
                    Err(error) => self.reject_edit(&error),
                }
            }
            return true;
        }
        let narrow = ui.ctx().content_rect().width() < 1200.;
        ui.label(
            egui::RichText::new(group_name.clone())
                .font(appearance::bold(ui.ctx(), if narrow { 21. } else { 25. })),
        );
        ui.heading("Placement");
        let mut on_base = base_id.is_some();
        let bases = run_cabinets
            .iter()
            .filter(|c| c.kind == CabinetKind::Base && c.bookcase.is_none() && c.row == row)
            .collect::<Vec<_>>();
        ui.horizontal_wrapped(|ui| {
            for (value, label, key) in [
                (false, "Floor-standing", "floor"),
                (true, "On base", "base"),
            ] {
                let response = ui.add_enabled(
                    !self.transition_input_pending() && (!value || !bases.is_empty()),
                    egui::Button::selectable(on_base == value, label),
                );
                if response.clicked() {
                    on_base = value;
                }
                response
                    .clone()
                    .on_disabled_hover_text("Add a base cabinet on this wall/island face first.");
                self.remember(format!("bookcase.placement.{key}"), &response);
            }
        });
        if on_base {
            if bases.is_empty() {
                ui.colored_label(
                    appearance::RED,
                    "No base cabinets are available in this run.",
                );
            } else {
                let mut picked = base_id
                    .clone()
                    .filter(|id| bases.iter().any(|c| c.id == *id))
                    .unwrap_or_else(|| bases[0].id.clone());
                let label = bases
                    .iter()
                    .find(|c| c.id == picked)
                    .map(|c| c.name.as_str())
                    .unwrap_or("Choose base cabinet");
                let response = egui::ComboBox::from_id_salt("bookcase.base")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        if self.transition_input_pending() {
                            ui.disable();
                        }
                        for base in &bases {
                            let response = ui.selectable_label(
                                picked == base.id,
                                format!("{} · {}", base.name, self.dimension(base.width)),
                            );
                            self.remember(format!("bookcase.base.{}", base.id), &response);
                            if response.clicked() {
                                picked = base.id.clone();
                            }
                        }
                    });
                self.remember("bookcase.base", &response.response);
                base_id = Some(picked);
            }
        } else {
            base_id = None;
        }
        if match_width && base_id.is_some() {
            if let Some(base) = base_id
                .as_deref()
                .and_then(|id| run_cabinets.iter().find(|c| c.id == id))
            {
                width = base.width;
            }
            ui.horizontal(|ui| {
                ui.label("Width");
                ui.strong(self.dimension(width));
                ui.small("· follows base");
            });
        } else {
            self.length(ui, "bookcase.width", "Width", &mut width);
        }
        ui.horizontal_wrapped(|ui| {
            self.length(ui, "bookcase.depth", "Depth", &mut depth);
        });
        ui.separator();
        ui.heading("Height");
        ui.add_enabled_ui(!self.transition_input_pending(), |ui| {
            ui.horizontal_wrapped(|ui| {
                let r = ui.selectable_value(&mut auto_height, true, "Fill to ceiling");
                self.remember("bookcase.height.fill", &r);
                let r = ui.selectable_value(&mut auto_height, false, "Set height");
                self.remember("bookcase.height.custom", &r);
            });
        });
        if auto_height {
            ui.strong(format!("{} high", self.dimension(height)));
        }
        if !auto_height {
            self.length(ui, "bookcase.height", "Overall height", &mut height);
        }
        if let Some(base) = base_id
            .as_deref()
            .and_then(|id| run_cabinets.iter().find(|c| c.id == id))
        {
            let top_thickness = project
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .find(|r| r.id == run_id)
                .map(|r| r.external_top_thickness)
                .unwrap_or(Length::ZERO);
            ui.small(format!(
                "Starts on the base top at {}.",
                self.dimension(base.height + top_thickness)
            ));
        } else {
            ui.small("Floor-standing height includes its independent plinth.");
        }

        let mut match_base_width = match_width;
        let response = ui.add_enabled(
            base_id.is_some() && !self.transition_input_pending(),
            egui::Checkbox::new(&mut match_base_width, "Match base width"),
        );
        self.remember("bookcase.match_base_width", &response);
        if width != original_width
            || depth != original_depth
            || (!auto_height
                && height
                    != if base_id.is_some() {
                        original_height - base_height
                    } else {
                        original_height
                    })
            || auto_height != original_auto_height
            || base_id != self.bookcase_base_id(project, &id)
            || match_base_width != match_width
        {
            match crate::bookcase::configure(
                project,
                &id,
                width,
                depth,
                if auto_height { None } else { Some(height) },
                base_id,
                match_base_width,
            ) {
                Ok(next) => *project = next,
                Err(error) => self.status = error,
            }
        }

        ui.separator();
        self.crown_editor(ui, project, &id);
        ui.heading("Shelves");
        let mut count = shelf_list.len();
        ui.horizontal_wrapped(|ui| {
            ui.label("Shelf count");
            let response = ui.add_enabled(
                !self.transition_input_pending(),
                egui::DragValue::new(&mut count)
                    .range(0..=64)
                    .speed(1)
                    .min_decimals(0)
                    .max_decimals(0),
            );
            self.remember("bookcase.shelf_count", &response);
            if response.changed() {
                match crate::bookcase::set_shelf_count(project, &id, count, ShelfKind::Adjustable) {
                    Ok(next) => *project = next,
                    Err(error) => self.status = error,
                }
            }
            if self.button(ui, "bookcase.space_evenly", "Space evenly") {
                match crate::bookcase::space_evenly(project, &id) {
                    Ok(next) => *project = next,
                    Err(error) => self.status = error,
                }
            }
        });
        let adjustable = shelf_list
            .iter()
            .all(|(_, _, kind)| *kind == ShelfKind::Adjustable);
        let mut all_adjustable = adjustable;
        let response = ui.checkbox(&mut all_adjustable, "Adjustable shelves");
        self.remember("bookcase.adjustable", &response);
        if response.changed() {
            match crate::bookcase::set_shelf_kind(
                project,
                &id,
                if all_adjustable {
                    ShelfKind::Adjustable
                } else {
                    ShelfKind::Fixed
                },
            ) {
                Ok(next) => *project = next,
                Err(error) => self.reject_edit(&error),
            }
        }
        let selected_shelf = shelf_list
            .iter()
            .any(|(shelf_id, _, _)| shelf_id == &self.selected);
        let details = self
            .editor_disclosure(
                ui,
                "Adjust shelf heights",
                "bookcase.shelf_details",
                selected_shelf,
            )
            .show(ui, |ui| {
                for (index, (shelf_id, mut elevation, kind)) in
                    shelf_list.iter().cloned().enumerate()
                {
                    ui.push_id(format!("bookcase_shelf_{shelf_id}"), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("Shelf {}", index + 1));
                            self.length(
                                ui,
                                &format!("bookcase.shelf.{shelf_id}.elevation"),
                                "Above bottom",
                                &mut elevation,
                            );
                            let mut next_kind = kind;
                            for (value, label) in [
                                (ShelfKind::Fixed, "Fixed"),
                                (ShelfKind::Adjustable, "Adjustable"),
                            ] {
                                let response = ui.selectable_value(&mut next_kind, value, label);
                                self.remember(
                                    format!("bookcase.shelf.{shelf_id}.{value:?}"),
                                    &response,
                                );
                            }
                            if elevation != shelf_list[index].1 || next_kind != shelf_list[index].2
                            {
                                match crate::bookcase::edit_shelf(
                                    project, &id, &shelf_id, elevation, next_kind,
                                ) {
                                    Ok(next) => *project = next,
                                    Err(error) => self.status = error,
                                }
                            }
                        });
                    });
                }
            });
        self.remember_disclosure("bookcase.shelf_details", &details);

        let disclosure = self
            .editor_disclosure(
                ui,
                "Source & construction checks",
                "Source & construction checks",
                false,
            )
            .show(ui, |ui| {
                ui.label(if source.trim().is_empty() {
                    "No source recorded."
                } else {
                    &source
                });
                let source_buffer = self
                    .buffers
                    .entry("bookcase.source".into())
                    .or_insert_with(|| source.clone());
                let response = ui.add(
                    egui::TextEdit::singleline(source_buffer)
                        .hint_text("Source / verification notes")
                        .desired_width(ui.available_width()),
                );
                self.remember("bookcase.source", &response);
                if response.changed() {
                    self.dirty_fields.insert("bookcase.source".into());
                }
                let source_commit = self.submit_active_inputs
                    || response.lost_focus()
                    || response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let source_text = self
                    .buffers
                    .get("bookcase.source")
                    .cloned()
                    .unwrap_or_default();
                let mut construction_verified = verified;
                let response = ui.checkbox(&mut construction_verified, "Construction verified");
                self.remember("bookcase.construction_verified", &response);
                if source_commit && source_text != source || response.changed() {
                    match crate::bookcase::set_verification(
                        project,
                        &id,
                        source_text,
                        construction_verified,
                    ) {
                        Ok(next) => {
                            *project = next;
                            self.dirty_fields.remove("bookcase.source");
                            self.resolve_input_error("bookcase.source");
                        }
                        Err(error) => {
                            self.field_errors
                                .insert("bookcase.source".into(), error.clone());
                            self.status = error;
                        }
                    }
                } else if source_commit {
                    self.dirty_fields.remove("bookcase.source");
                    self.resolve_input_error("bookcase.source");
                }
                if let Some(error) = self.field_errors.get("bookcase.source").cloned() {
                    let response = ui.colored_label(appearance::RED, error);
                    self.remember("error.bookcase.source", &response);
                }
                if !verified {
                    ui.colored_label(
                        appearance::AMBER_INK,
                        "Unverified construction remains a project check.",
                    );
                }
            });
        self.remember_disclosure("bookcase.verification", &disclosure);

        ui.small(format!("{} case modules", module_ids.len()));
        if self.button(ui, "bookcase.split", "Split modules") {
            match crate::bookcase::split(project, &id) {
                Ok(next) => {
                    self.status = if next == *project {
                        "The bookcase modules already fit the current stock limits."
                    } else {
                        "Bookcase modules split to fit the stock limits."
                    }
                    .into();
                    *project = next;
                }
                Err(error) => self.status = error,
            }
        }
        let _ = run_id;
        true
    }

    fn bookcase_base_id(&self, project: &Project, id: &str) -> Option<String> {
        let (_, _, _, first) = crate::bookcase::group(project, id)?;
        first
            .bookcase
            .as_ref()
            .and_then(|spec| spec.base_cabinet_id.clone())
    }
}
