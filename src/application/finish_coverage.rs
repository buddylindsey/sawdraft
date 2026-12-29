//! Public application vocabulary for shared structural finish exposure.
pub(super) use crate::finish_coverage::suggestions;
pub use crate::finish_coverage::{
    FinishCoverageFace, FinishCoverageSuggestion, FinishCoverageTarget,
};

use super::{ChangePreview, Session};
use crate::model::{FinishFaceMode, Surface};

impl Session {
    /// Deliberately replace selected physical cabinet faces in one review.
    /// Finish panels must already be enabled; this does not enable unrelated Auto
    /// faces or change the logical owner's material and coverage settings.
    pub fn preview_cabinet_finish_replacement(
        &self,
        id: &str,
        faces: &[FinishCoverageFace],
    ) -> Result<ChangePreview, String> {
        if faces.is_empty() {
            return Err("Select at least one cabinet finish face".into());
        }
        if faces.contains(&FinishCoverageFace::Front) {
            return Err("Cabinet finish coverings apply only to left, right and back faces".into());
        }
        let cabinet = self.project().cabinet(id).ok_or("Select a cabinet")?.2;
        let view = self
            .project()
            .construction(cabinet)
            .ok_or("Missing construction profile")?;
        if !view.finish_enabled() {
            return Err("Enable finish panels before replacing cabinet treatments".into());
        }

        let mut next = self.project().clone();
        let cabinet = next.cabinet_mut(id).expect("existing physical cabinet");
        let settings = cabinet.finish_panels.get_or_insert_with(Default::default);
        let mut notes = Vec::new();
        for (face, label, surface, mode) in [
            (
                FinishCoverageFace::Left,
                "left",
                &mut cabinet.surfaces.left,
                &mut settings.faces.left,
            ),
            (
                FinishCoverageFace::Right,
                "right",
                &mut cabinet.surfaces.right,
                &mut settings.faces.right,
            ),
            (
                FinishCoverageFace::Back,
                "back",
                &mut cabinet.surfaces.back,
                &mut settings.faces.back,
            ),
        ] {
            if !faces.contains(&face) {
                continue;
            }
            let treatment = match surface {
                Surface::PlainPanel => "plain applied panel",
                Surface::DecorativePanel => "decorative applied panel and trim",
                Surface::Unfinished => "unfinished carcass",
                Surface::FinishedCarcass => "finished carcass",
            };
            notes.push(format!(
                "{}: replace {label} {treatment} with a finish covering.",
                cabinet.name
            ));
            if matches!(surface, Surface::PlainPanel | Surface::DecorativePanel) {
                *surface = Surface::Unfinished;
            }
            *mode = FinishFaceMode::Cover;
        }
        let mut preview = self.preview_project(next);
        preview.annotate(notes);
        Ok(preview)
    }
}
