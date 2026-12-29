mod appliances;
pub mod autosave;
mod catalog;
pub(crate) mod ownership;
mod selection;
pub mod transitions;
pub(crate) use selection::renew_cabinet;
mod preparation;
use preparation::prepare_candidate;
pub(crate) use preparation::prepare_geometry;
mod finish_coverage;
mod plywood_buying;
mod reports;
pub use finish_coverage::{FinishCoverageFace, FinishCoverageSuggestion, FinishCoverageTarget};
pub use plywood_buying::{
    PlywoodBuyingAffectedPart, PlywoodBuyingDiagnostic, PlywoodBuyingProblem,
};
mod sink_verification;
use crate::{engine, measure::Length, model::*, persistence};
pub use reports::{
    PurchaseBasis, ReportCalculations, ReportKey, ReportScopeSelection, ReportSource,
};
pub use sink_verification::{SinkCheck, SinkCheckRequest};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct PartImpact {
    pub part_id: String,
    pub name: String,
    pub before: Part,
    pub after: Option<Part>,
    pub state: BuildState,
}
/// Counts of logical owners; partial cabinet exceptions can occur in both counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlywoodTypeCounts {
    pub affected: usize,
    pub exceptions: usize,
}
#[derive(Clone, Debug)]
pub struct ChangePreview {
    source_session: uuid::Uuid,
    source_revision: u64,
    plywood_type_counts: BTreeMap<PlywoodCabinetType, PlywoodTypeCounts>,
    project: Project,
    design: Design,
    impacts: Vec<PartImpact>,
    summary: Vec<String>,
    blocking_errors: Vec<String>,
}
impl ChangePreview {
    pub fn plywood_type_counts(&self, kind: PlywoodCabinetType) -> PlywoodTypeCounts {
        self.plywood_type_counts
            .get(&kind)
            .copied()
            .unwrap_or_default()
    }

    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn design(&self) -> &Design {
        &self.design
    }
    pub fn impacts(&self) -> &[PartImpact] {
        &self.impacts
    }
    pub fn summary(&self) -> &[String] {
        &self.summary
    }
    pub fn blocking_errors(&self) -> &[String] {
        &self.blocking_errors
    }
    /// Presentation annotations cannot change the prepared candidate or physical impacts.
    pub fn annotate(&mut self, notes: impl IntoIterator<Item = String>) {
        self.summary.extend(notes);
    }
}
#[derive(Clone)]
struct RecoveryCheckpoint {
    base: PathBuf,
    project: Project,
}
pub struct Session {
    identity: uuid::Uuid,
    accepted_state: uuid::Uuid,
    save_binding: uuid::Uuid,
    ownership: Option<std::sync::Arc<ownership::Ownership>>,
    project: Project,
    design: Design,
    pub dirty: bool,
    pub path: Option<PathBuf>,
    undo: Vec<Project>,
    redo: Vec<Project>,
    // Identities that have represented physical stock during this design history.
    physical_stock_ids: BTreeSet<String>,
    checkpoint: Option<RecoveryCheckpoint>,
    save_warning: Option<String>,
}
impl Session {
    /// Ephemeral identity separates reopened/recovered Sessions with matching file revisions.
    pub fn instance_id(&self) -> uuid::Uuid {
        self.identity
    }
    /// Capture accepted inputs for read-only report work. Optimization and pricing are lazy.
    pub fn report_source(&self) -> ReportSource {
        ReportSource::whole(self.identity, self.project.clone(), self.design.clone())
    }

    fn mark_changed(&mut self) {
        self.accepted_state = uuid::Uuid::new_v4();
        self.dirty = true;
    }

    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn design(&self) -> &Design {
        &self.design
    }
    /// A transient confirmation belongs to this accepted Session revision.
    pub fn sink_check_request(
        &self,
        sink_id: &str,
        check: SinkCheck,
        verified: bool,
    ) -> SinkCheckRequest {
        SinkCheckRequest {
            source_session: self.identity,
            source_revision: self.project.revision,
            sink_id: sink_id.into(),
            check,
            verified,
        }
    }

    pub fn new(mut project: Project) -> Self {
        crate::planning::ensure_glass_catalog(&mut project);
        let _ = crate::bookcase::normalize(&mut project, None);
        let design = calculate_safely(&project);
        Self {
            identity: uuid::Uuid::new_v4(),
            accepted_state: uuid::Uuid::new_v4(),
            save_binding: uuid::Uuid::new_v4(),
            ownership: None,
            physical_stock_ids: catalog::physical_stock_ids(&project).collect(),
            project,
            design,
            dirty: false,
            path: None,
            undo: vec![],
            redo: vec![],
            checkpoint: None,
            save_warning: None,
        }
    }
    pub fn preview_project(&self, project: Project) -> ChangePreview {
        self.preview_project_with_sink_checks(project, &[])
    }
    /// Replace the whole logical cabinet selection, clearing all role exceptions.
    /// None rejoins inheritance for every plywood role.
    pub fn preview_replace_cabinet_plywood(
        &self,
        id: &str,
        family: Option<&str>,
    ) -> Result<ChangePreview, String> {
        self.preview_cabinet_plywood_selection(id, None, family)
    }

    /// Change just one role; None removes that role so it follows general/inheritance.
    pub fn preview_cabinet_plywood_role(
        &self,
        id: &str,
        role: crate::construction::MaterialRole,
        family: Option<&str>,
    ) -> Result<ChangePreview, String> {
        if role == crate::construction::MaterialRole::Frame {
            return Err("Plywood choices cannot select hardwood frames".into());
        }
        if role == crate::construction::MaterialRole::Finish {
            return Err("Finish material must be selected through finish_panels".into());
        }
        self.preview_cabinet_plywood_selection(id, Some(role), family)
    }

    /// Set/reset only the logical cabinet's finish material, even when a physical
    /// member is selected. Clear captured member material pins so they cannot
    /// mask the owner choice or revive after reset; retain all coverage intent.
    pub fn preview_cabinet_finish_material(
        &self,
        id: &str,
        choice: Option<PlywoodChoice>,
    ) -> Result<ChangePreview, String> {
        let cabinet = self.project.cabinet(id).ok_or("Select a cabinet")?.2;
        let owner_id = self
            .project
            .construction(cabinet)
            .ok_or("Missing construction profile")?
            .owner()
            .root()
            .id
            .clone();
        let mut next = self.project.clone();
        for member in cabinets(&self.project).into_iter().filter(|c| {
            self.project
                .construction(c)
                .is_some_and(|view| view.owner().root().id == owner_id)
        }) {
            if let Some(settings) = next
                .cabinet_mut(&member.id)
                .and_then(|c| c.finish_panels.as_mut())
            {
                settings.material = None;
            }
        }
        let owner = next
            .cabinet_mut(&owner_id)
            .expect("existing construction owner");
        if choice.is_some() || owner.finish_panels.is_some() {
            owner
                .finish_panels
                .get_or_insert_with(Default::default)
                .material = choice;
        }
        Ok(self.preview_project(next))
    }

    fn preview_cabinet_plywood_selection(
        &self,
        id: &str,
        role: Option<crate::construction::MaterialRole>,
        family: Option<&str>,
    ) -> Result<ChangePreview, String> {
        if let Some(id) = family
            && !self.project.plywood_families.iter().any(|f| f.id == id)
        {
            return Err(format!("Unknown plywood family: {id}"));
        }
        let cabinet = self.project.cabinet(id).ok_or("Select a cabinet")?.2;
        let owner_id = self
            .project
            .construction(cabinet)
            .ok_or("Missing construction profile")?
            .owner()
            .root()
            .id
            .clone();
        let members: Vec<_> = cabinets(&self.project)
            .into_iter()
            .filter(|c| {
                self.project
                    .construction(c)
                    .is_some_and(|view| view.owner().root().id == owner_id)
            })
            .map(|c| c.id.clone())
            .collect();
        let mut next = self.project.clone();
        // Remove obsolete member pins too, so a later reset cannot revive them.
        for member in members {
            let c = next
                .cabinet_mut(&member)
                .expect("existing construction member");
            if let Some(role) = role {
                c.plywood_context.remove(&role);
            } else {
                c.plywood_context.clear();
                c.plywood_general_id = None;
            }
        }
        let owner = next
            .cabinet_mut(&owner_id)
            .expect("existing construction owner");
        if let Some(role) = role {
            if let Some(family) = family {
                owner
                    .plywood_context
                    .insert(role, PlywoodChoice::FamilyId(family.into()));
            }
        } else {
            owner.plywood_general_id = family.map(str::to_owned);
        }
        Ok(self.preview_project(next))
    }

    /// Explicit purchase comparison; ordinary edits never run the cut optimizer.
    pub fn preview_purchase_comparison(&self, project: Project) -> ChangePreview {
        let mut preview = self.preview_project(project);
        let mut summary = vec![];
        let project = preview.project();
        let design = preview.design();
        let before_cuts = crate::cutting::optimize(&self.project, &self.design);
        let before = crate::estimate::estimate(&self.project, &self.design, &before_cuts);
        let after_cuts = crate::cutting::optimize(project, design);
        let after = crate::estimate::estimate(project, design, &after_cuts);
        match (before.purchase_total_cents,after.purchase_total_cents) {
            (Some(old),Some(new))=>summary.push(format!("Combined project purchase estimate: {} {:.2} → {:.2} (change {:.2}); whole stock/packages recalculated.",project.currency,old as f64/100.,new as f64/100.,(new-old)as f64/100.)),
            _=>summary.push(format!("Purchase estimate INCOMPLETE: known project purchases {} {:.2} → {:.2}; proposed plan has {} missing prices and {} excluded part entries. Resolve readiness/pricing before buying.",project.currency,before.known_purchase_cents as f64/100.,after.known_purchase_cents as f64/100.,after.missing_prices.len(),after_cuts.exclusions.len())),
        }
        preview.summary.extend(summary);
        preview
    }

    /// Check requests are consumed by preparing this one candidate, after all sizing.
    pub fn preview_project_with_sink_checks(
        &self,
        project: Project,
        checks: &[SinkCheckRequest],
    ) -> ChangePreview {
        let prepared = prepare_candidate(&self.project, project);
        let mut project = prepared.project;
        let mut operation_errors = prepared.errors;
        let sizing_notes = prepared.notes;
        if let Err(error) = catalog::validate_physical_materials(&self.project, &project) {
            operation_errors.push(error);
        }
        if checks.iter().any(|r| {
            r.source_session != self.identity || r.source_revision != self.project.revision
        }) {
            operation_errors.push(
                "The sink check is out of date. Review the current inputs and check them again."
                    .into(),
            );
        } else if let Err(error) = sink_verification::apply_requests(&mut project, checks) {
            operation_errors.push(error);
        }
        let design = calculate_safely(&project);
        // Fitted base failures must reject the accepted candidate, not merely
        // annotate a design after the user's change has already been applied.
        operation_errors.extend(
            design
                .issues
                .iter()
                .filter(|i| i.severity == Severity::Error && i.field == "finish_base")
                .map(|i| i.message.clone()),
        );
        let mut impacts = vec![];
        for (id, record) in &self.project.progress {
            if record.state == BuildState::Planned {
                continue;
            }
            let before = self.design.parts.iter().find(|p| &p.id == id);
            let after = design.parts.iter().find(|p| &p.id == id);
            if before.map(part_fingerprint) != after.map(part_fingerprint)
                && let Some(before) = record.original.as_ref().or(before)
            {
                impacts.push(PartImpact {
                    part_id: id.clone(),
                    name: before.name.clone(),
                    before: before.clone(),
                    after: after.cloned(),
                    state: record.state,
                });
            }
        }
        let mut summary = vec![format!(
            "{} -> {} cabinets; {} -> {} parts; {} issues in proposed design",
            cabinets(&self.project).len(),
            cabinets(&project).len(),
            self.design.parts.len(),
            design.parts.len(),
            design.issues.len()
        )];
        summary.extend(sizing_notes);
        for old in cabinets(&self.project) {
            match project.cabinet(&old.id) {
                None => summary.push(format!("Remove cabinet: {}", old.name)),
                Some((_, _, new)) if new != old => summary.push(format!(
                    "Change {}: {} x {} x {} -> {} x {} x {}",
                    old.name,
                    old.width.display(),
                    old.height.display(),
                    old.depth.display(),
                    new.width.display(),
                    new.height.display(),
                    new.depth.display()
                )),
                _ => {}
            }
        }
        for new in cabinets(&project) {
            if self.project.cabinet(&new.id).is_none() {
                summary.push(format!(
                    "Add {:?}: {} — {} wide × {} high × {} deep at {} (face {})",
                    new.kind,
                    new.name,
                    new.width,
                    new.height,
                    new.depth,
                    new.offset,
                    new.row + 1
                ));
            }
        }
        let new_cabinets: Vec<_> = cabinets(&project)
            .into_iter()
            .filter(|c| self.project.cabinet(&c.id).is_none())
            .collect();
        if !new_cabinets.is_empty() {
            let mut bands = std::collections::BTreeSet::new();
            for c in new_cabinets {
                if let Some((_, run, _)) = project.cabinet(&c.id) {
                    bands.insert((run.id.clone(), c.row, c.mount_height, c.height));
                }
            }
            for (run_id, row, z, height) in bands {
                let gaps = crate::layout::gaps(&project, &run_id, row, z, height);
                let remaining = gaps
                    .iter()
                    .map(|g| format!("{} wide at {}", g.end - g.start, g.start))
                    .collect::<Vec<_>>()
                    .join(", ");
                summary.push(format!("Remaining gaps in run {run_id}, face {}: {}. No automatic filler is purchased.",row+1,if remaining.is_empty(){"none"}else{&remaining}));
            }
            summary.push(
                "Purchasing and optimized cut layouts are calculated in Shopping and Plans.".into(),
            );
        }
        if project.materials != self.project.materials
            || project.hardware != self.project.hardware
            || project.stocks != self.project.stocks
            || project.profiles != self.project.profiles
        {
            summary.push("Material, construction, stock, hardware or pricing settings changed; quantities and costs will be recalculated.".into());
        }
        ChangePreview {
            source_session: self.identity,
            source_revision: self.project.revision,
            plywood_type_counts: plywood_type_counts(&self.project, &project),
            project,
            design,
            impacts,
            summary,
            blocking_errors: operation_errors,
        }
    }
    pub fn preview_is_current(&self, preview: &ChangePreview) -> bool {
        preview.source_session == self.identity && preview.source_revision == self.project.revision
    }
    pub fn validate_change(&self, preview: &ChangePreview) -> Result<(), String> {
        if preview.source_session != self.identity
            || preview.source_revision != self.project.revision
        {
            return Err("This preview is out of date. Generate a fresh review of the current project before applying it.".into());
        }
        if !preview.blocking_errors.is_empty() {
            return Err(preview.blocking_errors.join("\n"));
        }
        persistence::validate_references(&preview.project)?;
        if let Some(issue) = preview.design.issues.iter().find(|issue| {
            issue.severity == Severity::Error
                && !(preview.project.cabinet(&issue.entity_id).is_some()
                    && self.project.cabinet(&issue.entity_id).is_none())
                && !self.design.issues.iter().any(|old| {
                    old.severity == issue.severity
                        && old.entity_id == issue.entity_id
                        && old.field == issue.field
                        && old.message == issue.message
                })
        }) {
            let name = preview
                .project
                .cabinet(&issue.entity_id)
                .map(|(_, _, c)| c.name.as_str())
                .unwrap_or(&issue.entity_id);
            return Err(format!("{name}: {}", issue.message));
        }
        let prior: std::collections::BTreeSet<_> = self
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| crate::layout::conflicts(&self.project, &r.id))
            .filter(|i| i.severity == Severity::Error)
            .map(|i| (i.entity_id, i.field, i.message))
            .collect();
        for issue in preview
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| crate::layout::conflicts(&preview.project, &r.id))
            .filter(|i| i.severity == Severity::Error)
        {
            if !prior.contains(&(
                issue.entity_id.clone(),
                issue.field.clone(),
                issue.message.clone(),
            )) {
                return Err(format!(
                    "{}: {} — {}",
                    issue.entity_id, issue.field, issue.message
                ));
            }
        }
        Ok(())
    }
    pub fn apply(&mut self, mut preview: ChangePreview) -> Result<(), String> {
        self.validate_change(&preview)?;
        if preview.project == self.project {
            return Ok(());
        }
        preview.project.revision = self.project.revision.saturating_add(1);
        // Physical progress cannot be changed by an imported design or profile update.
        preview.project.progress = self.project.progress.clone();
        preview.project.build_history = self.project.build_history.clone();
        preview.project.material_records = self.project.material_records.clone();
        preview.project.workshop_handoff = self.project.workshop_handoff.clone();
        for impact in preview.impacts {
            preview.project.build_history.push(BuildChange {
                revision: preview.project.revision,
                cut_quantity: self
                    .project
                    .progress
                    .get(&impact.part_id)
                    .map(|r| r.quantities(impact.before.quantity).0),
                assembled_quantity: self
                    .project
                    .progress
                    .get(&impact.part_id)
                    .map(|r| r.quantities(impact.before.quantity).1),
                part_id: impact.part_id,
                before: impact.before,
                after: impact.after,
                state: impact.state,
            });
        }
        self.physical_stock_ids
            .extend(catalog::physical_stock_ids(&preview.project));
        self.undo.push(self.project.clone());
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.project = preview.project;
        self.design = calculate_safely(&self.project);
        self.mark_changed();
        Ok(())
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        if let Some(mut previous) = self.undo.last().cloned() {
            previous.revision = self.project.revision.saturating_add(1);
            if catalog::preserve_physical_facts(
                &self.project,
                &mut previous,
                &self.physical_stock_ids,
            )
            .is_err()
            {
                return false;
            }
            self.undo.pop();
            self.redo.push(self.project.clone());
            self.project = previous;
            self.design = calculate_safely(&self.project);
            self.mark_changed();
            true
        } else {
            false
        }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(mut next) = self.redo.last().cloned() {
            next.revision = self.project.revision.saturating_add(1);
            if catalog::preserve_physical_facts(&self.project, &mut next, &self.physical_stock_ids)
                .is_err()
            {
                return false;
            }
            self.redo.pop();
            self.undo.push(self.project.clone());
            self.project = next;
            self.design = calculate_safely(&self.project);
            self.mark_changed();
            true
        } else {
            false
        }
    }
    pub fn recovery_base(&self) -> PathBuf {
        self.path
            .clone()
            .unwrap_or_else(persistence::unsaved_project_path)
    }
    pub fn discover_recovery(&mut self) -> Result<Option<Project>, String> {
        let base = self.recovery_base();
        let found = persistence::inspect_recovery(&base)?;
        self.checkpoint = found.as_ref().map(|r| RecoveryCheckpoint {
            base,
            project: r.project.clone(),
        });
        Ok(found.filter(|r| r.needs_restore).map(|r| r.project))
    }
    pub fn restore_recovery(&mut self) -> Result<(), String> {
        let checkpoint = self.checkpoint.as_ref().ok_or("No recovery is selected")?;
        persistence::validate_references(&checkpoint.project)?;
        self.project = checkpoint.project.clone();
        self.design = calculate_safely(&self.project);
        self.identity = uuid::Uuid::new_v4();
        self.undo.clear();
        self.redo.clear();
        self.physical_stock_ids = catalog::physical_stock_ids(&self.project).collect();
        self.mark_changed();
        Ok(())
    }
    pub fn discard_recovery(&mut self) -> Result<(), String> {
        if let Some(checkpoint) = &self.checkpoint {
            persistence::remove_recovery(&checkpoint.base, &checkpoint.project)?;
            self.checkpoint = None;
        }
        Ok(())
    }
    pub fn defer_recovery(&mut self) {
        self.checkpoint = None;
    }
    pub fn discard_changes(&mut self) -> Result<(), String> {
        // Leaving a document forgets only the in-memory observation. Legacy
        // recovery files belong to explicit recovery actions, not transitions.
        self.defer_recovery();
        Ok(())
    }

    pub fn save_warning(&self) -> Option<&str> {
        self.save_warning.as_deref()
    }
    pub fn save(&mut self) -> Result<(), String> {
        let path = self
            .path
            .clone()
            .ok_or("Choose Save As for a new project")?;
        self.save_as(&path)
    }
    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        let ownership = self.acquire_ownership(path)?;
        let _write = ownership.begin_write()?;
        persistence::save_project(&self.project, &ownership.target)?;
        self.save_binding = uuid::Uuid::new_v4();
        self.path = Some(ownership.target.clone());
        self.ownership = Some(ownership);
        self.dirty = false;
        self.save_warning = None;
        Ok(())
    }
    fn acquire_ownership(
        &self,
        path: &Path,
    ) -> Result<std::sync::Arc<ownership::Ownership>, String> {
        let target = ownership::physical_target(path)?;
        if let Some(owned) = &self.ownership
            && owned.target == target
        {
            return Ok(owned.clone());
        }
        ownership::Ownership::acquire(target).map(std::sync::Arc::new)
    }

    pub(crate) fn prepare_open(&self, path: &Path) -> Result<Self, String> {
        let ownership = self.acquire_ownership(path)?;
        Self::load_owned(ownership)
    }

    /// Open a first document without constructing a placeholder session.
    pub fn open_owned(path: &Path) -> Result<Self, String> {
        let target = ownership::physical_target(path)?;
        Self::load_owned(std::sync::Arc::new(ownership::Ownership::acquire(target)?))
    }

    /// Publish a new named project and retain its ownership, without an outgoing editor.
    /// Existing destinations are rejected; creation never implies overwrite consent.
    pub fn create_owned(name: &str, destination: &Path) -> Result<Self, String> {
        Self::create_owned_with_publisher(name, destination, persistence::save_project)
    }

    /// Per-call storage dependency for creation. The publisher must atomically publish
    /// the supplied project, preserving the destination on failure. It runs only after
    /// validation and collision checks, with ownership held throughout publication.
    pub fn create_owned_with_publisher(
        name: &str,
        destination: &Path,
        publisher: impl FnOnce(&Project, &Path) -> Result<(), String>,
    ) -> Result<Self, String> {
        let target = ownership::physical_target(destination)?;
        let ownership = std::sync::Arc::new(ownership::Ownership::acquire(target)?);
        let _write = ownership.begin_write()?;
        if ownership.target.try_exists().map_err(|e| e.to_string())? {
            return Err("The project destination already exists. Choose another file name.".into());
        }
        let mut project = crate::defaults::empty_project();
        project.name = name.to_owned();
        let mut next = Self::new(project);
        persistence::validate_references(&next.project)?;
        let data = serde_json::to_string(&next.project).map_err(|e| e.to_string())?;
        persistence::parse_project(&data)?;
        publisher(&next.project, &ownership.target)?;
        next.path = Some(ownership.target.clone());
        next.ownership = Some(ownership);
        Ok(next)
    }

    fn load_owned(ownership: std::sync::Arc<ownership::Ownership>) -> Result<Self, String> {
        let project = persistence::load_project(&ownership.target)?;
        let mut next = Self::new(project);
        next.path = Some(ownership.target.clone());
        next.ownership = Some(ownership);
        Ok(next)
    }

    /// Startup can supply a new named project before its first save. Existing
    /// documents must be read after acquiring ownership to avoid a stale snapshot.
    #[cfg(feature = "gui")]
    pub(crate) fn bind_startup_path(&mut self, path: &Path) -> Result<(), String> {
        let ownership = self.acquire_ownership(path)?;
        if ownership.target.try_exists().map_err(|e| e.to_string())? {
            let project = persistence::load_project(&ownership.target)?;
            *self = Self::new(project);
        } else {
            // A filename alone does not acknowledge a primary save. Let the
            // existing autosave driver publish this accepted initial state.
            self.mark_changed();
        }
        self.path = Some(ownership.target.clone());
        self.ownership = Some(ownership);
        Ok(())
    }

    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        let next = self.prepare_open(path)?;
        *self = next;
        Ok(())
    }

    /// Copy only the completely saved on-disk snapshot, never another window's edits.
    pub fn open_copy(
        &mut self,
        source: &Path,
        destination: &Path,
        overwrite: bool,
    ) -> Result<(), String> {
        let next = self.prepare_copy(source, destination, overwrite)?;
        *self = next;
        Ok(())
    }

    pub(crate) fn prepare_copy(
        &self,
        source: &Path,
        destination: &Path,
        overwrite: bool,
    ) -> Result<Self, String> {
        let source = ownership::physical_target(source)?;
        let ownership = self.acquire_ownership(destination)?;
        Self::copy_saved_snapshot(&source, ownership, overwrite)
    }

    /// Create an owned copy of saved bytes without an outgoing document.
    pub fn open_copy_owned(
        source: &Path,
        destination: &Path,
        overwrite: bool,
    ) -> Result<Self, String> {
        let source = ownership::physical_target(source)?;
        let target = ownership::physical_target(destination)?;
        let ownership = std::sync::Arc::new(ownership::Ownership::acquire(target)?);
        Self::copy_saved_snapshot(&source, ownership, overwrite)
    }

    fn copy_saved_snapshot(
        source: &Path,
        ownership: std::sync::Arc<ownership::Ownership>,
        overwrite: bool,
    ) -> Result<Self, String> {
        if source == ownership.target {
            return Err("Choose a different file name for the separate copy.".into());
        }
        if !overwrite && ownership.target.try_exists().map_err(|e| e.to_string())? {
            return Err(
                "The copy destination already exists. Choose another name or approve replacing it."
                    .into(),
            );
        }
        let project = persistence::load_project(source)?;
        let mut next = Self::new(project);
        let _write = ownership.begin_write()?;
        persistence::save_project(&next.project, &ownership.target)?;
        next.path = Some(ownership.target.clone());
        next.ownership = Some(ownership);
        Ok(next)
    }
    pub fn save_recovery(&mut self) -> Result<Option<PathBuf>, String> {
        if !self.dirty {
            return Ok(None);
        }
        let base = self.recovery_base();
        if self.path.is_none()
            && let Some(parent) = base.parent()
        {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let file = persistence::save_recovery_checked(&self.project, &base, |file| {
            if file.exists() {
                let actual = persistence::load_project(file)?;
                let observed = self
                    .checkpoint
                    .as_ref()
                    .is_some_and(|c| c.base == base && c.project == actual);
                if actual.id != self.project.id || (!observed && actual != self.project) {
                    return Err("An existing recovery copy was kept. Use Save As to save your current project to a chosen file.".into());
                }
            }
            Ok(())
        })?;
        self.checkpoint = Some(RecoveryCheckpoint {
            base,
            project: self.project.clone(),
        });
        Ok(Some(file))
    }
    /// Record cumulative instance counts against the original physical dimensions.
    pub fn record_part_quantities(
        &mut self,
        id: &str,
        cut: u32,
        assembled: u32,
    ) -> Result<(), String> {
        self.write_part_quantities(id, cut, assembled, false)
    }
    /// Explicit factual correction; retains the original basis even after a design edit.
    pub fn correct_part_quantities(
        &mut self,
        id: &str,
        cut: u32,
        assembled: u32,
    ) -> Result<(), String> {
        self.write_part_quantities(id, cut, assembled, true)
    }
    fn write_part_quantities(
        &mut self,
        id: &str,
        cut: u32,
        assembled: u32,
        correction: bool,
    ) -> Result<(), String> {
        let live = self.design.parts.iter().find(|p| p.id == id);
        let old = self.project.progress.get(id);
        let part = if correction {
            old.and_then(|r| r.original.as_ref()).or(live)
        } else {
            live
        }
        .ok_or("Select a current part or an original recorded part for correction")?
        .clone();
        if !correction
            && assembled > 0
            && crate::construction::prototype_front_part(&self.project, &part)
        {
            return Err("Drawer-front attachment is a prototype pending physical test; cut stock may be recorded, but final attachment cannot be marked assembled.".into());
        }
        if assembled > cut || cut > part.quantity {
            return Err(
                "Assembled quantity must be at most cut quantity, within the original part count"
                    .into(),
            );
        }
        if cut > 0 && !part.ready {
            return Err("Resolve provisional construction before recording work".into());
        }
        if let Some(old) = old {
            let (prior_cut, prior_assembled) = old.quantities(part.quantity);
            if !correction && prior_cut > 0 && old.fingerprint != part_fingerprint(&part) {
                return Err("Started part dimensions changed. Correct work on its original basis or explicitly supersede it before recording the new design".into());
            }
            if !correction && (cut < prior_cut || assembled < prior_assembled) {
                return Err(
                    "Reducing recorded work requires an explicit quantity correction".into(),
                );
            }
        }
        let state = if assembled > 0 {
            BuildState::Assembled
        } else if cut > 0 {
            BuildState::Cut
        } else {
            BuildState::Planned
        };
        if correction && let Some(previous) = old {
            let (prior_cut, prior_assembled) = previous.quantities(part.quantity);
            if (prior_cut, prior_assembled) != (cut, assembled) {
                self.project.build_history.push(BuildChange {
                    revision: self.project.revision.saturating_add(1),
                    part_id: id.into(),
                    before: part.clone(),
                    after: Some(part.clone()),
                    state: previous.state,
                    cut_quantity: Some(prior_cut),
                    assembled_quantity: Some(prior_assembled),
                });
            }
        }
        self.project.progress.insert(
            id.into(),
            ProgressRecord {
                state,
                cut_quantity: Some(cut),
                assembled_quantity: Some(assembled),
                fingerprint: part_fingerprint(&part),
                original: Some(part),
            },
        );
        self.project.revision = self.project.revision.saturating_add(1);
        self.mark_changed();
        Ok(())
    }
    /// Archive the prior physical basis before starting a replacement part design.
    pub fn supersede_part_progress(&mut self, id: &str) -> Result<(), String> {
        let current = self
            .design
            .parts
            .iter()
            .find(|p| p.id == id)
            .ok_or("Select a current replacement part")?
            .clone();
        let old = self
            .project
            .progress
            .get(id)
            .ok_or("No prior recorded work to supersede")?
            .clone();
        let original = old
            .original
            .ok_or("Prior record has no original snapshot")?;
        self.project.revision = self.project.revision.saturating_add(1);
        self.project.build_history.push(BuildChange {
            revision: self.project.revision,
            part_id: id.into(),
            before: original.clone(),
            after: Some(current.clone()),
            state: old.state,
            cut_quantity: Some(
                old.cut_quantity
                    .unwrap_or(if old.state == BuildState::Planned {
                        0
                    } else {
                        original.quantity
                    }),
            ),
            assembled_quantity: Some(old.assembled_quantity.unwrap_or(
                if old.state == BuildState::Assembled {
                    original.quantity
                } else {
                    0
                },
            )),
        });
        self.project.progress.insert(
            id.into(),
            ProgressRecord {
                state: BuildState::Planned,
                cut_quantity: Some(0),
                assembled_quantity: Some(0),
                fingerprint: part_fingerprint(&current),
                original: Some(current),
            },
        );
        self.mark_changed();
        Ok(())
    }
    pub fn mark_progress(&mut self, entity_id: &str, state: BuildState) -> Result<(), String> {
        let parts: Vec<_> = self
            .design
            .parts
            .iter()
            .filter(|p| {
                p.id == entity_id
                    || p.cabinet_id == entity_id
                    || p.shared_with.iter().any(|id| id == entity_id)
                    || p.run_id == entity_id
            })
            .cloned()
            .collect();
        if parts.is_empty() {
            return Err("Select a cabinet, run or part with generated components".into());
        }
        // Validate the entire broad action before mutating any factual record.
        for part in &parts {
            if state == BuildState::Assembled
                && crate::construction::prototype_front_part(&self.project, part)
            {
                return Err("Drawer-front attachment is a prototype pending physical test; final installation cannot be marked assembled.".into());
            }
            if state != BuildState::Planned && !part.ready {
                return Err(
                    "Resolve provisional construction before marking these parts cut or assembled"
                        .into(),
                );
            }
            if let Some(old) = self.project.progress.get(&part.id) {
                let (cut, assembled) = old.quantities(part.quantity);
                if cut > 0 && old.fingerprint != part_fingerprint(part) {
                    return Err("Started part dimensions changed; broad progress actions cannot relabel old physical work as the new design".into());
                }
                if (state == BuildState::Planned && cut > 0)
                    || (state == BuildState::Cut && assembled > 0)
                {
                    return Err(
                        "Reducing recorded work requires an explicit quantity correction".into(),
                    );
                }
            }
        }
        for part in parts {
            let cut = if state == BuildState::Planned {
                0
            } else {
                part.quantity
            };
            let assembled = if state == BuildState::Assembled {
                part.quantity
            } else {
                0
            };
            self.project.progress.insert(
                part.id.clone(),
                ProgressRecord {
                    state,
                    cut_quantity: Some(cut),
                    assembled_quantity: Some(assembled),
                    fingerprint: part_fingerprint(&part),
                    original: Some(part),
                },
            );
        }
        self.project.revision = self.project.revision.saturating_add(1);
        self.mark_changed();
        Ok(())
    }
    /// Replace one authoritative supply snapshot. `available` is previously checked
    /// supply; `received` moves units out of `ordered`, rather than duplicating them.
    pub fn record_material(&mut self, mut record: MaterialRecord) -> Result<(), String> {
        let scope = if record.scope_id == self.project.id {
            "project"
        } else if self.project.cabinet(&record.scope_id).is_some() {
            "cabinet"
        } else if self.project.rooms.iter().any(|r| r.id == record.scope_id) {
            "room"
        } else if self
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .any(|r| r.id == record.scope_id)
        {
            "run"
        } else if self
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.built_ins)
            .any(|g| g.id == record.scope_id)
        {
            "built_in"
        } else {
            return Err("Select an existing material requirement scope".into());
        };
        let (p, d) = scoped_export(&self.project, &self.design, scope, &record.scope_id)?;
        let c = crate::cutting::optimize(&p, &d);
        let e = crate::estimate::estimate(&p, &d, &c);
        if !crate::project_work::procurement(&p, &d, &c, &e, &record.scope_id)
            .rows
            .iter()
            .any(|row| row.basis == record.basis)
        {
            return Err("Confirmation does not match a current material, thickness, product revision or purchasing unit".into());
        }
        let mut candidate = self.project.clone();
        candidate.revision = candidate.revision.saturating_add(1);
        record.recorded_revision = candidate.revision;
        if let Some(old) = candidate
            .material_records
            .iter()
            .find(|r| r.id == record.id)
            && (old.scope_id != record.scope_id || old.basis != record.basis)
        {
            return Err("A confirmation identity cannot be moved to a different scope or supply basis; create a new confirmation".into());
        }
        candidate.material_records.retain(|r| r.id != record.id);
        candidate.material_records.push(record);
        persistence::validate_references(&candidate)?;
        self.project = candidate;
        self.mark_changed();
        Ok(())
    }
    pub fn record_handoff(&mut self) -> Result<(), String> {
        let cuts = crate::cutting::optimize(&self.project, &self.design);
        let mut unresolved: Vec<_> = self
            .design
            .issues
            .iter()
            .filter(|i| i.severity != Severity::Warning)
            .map(|i| format!("{}: {}", i.entity_id, i.message))
            .collect();
        unresolved.extend(
            self.design
                .parts
                .iter()
                .filter(|p| !p.ready)
                .map(|p| format!("{}: provisional construction", p.id)),
        );
        unresolved.extend(
            self.design
                .hardware
                .iter()
                .filter(|h| !h.ready)
                .map(|h| format!("{}: unresolved hardware", h.hardware_id)),
        );
        unresolved.extend(
            cuts.exclusions
                .iter()
                .map(|x| format!("{}: {}", x.part_id, x.reason)),
        );
        unresolved.extend(
            crate::clearance::issues(&self.project)
                .iter()
                .filter(|i| i.severity != Severity::Warning)
                .map(|i| format!("{}: {}", i.entity_id, i.message)),
        );
        unresolved.sort();
        unresolved.dedup();
        self.project.workshop_handoff = Some(WorkshopHandoff {
            recorded_revision: self.project.revision.saturating_add(1),
            source_basis: crate::project_work::source_basis(&self.project),
            parts: self.design.parts.clone(),
            requirement_basis: crate::project_work::requirements_basis(&self.design),
            unresolved_checks: unresolved,
        });
        self.project.revision = self.project.revision.saturating_add(1);
        self.mark_changed();
        Ok(())
    }
    pub fn preview_import(
        &self,
        input: &str,
        room_id: &str,
        run_id: &str,
    ) -> Result<ChangePreview, String> {
        if input.len() > 32 * 1024 * 1024 {
            return Err("Import exceeds the 32 MiB document limit".into());
        }
        let value: serde_json::Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
        if value.get("format").and_then(|v| v.as_str()) == Some("cabinet-designer") {
            let p = persistence::parse_project(input)?;
            if p.id != self.project.id {
                return Err("This is a different whole-house project. Use Open to inspect it, or import a standalone cabinet into the current project.".into());
            }
            return Ok(self.preview_project(p));
        }
        let mut doc = persistence::parse_cabinet(input)?;
        let mut p = self.project.clone();
        if !p
            .rooms
            .iter()
            .any(|r| r.id == room_id && r.runs.iter().any(|v| v.id == run_id))
        {
            return Err("Select the destination room and run before importing a cabinet".into());
        }
        let mut occupied_ids = persistence::validated_project_ids(&p)?;
        let mut remap = BTreeMap::new();
        macro_rules! merge {
            ($field:ident,$prefix:expr) => {
                for incoming in &doc.$field {
                    if let Some(existing) = p.$field.iter().find(|v| v.id == incoming.id) {
                        if existing != incoming {
                            remap.insert(incoming.id.clone(), new_id($prefix));
                        }
                    } else if occupied_ids.contains(&incoming.id) {
                        remap.insert(incoming.id.clone(), new_id($prefix));
                    }
                }
                if !remap.is_empty() {
                    doc = remap_document(&doc, &remap)?;
                    remap.clear();
                }
                for item in &doc.$field {
                    if !p.$field.iter().any(|x| x.id == item.id) {
                        occupied_ids.insert(item.id.clone());
                        p.$field.push(item.clone());
                    }
                }
            };
        }
        for (id, offer) in &doc.hardwood_purchasing {
            if p.hardwood_purchasing
                .get(id)
                .or_else(|| p.bulk_hardwood(id))
                .is_some_and(|old| old != offer)
            {
                remap.insert(id.clone(), new_id("material"));
            }
        }
        if !remap.is_empty() {
            doc = remap_document(&doc, &remap)?;
            remap.clear();
        }
        merge!(materials, "material");
        merge!(plywood_families, "plywood-family");
        merge!(hardware, "hardware");
        merge!(stocks, "stock");
        merge!(profiles, "profile");
        // Older/no-selection templates carry their effective fallbacks in the embedded
        // profile. Capture those in the imported clone before destination defaults apply.
        let construction = p
            .construction(&doc.cabinet)
            .ok_or("Missing imported profile")?;
        let context = crate::construction::EffectiveConstruction::PLYWOOD_ROLES
            .into_iter()
            .map(|role| {
                let choice = doc
                    .cabinet
                    .plywood_context
                    .get(&role)
                    .cloned()
                    .unwrap_or_else(|| {
                        doc.cabinet.plywood_general_id.as_ref().map_or_else(
                            || PlywoodChoice::MaterialId(construction.fallback_id(role).into()),
                            |id| PlywoodChoice::FamilyId(id.clone()),
                        )
                    });
                (role, choice)
            })
            .collect();
        doc.cabinet.plywood_context = context;
        for (id, offer) in &doc.hardwood_purchasing {
            if let Some(existing) = p.hardwood_purchasing.get(id) {
                if existing != offer {
                    return Err(format!(
                        "Imported hardwood purchasing settings conflict for material {id}; use a distinct material identity"
                    ));
                }
            } else {
                p.hardwood_purchasing.insert(id.clone(), offer.clone());
            }
        }
        remap.insert(doc.cabinet.id.clone(), new_id("cab"));
        for s in &doc.cabinet.sections {
            remap.insert(s.id.clone(), new_id("section"));
            for f in &s.fronts {
                remap.insert(f.id.clone(), new_id("front"));
            }
            for shelf in &s.shelves {
                remap.insert(shelf.id.clone(), new_id("shelf"));
            }
        }
        for sink in &doc.cabinet.sinks {
            remap.insert(sink.id.clone(), new_id("sink"));
        }
        doc = remap_document(&doc, &remap)?;
        for clearance in &mut doc.operating_clearances {
            clearance.id = new_id("clearance");
            clearance.verified_input_basis = None;
            if clearance
                .adjacent_object_id
                .as_ref()
                .is_some_and(|id| !remap.values().any(|new| new == id))
            {
                clearance.adjacent_object_id = None;
            }
        }
        p.operating_clearances
            .extend(doc.operating_clearances.clone());
        // Begin at nominal contact so both facing Auto choices see the incoming
        // body before reserving finish growth. Existing nominal geometry stays put.
        let target_run = crate::layout::run(&p, run_id).unwrap().1;
        doc.cabinet.offset = target_run
            .cabinets
            .iter()
            .filter(|c| c.row == doc.cabinet.row && c.mount_height == doc.cabinet.mount_height)
            .map(|c| c.offset + c.width)
            .max()
            .unwrap_or(target_run.filler_left);
        let run = p
            .rooms
            .iter_mut()
            .find(|r| r.id == room_id)
            .unwrap()
            .runs
            .iter_mut()
            .find(|r| r.id == run_id)
            .unwrap();
        let mut source_note = None;
        if doc.cabinet.kind != CabinetKind::Upper
            && let Some(source) = &doc.source_platform
        {
            let old_base = if source.enabled {
                source.height
            } else {
                Length::ZERO
            };
            let new_base = if run.platform.enabled {
                run.platform.height
            } else {
                Length::ZERO
            };
            if old_base != new_base {
                doc.cabinet.height = doc.cabinet.height - old_base + new_base;
                source_note = Some(format!(
                    "Preserved source carcass/front dimensions: source platform {}, target platform {}; adjusted installed height to {}.",
                    old_base, new_base, doc.cabinet.height
                ));
            }
        }
        doc.cabinet.stack_group = None;
        doc.cabinet.stack_order = 0;
        let imported_id = doc.cabinet.id.clone();
        run.cabinets.push(doc.cabinet);
        // A required skin can separate the structural faces and expose another
        // Auto skin. Re-evaluate both sides at the resulting proposed offset,
        // retaining explicit/legacy allowances, until placement is stable.
        let mut visited = Vec::new();
        loop {
            let incoming = p.cabinet(&imported_id).unwrap().2;
            if visited.contains(&incoming.offset) {
                return Err("Finish allowances do not settle at the append position".into());
            }
            visited.push(incoming.offset);
            let target_run = crate::layout::run(&p, run_id).unwrap().1;
            let end = target_run
                .cabinets
                .iter()
                .filter(|c| {
                    c.id != imported_id
                        && c.row == incoming.row
                        && c.mount_height == incoming.mount_height
                })
                .map(|c| c.offset + c.width + crate::placement::side_overhangs(&p, c)[1])
                .max()
                .unwrap_or(target_run.filler_left);
            let offset = end + crate::placement::side_overhangs(&p, incoming)[0];
            if offset == incoming.offset {
                break;
            }
            p.cabinet_mut(&imported_id).unwrap().offset = offset;
        }
        persistence::validate_references(&p)?;
        let mut preview = self.preview_project(p);
        if let Some(note) = source_note {
            preview.summary.push(note);
        }
        Ok(preview)
    }
}
pub(crate) fn remap_document(
    doc: &CabinetDocument,
    map: &BTreeMap<String, String>,
) -> Result<CabinetDocument, String> {
    fn visit(v: &mut serde_json::Value, map: &BTreeMap<String, String>, key: &str) {
        match v {
            serde_json::Value::String(s)
                if key == "id" || key.ends_with("_id") || key.ends_with("_material") =>
            {
                if let Some(new) = map.get(s) {
                    *s = new.clone();
                }
            }
            serde_json::Value::Array(a) => {
                for v in a {
                    visit(v, map, key)
                }
            }
            serde_json::Value::Object(o) => {
                for (k, v) in o {
                    visit(v, map, k)
                }
            }
            _ => {}
        }
    }
    let mut value = serde_json::to_value(doc).map_err(|e| e.to_string())?;
    visit(&mut value, map, "");
    if let Some(offers) = value
        .get_mut("hardwood_purchasing")
        .and_then(|v| v.as_object_mut())
    {
        let old = std::mem::take(offers);
        for (id, offer) in old {
            offers.insert(map.get(&id).cloned().unwrap_or(id), offer);
        }
    }
    serde_json::from_value(value).map_err(|e| e.to_string())
}
/// Aggregate component changes at the existing construction ownership boundary.
fn plywood_type_counts(
    before: &Project,
    after: &Project,
) -> BTreeMap<PlywoodCabinetType, PlywoodTypeCounts> {
    use crate::construction::{EffectiveConstruction, PlywoodSource};
    let mut owners = BTreeMap::<(PlywoodCabinetType, String), (bool, bool)>::new();
    for cabinet in cabinets(after) {
        let Some(new) = after.construction(cabinet) else {
            continue;
        };
        let Some(old) = before
            .cabinet(&cabinet.id)
            .and_then(|(_, _, c)| before.construction(c))
        else {
            continue;
        };
        let kind = new.cabinet_type();
        let counts = owners
            .entry((kind, new.owner().root().id.clone()))
            .or_default();
        for role in EffectiveConstruction::PLYWOOD_ROLES {
            counts.0 |= old.material_id(role) != new.material_id(role);
            // Count explicit owner exceptions whenever the effective inherited
            // choice changes, including project defaults and partial role pins.
            counts.1 |= (before.plywood_defaults != after.plywood_defaults
                || before.plywood_type_defaults != after.plywood_type_defaults)
                && new.material_source(role) == PlywoodSource::Cabinet
                && old.inherited_material_id(role) != new.inherited_material_id(role);
        }
    }
    let mut result = BTreeMap::<_, PlywoodTypeCounts>::new();
    for ((kind, _), (affected, exceptions)) in owners {
        let counts = result.entry(kind).or_default();
        counts.affected += usize::from(affected);
        counts.exceptions += usize::from(exceptions);
    }
    result
}

fn cabinets(p: &Project) -> Vec<&Cabinet> {
    p.rooms
        .iter()
        .flat_map(|r| r.runs.iter())
        .flat_map(|r| r.cabinets.iter())
        .collect()
}
pub fn calculate_safely(p: &Project) -> Design {
    engine::calculate_safely(p)
}

pub fn part_fingerprint(part: &Part) -> String {
    let physical = (
        &part.material_id,
        part.width,
        part.length,
        part.thickness,
        part.finished_width,
        part.finished_length,
        part.quantity,
        part.grain,
        &part.axes,
        &part.machining,
    );
    let bytes = if let Some(thickness) = part.finished_thickness {
        serde_json::to_vec(&("milled-thickness-v1", physical, thickness))
    } else {
        serde_json::to_vec(&physical)
    }
    .expect("serializable physical part");
    let mut hash = 0xcbf29ce484222325u64;
    for b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}
pub fn fit_run(project: &Project, run_id: &str) -> Result<Project, String> {
    crate::layout::fit_run(project, run_id)
}

/// Export a source subset without regenerating or resizing physical parts.
/// Shared parts retain their original dimensions and identities, even when another cabinet owns them.
pub fn scoped_export(
    project: &Project,
    design: &Design,
    scope: &str,
    id: &str,
) -> Result<(Project, Design), String> {
    use std::collections::BTreeSet;
    let mut selected = BTreeSet::new();
    let mut rooms = BTreeSet::new();
    let mut runs = BTreeSet::new();
    let group_members: std::collections::BTreeSet<_> = project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.built_ins)
        .filter(|g| g.id == id)
        .flat_map(|g| g.columns.iter().flat_map(|c| c.modules.iter().cloned()))
        .collect();
    for room in &project.rooms {
        if scope == "room" && room.id == id {
            rooms.insert(room.id.clone());
        }
        for run in &room.runs {
            if (scope == "run" && run.id == id) || (scope == "room" && room.id == id) {
                rooms.insert(room.id.clone());
                runs.insert(run.id.clone());
            }
            for cab in &run.cabinets {
                if scope == "project"
                    || (scope == "room" && room.id == id)
                    || (scope == "run" && run.id == id)
                    || (scope == "cabinet" && cab.id == id)
                    || (scope == "built_in" && group_members.contains(&cab.id))
                {
                    selected.insert(cab.id.clone());
                    rooms.insert(room.id.clone());
                    runs.insert(run.id.clone());
                }
            }
        }
    }
    if scope == "project" {
        return Ok((project.clone(), design.clone()));
    }
    if !["room", "run", "cabinet", "built_in"].contains(&scope) {
        return Err("Unknown export scope".into());
    }
    if selected.is_empty() && runs.is_empty() {
        return Err("Select an existing scope before exporting".into());
    }
    let mut p = project.clone();
    p.material_records.retain(|record| record.scope_id == id);
    p.operating_clearances
        .retain(|c| selected.contains(&c.cabinet_id));
    p.rooms.retain(|r| rooms.contains(&r.id));
    let mut removed_openings = std::collections::BTreeSet::new();
    for room in &mut p.rooms {
        room.runs.retain(|r| runs.contains(&r.id));
        room.obstacles.retain(|o| {
            let keep = o
                .wall_face
                .as_ref()
                .is_none_or(|face| runs.contains(&face.run_id));
            if !keep {
                removed_openings.insert(o.id.clone());
            }
            keep
        });
        for run in &mut room.runs {
            run.cabinets.retain(|c| selected.contains(&c.id));
            for group in &mut run.built_ins {
                if group.full_height.is_some()
                    && group
                        .columns
                        .iter()
                        .flat_map(|c| &c.modules)
                        .any(|id| !selected.contains(id))
                {
                    group.full_height = None;
                }
                for column in &mut group.columns {
                    column.modules.retain(|id| selected.contains(id));
                }
                group.columns.retain(|column| !column.modules.is_empty());
            }
            run.built_ins.retain(|group| !group.columns.is_empty());
        }
    }
    for clearance in &mut p.operating_clearances {
        if clearance
            .adjacent_object_id
            .as_ref()
            .is_some_and(|id| removed_openings.contains(id))
        {
            clearance.adjacent_object_id = None;
            clearance.verified_input_basis = None;
        }
    }
    p.name = format!(
        "{} - {} scope; original physical geometry retained",
        p.name, scope
    );
    let mut d = design.clone();
    d.parts.retain(|part| {
        selected.contains(&part.cabinet_id)
            || part.shared_with.iter().any(|c| selected.contains(c))
            || (part.cabinet_id.is_empty()
                && runs.contains(&part.run_id)
                && part.shared_with.is_empty())
    });
    d.hardware.retain(|h| selected.contains(&h.cabinet_id));
    d.crowns.retain(|c| selected.contains(&c.cabinet_id));
    d.openings.retain(|o| selected.contains(&o.cabinet_id));
    d.assemblies.retain(|a| selected.contains(&a.cabinet_id));
    let part_ids: BTreeSet<_> = d.parts.iter().map(|p| p.id.clone()).collect();
    p.progress.retain(|key, r| {
        if part_ids.contains(key) {
            return true;
        }
        r.original.as_ref().is_some_and(|part| {
            selected.contains(&part.cabinet_id)
                || part.shared_with.iter().any(|c| selected.contains(c))
                || (part.cabinet_id.is_empty() && runs.contains(&part.run_id))
        })
    });
    p.build_history.retain(|r| {
        selected.contains(&r.before.cabinet_id)
            || r.before.shared_with.iter().any(|c| selected.contains(c))
            || (r.before.cabinet_id.is_empty() && runs.contains(&r.before.run_id))
    });
    if let Some(h) = &mut p.workshop_handoff {
        h.parts.retain(|part| {
            selected.contains(&part.cabinet_id)
                || part.shared_with.iter().any(|id| selected.contains(id))
                || (part.cabinet_id.is_empty() && runs.contains(&part.run_id))
        });
    }
    let ownership = crate::scope_ownership::ScopeOwnership::captured(project, design);
    d.issues
        .retain(|issue| ownership.affects(&issue.entity_id, scope, id));
    d.scope_ownership = Some(ownership);
    Ok((p, d))
}

#[cfg(test)]
#[path = "../tests/internal/mod.rs"]
mod tests;
