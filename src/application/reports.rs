//! Owned immutable input for shop reports. Expensive cuts and pricing stay lazy.
use crate::{build_packet::AliasMap, cutting::CutPlan, estimate::Estimate, model::*};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurchaseBasis {
    WholeProject,
    IndependentScope,
    CombinedAllocation,
}
impl PurchaseBasis {
    pub fn label(self) -> &'static str {
        match self {
            Self::WholeProject => "whole_project",
            Self::IndependentScope => "standalone_scope_plan",
            Self::CombinedAllocation => "combined_project_allocation",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportScopeSelection {
    pub kind: String,
    pub id: String,
    pub name: String,
}

/// Stable guard for a report result. Session identity distinguishes reopened files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportKey {
    pub session_id: uuid::Uuid,
    pub project_id: String,
    pub revision: u64,
    pub scope_kind: String,
    pub scope_id: String,
    pub purchase_basis: PurchaseBasis,
}

pub struct ReportCalculations {
    pub cuts: CutPlan,
    pub estimate: Estimate,
}

/// Immutable snapshot of accepted design inputs plus a selected report meaning.
/// `project`/`design` expose only read access; derived purchase calculations are shared
/// lazily, so Plans and guide preparation do not invoke the cut optimizer.
#[derive(Clone)]
pub struct ReportSource {
    key: ReportKey,
    scope: ReportScopeSelection,
    source_project: Arc<Project>,
    source_design: Arc<Design>,
    project: Arc<Project>,
    design: Arc<Design>,
    aliases: Arc<AliasMap>,
    whole_calculations: Arc<OnceLock<Result<Arc<ReportCalculations>, String>>>,
    calculations: Arc<OnceLock<Result<Arc<ReportCalculations>, String>>>,
}

impl ReportSource {
    pub(super) fn whole(session_id: uuid::Uuid, project: Project, design: Design) -> Self {
        let aliases = Arc::new(AliasMap::new(&project, &design));
        let scope = ReportScopeSelection {
            kind: "project".into(),
            id: project.id.clone(),
            name: project.name.clone(),
        };
        let key = ReportKey {
            session_id,
            project_id: project.id.clone(),
            revision: project.revision,
            scope_kind: scope.kind.clone(),
            scope_id: scope.id.clone(),
            purchase_basis: PurchaseBasis::WholeProject,
        };
        let project = Arc::new(project);
        let design = Arc::new(design);
        let calculations = Arc::new(OnceLock::new());
        Self {
            key,
            scope,
            source_project: project.clone(),
            source_design: design.clone(),
            project,
            design,
            aliases,
            whole_calculations: calculations.clone(),
            calculations,
        }
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn synthetic_for_export_tests(
        source_project: Project,
        source_design: Design,
        project: Project,
        design: Design,
        cuts: CutPlan,
        estimate: Estimate,
        scope: ReportScopeSelection,
        purchase_basis: PurchaseBasis,
    ) -> Self {
        let session_id = uuid::Uuid::new_v4();
        let aliases = Arc::new(AliasMap::new(&source_project, &source_design));
        let whole_calculations = Arc::new(OnceLock::new());
        let _ = whole_calculations.set(Ok(Arc::new(ReportCalculations {
            cuts: cuts.clone(),
            estimate: estimate.clone(),
        })));
        let project = Arc::new(project);
        let design = Arc::new(design);
        Self {
            key: ReportKey {
                session_id,
                project_id: source_project.id.clone(),
                revision: source_project.revision,
                scope_kind: scope.kind.clone(),
                scope_id: scope.id.clone(),
                purchase_basis,
            },
            scope,
            source_project: Arc::new(source_project),
            source_design: Arc::new(source_design),
            project,
            design,
            aliases,
            whole_calculations: whole_calculations.clone(),
            calculations: if purchase_basis == PurchaseBasis::CombinedAllocation {
                whole_calculations
            } else {
                let calculations = Arc::new(OnceLock::new());
                let _ = calculations.set(Ok(Arc::new(ReportCalculations { cuts, estimate })));
                calculations
            },
        }
    }

    /// Select an independent scope or its share of combined-project purchases.
    /// Independent plans filter the original Design before creating their lazy cut plan;
    /// allocation keeps the whole-project calculations and filters contributors only.
    pub fn with_scope(
        &self,
        kind: &str,
        id: &str,
        name: &str,
        purchase_basis: PurchaseBasis,
    ) -> Result<Self, String> {
        if purchase_basis == PurchaseBasis::WholeProject {
            return Err(
                "Choose independent-scope or combined-allocation basis for a selected scope."
                    .into(),
            );
        }
        crate::purchasing::scope_members(&self.source_project, kind, id)?;
        let (project, design) = if purchase_basis == PurchaseBasis::IndependentScope {
            crate::application::scoped_export(&self.source_project, &self.source_design, kind, id)?
        } else {
            (
                (*self.source_project).clone(),
                (*self.source_design).clone(),
            )
        };
        let key = ReportKey {
            session_id: self.key.session_id,
            project_id: self.key.project_id.clone(),
            revision: self.key.revision,
            scope_kind: kind.into(),
            scope_id: id.into(),
            purchase_basis,
        };
        Ok(Self {
            key,
            scope: ReportScopeSelection {
                kind: kind.into(),
                id: id.into(),
                name: name.into(),
            },
            source_project: self.source_project.clone(),
            source_design: self.source_design.clone(),
            project: Arc::new(project),
            design: Arc::new(design),
            aliases: self.aliases.clone(),
            whole_calculations: self.whole_calculations.clone(),
            calculations: if purchase_basis == PurchaseBasis::CombinedAllocation {
                self.whole_calculations.clone()
            } else {
                Arc::new(OnceLock::new())
            },
        })
    }

    pub fn key(&self) -> &ReportKey {
        &self.key
    }
    pub fn scope(&self) -> &ReportScopeSelection {
        &self.scope
    }
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn design(&self) -> &Design {
        &self.design
    }
    pub fn source_project(&self) -> &Project {
        &self.source_project
    }
    /// Explain structural exposure without resolving saved finish intent or running
    /// report calculations. Scope selects results, not the contacting geometry.
    pub fn finish_coverage_suggestions(&self) -> Vec<super::FinishCoverageSuggestion> {
        let mut suggestions = super::finish_coverage::suggestions(&self.source_project);
        if self.scope.kind != "project" {
            let members = crate::purchasing::scope_members(
                &self.source_project,
                &self.scope.kind,
                &self.scope.id,
            )
            .expect("ReportSource scope was validated when selected");
            suggestions.retain(|s| members.contains(&s.cabinet_id));
        }
        suggestions
    }
    pub fn aliases(&self) -> &AliasMap {
        &self.aliases
    }
    /// Observable lazy boundary: design and build-guide consumers do not run the optimizer.
    pub fn calculations_ready(&self) -> bool {
        self.calculations.get().is_some()
    }

    pub fn calculations(&self) -> Result<&ReportCalculations, String> {
        self.calculations
            .get_or_init(|| {
                let cuts = crate::cutting::optimize(&self.project, &self.design);
                let estimate = crate::estimate::estimate(&self.project, &self.design, &cuts);
                if cuts.project_id != self.project.id
                    || cuts.revision != self.project.revision
                    || estimate.project_id != self.project.id
                    || estimate.revision != self.project.revision
                {
                    return Err("Report calculations do not match their captured project.".into());
                }
                Ok(Arc::new(ReportCalculations { cuts, estimate }))
            })
            .as_ref()
            .map(Arc::as_ref)
            .map_err(Clone::clone)
    }
}
