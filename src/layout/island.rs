//! Matching physical positions across the two oppositely viewed island faces.
use super::*;
fn floor(c: &Cabinet) -> bool {
    c.kind != CabinetKind::Upper
}
pub fn island_back_matches(run: &Run) -> bool {
    let mut front: Vec<_> = run
        .cabinets
        .iter()
        .filter(|c| c.row == 0 && floor(c))
        .map(|c| (c.offset, c.width))
        .collect();
    let mut back: Vec<_> = run
        .cabinets
        .iter()
        .filter(|c| c.row == 1 && floor(c))
        .map(|c| (run.length - c.offset - c.width, c.width))
        .collect();
    front.sort();
    back.sort();
    !front.is_empty() && front == back
}
/// Copy into an empty back, or align an existing row of matching widths. No resizing.
/// A legacy wall-fitting reserve is cleared explicitly by this user action only.
pub fn match_island_back(p: &Project, run_id: &str) -> Result<Project, String> {
    let (_, r) = run(p, run_id).ok_or("Select an island.")?;
    if r.kind != RunKind::Island {
        return Err("Choose an island to copy its opposing cabinets.".into());
    }
    if r.filler_left != r.filler_right {
        return Err("Matching ends needs equal left/right fillers. Set matching filler widths in Island settings; no cabinets were changed.".into());
    }
    let mut front: Vec<_> = r
        .cabinets
        .iter()
        .filter(|c| c.row == 0 && floor(c))
        .cloned()
        .collect();
    front.sort_by_key(|c| c.offset);
    if front.is_empty() {
        return Err("Add front cabinets first.".into());
    }
    let mut back: Vec<_> = r
        .cabinets
        .iter()
        .filter(|c| c.row == 1 && floor(c))
        .cloned()
        .collect();
    if r.appliance_openings.iter().any(|o| o.row == 1) {
        return Err("The back has an appliance or reserved space. Arrange that side independently; nothing was changed.".into());
    }
    if front.iter().chain(&back).any(|c| {
        c.stack_group.is_some()
            || c.above_appliance.is_some()
            || c.bookcase.is_some()
            || r.built_ins
                .iter()
                .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
            || r.cabinets.iter().any(|other| {
                other
                    .bookcase
                    .as_ref()
                    .is_some_and(|b| b.base_cabinet_id.as_ref() == Some(&c.id))
            })
    }) {
        return Err("Copy/align ordinary floor cabinets here. A built-in or supporting base needs its whole-assembly controls.".into());
    }
    let copying = back.is_empty();
    if !copying && back.len() != front.len() {
        return Err("The rows have different cabinet counts. Edit the back independently or make the counts match before aligning.".into());
    }
    let mut next = p.clone();
    let rr = run_mut(&mut next, run_id)?;
    rr.fitting_allowance = Z;
    let mut copies = vec![];
    for source in &front {
        let target = r.length - source.offset - source.width;
        if copying {
            let mut c = source.clone();
            crate::application::renew_cabinet(&mut c);
            c.row = 1;
            c.offset = target;
            c.position_locked = false;
            c.surfaces.back = Surface::FinishedCarcass;
            std::mem::swap(&mut c.surfaces.left, &mut c.surfaces.right);
            std::mem::swap(&mut c.scribe_left, &mut c.scribe_right);
            copies.push((source.id.clone(), c.id.clone()));
            rr.cabinets.push(c);
        } else {
            let index = back.iter().position(|c| c.width == source.width).ok_or(
                "The back has different widths. Nothing was resized; edit that row independently.",
            )?;
            let c = back.remove(index);
            if c.position_locked && c.offset != target {
                return Err("Unlock the back cabinet positions before aligning the rows.".into());
            }
            rr.cabinets
                .iter_mut()
                .find(|v| v.id == c.id)
                .unwrap()
                .offset = target;
        }
    }
    for (source, copy) in copies {
        copy_platform(p, &mut next, &source, &copy)?;
    }
    checked(p, next, run_id)
}
