use super::*;

/// Result of submitting buffered editors through their ordinary candidate paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InputSubmission {
    Ready,
    Invalid,
    ReviewRequired,
}

impl DesignerApp {
    pub(super) fn input_submission_outcome(&self) -> InputSubmission {
        if self.pending.is_some() {
            InputSubmission::ReviewRequired
        } else if !self.dirty_fields.is_empty() || !self.field_errors.is_empty() {
            InputSubmission::Invalid
        } else {
            InputSubmission::Ready
        }
    }

    /// Only successful validation (or an explicit Keep previous) resolves an input
    /// obligation; generic editor cleanup must not release a pending command.
    pub(super) fn resolve_input_error(&mut self, key: &str) {
        self.transition
            .unresolved_inputs
            .remove(&(self.input_entity.clone(), key.into()));
        self.field_errors.remove(key);
    }

    pub(super) fn dimension(&self, value: Length) -> String {
        self.units.format(value)
    }
    pub(super) fn clear_input_drafts(&mut self) {
        self.field_disclosures.clear();
        self.buffers.clear();
        self.dirty_fields.clear();
        self.field_attempts.clear();
        self.field_errors.clear();
    }
    /// A reviewed repair may coexist with other rejected fields. Refresh the
    /// accepted values without losing those fields' drafts or validation evidence.
    pub(super) fn clear_resolved_input_drafts(&mut self) {
        if !self.transition_input_pending() {
            self.clear_input_drafts();
            return;
        }
        let unresolved = &self.transition.unresolved_inputs;
        let entity = &self.input_entity;
        let keep = |key: &String| unresolved.contains(&(entity.clone(), key.clone()));
        self.buffers.retain(|key, _| keep(key));
        self.dirty_fields.retain(keep);
        self.field_attempts.retain(|key, _| keep(key));
        self.field_errors.retain(|key, _| keep(key));
    }
    pub(super) fn reject_edit(&mut self, error: &str) {
        self.status = format!("Edit rejected — accepted design unchanged. {error}");
        for (key, (attempt, accepted)) in &self.field_attempts {
            self.buffers.insert(key.clone(), accepted.clone());
            self.field_errors.insert(
                key.clone(),
                format!(
                    "Not applied: {attempt}. Accepted value: {}. {error}",
                    if accepted.is_empty() {
                        "not specified"
                    } else {
                        accepted
                    }
                ),
            );
        }
        self.dirty_fields.clear();
    }
    pub(super) fn length(&mut self, ui: &mut egui::Ui, key: &str, label: &str, value: &mut Length) {
        let mut optional = Some(*value);
        self.measurement_input(ui, key, label, &mut optional, false);
        if let Some(v) = optional {
            *value = v;
        }
    }
    pub(super) fn optional_length(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Option<Length>,
    ) {
        self.measurement_input(ui, key, label, value, true);
    }
    fn measurement_input(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Option<Length>,
        optional: bool,
    ) {
        let accepted = value.map(|v| self.units.input(v)).unwrap_or_default();
        let exact = value
            .map(|v| v.to_string())
            .unwrap_or_else(|| "not specified".into());
        let automatic = key.starts_with("front.")
            || key.starts_with("drawer.")
            || key.starts_with("section.")
            || key == "fridge.top_height";
        let hint = if !optional {
            "Measurement"
        } else if automatic {
            "Automatic"
        } else {
            "Not specified"
        };
        let mut commit = None;
        ui.horizontal_wrapped(|ui|{
            let basic=self.destination==Destination::Design && self.workspace==Workspace::Elevation && self.detail_return.is_none() && matches!(key,"cabinet.width"|"cabinet.height"|"cabinet.depth"|"cabinet.mount");
            if basic {ui.add_sized([52.,30.],egui::Label::new(label).wrap().halign(egui::Align::LEFT));}else{ui.label(label);}
            let text=self.buffers.entry(key.into()).or_insert_with(||accepted.clone());
            let width=if key.starts_with("design."){if ui.ctx().content_rect().width()<1200.{72.}else{94.}}else if basic{85.}else{105.};
            let prominent=basic||key.starts_with("design.");
            let r=ui.add(egui::TextEdit::singleline(text).id_salt(key).hint_text(hint).desired_width(width).font(egui::FontId::proportional(if basic{18.}else if prominent{16.}else{14.})).margin(if prominent{egui::Margin::symmetric(8,7)}else{egui::Margin::symmetric(6,3)}));
            if r.changed(){self.dirty_fields.insert(key.into());}
            if (self.submit_active_inputs||r.lost_focus()||r.has_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter))) && (self.dirty_fields.remove(key) || r.has_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter)) && self.field_errors.contains_key(key)){commit=Some(text.clone());}
            self.remember(key,&r);
            if value.is_some_and(|v|self.units.format(v).starts_with('≈')) {ui.small("≈").on_hover_text(format!("Display approximation. Exact stored value: {exact}. No rounding is applied to construction."));}
            r.on_hover_text(format!("Exact stored value: {exact}. Enter fractions, inches or mm. Only deliberately edited text is applied."));
        });
        if let Some(attempt) = commit {
            let parsed = if optional && attempt.trim().is_empty() {
                Ok(None)
            } else {
                attempt.parse::<Length>().map(Some)
            };
            match parsed {
                Ok(next) => {
                    self.resolve_input_error(key);
                    if *value != next {
                        self.field_attempts
                            .insert(key.into(), (attempt, accepted.clone()));
                        *value = next;
                    } else {
                        self.buffers.insert(key.into(), accepted.clone());
                    }
                }
                Err(error) => {
                    self.buffers.insert(key.into(), accepted.clone());
                    self.field_errors.insert(
                        key.into(),
                        format!(
                            "Not applied: {attempt}. Accepted value: {}. {error}",
                            if accepted.is_empty() {
                                "not specified"
                            } else {
                                &accepted
                            }
                        ),
                    );
                    self.status="Measurement rejected — accepted design unchanged. Correct the marked field.".into();
                }
            }
        }
        if let Some(error) = self.field_errors.get(key).cloned() {
            let r = ui.colored_label(Color32::from_rgb(170, 45, 25), error);
            self.remember(format!("error.{key}"), &r);
        }
    }
}

/// Scroll content moves vertically; only its horizontal bounds narrow the clip rectangle.
pub(super) fn scroll_viewport(ui: &egui::Ui) -> Rect {
    let clip = ui.clip_rect();
    let content = ui.max_rect();
    Rect::from_min_max(
        Pos2::new(clip.left().max(content.left()), clip.top()),
        Pos2::new(clip.right().min(content.right()), clip.bottom()),
    )
}
