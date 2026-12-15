//! Whole-cabinet batch actions. Selection itself is transient desktop state.
use super::*;
use std::collections::BTreeSet;

fn targets(project: &Project, ids: &[String]) -> Result<Vec<Cabinet>, String> {
    let unique: BTreeSet<_> = ids.iter().collect();
    if unique.is_empty() {
        return Err("Select at least one cabinet.".into());
    }
    let mut cabinets = vec![];
    let mut context = None;
    for id in unique {
        let (_, run, cabinet) = project
            .cabinet(id)
            .ok_or("The selection changed. Select the cabinets again.")?;
        let scope = (run.id.clone(), cabinet.row);
        if context.as_ref().is_some_and(|old| old != &scope) {
            return Err("Select cabinets on one wall/island face at a time.".into());
        }
        context = Some(scope);
        let grouped = run
            .built_ins
            .iter()
            .any(|g| g.columns.iter().any(|col| col.modules.contains(id)))
            || run.cabinets.iter().any(|c| {
                c.bookcase
                    .as_ref()
                    .is_some_and(|b| b.base_cabinet_id.as_ref() == Some(id))
            });
        if grouped
            || cabinet.bookcase.is_some()
            || cabinet.stack_group.is_some()
            || cabinet.above_appliance.is_some()
        {
            return Err(format!(
                "{} belongs to a bookcase, built-in, upper stack or refrigerator link. Use its individual assembly controls; nothing in this selection was changed.",
                cabinet.name
            ));
        }
        cabinets.push(cabinet.clone());
    }
    cabinets
        .sort_by(|a, b| (a.offset, a.mount_height, &a.id).cmp(&(b.offset, b.mount_height, &b.id)));
    Ok(cabinets)
}
/// Renew physical identities, without transferring installation approval to another cabinet.
pub(crate) fn renew_cabinet(c: &mut Cabinet) {
    if c.square_top_doors {
        c.height_locked = false;
    }
    c.square_top_doors = false;
    c.top_box_height = None;
    c.stack_group = None;
    c.stack_order = 0;
    c.id = new_id("cab");
    for s in &mut c.sections {
        s.id = new_id("section");
        for f in &mut s.fronts {
            f.id = new_id("front");
        }
        for shelf in &mut s.shelves {
            shelf.id = new_id("shelf");
        }
    }
    for sink in &mut c.sinks {
        sink.id = new_id("sink");
        sink.installation_verified = false;
        if let Some(apron) = &mut sink.apron {
            apron.verified = false;
        }
        if let Some(support) = &mut sink.support {
            support.verified = false;
        }
    }
}
impl Session {
    pub fn preview_duplicate_cabinets(
        &self,
        ids: &[String],
    ) -> Result<(ChangePreview, Vec<String>), String> {
        let originals = targets(&self.project, ids)?;
        let run_id = self.project.cabinet(&originals[0].id).unwrap().1.id.clone();
        let mut candidate = self.project.clone();
        crate::layout::materialize_platforms(&mut candidate);
        let mut copies = vec![];
        for original in originals {
            let mut copied = original.clone();
            renew_cabinet(&mut copied);
            copied.name = crate::planning::duplicate_cabinet_name(&candidate, &original.name);
            let gaps = crate::layout::gaps(
                &candidate,
                &run_id,
                copied.row,
                copied.mount_height,
                copied.height,
            );
            let mut placed = None;
            for gap in gaps {
                let Ok(fit) = crate::layout::fit_cabinet_to_gap(&candidate, &gap, &copied) else {
                    continue;
                };
                if fit.width < copied.width {
                    continue;
                }
                copied.offset = fit.offset;
                let Ok(mut next) = crate::layout::place_in_gap(
                    &candidate,
                    &gap,
                    &crate::layout::GapItem::cabinet(copied.clone()),
                ) else {
                    continue;
                };
                crate::layout::copy_platform(&self.project, &mut next, &original.id, &copied.id)?;
                let preview = self.preview_project(next);
                if self.validate_change(&preview).is_ok() {
                    placed = Some(preview.project().clone());
                    break;
                }
            }
            let Some(next) = placed else {
                return Err(format!(
                    "No copies were added: {} has no fitting space. Make room or lengthen this wall/island.",
                    original.name
                ));
            };
            candidate = next;
            copies.push(copied.id);
        }
        let mut preview = self.preview_project(candidate);
        self.validate_change(&preview)?;
        preview.annotate([format!("Duplicate {} selected cabinets into available gaps without resizing them. Existing cabinets and recorded work stay unchanged.",copies.len())]);
        Ok((preview, copies))
    }
    pub fn preview_delete_cabinets(&self, ids: &[String]) -> Result<ChangePreview, String> {
        let cabinets = targets(&self.project, ids)?;
        let deleting: BTreeSet<_> = cabinets.iter().map(|c| c.id.as_str()).collect();
        let mut candidate = self.project.clone();
        crate::layout::materialize_platforms(&mut candidate);
        for run in candidate.rooms.iter_mut().flat_map(|r| &mut r.runs) {
            run.cabinets.retain(|c| !deleting.contains(c.id.as_str()));
            if let Some(spans) = &mut run.platform_spans {
                spans.retain(|s| !s.members.iter().any(|id| deleting.contains(id.as_str())));
            }
        }
        let mut preview = self.preview_project(candidate);
        self.validate_change(&preview)?;
        preview.annotate([format!("Delete {} selected cabinets and their own bases. Leave the empty spaces; retained physical work remains in history.",cabinets.len())]);
        Ok(preview)
    }
}
