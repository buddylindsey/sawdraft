use crate::{engine, measure::Length, model::*, persistence};
use std::{
    collections::BTreeMap,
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
#[derive(Clone, Debug)]
pub struct ChangePreview {
    pub project: Project,
    pub design: Design,
    pub impacts: Vec<PartImpact>,
    pub summary: Vec<String>,
    pub blocking_errors: Vec<String>,
}
pub struct Session {
    pub project: Project,
    pub design: Design,
    pub dirty: bool,
    pub path: Option<PathBuf>,
    undo: Vec<Project>,
    redo: Vec<Project>,
}
impl Session {
    pub fn new(mut project: Project) -> Self {
        crate::planning::ensure_glass_catalog(&mut project);
        let _ = crate::bookcase::normalize(&mut project, None);
        let design = calculate_safely(&project);
        Self {
            project,
            design,
            dirty: false,
            path: None,
            undo: vec![],
            redo: vec![],
        }
    }
    pub fn preview_project(&self, mut project: Project) -> ChangePreview {
        let mut operation_errors = vec![];
        if let Err(error) = crate::planning::sync_stacks(&mut project, Some(&self.project)) {
            operation_errors.push(error);
        }
        // Deleting a cabinet removes its own base only; neighbors retain their geometry and IDs.
        for run in project.rooms.iter_mut().flat_map(|r| &mut r.runs) {
            let ids: std::collections::BTreeSet<_> =
                run.cabinets.iter().map(|c| c.id.clone()).collect();
            if let Some(spans) = &mut run.platform_spans {
                spans.retain(|s| s.members.iter().any(|id| ids.contains(id)));
            }
        }
        let live: std::collections::BTreeSet<_> =
            cabinets(&project).iter().map(|c| c.id.clone()).collect();
        project
            .operating_clearances
            .retain(|c| live.contains(&c.cabinet_id));
        let adjacent_context: std::collections::BTreeMap<
            String,
            std::collections::BTreeSet<String>,
        > = project
            .rooms
            .iter()
            .flat_map(|room| {
                room.runs.iter().flat_map(move |run| {
                    run.cabinets.iter().map(move |owner| {
                        (
                            owner.id.clone(),
                            run.cabinets
                                .iter()
                                .filter(|c| c.id != owner.id)
                                .map(|c| c.id.clone())
                                .chain(run.appliance_openings.iter().map(|o| o.id.clone()))
                                .chain(room.obstacles.iter().map(|o| o.id.clone()))
                                .collect(),
                        )
                    })
                })
            })
            .collect();
        for record in &mut project.operating_clearances {
            if let Some(adjacent) = record.adjacent_object_id.as_ref()
                && !adjacent_context
                    .get(&record.cabinet_id)
                    .is_some_and(|ids| ids.contains(adjacent))
            {
                let name = self
                    .project
                    .cabinet(adjacent)
                    .map(|(_, _, c)| c.name.clone())
                    .or_else(|| {
                        self.project
                            .rooms
                            .iter()
                            .flat_map(|room| {
                                room.obstacles.iter().map(|o| (&o.id, &o.name)).chain(
                                    room.runs.iter().flat_map(|r| {
                                        r.appliance_openings.iter().map(|o| (&o.id, &o.name))
                                    }),
                                )
                            })
                            .find(|(id, _)| *id == adjacent)
                            .map(|(_, name)| name.clone())
                    })
                    .unwrap_or_else(|| adjacent.clone());
                record.site_condition.push_str(&format!(" Former adjacent object '{name}' was removed or changed scope; verify the new end/site condition."));
                record.adjacent_object_id = None;
                record.verified_input_basis = None;
            }
        }
        let added: Vec<_> = cabinets(&project)
            .iter()
            .filter(|c| self.project.cabinet(&c.id).is_none() && c.kind != CabinetKind::Upper)
            .map(|c| c.id.clone())
            .collect();
        for id in added {
            if let Err(error) = crate::layout::add_platform_for_cabinet(&mut project, &id) {
                operation_errors.push(error);
            }
        }
        let mut sizing_issues = vec![];
        for room in &project.rooms {
            for run in &room.runs {
                if !run.auto_upper_height {
                    continue;
                }
                let old = self
                    .project
                    .rooms
                    .iter()
                    .find(|r| r.id == room.id)
                    .and_then(|r| {
                        r.runs
                            .iter()
                            .find(|old| old.id == run.id)
                            .map(|old| (r, old))
                    });
                if old.is_some_and(|(r, old)| {
                    old.effective_ceiling(r.ceiling) != run.effective_ceiling(room.ceiling)
                        || old.counter_height != run.counter_height
                        || old.upper_gap != run.upper_gap
                        || old.ceiling_allowance != run.ceiling_allowance
                        || run.cabinets.iter().any(|c| {
                            old.cabinets
                                .iter()
                                .find(|before| before.id == c.id)
                                .is_some_and(|before| before.crown != c.crown)
                        })
                }) {
                    sizing_issues.push(run.id.clone());
                }
            }
        }
        let mut sizing_notes = vec![];
        for id in sizing_issues {
            if let Err(error) = crate::upper_layout::resize_uppers(&mut project, &id) {
                sizing_notes.push(error);
            }
        }

        let linked_runs: Vec<_> = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .filter(|r| r.cabinets.iter().any(|c| c.above_appliance.is_some()))
            .map(|r| r.id.clone())
            .collect();
        for id in linked_runs {
            if let Err(error) = crate::layout::update_linked_uppers(&mut project, &id) {
                operation_errors.push(error);
            }
        }
        if let Err(error) = crate::bookcase::normalize(&mut project, Some(&self.project)) {
            operation_errors.push(error);
        }
        let groups: Vec<_> = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.built_ins)
            .map(|g| g.id.clone())
            .collect();
        for id in groups {
            match crate::layout::resize_built_in(&project, &id) {
                Ok(next) => project = next,
                Err(error) => operation_errors.push(error),
            }
        }
        operation_errors.extend(sizing_notes.iter().cloned());
        // Numeric edits and group resizing follow the same independent-base changes as dragging.
        // Keep an explicitly edited base dimension; update only dimensions still equal to their prior snapshot.
        for run in project.rooms.iter_mut().flat_map(|r| &mut r.runs) {
            if let Some(spans) = &mut run.platform_spans {
                for span in spans {
                    if span.members.len() != 1 {
                        continue;
                    }
                    let id = &span.members[0];
                    let Some((_, old_run, old)) = self.project.cabinet(id) else {
                        continue;
                    };
                    let Some(cab) = run.cabinets.iter().find(|c| &c.id == id) else {
                        continue;
                    };
                    let Some(before) = old_run
                        .platform_spans
                        .as_ref()
                        .and_then(|v| v.iter().find(|s| s.id == span.id))
                    else {
                        continue;
                    };
                    if span.offset == before.offset {
                        span.offset = span.offset + cab.offset - old.offset;
                    }
                    if span.width == before.width {
                        span.width = span.width + cab.width - old.width;
                    }
                    if span.depth == before.depth {
                        span.depth = span.depth + cab.depth - old.depth;
                    }
                    if span.row == before.row {
                        span.row = cab.row;
                    }
                    if span.profile_id == before.profile_id
                        && span.profile_override == before.profile_override
                    {
                        span.profile_id = cab.profile_id.clone();
                        span.profile_override = cab.profile_override.clone();
                    }
                }
            }
        }
        for c in project
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .flat_map(|r| &mut r.cabinets)
        {
            if let Some((_, _, before)) = self.project.cabinet(&c.id) {
                crate::planning::sync_sink_positions(c, before);
            }
        }
        crate::planning::ensure_glass_catalog(&mut project);
        let design = calculate_safely(&project);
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
            let before_cuts = crate::cutting::optimize(&self.project, &self.design);
            let before = crate::estimate::estimate(&self.project, &self.design, &before_cuts);
            let after_cuts = crate::cutting::optimize(&project, &design);
            let after = crate::estimate::estimate(&project, &design, &after_cuts);
            match (before.purchase_total_cents,after.purchase_total_cents) {
                (Some(old),Some(new))=>summary.push(format!("Combined project purchase estimate: {} {:.2} → {:.2} (change {:.2}); whole stock/packages recalculated.",project.currency,old as f64/100.,new as f64/100.,(new-old)as f64/100.)),
                _=>summary.push(format!("Purchase estimate INCOMPLETE: known project purchases {} {:.2} → {:.2}; proposed plan has {} missing prices and {} excluded part entries. Resolve readiness/pricing before buying.",project.currency,before.known_purchase_cents as f64/100.,after.known_purchase_cents as f64/100.,after.missing_prices.len(),after_cuts.exclusions.len())),
            }
        }
        if project.materials != self.project.materials
            || project.hardware != self.project.hardware
            || project.stocks != self.project.stocks
            || project.profiles != self.project.profiles
        {
            summary.push("Material, construction, stock, hardware or pricing settings changed; quantities and costs will be recalculated.".into());
        }
        ChangePreview {
            project,
            design,
            impacts,
            summary,
            blocking_errors: operation_errors,
        }
    }
    pub fn validate_change(&self, preview: &ChangePreview) -> Result<(), String> {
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
        self.undo.push(self.project.clone());
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.project = preview.project;
        self.design = calculate_safely(&self.project);
        self.dirty = true;
        Ok(())
    }
    pub fn undo(&mut self) -> bool {
        if let Some(mut previous) = self.undo.pop() {
            previous.progress = self.project.progress.clone();
            previous.build_history = self.project.build_history.clone();
            previous.material_records = self.project.material_records.clone();
            previous.workshop_handoff = self.project.workshop_handoff.clone();
            previous.revision = self.project.revision.saturating_add(1);
            self.redo.push(self.project.clone());
            self.project = previous;
            self.design = calculate_safely(&self.project);
            self.dirty = true;
            true
        } else {
            false
        }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(mut next) = self.redo.pop() {
            next.progress = self.project.progress.clone();
            next.build_history = self.project.build_history.clone();
            next.material_records = self.project.material_records.clone();
            next.workshop_handoff = self.project.workshop_handoff.clone();
            next.revision = self.project.revision.saturating_add(1);
            self.undo.push(self.project.clone());
            self.project = next;
            self.design = calculate_safely(&self.project);
            self.dirty = true;
            true
        } else {
            false
        }
    }
    pub fn save(&mut self) -> Result<(), String> {
        let path = self
            .path
            .clone()
            .ok_or("Choose Save As for a new project")?;
        persistence::save_project(&self.project, &path)?;
        self.dirty = false;
        Ok(())
    }
    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        persistence::save_project(&self.project, path)?;
        self.path = Some(path.to_owned());
        self.dirty = false;
        Ok(())
    }
    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        let p = persistence::load_project(path)?;
        *self = Self::new(p);
        self.path = Some(path.to_owned());
        Ok(())
    }
    pub fn save_recovery(&self) -> Result<Option<PathBuf>, String> {
        if !self.dirty {
            return Ok(None);
        }
        let path = if let Some(p) = &self.path {
            p.clone()
        } else {
            let root = std::env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
                .unwrap_or_else(std::env::temp_dir)
                .join("cabinet-designer");
            std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            root.join("unsaved.cabinet.json")
        };
        persistence::save_recovery(&self.project, &path).map(Some)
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
        self.dirty = true;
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
        self.dirty = true;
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
        self.dirty = true;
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
        self.dirty = true;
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
        self.dirty = true;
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
        let mut remap = BTreeMap::new();
        macro_rules! merge {
            ($field:ident,$prefix:expr) => {
                for incoming in &doc.$field {
                    if let Some(existing) = p.$field.iter().find(|v| v.id == incoming.id) {
                        if existing != incoming {
                            remap.insert(incoming.id.clone(), new_id($prefix));
                        }
                    }
                }
                if !remap.is_empty() {
                    doc = remap_document(&doc, &remap)?;
                    remap.clear();
                }
                for item in &doc.$field {
                    if !p.$field.iter().any(|x| x.id == item.id) {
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
        merge!(hardware, "hardware");
        merge!(stocks, "stock");
        merge!(profiles, "profile");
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
        doc.cabinet.offset = run
            .cabinets
            .iter()
            .filter(|c| c.row == doc.cabinet.row && c.mount_height == doc.cabinet.mount_height)
            .map(|c| c.offset + c.width)
            .max()
            .unwrap_or(run.filler_left);
        run.cabinets.push(doc.cabinet);
        persistence::validate_references(&p)?;
        let mut preview = self.preview_project(p);
        if let Some(note) = source_note {
            preview.summary.push(note);
        }
        Ok(preview)
    }
}
fn remap_document(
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
    let bytes = serde_json::to_vec(&physical).expect("serializable physical part");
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
    for room in &mut p.rooms {
        room.runs.retain(|r| runs.contains(&r.id));
        for run in &mut room.runs {
            run.cabinets.retain(|c| selected.contains(&c.id));
            for group in &mut run.built_ins {
                for column in &mut group.columns {
                    column.modules.retain(|id| selected.contains(id));
                }
                group.columns.retain(|column| !column.modules.is_empty());
            }
            run.built_ins.retain(|group| !group.columns.is_empty());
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
    let layout_ids: BTreeSet<_> = p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| {
            r.appliance_openings
                .iter()
                .map(|o| o.id.clone())
                .chain(r.built_ins.iter().map(|g| g.id.clone()))
        })
        .collect();
    let child_ids: BTreeSet<_> = p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .flat_map(|c| {
            c.sections
                .iter()
                .flat_map(|s| {
                    std::iter::once(s.id.clone())
                        .chain(s.fronts.iter().map(|f| f.id.clone()))
                        .chain(s.shelves.iter().map(|s| s.id.clone()))
                })
                .chain(c.sinks.iter().map(|s| s.id.clone()))
        })
        .collect();
    d.issues.retain(|i| {
        child_ids.contains(&i.entity_id)
            || selected.contains(&i.entity_id)
            || rooms.contains(&i.entity_id)
            || runs.contains(&i.entity_id)
            || part_ids.contains(&i.entity_id)
            || layout_ids.contains(&i.entity_id)
            || d.crowns.iter().any(|c| c.id == i.entity_id)
            || i.entity_id == project.id
    });
    Ok((p, d))
}
