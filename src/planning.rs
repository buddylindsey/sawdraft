//! Practical planning operations over the existing cabinet, front and run model.
use crate::construction::MaterialRole;
use crate::{engine, measure::Length, model::*};
use std::collections::BTreeMap;

pub use crate::upper_layout::square_top_height;
mod fronts;
mod open_upper;
pub use open_upper::{lower_open_compartment, microwave_upper, set_lower_open_compartment};
mod shelves;
mod sinks;
pub use fronts::{BASE_FRONT_LAYOUTS, BaseFrontLayout, duplicate_cabinet_name};
pub use shelves::add_shelf;
pub use sinks::{
    SinkSizeProposal, add_sink, distribute_sinks, evenly_spaced_sinks, propose_sink_size,
    remove_sink, sync_sink_positions,
};

/// Add two independently built boxes sharing the existing upper stack identity.
pub fn stack_upper(p: &Project, id: &str, infill: DoorInfill) -> Result<Project, String> {
    let (room, run, source) = p.cabinet(id).ok_or("Select an upper cabinet.")?;
    if source.kind != CabinetKind::Upper
        || source.stack_group.is_some()
        || source.above_appliance.is_some()
        || run
            .built_ins
            .iter()
            .any(|g| g.columns.iter().any(|c| c.modules.contains(&source.id)))
    {
        return Err("Choose an independent upper to add a small top cabinet.".into());
    }
    if source.sections.len() != 1 {
        return Err("Split one full-width upper section at a time.".into());
    }
    let mut top = source.clone();
    top.id = new_id("cab");
    top.name = format!("{} · top", source.name);
    top.sections = vec![Section {
        id: new_id("section"),
        width: None,
        fronts: vec![Front {
            infill,
            ..Front::new(FrontKind::DoorPair)
        }],
        shelves: vec![],
    }];
    top.square_top_doors = true;
    top.height_locked = true;
    top.height = crate::upper_layout::resolved_top_box_height(p, room, &top)?;
    if source.height - top.height <= Length::whole(8) {
        return Err("There is not enough upper height for a normal cabinet below square top doors. Reduce width or increase the available height.".into());
    }
    let group = new_id("upper-stack");
    top.stack_group = Some(group.clone());
    top.stack_order = 1;
    top.mount_height = source.mount_height + source.height - top.height;
    let mut next = p.clone();
    let lower = next.cabinet_mut(id).unwrap();
    lower.height = lower.height - top.height;
    lower.stack_group = Some(group);
    lower.stack_order = 0;
    lower.crown = None;
    for front in lower.sections.iter_mut().flat_map(|s| &mut s.fronts) {
        front.height = None;
        front.opening_height = None;
    }
    let split = lower.height;
    let shelves = lower.sections[0].shelves.clone();
    lower.sections[0]
        .shelves
        .retain(|shelf| shelf.elevation < split);
    for mut shelf in shelves.into_iter().filter(|shelf| shelf.elevation > split) {
        shelf.id = new_id("shelf");
        shelf.elevation = shelf.elevation - split;
        top.sections[0].shelves.push(shelf);
    }
    next.rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run.id)
        .unwrap()
        .cabinets
        .push(top);
    ensure_glass_catalog(&mut next);
    Ok(next)
}

/// Keep square-door stacks aligned through the same preview/apply path as all other edits.
pub fn sync_stacks(p: &mut Project, old: Option<&Project>) -> Result<(), String> {
    let mut changes = Vec::new();
    for room in &p.rooms {
        for run in &room.runs {
            let mut groups: BTreeMap<&str, Vec<&Cabinet>> = BTreeMap::new();
            for c in &run.cabinets {
                if let Some(group) = c.stack_group.as_deref() {
                    groups.entry(group).or_default().push(c);
                }
            }
            for members in groups.values_mut() {
                let current_square = members.iter().any(|c| c.square_top_doors);
                let was_square = old.is_some_and(|p| {
                    p.rooms
                        .iter()
                        .flat_map(|r| &r.runs)
                        .flat_map(|r| &r.cabinets)
                        .any(|c| c.square_top_doors && c.stack_group == members[0].stack_group)
                });
                if !current_square && !was_square {
                    continue;
                }
                members.sort_by_key(|c| c.stack_order);
                if members.len() == 1 && old.is_some() {
                    changes.push((members[0].id.clone(), None));
                    continue;
                }
                if members.len() != 2 || !members[1].square_top_doors {
                    return Err("A square-door upper stack needs a lower and a top box.".into());
                }
                if members.iter().any(|c| {
                    c.height <= Length::ZERO || c.width <= Length::ZERO || c.depth <= Length::ZERO
                }) {
                    return Err(
                        "Upper-stack box dimensions must be positive before resizing.".into(),
                    );
                }
                let edited: Vec<_> = members
                    .iter()
                    .filter(|c| {
                        old.and_then(|p| p.cabinet(&c.id))
                            .is_some_and(|(_, _, before)| {
                                before.width != c.width
                                    || before.depth != c.depth
                                    || before.offset != c.offset
                            })
                    })
                    .collect();
                let reference = edited.first().copied().copied().unwrap_or(members[0]);
                if edited.iter().any(|c| {
                    c.width != reference.width
                        || c.depth != reference.depth
                        || c.offset != reference.offset
                }) {
                    return Err("Edit one upper-stack position/width/depth at a time.".into());
                }
                let mut top = members[1].clone();
                top.width = reference.width;
                let top_height = crate::upper_layout::resolved_top_box_height(p, room, &top)?;
                let total = if run.auto_upper_height {
                    run.upper_height(room.ceiling) - crate::crown::height(members[1].crown.as_ref())
                } else {
                    members.iter().fold(Length::ZERO, |n, c| n + c.height)
                };
                let mount = if run.auto_upper_height {
                    run.counter_height + run.upper_gap
                } else {
                    members[0].mount_height
                };
                let lower_height = total - top_height;
                if lower_height <= Length::whole(8) {
                    return Err(
                        "The square-door top leaves too little height for the lower upper cabinet."
                            .into(),
                    );
                }
                for (index, c) in members.iter().enumerate() {
                    let height = if index == 0 { lower_height } else { top_height };
                    let elevation = if index == 0 {
                        mount
                    } else {
                        mount + lower_height
                    };
                    if c.position_locked
                        && (c.offset != reference.offset || c.mount_height != elevation)
                        || c.width_locked && c.width != reference.width
                        || c.depth_locked && c.depth != reference.depth
                        || index == 0 && c.height_locked && c.height != height
                    {
                        return Err(format!(
                            "{} has a locked dimension preventing the stack edit.",
                            c.name
                        ));
                    }
                    changes.push((
                        c.id.clone(),
                        Some((
                            reference.width,
                            reference.depth,
                            reference.offset,
                            height,
                            elevation,
                        )),
                    ));
                }
            }
        }
    }
    for (id, sizing) in changes {
        let c = p.cabinet_mut(&id).unwrap();
        if let Some((width, depth, offset, height, mount)) = sizing {
            for shelf in c.sections.iter_mut().flat_map(|s| &mut s.shelves) {
                shelf.elevation = Length(shelf.elevation.0 * height.0 / c.height.0);
            }
            c.width = width;
            c.depth = depth;
            c.offset = offset;
            c.height = height;
            c.mount_height = mount;
        } else {
            if c.square_top_doors {
                c.height_locked = false;
            }
            c.square_top_doors = false;
            c.top_box_height = None;
            c.stack_group = None;
            c.stack_order = 0;
        }
    }
    Ok(())
}

/// Catalog each glass allowance by front and leaf geometry so old checked inserts cannot
/// become interchangeable supply after a resize. Final glass cut sizes remain supplier-confirmed.
pub fn ensure_glass_catalog(p: &mut Project) {
    if !p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .flat_map(|c| &c.sections)
        .flat_map(|s| &s.fronts)
        .any(|f| f.infill == DoorInfill::Glass)
    {
        return;
    }
    let design = engine::calculate_safely(p);
    let mut additions = Vec::new();
    for c in p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
    {
        for front in c
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .filter(|f| f.infill == DoorInfill::Glass)
        {
            let Some(opening) = design.openings.iter().find(|o| o.front_id == front.id) else {
                continue;
            };
            let gap = p.profile(c).map_or(Length::ZERO, |p| p.door_gap);
            let width = if front.kind == FrontKind::DoorPair {
                (opening.front_width - gap) / 2
            } else {
                opening.front_width
            };
            let Some(construction) = p.construction(c) else {
                continue;
            };
            let frame_thickness = construction
                .material(MaterialRole::Frame)
                .map_or(Length::ZERO, |m| m.thickness);
            let id = glass_insert_id(
                &front.id,
                width,
                opening.front_height,
                construction.profile(),
                frame_thickness,
            );
            if p.hardware_item(&id).is_some() {
                continue;
            }
            additions.push(Hardware { id, name:format!("Glass insert · {} · supplier sized",c.name), sku:String::new(),kind:HardwareKind::GlassInsert,revision:1,
                source:"Unresolved glass insert allowance. Door leaf dimensions identify this requirement; confirm final glass cut size, thickness and retention with the supplier.".into(),verified:false,
                price_cents:None,price_unit:PriceUnit::Each,package_quantity:1,supplier:String::new(),slide:None,pull:None,hinge:None,accessories:vec![],pin:None });
        }
    }
    p.hardware.extend(additions);
}

/// One tall attached front uses a shallow self-built bin-support tray.
pub fn drawer_fronts(count: usize) -> Vec<Front> {
    (0..count)
        .map(|_| Front {
            drawer_height: (count == 1).then_some(Length::whole(6)),
            ..Front::new(FrontKind::Drawer)
        })
        .collect()
}
/// Conservative planning suggestion, rounded up to three inches, not a product installation rule.
pub fn sink_cabinet_width(p: &Project, c: &Cabinet) -> Length {
    let construction = p.construction(c);
    let profile = construction.map(|v| v.profile());
    let side = construction
        .and_then(|v| v.material(MaterialRole::Case))
        .map_or(l("3/4"), |m| m.thickness);
    let left = side + profile.map_or(Length::ZERO, |p| p.case_inset_left);
    let right = side + profile.map_or(Length::ZERO, |p| p.case_inset_right);
    let count = c.sinks.len() as i64;
    let even = evenly_spaced_sinks(c);
    let half = |s: &Sink| s.width.max(s.bowl_width.unwrap_or(s.width)) / 2 + s.clearance;
    let mut need = Length::ZERO;
    for (i, sink) in c.sinks.iter().enumerate() {
        let envelope = half(sink);
        let required = if even {
            // Solve the exterior edge bounds with centers still at their default fractions.
            ((envelope + left) * (2 * count) / (2 * i as i64 + 1))
                .max((envelope + right) * (2 * count) / (2 * count - 2 * i as i64 - 1))
        } else {
            // Widening a custom layout cannot repair its left edge or inter-sink overlap.
            (sink.center_x + envelope + right).max(envelope * 2 + left + right)
        };
        need = need
            .max(required)
            .max(sink.minimum_cabinet.unwrap_or(Length::ZERO));
        if even && i > 0 {
            need = need.max((half(&c.sinks[i - 1]) + envelope) * count);
        }
    }
    if c.sinks.is_empty() {
        return c.width;
    }
    Length::whole((need.inches() / 3.).ceil() as i64 * 3)
}

/// A deliberate stack-width edit changes both boxes, preserving their fit locks.
pub fn set_stack_width(p: &Project, id: &str, width: Length) -> Result<Project, String> {
    if width <= Length::ZERO {
        return Err("Stack width must be positive.".into());
    }
    let (_, run, c) = p.cabinet(id).ok_or("Select an upper stack.")?;
    let group = c
        .stack_group
        .as_ref()
        .ok_or("This cabinet is not part of a stack.")?;
    let mut next = p.clone();
    for member in next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run.id)
        .unwrap()
        .cabinets
        .iter_mut()
        .filter(|c| c.stack_group.as_ref() == Some(group))
    {
        member.width = width;
    }
    sync_stacks(&mut next, None)?;
    ensure_glass_catalog(&mut next);
    Ok(next)
}
