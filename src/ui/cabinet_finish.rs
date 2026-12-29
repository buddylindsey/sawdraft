//! Buffered physical face choices. Session owns preparation, fit and parts.
use super::*;
use crate::application::{FinishCoverageFace as Face, FinishCoverageTarget as Target};

#[derive(Default)]
pub(super) struct CabinetFinishDraft {
    owner: String,
    session: uuid::Uuid,
    preview: Option<ChangePreview>,
    error: Option<String>,
    rows: Vec<FaceRow>,
}
struct FaceRow {
    target: Target,
    face: Face,
    mode: FinishFaceMode,
    effective: String,
}
fn face_key(face: Face) -> &'static str {
    match face {
        Face::Front => "front",
        Face::Left => "left",
        Face::Right => "right",
        Face::Back => "back",
    }
}
fn mode_slot(
    settings: &mut CabinetFinishPanels,
    target: Target,
    face: Face,
) -> &mut FinishFaceMode {
    match (target, face) {
        (Target::Cabinet, Face::Left) => &mut settings.faces.left,
        (Target::Cabinet, Face::Right) => &mut settings.faces.right,
        (Target::Cabinet, _) => &mut settings.faces.back,
        (Target::Kick, Face::Front) => &mut settings.base_faces.front,
        (Target::Kick, Face::Left) => &mut settings.base_faces.left,
        (Target::Kick, Face::Right) => &mut settings.base_faces.right,
        (Target::Kick, Face::Back) => &mut settings.base_faces.back,
    }
}
fn mode_label(mode: FinishFaceMode) -> &'static str {
    match mode {
        FinishFaceMode::Auto => "Auto",
        FinishFaceMode::Cover => "Cover",
        FinishFaceMode::LeaveUncovered => "Leave uncovered",
    }
}
impl CabinetFinishDraft {
    // Refresh only when a draft changes; repainting/scrolling never recalculates a candidate.
    fn refresh(&mut self, session: &Session, candidate: Project) {
        let preview = session.preview_project(candidate);
        self.error = session.validate_change(&preview).err();
        self.rows.clear();
        let candidate = preview.project();
        if let Some((_, run, c)) = candidate.cabinet(&self.owner) {
            let has_base = crate::placement::effective_platform(run, c).is_some();
            if let Some(view) = candidate.construction(c) {
                let mut settings = c.finish_panels.clone().unwrap_or_default();
                for suggestion in crate::finish_coverage::suggestions(candidate)
                    .into_iter()
                    .filter(|s| s.cabinet_id == self.owner)
                {
                    let target = suggestion.target;
                    let face = suggestion.face;
                    if target == Target::Kick && !has_base {
                        continue;
                    }
                    let mode = *mode_slot(&mut settings, target, face);
                    let covered = match (target, face) {
                        (Target::Cabinet, Face::Left) => view.finish_sides()[0],
                        (Target::Cabinet, Face::Right) => view.finish_sides()[1],
                        (Target::Cabinet, _) => view.finish_back(),
                        (Target::Kick, face) => view.finish_base_faces()[match face {
                            Face::Front => 0,
                            Face::Left => 1,
                            Face::Right => 2,
                            Face::Back => 3,
                        }],
                    };
                    self.rows.push(FaceRow {
                        target,
                        face,
                        mode,
                        effective: format!(
                            "{} → {}. Auto: {}",
                            mode_label(mode),
                            if covered { "Covered" } else { "Uncovered" },
                            suggestion.reason
                        ),
                    });
                }
            }
        }
        self.preview = Some(preview);
    }
}
impl DesignerApp {
    pub(super) fn cabinet_finish(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some(id) = self.cabinet_id.clone() else {
            return;
        };
        let enabled = project
            .cabinet(&id)
            .and_then(|(_, _, c)| project.construction(c))
            .is_some_and(|view| view.finish_enabled());
        let mut draft = std::mem::take(&mut self.cabinet_finish_draft);
        if !enabled {
            return;
        }
        if draft.owner != id
            || draft.session != self.session.instance_id()
            || draft
                .preview
                .as_ref()
                .is_some_and(|p| !self.session.preview_is_current(p))
        {
            draft = CabinetFinishDraft {
                owner: id.clone(),
                session: self.session.instance_id(),
                ..Default::default()
            };
        }
        ui.strong("Finish coverage");
        if draft.preview.is_none() {
            ui.small("Physical cabinet faces and its independent kick base.");
            if self.button(ui, "details.finish.edit", "Edit face coverage") {
                draft.refresh(&self.session, self.session.project().clone());
            }
        }
        if draft.preview.is_some() {
            if let Some((_, _, c)) = project.cabinet(&id) {
                let r = ui
                    .add(egui::Label::new(&c.name).truncate())
                    .on_hover_text(&c.name);
                self.remember("details.finish.owner", &r);
            }
            let mut change = None;
            for row in &draft.rows {
                let target = if row.target == Target::Cabinet {
                    "cabinet"
                } else {
                    "base"
                };
                let key = format!("details.finish.{target}.{}", face_key(row.face));
                ui.label(format!(
                    "{} {}",
                    if row.target == Target::Cabinet {
                        "Cabinet"
                    } else {
                        "Kick base"
                    },
                    face_key(row.face)
                ));
                ui.horizontal_wrapped(|ui| {
                    for (suffix, mode) in [
                        ("auto", FinishFaceMode::Auto),
                        ("cover", FinishFaceMode::Cover),
                        ("uncovered", FinishFaceMode::LeaveUncovered),
                    ] {
                        let r = ui.selectable_label(row.mode == mode, mode_label(mode));
                        self.remember(format!("{key}.{suffix}"), &r);
                        if r.clicked() && row.mode != mode {
                            change = Some((row.target, row.face, mode));
                        }
                    }
                });
                let r = ui.add(egui::Label::new(&row.effective).wrap());
                self.remember(format!("{key}.effective"), &r);
            }
            if let Some((target, face, mode)) = change {
                let mut candidate = draft.preview.as_ref().unwrap().project().clone();
                let c = candidate.cabinet_mut(&id).unwrap();
                *mode_slot(
                    c.finish_panels.get_or_insert_with(Default::default),
                    target,
                    face,
                ) = mode;
                draft.refresh(&self.session, candidate);
            }
            if let Some(error) = &draft.error {
                let r = ui.add(
                    egui::Label::new(egui::RichText::new(error).color(appearance::RED)).wrap(),
                );
                self.remember("details.finish.errors", &r);
            }
            ui.horizontal(|ui| {
                let apply = ui.add_enabled(
                    // A field losing focus may submit another edit in this frame.
                    // Let that candidate settle before accepting this reviewed snapshot.
                    draft.error.is_none()
                        && !self.transition_input_pending()
                        && project == self.session.project(),
                    egui::Button::new(egui::RichText::new("Apply coverage").color(Color32::WHITE))
                        .fill(appearance::GREEN)
                        .stroke(Stroke::new(1., appearance::GREEN)),
                );
                self.remember("details.finish.apply", &apply);
                if apply.clicked() {
                    let preview = draft.preview.take().unwrap();
                    if !preview.impacts().is_empty() {
                        self.pending = Some(preview);
                    } else {
                        match self.session.apply(preview) {
                            Ok(()) => {
                                *project = self.session.project().clone();
                                self.status = "Finish coverage updated.".into();
                            }
                            Err(error) => self.status = error,
                        }
                    }
                }
                if self.button(ui, "details.finish.cancel", "Cancel") {
                    draft.preview = None;
                }
            });
            ui.small("Choices stay buffered until Apply. Started physical work is reviewed before acceptance.");
        }
        self.cabinet_finish_draft = draft;
        ui.separator();
    }
}
