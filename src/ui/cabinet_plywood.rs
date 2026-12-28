//! Sparse logical-owner edits, rebased through Session operations before submission.
use super::plywood_selection::role_key;
use super::*;
use crate::application::PlywoodBuyingProblem;
use crate::construction::{CabinetSelectionOrigin, MaterialRole, PlywoodSelection, PlywoodSource};

#[derive(Default)]
pub(super) struct CabinetPlywoodDraft {
    owner: String,
    session_id: uuid::Uuid,
    validation: Option<String>,
    pub(super) open: bool,
    pub(super) parts: bool,
    pub(super) reveal_finish: bool,
    finish: Option<Option<PlywoodChoice>>,
    whole: Option<Option<String>>,
    roles: BTreeMap<MaterialRole, Option<String>>,
    preview: Option<ChangePreview>,
}
impl CabinetPlywoodDraft {
    fn preview(&self, session: &Session) -> Result<ChangePreview, String> {
        let mut candidate = if let Some(value) = &self.whole {
            session
                .preview_replace_cabinet_plywood(&self.owner, value.as_deref())?
                .project()
                .clone()
        } else {
            session.project().clone()
        };
        for (role, value) in &self.roles {
            let scratch = Session::new(candidate);
            candidate = scratch
                .preview_cabinet_plywood_role(&self.owner, *role, value.as_deref())?
                .project()
                .clone();
        }
        if let Some(choice) = &self.finish {
            let scratch = Session::new(candidate);
            candidate = scratch
                .preview_cabinet_finish_material(&self.owner, choice.clone())?
                .project()
                .clone();
        }
        Ok(session.preview_project(candidate))
    }
}
impl DesignerApp {
    /// Keep an unresolved specification visible without displacing basic controls
    /// with the full material editor or optional buying/price repairs.
    pub(super) fn cabinet_plywood_notice(&mut self, ui: &mut egui::Ui, project: &Project) {
        let Some(owner) = self.cabinet_id.as_deref().and_then(|id| {
            project
                .cabinet(id)
                .and_then(|(_, _, c)| project.construction(c))
                .map(|view| view.owner().root().id.as_str())
        }) else {
            return;
        };
        let Ok(report) = self.cached_reports(true) else {
            return;
        };
        if report.plywood.iter().any(|diagnostic| {
            matches!(
                diagnostic.problem,
                PlywoodBuyingProblem::MissingVariant {
                    nominal_thickness: None,
                    ..
                }
            ) && diagnostic
                .affected
                .iter()
                .any(|part| part.owner_id == owner)
        }) {
            ui.label(
                egui::RichText::new(
                    "Plywood nominal requirement is unknown. Review material choices below.",
                )
                .small()
                .color(appearance::AMBER_INK),
            );
        }
    }

    pub(super) fn cabinet_plywood(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some(id) = self.cabinet_id.clone() else {
            return;
        };
        let Some(view) = project
            .cabinet(&id)
            .and_then(|(_, _, c)| project.construction(c))
        else {
            return;
        };
        let owner = view.owner().root().id.clone();
        let mut draft = std::mem::take(&mut self.cabinet_plywood_draft);
        if draft.owner != owner || draft.session_id != self.session.instance_id() {
            draft = CabinetPlywoodDraft {
                owner,
                session_id: self.session.instance_id(),
                ..Default::default()
            };
        }
        if draft
            .preview
            .as_ref()
            .is_some_and(|p| !self.session.preview_is_current(p))
        {
            draft.preview = None;
        }
        if draft.open && draft.preview.is_none() {
            match draft.preview(&self.session) {
                Ok(p) => {
                    draft.validation = self.session.validate_change(&p).err();
                    draft.preview = Some(p);
                }
                Err(e) => {
                    ui.colored_label(appearance::RED, e);
                }
            }
        }
        let candidate = draft
            .preview
            .as_ref()
            .map_or(project as &Project, |p| p.project());
        self.cabinet_plywood_labels(ui, candidate, &id, None);
        if let Some(view) = candidate
            .cabinet(&id)
            .and_then(|(_, _, c)| candidate.construction(c))
        {
            self.finish_selection_labels(
                ui,
                "details.plywood.finish",
                candidate,
                view.finish_material(),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if self.button(ui, "details.plywood.customize", "Customize") {
                draft.open = true;
            }
            if self.button(ui, "details.plywood.reset", "Use default") {
                draft.open = true;
                draft.whole = Some(None);
                draft.roles.clear();
                draft.preview = None;
            }
        });
        if draft.open {
            ui.small("Whole plywood replaces all part choices. Part choices refine it; hardwood and supporting bases stay independent.");
            let candidate = draft
                .preview
                .as_ref()
                .map_or(project as &Project, |p| p.project());
            let mut general = candidate
                .cabinet(&id)
                .and_then(|(_, _, c)| candidate.construction(c))
                .and_then(|v| v.owner().root().plywood_general_id.clone());
            ui.label("Whole plywood");
            if self.plywood_family_picker(ui, "details.plywood.general", &mut general, candidate) {
                draft.whole = Some(general);
                draft.roles.clear();
                draft.preview = None;
            }
            let heading = ui.label("Finish coverings (nominal 1/4 inch)");
            if draft.reveal_finish {
                heading.scroll_to_me(Some(egui::Align::Min));
                draft.reveal_finish = false;
            }
            let candidate = draft
                .preview
                .as_ref()
                .map_or(project as &Project, |p| p.project());
            let choice = candidate
                .cabinet(&draft.owner)
                .and_then(|(_, _, c)| c.finish_panels.as_ref())
                .and_then(|s| s.material.as_ref());
            let mut value = match choice {
                Some(PlywoodChoice::FamilyId(id)) => Some(id.clone()),
                _ => None,
            };
            let display = match choice {
                Some(PlywoodChoice::MaterialId(id)) => Some(format!(
                    "Custom: {}",
                    candidate.material(id).map_or(id.as_str(), |m| &m.name)
                )),
                _ => None,
            };
            if self.plywood_family_picker_display(
                ui,
                "details.plywood.finish",
                &mut value,
                candidate,
                display.as_deref(),
            ) {
                draft.finish = Some(value.map(PlywoodChoice::FamilyId));
                draft.preview = None;
            }
            if self.button(ui, "details.plywood.finish.reset", "Use default finish") {
                draft.finish = Some(None);
                draft.preview = None;
            }
            if self.button(
                ui,
                "details.plywood.parts",
                if draft.parts {
                    "Hide part choices"
                } else {
                    "Part choices…"
                },
            ) {
                draft.parts = !draft.parts;
            }
            if draft.parts {
                for (role, label) in [
                    (MaterialRole::Case, "Cabinet boxes"),
                    (MaterialRole::Back, "Backs"),
                    (MaterialRole::Drawer, "Drawer sides"),
                    (MaterialRole::DrawerBottom, "Drawer bottoms"),
                    (MaterialRole::DoorPanel, "Door panels"),
                    (MaterialRole::DrawerPanel, "Drawer panels"),
                ] {
                    ui.label(label);
                    let candidate = draft
                        .preview
                        .as_ref()
                        .map_or(project as &Project, |p| p.project());
                    let (mut value, display) = role_selection(candidate, &id, role);
                    // An explicit Inherit choice also clears an imported direct material pin.
                    if self.plywood_family_picker_display(
                        ui,
                        &format!("details.plywood.{}", role_key(role)),
                        &mut value,
                        project,
                        display.as_deref(),
                    ) {
                        draft.roles.insert(role, value);
                        draft.preview = None;
                    }
                    let candidate = draft
                        .preview
                        .as_ref()
                        .map_or(project as &Project, |p| p.project());
                    self.cabinet_plywood_labels(ui, candidate, &id, Some(role));
                }
            }
            if draft.preview.is_some()
                && let Some(error) = &draft.validation
            {
                ui.colored_label(appearance::RED, error);
            }
            ui.horizontal(|ui| {
                if self.button(ui, "details.plywood.apply", "Apply") {
                    match draft.preview(&self.session) {
                        Ok(preview) => {
                            if let Err(error) = self.session.validate_change(&preview) {
                                self.status = error.clone();
                                draft.validation = Some(error);
                                draft.preview = Some(preview);
                                return;
                            }
                            *project = preview.project().clone();
                            draft = CabinetPlywoodDraft {
                                owner: draft.owner.clone(),
                                ..Default::default()
                            };
                        }
                        Err(e) => self.status = e,
                    }
                }
                if self.button(ui, "details.plywood.cancel", "Cancel") {
                    draft = CabinetPlywoodDraft {
                        owner: draft.owner.clone(),
                        ..Default::default()
                    };
                }
            });
        }
        self.cabinet_plywood_draft = draft;
        self.plywood_repairs(ui, project, true);
        ui.separator();
    }
    fn cabinet_plywood_labels(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        id: &str,
        role: Option<MaterialRole>,
    ) {
        let Some(view) = project
            .cabinet(id)
            .and_then(|(_, _, c)| project.construction(c))
        else {
            return;
        };
        let key = format!("details.plywood.{}", role.map_or("general", role_key));
        let role = role.unwrap_or(MaterialRole::Case);
        let name = view
            .family_id(role)
            .and_then(|id| project.plywood_families.iter().find(|f| f.id == id))
            .map(|f| f.name.as_str())
            .or_else(|| {
                project
                    .material(view.material_id(role))
                    .map(|m| m.name.as_str())
            })
            .unwrap_or("Unresolved material");
        let display = if key.ends_with("general") {
            format!("Boxes / shelves: {name}")
        } else {
            name.to_owned()
        };
        let r = ui
            .add(egui::Label::new(display).truncate())
            .on_hover_text(name);
        self.remember(format!("{key}.effective"), &r);
        let source = match view.material_source(role) {
            PlywoodSource::Cabinet => "Custom",
            PlywoodSource::Project => "Project",
            PlywoodSource::Construction => "Construction",
            PlywoodSource::CabinetType(kind) => match kind {
                PlywoodCabinetType::Base => "Base cabinet default",
                PlywoodCabinetType::Upper => "Upper default",
                PlywoodCabinetType::FullHeight => "Full-height default",
                PlywoodCabinetType::Bookcase => "Bookcase default",
            },
        };
        let r = ui.small(format!("From {source}"));
        self.remember(format!("{key}.source"), &r);
    }
}

// Project the resolver's winning role choice, not the effective result of a
// general choice. Imported material pins are display-only and never converted.
fn role_selection(
    candidate: &Project,
    id: &str,
    role: MaterialRole,
) -> (Option<String>, Option<String>) {
    let choice = candidate
        .cabinet(id)
        .and_then(|(_, _, c)| candidate.construction(c))
        .and_then(|v| v.cabinet_selection(role));
    match choice {
        Some((choice, CabinetSelectionOrigin::RootRole | CabinetSelectionOrigin::MemberRole)) => {
            match choice {
                PlywoodSelection::Family(id) => (Some(id.into()), None),
                PlywoodSelection::Material(id) => {
                    let name = candidate.material(id).map_or(id, |m| m.name.as_str());
                    (None, Some(format!("Custom: {name}")))
                }
            }
        }
        _ => (None, None),
    }
}
