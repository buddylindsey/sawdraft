//! Derived setup problems for the captured purchasing calculation, never project state.
use super::ReportSource;
use crate::{construction::MaterialRole, measure::Length, model::Part};
use std::collections::BTreeMap;

/// Stable repair keys; display names are deliberately not identities.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlywoodBuyingProblem {
    MissingVariant {
        family_id: String,
        role: MaterialRole,
        nominal_thickness: Option<Length>,
    },
    MissingSheetOffer {
        material_id: String,
        thickness: Length,
    },
    PriceNeeded {
        stock_id: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlywoodBuyingAffectedPart {
    pub owner_id: String,
    pub cabinet_id: String,
    pub part_id: String,
    pub role: String,
    pub quantity: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlywoodBuyingDiagnostic {
    pub problem: PlywoodBuyingProblem,
    pub affected: Vec<PlywoodBuyingAffectedPart>,
}

impl ReportSource {
    /// Captured finish-selection setup, even while fabrication is disabled.
    /// This does not imply demand, create affected-part rows, or initialize cuts.
    pub fn finish_material_problems(
        &self,
        cabinet_id: &str,
    ) -> Result<Vec<PlywoodBuyingProblem>, String> {
        let project = self.source_project();
        let members =
            crate::purchasing::scope_members(project, &self.scope().kind, &self.scope().id)?;
        if !members.contains(cabinet_id) {
            return Err(format!("Cabinet is outside the report scope: {cabinet_id}"));
        }
        let cabinet = project.cabinet(cabinet_id).ok_or("Select a cabinet")?.2;
        let view = project
            .construction(cabinet)
            .ok_or("Missing construction profile")?;
        Ok(finish_material_problems(project, view.finish_material()))
    }

    /// Project-default setup remains actionable with no inheriting cabinets.
    pub fn project_finish_material_problems(&self) -> Vec<PlywoodBuyingProblem> {
        let project = self.source_project();
        finish_material_problems(project, project.finish_material())
    }

    /// May initialize the captured lazy cut/estimate calculation. Call from report
    /// preparation/background work, not a UI repaint. Combined scopes retain the
    /// whole project's placements and only filter their affected contributors.
    pub fn plywood_buying_diagnostics(&self) -> Result<Vec<PlywoodBuyingDiagnostic>, String> {
        let calculations = self.calculations()?;
        let project = self.project();
        // Scoping removes other components, not their original construction ownership.
        let construction_project = self.source_project();
        let members =
            crate::purchasing::scope_members(project, &self.scope().kind, &self.scope().id)?;
        let mut groups =
            BTreeMap::<PlywoodBuyingProblem, BTreeMap<String, PlywoodBuyingAffectedPart>>::new();
        let mut add = |problem, part: &Part, quantity| {
            if quantity == 0
                || !(members.contains(&part.cabinet_id)
                    || part.shared_with.iter().any(|id| members.contains(id))
                    || (part.cabinet_id.is_empty()
                        && match self.scope().kind.as_str() {
                            "project" => true,
                            "room" => part.room_id == self.scope().id,
                            "run" => part.run_id == self.scope().id,
                            _ => false,
                        }))
            {
                return;
            }
            let owner_id = construction_project
                .cabinet(&part.cabinet_id)
                .and_then(|(_, _, cabinet)| construction_project.construction(cabinet))
                .map_or_else(
                    || part.cabinet_id.clone(),
                    |view| view.owner().root().id.clone(),
                );
            let row = groups
                .entry(problem)
                .or_default()
                .entry(part.id.clone())
                .or_insert_with(|| PlywoodBuyingAffectedPart {
                    owner_id,
                    cabinet_id: part.cabinet_id.clone(),
                    part_id: part.id.clone(),
                    role: part.role.clone(),
                    quantity: 0,
                });
            row.quantity += quantity;
        };
        for part in &self.design().parts {
            if let Some(requirements) = self.design().unresolved_plywood.get(&part.id) {
                for requirement in requirements {
                    add(
                        PlywoodBuyingProblem::MissingVariant {
                            family_id: requirement.family_id.clone(),
                            role: requirement.role,
                            nominal_thickness: requirement.nominal_thickness,
                        },
                        part,
                        part.quantity,
                    );
                }
            }
            if crate::cutting::missing_sheet_offer(project, part) {
                for excluded in calculations
                    .cuts
                    .exclusions
                    .iter()
                    .filter(|e| e.part_id == part.id)
                {
                    add(
                        PlywoodBuyingProblem::MissingSheetOffer {
                            material_id: part.material_id.clone(),
                            thickness: part.thickness,
                        },
                        part,
                        excluded.quantity,
                    );
                }
            }
        }
        for line in calculations
            .estimate
            .lines
            .iter()
            .filter(|line| line.kind == "stock" && line.unit_price_cents.is_none())
        {
            for placement in calculations
                .cuts
                .sheets
                .iter()
                .filter(|plan| plan.stock_id == line.id)
                .flat_map(|plan| &plan.placements)
            {
                if let Some(part) = self
                    .design()
                    .parts
                    .iter()
                    .find(|part| part.id == placement.part_id)
                {
                    add(
                        PlywoodBuyingProblem::PriceNeeded {
                            stock_id: line.id.clone(),
                        },
                        part,
                        1,
                    );
                }
            }
        }
        Ok(groups
            .into_iter()
            .map(|(problem, affected)| PlywoodBuyingDiagnostic {
                problem,
                affected: affected.into_values().collect(),
            })
            .collect())
    }
}

fn finish_material_problems(
    project: &crate::model::Project,
    view: crate::construction::EffectiveFinishMaterial<'_>,
) -> Vec<PlywoodBuyingProblem> {
    let Some(material) = view.material() else {
        return vec![PlywoodBuyingProblem::MissingVariant {
            family_id: view.family_id().unwrap_or(view.material_id()).into(),
            role: MaterialRole::Finish,
            nominal_thickness: Some(Length::inch(1, 4)),
        }];
    };
    let offers: Vec<_> = project
        .stocks
        .iter()
        .filter(|stock| {
            crate::cutting::compatible_material_stock(
                material,
                stock,
                material.thickness,
                project.cutting.use_offcuts,
            )
        })
        .collect();
    if offers.is_empty() {
        return vec![PlywoodBuyingProblem::MissingSheetOffer {
            material_id: material.id.clone(),
            thickness: material.thickness,
        }];
    }
    offers
        .into_iter()
        .filter(|stock| stock.price_cents.is_none())
        .map(|stock| PlywoodBuyingProblem::PriceNeeded {
            stock_id: stock.id.clone(),
        })
        .collect()
}
