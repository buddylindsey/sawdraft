//! Shared family selection controls and sparse project/type edits.
use super::*;
use crate::application::PlywoodBuyingProblem;
use crate::construction::MaterialRole;

#[derive(Default)]
pub(super) struct DefaultsDraft {
    preview: Option<crate::application::ChangePreview>,
    parts: Option<Option<PlywoodCabinetType>>,
    reveal_parts: bool,
    fields: BTreeMap<(Option<PlywoodCabinetType>, Option<MaterialRole>), Option<String>>,
}
impl DefaultsDraft {
    fn candidate(&self, current: &Project) -> Project {
        let mut candidate = current.clone();
        for ((kind, role), value) in &self.fields {
            let defaults = match kind {
                Some(kind) => candidate.plywood_type_defaults.entry(*kind).or_default(),
                None => candidate
                    .plywood_defaults
                    .get_or_insert_with(Default::default),
            };
            match role {
                None => defaults.general = value.clone(),
                Some(role) => {
                    if let Some(value) = value {
                        defaults.roles.insert(*role, value.clone());
                    } else {
                        defaults.roles.remove(role);
                    }
                }
            }
        }
        candidate
            .plywood_type_defaults
            .retain(|_, d| d.general.is_some() || !d.roles.is_empty());
        candidate
    }
}
pub(super) fn role_key(role: MaterialRole) -> &'static str {
    match role {
        MaterialRole::Case => "case",
        MaterialRole::Back => "back",
        MaterialRole::Frame => "frame",
        MaterialRole::Drawer => "drawer",
        MaterialRole::DrawerBottom => "drawer_bottom",
        MaterialRole::DrawerPanel => "drawer_panel",
        MaterialRole::DoorPanel => "door_panel",
        MaterialRole::Finish => "finish",
    }
}
impl DesignerApp {
    pub(super) fn appearance_input(&mut self, ui: &mut egui::Ui, key: &str, text: &mut String) {
        ui.horizontal(|ui| {
            let rgb =
                u32::from_str_radix(text.trim().trim_start_matches('#'), 16).unwrap_or(0x94704e);
            let mut color = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
            let r = ui.color_edit_button_srgb(&mut color);
            if r.changed() {
                *text = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
            }
            self.remember(format!("{key}.picker"), &r);
            let r = ui.add(egui::TextEdit::singleline(text).desired_width(180.));
            self.remember(key, &r);
        });
    }
    pub(super) fn plywood_family_picker(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        value: &mut Option<String>,
        project: &Project,
    ) -> bool {
        self.plywood_family_picker_display(ui, key, value, project, None)
    }
    pub(super) fn plywood_family_picker_display(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        value: &mut Option<String>,
        project: &Project,
        display: Option<&str>,
    ) -> bool {
        let mut chosen = false;
        let name = display.unwrap_or_else(|| {
            value
                .as_ref()
                .and_then(|id| project.plywood_families.iter().find(|f| &f.id == id))
                .map_or("Inherit", |f| f.name.as_str())
        });
        let r = egui::ComboBox::from_id_salt(key)
            .width(210.)
            .height(220.)
            .truncate()
            .selected_text(name)
            .show_ui(ui, |ui| {
                self.widget_rects
                    .insert(format!("{key}.options"), input_fields::scroll_viewport(ui));
                let r = ui.selectable_label(display.is_none() && value.is_none(), "Inherit");
                if r.clicked() {
                    *value = None;
                }
                chosen |= r.clicked();
                self.remember(format!("{key}.option.inherit"), &r);
                for family in &project.plywood_families {
                    let r = ui.selectable_value(value, Some(family.id.clone()), &family.name);
                    chosen |= r.clicked();
                    self.remember(format!("{key}.option.{}", family.id), &r);
                }
            });
        self.remember(key, &r.response);
        r.response.on_hover_text(name);
        chosen
    }
    pub(super) fn plywood_defaults_editor(&mut self, ui: &mut egui::Ui, project: &Project) {
        ui.heading("Plywood");
        ui.small("Choose the wood to inherit. Custom cabinet choices stay in place.");
        let scopes = [
            (None, "project", "Project"),
            (Some(PlywoodCabinetType::Base), "base", "Base cabinets"),
            (Some(PlywoodCabinetType::Upper), "upper", "Uppers"),
            (
                Some(PlywoodCabinetType::FullHeight),
                "full_height",
                "Full-height cabinets",
            ),
            (Some(PlywoodCabinetType::Bookcase), "bookcase", "Bookcases"),
        ];
        let mut candidate = self.catalog.plywood.candidate(project);
        for (kind, scope, label) in scopes {
            self.plywood_choice_row(ui, project, &mut candidate, kind, scope, None, label);
        }
        if let Some(selected) = self.catalog.plywood.parts {
            let (_, scope, label) = scopes.into_iter().find(|(k, _, _)| *k == selected).unwrap();
            ui.separator();
            ui.horizontal(|ui| {
                let heading = ui.strong(format!("{label} part choices"));
                if std::mem::take(&mut self.catalog.plywood.reveal_parts) {
                    heading.scroll_to_me(Some(egui::Align::Min));
                }
                if self.button(ui, "plywood.parts.close", "Close part choices") {
                    self.catalog.plywood.parts = None;
                }
            });
            for (role, label) in [
                (MaterialRole::Case, "Cabinet boxes"),
                (MaterialRole::Back, "Backs"),
                (MaterialRole::Drawer, "Drawer boxes"),
                (MaterialRole::DrawerBottom, "Drawer bottoms"),
                (MaterialRole::DrawerPanel, "Drawer panels"),
                (MaterialRole::DoorPanel, "Door panels"),
            ] {
                self.plywood_choice_row(
                    ui,
                    project,
                    &mut candidate,
                    selected,
                    scope,
                    Some(role),
                    label,
                );
            }
        }
        ui.separator();
        self.plywood_repairs(ui, project, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn plywood_choice_row(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        candidate: &mut Project,
        kind: Option<PlywoodCabinetType>,
        scope: &str,
        role: Option<MaterialRole>,
        label: &str,
    ) {
        let defaults = match kind {
            Some(k) => candidate.plywood_type_defaults.get(&k),
            None => candidate.plywood_defaults.as_ref(),
        };
        let mut value = defaults.and_then(|d| match role {
            None => d.general.clone(),
            Some(r) => d.roles.get(&r).cloned(),
        });
        let old = value.clone();
        let key = format!("plywood.{scope}.{}", role.map_or("general", role_key));
        ui.horizontal(|ui| {
            ui.add_sized([145., 24.], egui::Label::new(label));
            self.plywood_family_picker(ui, &key, &mut value, project);
            if old != value {
                self.catalog.plywood.preview = None;
                self.catalog.plywood.fields.insert((kind, role), value);
                *candidate = self.catalog.plywood.candidate(project);
            }
            if role.is_none() && self.button(ui, &format!("plywood.{scope}.parts"), "Part choices…")
            {
                self.catalog.plywood.parts = Some(kind);
                self.catalog.plywood.reveal_parts = true;
            }
            let (effective, source) =
                crate::construction::plywood_default_selection(candidate, kind, role);
            let name = effective
                .and_then(|id| project.plywood_families.iter().find(|f| f.id == id))
                .map_or("Construction material", |f| f.name.as_str());
            let source = match source {
                crate::construction::PlywoodSource::CabinetType(_) => "cabinet type",
                crate::construction::PlywoodSource::Project => "project",
                _ => "construction",
            };
            let r = ui
                .add_sized(
                    [140., 20.],
                    egui::Label::new(egui::RichText::new(name).small()).truncate(),
                )
                .on_hover_text(name);
            self.remember(format!("{key}.effective"), &r);
            let r = ui.small(format!("From {source}"));
            self.remember(format!("{key}.source"), &r);
        });
    }
    pub(super) fn plywood_defaults_actions(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if !self.catalog.plywood.fields.is_empty() {
            let preview = self
                .catalog
                .plywood
                .preview
                .take()
                .filter(|preview| self.session.preview_is_current(preview))
                .unwrap_or_else(|| {
                    self.session
                        .preview_project(self.catalog.plywood.candidate(project))
                });
            ui.horizontal_wrapped(|ui| {
                for (kind, key, label) in [
                    (PlywoodCabinetType::Base, "base", "Base"),
                    (PlywoodCabinetType::Upper, "upper", "Upper"),
                    (PlywoodCabinetType::FullHeight, "full_height", "Full-height"),
                    (PlywoodCabinetType::Bookcase, "bookcase", "Bookcases"),
                ] {
                    let counts = preview.plywood_type_counts(kind);
                    if counts.affected == 0 && counts.exceptions == 0 {
                        continue;
                    }
                    let r = ui.small(format!(
                        "{label}: {} affected / {} custom",
                        counts.affected, counts.exceptions
                    ));
                    self.remember(format!("plywood.summary.{key}"), &r);
                }
            });
            for error in preview.blocking_errors() {
                ui.colored_label(appearance::RED, error);
            }
            ui.horizontal(|ui| {
                if self.button(ui, "plywood.apply", "Apply plywood defaults") {
                    *project = self.catalog.plywood.candidate(project);
                    self.catalog.plywood = Default::default();
                }
                if self.button(ui, "plywood.cancel", "Cancel plywood edits") {
                    self.catalog.plywood = Default::default();
                }
            });
            if !self.catalog.plywood.fields.is_empty() {
                self.catalog.plywood.preview = Some(preview);
            }
        }
    }
    pub(super) fn plywood_repairs(&mut self, ui: &mut egui::Ui, project: &Project, details: bool) {
        let Ok(report) = self.cached_reports(true) else {
            ui.small("Preparing material setup checks…");
            return;
        };
        let owner = details.then(|| {
            self.cabinet_id.as_deref().and_then(|id| {
                project
                    .cabinet(id)
                    .and_then(|(_, _, c)| project.construction(c))
                    .map(|view| view.owner().root().id.as_str())
            })
        });
        for diagnostic in &report.plywood {
            if let Some(owner) = owner
                && !diagnostic
                    .affected
                    .iter()
                    .any(|part| Some(part.owner_id.as_str()) == owner)
            {
                continue;
            }
            match &diagnostic.problem {
                PlywoodBuyingProblem::MissingVariant {
                    family_id,
                    role,
                    nominal_thickness,
                } => {
                    if let Some(nominal) = nominal_thickness {
                        if self.button(
                            ui,
                            &format!("plywood.repair.variant.{family_id}.{}", role_key(*role)),
                            &format!(
                                "Add missing {nominal} variant to {family_id} ({})",
                                role_key(*role)
                            ),
                        ) {
                            self.open_family_variant(project, family_id, *nominal);
                            self.project_setup_open = true;
                            self.project_setup_tab = 0;
                        }
                    } else {
                        ui.label("Nominal requirement is unknown. Choose another family or correct the construction material's nominal specification.");
                        if self.button(
                            ui,
                            &format!("plywood.repair.choose.{}", role_key(*role)),
                            "Choose another plywood selection",
                        ) {
                            if details {
                                self.cabinet_plywood_draft.open = true;
                                self.cabinet_plywood_draft.parts = true;
                            } else {
                                self.catalog.material_details = false;
                                self.catalog.plywood.parts = Some(None);
                                self.catalog.plywood.reveal_parts = true;
                            }
                        }
                    }
                }
                PlywoodBuyingProblem::MissingSheetOffer { material_id, .. } => {
                    if self.button(
                        ui,
                        &format!("plywood.repair.offer.{material_id}"),
                        &format!(
                            "Add sheet offer for {}",
                            project
                                .material(material_id)
                                .map_or(material_id.as_str(), |m| &m.name)
                        ),
                    ) {
                        self.open_plywood_stock(material_id.clone(), None);
                    }
                }
                PlywoodBuyingProblem::PriceNeeded { stock_id } => {
                    if self.button(
                        ui,
                        &format!("plywood.repair.price.{stock_id}"),
                        &format!(
                            "Enter price for {}",
                            project
                                .stocks
                                .iter()
                                .find(|s| &s.id == stock_id)
                                .map_or(stock_id.as_str(), |s| &s.name)
                        ),
                    ) && let Some(stock) = project.stocks.iter().find(|s| &s.id == stock_id)
                    {
                        self.open_plywood_stock(stock.material_id.clone(), Some(stock_id.clone()));
                    }
                }
            }
        }
    }
    pub(super) fn open_plywood_stock(&mut self, material: String, stock: Option<String>) {
        self.project_setup_open = true;
        self.begin_stock_draft(material);
        self.catalog.stock_selected = stock;
        self.catalog.stock_query.clear();
        self.catalog.stock_offers = true;
        self.project_setup_tab = 3;
    }
}
