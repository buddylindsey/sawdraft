//! Shared upper-column operations used by the desktop and project session.
use crate::{measure::Length, model::*};
use std::collections::BTreeMap;
mod settings;
pub use settings::{TopHeightScope, resolved_top_box_height, set_top_box_height, small_top};

fn scaled(value: Length, target: Length, previous: Length) -> Length {
    Length(value.0 * target.0 / previous.0)
}
/// Fit every independent upper column into its run's available vertical envelope.
/// Stack members preserve their height shares; shelves preserve local relative height.
pub fn resize_uppers(project: &mut Project, run_id: &str) -> Result<(), String> {
    let mut next = project.clone();
    crate::planning::sync_stacks(&mut next, None)?;
    let fixed_compartments: BTreeMap<_, _> = next
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .filter_map(|c| {
            let profile = next.profile(c)?;
            let (_, divider) = crate::planning::lower_open_compartment(c, profile.frame_width)?;
            Some((c.id.clone(), c.sections[0].shelves[divider].id.clone()))
        })
        .collect();
    let (ceiling, run) = next
        .rooms
        .iter_mut()
        .find_map(|room| {
            let ceiling = room.ceiling;
            room.runs
                .iter_mut()
                .find(|run| run.id == run_id)
                .map(|run| (ceiling, run))
        })
        .ok_or("Select a run to resize its upper columns")?;
    let available = run.upper_height(ceiling);
    let mount = run.counter_height + run.upper_gap;
    if available <= Length::ZERO || mount < Length::ZERO {
        return Err(
            "Ceiling and installation references leave no positive upper-cabinet envelope".into(),
        );
    }
    let mut groups: BTreeMap<(u8, String), Vec<usize>> = BTreeMap::new();
    for (index, c) in run.cabinets.iter().enumerate().filter(|(_, c)| {
        c.kind == CabinetKind::Upper
            && !c.stack_group.as_ref().is_some_and(|group| {
                run.cabinets
                    .iter()
                    .any(|top| top.square_top_doors && top.stack_group.as_ref() == Some(group))
            })
            && c.above_appliance.is_none()
            && !run
                .built_ins
                .iter()
                .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
    }) {
        if c.width <= Length::ZERO || c.depth <= Length::ZERO || c.height <= Length::ZERO {
            return Err(format!(
                "{} needs positive width, depth and height before automatic resizing",
                c.name
            ));
        }
        for shelf in c.sections.iter().flat_map(|s| &s.shelves) {
            if shelf.elevation <= Length::ZERO
                || shelf.elevation >= c.height
                || shelf.depth <= Length::ZERO
            {
                return Err(format!(
                    "{} has a shelf outside its current box; correct the shelf before resizing",
                    c.name
                ));
            }
        }
        groups
            .entry((
                c.row,
                c.stack_group
                    .clone()
                    .filter(|id| !id.is_empty())
                    .unwrap_or_else(|| c.id.clone()),
            ))
            .or_default()
            .push(index);
    }
    for indices in groups.values_mut() {
        indices.sort_by_key(|i| (run.cabinets[*i].stack_order, run.cabinets[*i].mount_height));
        let first = &run.cabinets[indices[0]];
        if indices.iter().any(|i| {
            let c = &run.cabinets[*i];
            c.offset != first.offset || c.width != first.width || c.depth != first.depth
        }) {
            return Err(
                "Members of an upper stack must share one run position, width and depth".into(),
            );
        }
        if indices
            .windows(2)
            .any(|pair| run.cabinets[pair[0]].stack_order == run.cabinets[pair[1]].stack_order)
        {
            return Err("Each box in an upper stack needs a distinct stack order".into());
        }
        let available =
            available - crate::crown::height(run.cabinets[*indices.last().unwrap()].crown.as_ref());
        let locked = indices
            .iter()
            .filter(|i| run.cabinets[**i].height_locked)
            .map(|i| run.cabinets[*i].height)
            .fold(Length::ZERO, |a, b| a + b);
        let total = indices
            .iter()
            .filter(|i| !run.cabinets[**i].height_locked)
            .map(|i| run.cabinets[*i].height)
            .fold(Length::ZERO, |a, b| a + b);
        let free = available - locked;
        if free < Length::ZERO || (total == Length::ZERO && free != Length::ZERO) {
            return Err("Locked upper heights do not fit the available envelope".into());
        }
        let mut elevation = mount;
        for index in indices.iter() {
            let c = &mut run.cabinets[*index];
            let previous = c.height;
            let height = if c.height_locked {
                previous
            } else {
                scaled(previous, free, total)
            };
            if c.position_locked && c.mount_height != elevation {
                return Err(format!("{} has a locked mounting position", c.name));
            }
            if height <= Length::ZERO {
                return Err("Automatic sizing produced a nonpositive stacked box".into());
            }
            for section in &mut c.sections {
                for shelf in &mut section.shelves {
                    if fixed_compartments.get(&c.id) != Some(&shelf.id) {
                        shelf.elevation = scaled(shelf.elevation, height, previous);
                    }
                }
            }
            c.height = height;
            c.mount_height = elevation;
            elevation = elevation + height;
        }
    }
    *project = next;
    Ok(())
}
/// Split unstacked uppers while retaining shelves in their correct local compartment.
pub fn split_uppers(project: &mut Project, run_id: &str) -> Result<(), String> {
    let mut next = project.clone();
    let run = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run_id)
        .ok_or("Select a run")?;
    let mut additions = Vec::new();
    let mut changed = false;
    let grouped: std::collections::BTreeSet<_> = run
        .built_ins
        .iter()
        .flat_map(|g| &g.columns)
        .flat_map(|c| &c.modules)
        .cloned()
        .collect();
    for lower in run.cabinets.iter_mut().filter(|c| {
        c.kind == CabinetKind::Upper
            && c.stack_group.is_none()
            && c.above_appliance.is_none()
            && !grouped.contains(&c.id)
    }) {
        if lower.height <= Length::ZERO {
            return Err("An upper needs positive height before splitting".into());
        }
        let mut top = lower.clone();
        lower.crown = None;
        let original_height = lower.height;
        let split = original_height / 2;
        let group = new_id("upper-stack");
        lower.height = split;
        lower.stack_group = Some(group.clone());
        lower.stack_order = 0;
        top.id = new_id("cab");
        top.name.push_str(" · top");
        top.height = original_height - split;
        top.mount_height = lower.mount_height + split;
        top.stack_group = Some(group);
        top.stack_order = 1;
        for (bottom_section, top_section) in lower.sections.iter_mut().zip(&mut top.sections) {
            let shelves = bottom_section.shelves.clone();
            bottom_section.shelves.clear();
            top_section.shelves.clear();
            for shelf in shelves {
                if shelf.elevation <= Length::ZERO || shelf.elevation >= original_height {
                    return Err("Correct shelves outside the upper box before splitting".into());
                }
                if shelf.elevation < split {
                    bottom_section.shelves.push(shelf);
                } else if shelf.elevation > split {
                    let mut shelf = shelf;
                    shelf.id = new_id("shelf");
                    shelf.elevation = shelf.elevation - split;
                    top_section.shelves.push(shelf);
                }
                // A shelf exactly at the split becomes the new boxes' bottom/top boundary.
            }
            for front in &mut bottom_section.fronts {
                front.height = None;
                front.opening_height = None;
            }
            top_section.id = new_id("section");
            for front in &mut top_section.fronts {
                front.id = new_id("front");
                front.height = None;
                front.opening_height = None;
            }
        }
        for sink in &mut top.sinks {
            sink.id = new_id("sink");
        }
        additions.push(top);
        changed = true;
    }
    if !changed {
        return Err("This run has no unstacked upper cabinets to split".into());
    }
    run.cabinets.extend(additions);
    *project = next;
    Ok(())
}

/// Real door leaf dimensions determine the small upper's exterior height.
pub fn square_top_height(p: &Project, c: &Cabinet) -> Result<Length, String> {
    if c.sections.len() != 1 || c.sections[0].width.is_some() || c.sections[0].fronts.len() != 1 {
        return Err(
            "Square top doors need one full-width section with one door or door pair.".into(),
        );
    }
    let front = &c.sections[0].fronts[0];
    let profile = p
        .profile(c)
        .ok_or("Select a construction profile for square upper doors.")?;
    let visible = c.width - profile.frame_width * 2 + profile.overlay * 2;
    let leaf = match front.kind {
        FrontKind::Door => visible,
        FrontKind::DoorPair => (visible - profile.door_gap) / 2,
        _ => return Err("Square top fronts must be doors.".into()),
    };
    if leaf <= profile.front_frame_width * 2 {
        return Err("The top door is too narrow for its selected Shaker frame.".into());
    }
    Ok(leaf + profile.frame_width * 2 - profile.overlay * 2)
}

/// Persisted square stacks must already be coherent; loading does not reposition boxes.
pub fn validate_square_stacks(p: &Project) -> Result<(), String> {
    if p.top_box_height.is_some_and(|h| h <= Length::ZERO) {
        return Err("Project top cabinet height must be positive.".into());
    }
    for room in &p.rooms {
        if room.top_box_height.is_some_and(|h| h <= Length::ZERO) {
            return Err("Room top cabinet height must be positive.".into());
        }
        for run in &room.runs {
            if run
                .cabinets
                .iter()
                .any(|c| c.top_box_height.is_some() && !c.square_top_doors)
            {
                return Err(
                    "A top-box height override belongs to a managed small-top cabinet.".into(),
                );
            }
            for top in run.cabinets.iter().filter(|c| c.square_top_doors) {
                let group = top
                    .stack_group
                    .as_ref()
                    .ok_or("Square top doors need an upper-stack group.")?;
                let mut members: Vec<_> = run
                    .cabinets
                    .iter()
                    .filter(|c| c.stack_group.as_ref() == Some(group))
                    .collect();
                members.sort_by_key(|c| c.stack_order);
                if members.len() != 2
                    || members[0].square_top_doors
                    || members[0].stack_order != 0
                    || top.stack_order != 1
                    || members[1].id != top.id
                {
                    return Err("A square-door stack needs exactly one lower box (order 0) and one top box (order 1).".into());
                }
                let lower = members[0];
                if members.iter().any(|c| {
                    c.kind != CabinetKind::Upper
                        || c.width <= Length::ZERO
                        || c.depth <= Length::ZERO
                        || c.height <= Length::ZERO
                        || c.above_appliance.is_some()
                }) || lower.offset != top.offset
                    || lower.width != top.width
                    || lower.depth != top.depth
                    || lower.row != top.row
                    || lower.mount_height + lower.height != top.mount_height
                    || resolved_top_box_height(p, room, top)? != top.height
                {
                    return Err("Square upper-stack boxes must share position, width, depth and row, meet vertically and have the configured top height (or square door leaves when no height is configured).".into());
                }
                if run.auto_upper_height
                    && (lower.mount_height != run.counter_height + run.upper_gap
                        || lower.height + top.height + crate::crown::height(top.crown.as_ref())
                            != run.upper_height(room.ceiling))
                {
                    return Err("An automatically sized square-door stack must fill its run's upper height envelope.".into());
                }
            }
        }
    }
    Ok(())
}
