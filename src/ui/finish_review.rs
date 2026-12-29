//! Buffered coverage presentation; physical changes belong to Session.
use super::*;
use crate::application::{FinishCoverageFace as Face, FinishCoverageTarget as Target};
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct FinishReview {
    pub replacements: Vec<(String, Face)>,
    pub error: Option<String>,
    rows: Vec<ReviewRow>,
    sizes: Vec<(String, String)>,
    validation: Option<Result<(), String>>,
    #[cfg(test)]
    validation_count: std::rc::Rc<std::cell::Cell<usize>>,
}
struct ReviewRow {
    id: String,
    face: Face,
    target: Target,
    text: String,
    replaceable: bool,
    enabled: bool,
}
fn face_key(face: Face) -> &'static str {
    match face {
        Face::Front => "front",
        Face::Left => "left",
        Face::Right => "right",
        Face::Back => "back",
    }
}
impl FinishReview {
    pub fn display_validation(
        &mut self,
        session: &Session,
        preview: &ChangePreview,
    ) -> Result<(), String> {
        // The pending candidate is immutable until refresh replaces it. Always
        // check freshness, even when its full display validation is already warm.
        // Session::apply still performs authoritative validation on acceptance.
        if !session.preview_is_current(preview) {
            return Err("This preview is out of date. Generate a fresh review of the current project before applying it.".into());
        }
        self.validation
            .get_or_insert_with(|| {
                #[cfg(test)]
                {
                    self.validation_count.set(self.validation_count.get() + 1);
                }
                session.validate_change(preview)
            })
            .clone()
    }

    pub fn refresh(&mut self, accepted: &Project, preview: &ChangePreview) {
        self.validation = None;
        self.rows.clear();
        self.sizes.clear();
        let candidate = preview.project();
        for suggestion in crate::finish_coverage::suggestions(candidate) {
            let id = &suggestion.cabinet_id;
            let Some((_, run, c)) = candidate.cabinet(id) else {
                continue;
            };
            let Some((_, old_run, old)) = accepted.cabinet(id) else {
                continue;
            };
            let face = suggestion.face;
            let target = suggestion.target;
            if !self.sizes.iter().any(|(key, _)| key == id) {
                let before = crate::placement::envelope(accepted, old_run, old);
                let after = crate::placement::envelope(candidate, run, c);
                self.sizes.push((id.clone(), format!(
                    "{} · Finished width: {} → {}; height: {} → {}; depth: {} → {}. Box and position retained.",
                    c.name, before.width, after.width, before.height, after.height, before.depth, after.depth
                )));
            }
            let surface = match (target, face) {
                (Target::Cabinet, Face::Left) => Some(old.surfaces.left),
                (Target::Cabinet, Face::Right) => Some(old.surfaces.right),
                (Target::Cabinet, Face::Back) => Some(old.surfaces.back),
                _ => None,
            };
            let treatment = match surface {
                Some(Surface::PlainPanel) => "plain applied panel",
                Some(Surface::DecorativePanel) => "decorative applied panel and trim",
                Some(Surface::FinishedCarcass) => "finished carcass",
                Some(Surface::Unfinished) => "unfinished carcass",
                None => "independent kick base",
            };
            let settings = c.finish_panels.clone().unwrap_or_default();
            let mode = match (target, face) {
                (Target::Cabinet, Face::Left) => settings.faces.left,
                (Target::Cabinet, Face::Right) => settings.faces.right,
                (Target::Cabinet, _) => settings.faces.back,
                (Target::Kick, Face::Front) => settings.base_faces.front,
                (Target::Kick, Face::Left) => settings.base_faces.left,
                (Target::Kick, Face::Right) => settings.base_faces.right,
                (Target::Kick, Face::Back) => settings.base_faces.back,
            };
            let covered = candidate
                .construction(c)
                .is_some_and(|view| match (target, face) {
                    (Target::Cabinet, Face::Left) => view.finish_sides()[0],
                    (Target::Cabinet, Face::Right) => view.finish_sides()[1],
                    (Target::Cabinet, _) => view.finish_back(),
                    (Target::Kick, face) => view.finish_base_faces()[match face {
                        Face::Front => 0,
                        Face::Left => 1,
                        Face::Right => 2,
                        Face::Back => 3,
                    }],
                });
            let replaceable = matches!(
                surface,
                Some(Surface::PlainPanel | Surface::DecorativePanel)
            );
            let replacing = self.replacements.contains(&(id.clone(), face));
            let proposal = if replacing {
                "replace with one finish covering"
            } else if replaceable && covered {
                "existing panel retained; explicit replacement required before covering"
            } else if covered {
                "add / retain one finish covering"
            } else {
                "leave existing treatment; no new covering"
            };
            let mode = match mode {
                FinishFaceMode::Auto => "Auto",
                FinishFaceMode::Cover => "Cover",
                FinishFaceMode::LeaveUncovered => "Leave uncovered",
            };
            let material = candidate
                .construction(c)
                .and_then(|view| candidate.material(view.finish_material().material_id()))
                .map(|material| {
                    if material.nominal.trim().is_empty() {
                        material.name.clone()
                    } else {
                        format!("{} (nominal {})", material.name, material.nominal)
                    }
                })
                .unwrap_or_else(|| "Unresolved finish material — choose an available finish material in Project settings → Materials".into());
            self.rows.push(ReviewRow {
                id: id.clone(), face, target, replaceable,
                enabled: candidate.construction(c).is_some_and(|view| view.finish_enabled()),
                text: format!("{} / {} · {} {}: existing {treatment}. {mode} → {proposal}. Finish material: {material}. Auto: {}", run.name, c.name,
                    if target == Target::Cabinet {"cabinet"} else {"kick base"}, face_key(face), suggestion.reason),
            });
        }
    }
}
impl DesignerApp {
    pub(super) fn finish_review_impacts(&mut self, ui: &mut egui::Ui, preview: &ChangePreview) {
        ui.strong("Started physical work");
        let text = if preview.impacts().is_empty() {
            "No recorded cut or assembled parts change.".to_owned()
        } else {
            preview.impacts().iter().map(|impact| {
                let before = &impact.before;
                let (cut, assembled) = self.session.project().progress.get(&impact.part_id)
                    .map_or((0, 0), |record| record.quantities(before.quantity));
                let after = impact.after.as_ref().map(|p| format!("{} × {} × {} · {}", p.width, p.length, p.thickness, p.material_id))
                    .unwrap_or_else(|| "removed from this design".into());
                format!("{} [{}] · recorded {cut} cut / {assembled} assembled\nBefore: {} × {} × {} · {}\nAfter: {after}",
                    impact.name, impact.part_id, before.width, before.length, before.thickness, before.material_id)
            }).collect::<Vec<_>>().join("\n\n")
        };
        let r = ui.add(egui::Label::new(text).wrap());
        self.remember("finish.review.impacts", &r);
        for impact in preview.impacts() {
            egui::CollapsingHeader::new(format!("Full old/new part details · {}", impact.part_id))
                .id_salt((&impact.part_id, "finish_review_details"))
                .show(ui, |ui| {
                    if impact
                        .after
                        .as_ref()
                        .is_some_and(|after| after.machining != impact.before.machining)
                    {
                        ui.label("Machining changes — inspect the new part drawing before rework.");
                    }
                    ui.add(
                        egui::Label::new(
                            serde_json::to_string_pretty(&(&impact.before, &impact.after))
                                .unwrap_or_default(),
                        )
                        .wrap(),
                    );
                });
        }
        ui.separator();
    }
    pub(super) fn open_finish_review(&mut self) {
        if self.pending.is_some() {
            return;
        }
        match self.session.preview_finish_coverage_review(&[]) {
            Ok(preview) => {
                let mut review = FinishReview::default();
                review.refresh(self.session.project(), &preview);
                self.finish_review = Some(review);
                self.pending = Some(preview);
            }
            Err(error) => self.status = error,
        }
    }
    pub(super) fn finish_review_rows(
        &mut self,
        ui: &mut egui::Ui,
        review: &mut FinishReview,
        preview: &ChangePreview,
    ) -> bool {
        ui.label("Proposed project Auto coverage. Existing applied panels require explicit replacement. Cancel discards this review.");
        let mut changed = false;
        for (id, size) in &review.sizes {
            let r = ui.add(egui::Label::new(size).wrap());
            self.remember(format!("finish.review.size.{id}"), &r);
        }
        ui.separator();
        for row in &review.rows {
            let target = if row.target == Target::Cabinet {
                "cabinet"
            } else {
                "kick"
            };
            let face = face_key(row.face);
            let r = ui.add(egui::Label::new(&row.text).wrap());
            self.remember(format!("finish.review.row.{}.{target}.{face}", row.id), &r);
            if row.replaceable {
                let mut selected = review.replacements.contains(&(row.id.clone(), row.face));
                let r = ui.add_enabled(
                    row.enabled && self.session.preview_is_current(preview),
                    egui::Checkbox::new(
                        &mut selected,
                        "Replace this applied treatment with a finish covering",
                    ),
                );
                self.remember(format!("finish.review.replace.{}.{face}", row.id), &r);
                if r.changed() {
                    review
                        .replacements
                        .retain(|(id, f)| id != &row.id || f != &row.face);
                    if selected {
                        review.replacements.push((row.id.clone(), row.face));
                    }
                    changed = true;
                }
            }
            ui.separator();
        }
        changed
    }
}
