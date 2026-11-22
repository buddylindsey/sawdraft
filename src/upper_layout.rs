//! Shared upper-column operations used by the desktop and project session.
use crate::{measure::Length, model::*};
use std::collections::BTreeMap;

fn scaled(value: Length, target: Length, previous: Length) -> Length {
    Length(value.0 * target.0 / previous.0)
}
/// Fit every independent upper column into its run's available vertical envelope.
/// Stack members preserve their height shares; shelves preserve local relative height.
pub fn resize_uppers(project: &mut Project, run_id: &str) -> Result<(), String> {
    let mut next = project.clone();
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
                    shelf.elevation = scaled(shelf.elevation, height, previous);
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
