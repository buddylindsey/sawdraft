//! Buffered family definitions; only Apply enters the ordinary project transaction.
use super::*;
use std::collections::BTreeSet;

pub(super) struct FamilyDraft {
    family: PlywoodFamily,
    color: String,
    variants: Vec<VariantDraft>,
    error: Option<String>,
    submitted: Option<Project>,
}
struct VariantDraft {
    material: String,
    nominal: String,
    actual: String,
    baseline: Option<Length>,
    actual_edited: bool,
}
impl FamilyDraft {
    fn new(family: PlywoodFamily, project: &Project) -> Self {
        let variants = family
            .variants
            .iter()
            .map(|v| VariantDraft {
                baseline: project.material(&v.material_id).map(|m| m.thickness),
                actual_edited: false,
                material: v.material_id.clone(),
                nominal: v.nominal_thickness.to_string(),
                actual: project
                    .material(&v.material_id)
                    .map_or(String::new(), |m| m.thickness.to_string()),
            })
            .collect();
        Self {
            color: family
                .appearance
                .as_ref()
                .map_or(String::new(), |a| a.color.clone()),
            family,
            variants,
            error: None,
            submitted: None,
        }
    }
    fn candidate(&self, project: &Project) -> Result<Project, String> {
        if self.family.name.trim().is_empty() {
            return Err("Enter a family name.".into());
        }
        let mut candidate = project.clone();
        let mut family = self.family.clone();
        family.appearance = (!self.color.trim().is_empty()).then(|| PlywoodAppearance {
            color: self.color.trim().into(),
        });
        family.variants.clear();
        let mut actuals = BTreeMap::new();
        let mut nominals = BTreeSet::new();
        for (index, row) in self.variants.iter().enumerate() {
            let positive = |text: &str, field: &str| -> Result<Length, String> {
                text.parse::<Length>().ok().filter(|n| *n > Length::ZERO)
                    .ok_or_else(|| format!("Variant {}: enter a positive {field} thickness (for example 3/4 in or 19.05 mm).", index + 1))
            };
            let nominal = positive(&row.nominal, "nominal")?;
            let current = project
                .material(&row.material)
                .filter(|m| m.kind == MaterialKind::Sheet)
                .ok_or("Choose an existing sheet material for each variant.")?;
            let actual = if row.actual_edited {
                let actual = positive(&row.actual, "actual")?;
                if row.baseline != Some(current.thickness) && actual != current.thickness {
                    return Err(format!(
                        "Variant {}: actual thickness changed in Material details. Cancel family edits and reselect the family to review the accepted thickness before editing again.",
                        index + 1
                    ));
                }
                actual
            } else {
                current.thickness
            };
            if !nominals.insert(nominal) {
                return Err(format!(
                    "Variant {}: nominal thickness {nominal} already exists. Remove the duplicate or enter a different nominal requirement.",
                    index + 1
                ));
            }
            if actuals
                .insert(row.material.clone(), actual)
                .is_some_and(|old| old != actual)
            {
                return Err("One physical material must have one actual thickness. Choose separate materials or enter matching actual thicknesses.".into());
            }
            let material = candidate
                .materials
                .iter_mut()
                .find(|m| m.id == row.material && m.kind == MaterialKind::Sheet)
                .ok_or("Choose an existing sheet material for each variant.")?;
            material.thickness = actual;
            family.variants.push(PlywoodVariant {
                nominal_thickness: nominal,
                material_id: row.material.clone(),
            });
        }
        if let Some(existing) = candidate
            .plywood_families
            .iter_mut()
            .find(|f| f.id == family.id)
        {
            *existing = family;
        } else {
            candidate.plywood_families.push(family);
        }
        crate::persistence::validate_references(&candidate)?;
        Ok(candidate)
    }
}
impl DesignerApp {
    // Run after the ordinary Session proposal/review path, never on mere submission.
    pub(super) fn finish_family_acceptance(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let Some(draft) = self.catalog.family.as_mut() else {
            return;
        };
        let Some(submitted) = draft.submitted.take() else {
            return;
        };
        let project = self.session.project();
        let family = project
            .plywood_families
            .iter()
            .find(|f| f.id == draft.family.id);
        if family
            == submitted
                .plywood_families
                .iter()
                .find(|f| f.id == draft.family.id)
            && draft.variants.iter().all(|row| {
                project.material(&row.material).map(|m| m.thickness)
                    == submitted.material(&row.material).map(|m| m.thickness)
            })
            && let Some(family) = family
        {
            *draft = FamilyDraft::new(family.clone(), project);
        }
    }

    pub(super) fn plywood_catalog(&mut self, ui: &mut egui::Ui, project: &Project) {
        ui.heading("Plywood families & thickness variants");
        ui.small("Optional setup. Enter exact nominal requirements and measured stock thickness; prices and project defaults are not required. Bare measurements are inches; mm is also accepted.");
        let mut selected = self.catalog.family.as_ref().map(|d| d.family.id.clone());
        let previous = selected.clone();
        let label = self
            .catalog
            .family
            .as_ref()
            .map_or("Choose a family", |d| d.family.name.as_str())
            .to_owned();
        let picker = egui::ComboBox::from_id_salt("catalog.family.select")
            .width(ui.available_width().min(620.))
            .height(220.)
            .truncate()
            .selected_text(&label)
            .show_ui(ui, |ui| {
                self.widget_rects.insert(
                    "catalog.family.options".into(),
                    input_fields::scroll_viewport(ui),
                );
                for family in &project.plywood_families {
                    let r = ui.add(
                        egui::Button::selectable(
                            selected.as_ref() == Some(&family.id),
                            egui::RichText::new(&family.name),
                        )
                        .truncate(),
                    );
                    if r.clicked() {
                        selected = Some(family.id.clone());
                    }
                    self.remember(format!("catalog.family.select.{}", family.id), &r);
                    r.on_hover_text(&family.name);
                }
            });
        self.remember("catalog.family.select", &picker.response);
        picker.response.on_hover_text(label);
        if selected != previous {
            self.catalog.family = selected
                .and_then(|id| project.plywood_families.iter().find(|f| f.id == id))
                .map(|f| FamilyDraft::new(f.clone(), project));
        }
        if self.button(ui, "catalog.family.add", "+ Plywood family") {
            self.catalog.family = Some(FamilyDraft::new(
                PlywoodFamily {
                    id: new_id("plywood-family"),
                    name: "New plywood family".into(),
                    variants: vec![],
                    appearance: None,
                },
                project,
            ));
        }
        if let Some(mut draft) = self.catalog.family.take() {
            // History or another accepted edit may replace the illustrative value.
            if let Some(accepted) = project
                .plywood_families
                .iter()
                .find(|f| f.id == draft.family.id)
                && accepted.appearance != draft.family.appearance
            {
                draft.family.appearance = accepted.appearance.clone();
                draft.color = accepted
                    .appearance
                    .as_ref()
                    .map_or(String::new(), |a| a.color.clone());
            }
            ui.push_id(&draft.family.id, |ui| {
                ui.label("Illustrative color (#RRGGBB, blank for default)");
                let r = ui.text_edit_singleline(&mut draft.color);
                self.remember("catalog.family.appearance", &r);
                ui.label("Family name");
                let r = ui.add(egui::TextEdit::singleline(&mut draft.family.name).desired_width(620.));
                self.remember("catalog.family.name", &r);
                ui.small("Actual thickness belongs to the physical material and changes everywhere that material is used. Apply uses the existing design and started-work review.");
                let mut remove = None;
                for (index, row) in draft.variants.iter_mut().enumerate() {
                    if !row.actual_edited && let Some(material) = project.material(&row.material) {
                        row.actual = material.thickness.to_string();
                        row.baseline = Some(material.thickness);
                    }
                    ui.push_id(index, |ui| ui.group(|ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(format!("Variant {} · physical sheet material", index + 1));
                        let old = row.material.clone();
                        let name = project.material(&row.material).map_or("Choose a sheet material", |m| m.name.as_str());
                        let picker = egui::ComboBox::from_id_salt("material").width(ui.available_width().min(600.)).height(200.).truncate().selected_text(name).show_ui(ui, |ui| {
                            self.widget_rects.insert(format!("catalog.variant.{index}.options"), input_fields::scroll_viewport(ui));
                            for m in project.materials.iter().filter(|m| m.kind == MaterialKind::Sheet) {
                                let r = ui.add(egui::Button::selectable(row.material == m.id, &m.name).truncate());
                                if r.clicked() { row.material = m.id.clone(); }
                                self.remember(format!("catalog.variant.{index}.material.{}", m.id), &r);
                                r.on_hover_text(&m.name);
                            }
                        });
                        self.remember(format!("catalog.variant.{index}.material"), &picker.response);
                        picker.response.on_hover_text(name);
                        if old != row.material {
                            let thickness = project.material(&row.material).unwrap().thickness;
                            row.actual = thickness.to_string();
                            row.baseline = Some(thickness);
                            row.actual_edited = false;
                        }
                        ui.horizontal(|ui| {
                            ui.label("Nominal thickness");
                            let r = ui.add(egui::TextEdit::singleline(&mut row.nominal).desired_width(120.));
                            self.remember(format!("catalog.variant.{index}.nominal"), &r);
                            ui.label("Actual thickness");
                            let r = ui.add(egui::TextEdit::singleline(&mut row.actual).desired_width(120.));
                            row.actual_edited |= r.changed();
                            self.remember(format!("catalog.variant.{index}.actual"), &r);
                        });
                        if self.button(ui, &format!("catalog.variant.{index}.remove"), "Remove variant") { remove = Some(index); }
                    }));
                }
                if let Some(index) = remove { draft.variants.remove(index); }
                if self.button(ui, "catalog.variant.add", "+ Thickness variant") {
                    draft.variants.push(VariantDraft { material: String::new(), nominal: String::new(), actual: String::new(), baseline: None, actual_edited: false });
                }
            });
            self.catalog.family = Some(draft);
        }
        ui.separator();
    }
    pub(super) fn plywood_catalog_actions(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some(mut draft) = self.catalog.family.take() else {
            return;
        };
        if let Some(error) = &draft.error {
            let r = ui.colored_label(appearance::RED, error);
            self.remember("catalog.family.error", &r);
        }
        let mut cancel = false;
        ui.horizontal(|ui| {
            let r = ui.add(
                egui::Button::new(egui::RichText::new("Apply family").color(Color32::WHITE))
                    .fill(appearance::GREEN),
            );
            self.remember("catalog.family.apply", &r);
            if r.clicked() {
                match draft.candidate(project) {
                    Ok(candidate) => {
                        draft.submitted = Some(candidate.clone());
                        *project = candidate;
                        draft.error = None;
                    }
                    Err(error) => draft.error = Some(error),
                }
            }
            cancel = self.button(ui, "catalog.family.cancel", "Cancel family edits");
            ui.small("Family edits stay drafts until Apply.");
        });
        if !cancel {
            self.catalog.family = Some(draft);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_physical_material_cannot_receive_conflicting_actual_thicknesses() {
        let project = crate::defaults::legacy_project();
        let mut draft = FamilyDraft::new(
            PlywoodFamily {
                id: "custom-family".into(),
                name: "Custom".into(),
                variants: vec![],
                appearance: None,
            },
            &project,
        );
        draft.variants = vec![
            VariantDraft {
                material: "ply34".into(),
                nominal: "3/4".into(),
                actual: "23/32".into(),
                baseline: Some(l("3/4")),
                actual_edited: true,
            },
            VariantDraft {
                material: "ply34".into(),
                nominal: "1/2".into(),
                actual: "15/32".into(),
                baseline: Some(l("3/4")),
                actual_edited: true,
            },
        ];
        assert!(
            draft
                .candidate(&project)
                .unwrap_err()
                .contains("one actual thickness")
        );
    }

    #[test]
    fn removing_a_variant_preserves_exact_remaining_material_and_appearance() {
        let mut project = crate::defaults::legacy_project();
        let exact: Length = "18.256251 mm".parse().unwrap();
        project
            .materials
            .iter_mut()
            .find(|m| m.id == "ply34")
            .unwrap()
            .thickness = exact;
        let family = PlywoodFamily {
            id: "custom-family".into(),
            name: "Custom".into(),
            variants: vec![
                PlywoodVariant {
                    nominal_thickness: l("3/4"),
                    material_id: "ply34".into(),
                },
                PlywoodVariant {
                    nominal_thickness: l("1/4"),
                    material_id: "ply14".into(),
                },
            ],
            appearance: Some(PlywoodAppearance {
                color: "#71543b".into(),
            }),
        };
        project.plywood_families.push(family.clone());
        let mut draft = FamilyDraft::new(family.clone(), &project);
        draft.variants.remove(1);
        let candidate = draft.candidate(&project).unwrap();
        assert_eq!(candidate.materials, project.materials);
        assert_eq!(candidate.material("ply34").unwrap().thickness, exact);
        assert_eq!(candidate.plywood_families[0].appearance, family.appearance);
        assert_eq!(candidate.plywood_families[0].variants, family.variants[..1]);
        assert_eq!(candidate.profiles, project.profiles);
    }
}
