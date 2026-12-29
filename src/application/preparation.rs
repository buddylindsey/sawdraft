//! One-way preparation: this owner calls geometry helpers, never checked public operations.
use super::*;
pub(super) struct PreparedCandidate {
    pub project: Project,
    pub errors: Vec<String>,
    pub notes: Vec<String>,
}
pub(crate) fn prepare_geometry(previous: &Project, project: Project) -> Result<Project, String> {
    let prepared = prepare_candidate(previous, project);
    if prepared.errors.is_empty() {
        Ok(prepared.project)
    } else {
        Err(prepared.errors.join("\n"))
    }
}
pub(super) fn prepare_candidate(previous: &Project, mut project: Project) -> PreparedCandidate {
    let mut operation_errors = vec![];
    if let Err(error) = crate::planning::sync_stacks(&mut project, Some(previous)) {
        operation_errors.push(error);
    }
    let added: Vec<_> = cabinets(&project)
        .iter()
        .filter(|c| previous.cabinet(&c.id).is_none() && c.kind != CabinetKind::Upper)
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
            let old = previous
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
        if let Err(error) = crate::layout::update_linked_upper_geometry(&mut project, &id) {
            operation_errors.push(error);
        }
    }
    if let Err(error) = crate::bookcase::normalize(&mut project, Some(previous)) {
        operation_errors.push(error);
    }
    if let Err(error) = crate::full_height::sync(&mut project) {
        operation_errors.push(error);
    }
    let groups: Vec<_> = project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| {
            r.built_ins.iter().filter(|g| {
                !g.columns.iter().flat_map(|c| &c.modules).any(|id| {
                    r.cabinets
                        .iter()
                        .any(|c| &c.id == id && c.bookcase.is_some())
                })
            })
        })
        .map(|g| g.id.clone())
        .collect();
    for id in groups {
        match crate::layout::resize_built_in_geometry(&project, &id) {
            Ok(next) => project = next,
            Err(error) => operation_errors.push(error),
        }
    }
    crate::full_height::ensure_hinges(&mut project, Some(previous));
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
                let Some((_, old_run, old)) = previous.cabinet(id) else {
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
                    && before.profile_id == old.profile_id
                    && before.profile_override == old.profile_override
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
        if let Some((_, _, before)) = previous.cabinet(&c.id) {
            crate::planning::sync_sink_positions(c, before);
        }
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
    let adjacent_context: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        project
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
            let name = previous
                .cabinet(adjacent)
                .map(|(_, _, c)| c.name.clone())
                .or_else(|| {
                    previous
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
    for c in cabinets(&project) {
        if let Some(view) = project.construction(c) {
            for ((side, surface), covered) in [
                ("left", c.surfaces.left),
                ("right", c.surfaces.right),
                ("back", c.surfaces.back),
            ]
            .into_iter()
            .zip({
                let [left, right] = view.finish_sides();
                [left, right, view.finish_back()]
            }) {
                if covered && matches!(surface, Surface::PlainPanel | Surface::DecorativePanel) {
                    operation_errors.push(format!("{}: replace the existing {side} applied panel treatment explicitly before adding a finish covering.", c.name));
                }
            }
        }
    }
    crate::planning::ensure_glass_catalog(&mut project);
    sink_verification::invalidate(previous, &mut project);
    PreparedCandidate {
        project,
        errors: operation_errors,
        notes: sizing_notes,
    }
}
