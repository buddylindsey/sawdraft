//! Configurable drawer/door assemblies over ordinary, separately built boxes.
//! Group intent owns the default; real fronts and modules own their counts/geometry.
use crate::{layout, measure::Length, model::*};
const Z: Length = Length::ZERO;
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub width: Length,
    pub depth: Length,
    pub height: Option<Length>,
    pub drawers: u32,
    pub drawer_height: Length,
    pub door_boxes: u32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            width: Length::whole(30),
            depth: Length::whole(24),
            height: None,
            drawers: 3,
            drawer_height: Length::whole(8),
            door_boxes: 2,
        }
    }
}
pub fn group<'a>(
    p: &'a Project,
    id: &str,
) -> Option<(&'a Room, &'a Run, &'a BuiltInGroup, &'a Cabinet)> {
    p.rooms.iter().find_map(|room| {
        room.runs.iter().find_map(|run| {
            run.built_ins.iter().find_map(|g| {
                if g.full_height.is_none()
                    || !(g.id == id || g.columns.iter().any(|c| c.modules.iter().any(|m| m == id)))
                {
                    return None;
                }
                let root_id = g.columns.first()?.modules.first()?;
                let root = run.cabinets.iter().find(|c| &c.id == root_id)?;
                Some((room, run, g, root))
            })
        })
    })
}
fn counts(drawers: u32, doors: u32) -> Result<(), String> {
    if !(1..=12).contains(&drawers) || !(1..=8).contains(&doors) {
        return Err("Choose 1–12 drawers and 1–8 door boxes above them.".into());
    }
    Ok(())
}
fn topology<'a>(run: &'a Run, g: &'a BuiltInGroup) -> Result<Vec<&'a Cabinet>, String> {
    if g.columns.len() != 1 {
        return Err("A full-height unit must have one vertical column.".into());
    }
    let boxes = g.columns[0]
        .modules
        .iter()
        .map(|id| {
            run.cabinets
                .iter()
                .find(|c| c.id == *id)
                .ok_or_else(|| "A full-height box is missing.".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if boxes.len() < 2
        || boxes.iter().any(|c| {
            c.sections.len() != 1
                || c.bookcase.is_some()
                || c.stack_group.is_some()
                || c.above_appliance.is_some()
                || c.row != g.row
        })
    {
        return Err("A full-height unit needs one drawer box and separate door boxes, without competing assembly links.".into());
    }
    let root = boxes[0];
    counts(root.sections[0].fronts.len() as u32, boxes.len() as u32 - 1)?;
    if root.kind != CabinetKind::Base
        || !root.sinks.is_empty()
        || !root.sections[0].shelves.is_empty()
        || root.sections[0].fronts.iter().any(|f| {
            f.kind != FrontKind::Drawer || f.height.is_none() || f.opening_height.is_some()
        })
        || boxes.iter().skip(1).any(|c| {
            c.kind != CabinetKind::Upper
                || !c.sinks.is_empty()
                || c.sections[0].fronts.len() != 1
                || c.sections[0]
                    .fronts
                    .iter()
                    .any(|f| !matches!(f.kind, FrontKind::Door | FrontKind::DoorPair))
        })
    {
        return Err("Keep drawers with explicit front heights in the bottom box and doors in the boxes above.".into());
    }
    Ok(boxes)
}
fn drawer_box_height(p: &Project, c: &Cabinet) -> Result<Length, String> {
    let profile = p
        .profile(c)
        .ok_or("Choose a construction profile for the drawer box.")?;
    let fronts = &c.sections[0].fronts;
    for f in fronts {
        let h = f
            .height
            .ok_or("Enter each drawer's visible front height.")?;
        if h <= profile
            .front_frame_width
            .min(f.horizontal_rail_width(profile, h))
            * 2
            + profile.panel_fit_clearance
        {
            return Err("Drawer fronts are too short for their Shaker rails and panel. Increase the front height.".into());
        }
    }
    Ok(fronts
        .iter()
        .map(|f| f.height.unwrap())
        .fold(Z, |a, b| a + b)
        + profile.frame_width * (fronts.len() as i64 + 1)
        - profile.overlay * (fronts.len() as i64 * 2))
}
/// Geometry only; the application preparation owner resizes the group afterward.
pub fn sync(p: &mut Project) -> Result<(), String> {
    if !p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.built_ins)
        .any(|g| g.full_height.is_some())
    {
        return Ok(());
    }
    let mut next = p.clone();
    let ids: Vec<_> = p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.built_ins)
        .filter(|g| g.full_height.is_some())
        .map(|g| g.id.clone())
        .collect();
    for id in ids {
        let (_, run, g, root) = group(&next, &id).ok_or("Full-height unit has no bottom box.")?;
        topology(run, g)?;
        if g.full_height.as_ref().unwrap().drawer_front_height <= Z {
            return Err("Default drawer-front height must be positive.".into());
        }
        let height = drawer_box_height(&next, root)? + g.base_height;
        let root_id = root.id.clone();
        let c = next.cabinet_mut(&root_id).unwrap();
        c.height = height;
        c.height_locked = true;
    }
    *p = next;
    Ok(())
}
pub fn validate(p: &Project) -> Result<(), String> {
    for run in p.rooms.iter().flat_map(|r| &r.runs) {
        for g in run.built_ins.iter().filter(|g| g.full_height.is_some()) {
            let boxes = topology(run, g)?;
            if g.full_height.as_ref().unwrap().drawer_front_height <= Z {
                return Err("Default drawer-front height must be positive.".into());
            }
            if boxes[0].height != drawer_box_height(p, boxes[0])? + g.base_height {
                return Err("Full-height drawer box height does not match its visible fronts and face-frame rails.".into());
            }
            for c in &boxes {
                let profile = p.profile(c).ok_or("Choose a box construction profile.")?;
                let front = &c.sections[0].fronts[0];
                let full_width = c.width - profile.frame_width * 2 + profile.overlay * 2;
                let leaf_width = if front.kind == FrontKind::DoorPair {
                    (full_width - profile.door_gap) / 2
                } else {
                    full_width
                };
                if leaf_width <= profile.front_frame_width * 2 + profile.panel_fit_clearance {
                    return Err(
                        "This unit is too narrow for its Shaker fronts. Increase its width.".into(),
                    );
                }
            }
            for c in boxes.iter().skip(1) {
                let profile = p
                    .profile(c)
                    .ok_or("Choose a door-box construction profile.")?;
                if c.height - profile.frame_width * 2 + profile.overlay * 2
                    <= profile.front_frame_width * 2 + profile.panel_fit_clearance
                {
                    return Err("Not enough height remains for the door boxes above these drawers. Reduce drawer height/count, door-box count, or increase the overall height.".into());
                }
            }
        }
    }
    Ok(())
}
fn finish(p: &Project, next: Project, rid: &str) -> Result<Project, String> {
    let next = layout::checked(p, next, rid)?;
    crate::persistence::validate_references(&next)?;
    Ok(next)
}
fn module(p: &Project, kind: CabinetKind, name: &str) -> Cabinet {
    let mut c = Cabinet::preset(kind, name);
    if let Some(profile) = p.profiles.first() {
        c.profile_id = profile.id.clone();
    }
    c.slide_id.clear();
    c.hinge_id.clear();
    c.pull_id = None;
    c.shelf_pin_id = None;
    c.width_locked = false;
    c.height_locked = false;
    c
}
pub fn add(p: &Project, gap: &layout::Gap, opt: &Options) -> Result<(Project, String), String> {
    counts(opt.drawers, opt.door_boxes)?;
    let (room, r) = layout::run(p, &gap.run_id).ok_or("Choose an existing wall/island.")?;
    if gap.z != Z || !layout::gaps(p, &r.id, gap.row, gap.z, gap.height).contains(gap) {
        return Err("Select current empty floor space for a full-height unit.".into());
    }
    if opt.width <= Z || opt.depth <= Z || gap.start + opt.width > gap.end {
        return Err("Set a positive width and depth that fit the selected space.".into());
    }
    let height = opt.height.unwrap_or(r.effective_ceiling(room.ceiling));
    let mut root = module(p, CabinetKind::Base, "Full-height unit · drawers");
    root.width = opt.width;
    root.depth = opt.depth;
    root.offset = gap.start;
    root.row = gap.row;
    root.sections[0].fronts = (0..opt.drawers)
        .map(|_| Front {
            height: Some(opt.drawer_height),
            ..Front::new(FrontKind::Drawer)
        })
        .collect();
    root.height_locked = true;
    let root_id = root.id.clone();
    let mut boxes = vec![root];
    for n in 0..opt.door_boxes {
        let mut c = module(
            p,
            CabinetKind::Upper,
            &format!("Full-height unit · door box {}", n + 1),
        );
        c.width = opt.width;
        c.depth = opt.depth;
        c.offset = gap.start;
        c.row = gap.row;
        boxes.push(c);
    }
    let assembly = BuiltInGroup {
        full_height: Some(FullHeightSpec {
            drawer_front_height: opt.drawer_height,
        }),
        crown: None,
        id: new_id("full-height"),
        name: "Full-height cabinet".into(),
        row: gap.row,
        offset: gap.start,
        width: opt.width,
        depth: opt.depth,
        height,
        base_height: if r.platform.enabled {
            r.platform.height
        } else {
            Z
        },
        top_trim: Z,
        ceiling_allowance: r.ceiling_allowance,
        side_allowance: Z,
        auto_height: opt.height.is_none(),
        construction_verified: false,
        source: String::new(),
        columns: vec![BuiltInColumn {
            width: None,
            modules: boxes.iter().map(|c| c.id.clone()).collect(),
        }],
    };
    let mut next = p.clone();
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|v| v.id == r.id)
        .unwrap();
    rr.cabinets.extend(boxes);
    rr.built_ins.push(assembly);
    let mut next = finish(p, next, &r.id)?;
    let ids = group(&next, &root_id).unwrap().2.columns[0].modules.clone();
    for id in ids.iter().skip(1) {
        let c = next.cabinet(id).unwrap().2;
        let profile = next.profile(c).unwrap();
        let hinges =
            conservative_hinge_count(c.height - profile.frame_width * 2 + profile.overlay * 2);
        for f in &mut next.cabinet_mut(id).unwrap().sections[0].fronts {
            f.hinges_per_door = hinges;
        }
    }
    Ok((next, root_id))
}
pub fn configure(
    p: &Project,
    id: &str,
    drawers: u32,
    doors: u32,
    default: Length,
) -> Result<Project, String> {
    counts(drawers, doors)?;
    let (_, r, g, root) = group(p, id).ok_or("Select a full-height unit.")?;
    let mut next = p.clone();
    let root_id = root.id.clone();
    let old_default = g.full_height.as_ref().unwrap().drawer_front_height;
    let c = next.cabinet_mut(&root_id).unwrap();
    let fronts = &mut c.sections[0].fronts;
    fronts.truncate(drawers as usize);
    while fronts.len() < drawers as usize {
        fronts.push(Front {
            height: Some(default),
            ..Front::new(FrontKind::Drawer)
        });
    }
    if default != old_default {
        for f in fronts {
            f.height = Some(default);
        }
    }
    let mut ids = g.columns[0].modules.clone();
    let removed = ids.split_off(ids.len().min(doors as usize + 1));
    let mut additions = vec![];
    while ids.len() < doors as usize + 1 {
        let mut c = module(
            p,
            CabinetKind::Upper,
            &format!("Full-height unit · door box {}", ids.len()),
        );
        c.width = g.width;
        c.depth = g.depth;
        c.row = g.row;
        c.offset = g.offset;
        ids.push(c.id.clone());
        additions.push(c);
    }
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|v| v.id == r.id)
        .unwrap();
    rr.cabinets.retain(|c| !removed.contains(&c.id));
    rr.cabinets.extend(additions);
    let gg = rr.built_ins.iter_mut().find(|v| v.id == g.id).unwrap();
    gg.columns[0].modules = ids.clone();
    gg.full_height.as_mut().unwrap().drawer_front_height = default;
    if doors as usize + 1 != g.columns[0].modules.len() {
        for c in rr
            .cabinets
            .iter_mut()
            .filter(|c| !c.height_locked && ids.iter().skip(1).any(|id| *id == c.id))
        {
            for shelf in c.sections.iter_mut().flat_map(|s| &mut s.shelves) {
                shelf.elevation = Length(shelf.elevation.0 * Length::whole(36).0 / c.height.0);
            }
            c.height = Length::whole(36);
        }
    }
    next.operating_clearances
        .retain(|c| !removed.contains(&c.cabinet_id));
    let mut next = finish(p, next, &r.id)?;
    ensure_hinges(&mut next, Some(p));
    Ok(next)
}
/// Keep the existing conservative hinge-count screen satisfied as box heights change.
pub(crate) fn ensure_hinges(p: &mut Project, previous: Option<&Project>) {
    let changes: Vec<_> = p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| {
            r.built_ins
                .iter()
                .filter(|g| g.full_height.is_some())
                .flat_map(|g| g.columns.iter().flat_map(|c| c.modules.iter().skip(1)))
        })
        .filter_map(|id| {
            let (_, _, c) = p.cabinet(id)?;
            let profile = p.profile(c)?;
            Some((
                id.clone(),
                conservative_hinge_count(c.height - profile.frame_width * 2 + profile.overlay * 2),
            ))
        })
        .collect();
    for (id, count) in changes {
        for f in p
            .cabinet_mut(&id)
            .unwrap()
            .sections
            .iter_mut()
            .flat_map(|s| &mut s.fronts)
        {
            let prior = previous
                .and_then(|p| {
                    p.cabinet(&id)
                        .and_then(|(_, _, c)| p.profile(c).map(|profile| (c, profile)))
                })
                .and_then(|(c, profile)| {
                    c.sections
                        .iter()
                        .flat_map(|s| &s.fronts)
                        .find(|old| old.id == f.id)
                        .map(|old| {
                            (
                                old,
                                conservative_hinge_count(
                                    c.height - profile.frame_width * 2 + profile.overlay * 2,
                                ),
                            )
                        })
                });
            f.hinges_per_door =
                if prior.is_some_and(|(old, expected)| old.hinges_per_door == expected) {
                    count
                } else {
                    f.hinges_per_door.max(count)
                };
        }
    }
}
pub fn move_group(p: &Project, id: &str, offset: Length) -> Result<Project, String> {
    let (_, r, g, _) = group(p, id).ok_or("Select a full-height unit.")?;
    if g.columns[0]
        .modules
        .iter()
        .any(|id| p.cabinet(id).unwrap().2.position_locked)
    {
        return Err("Unlock the unit's box positions before moving it.".into());
    }
    let mut next = p.clone();
    next.rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.built_ins)
        .find(|v| v.id == g.id)
        .unwrap()
        .offset = offset;
    finish(p, next, &r.id)
}
pub fn remove(p: &Project, id: &str) -> Result<Project, String> {
    let (_, r, g, _) = group(p, id).ok_or("Select a full-height unit.")?;
    let mut next = p.clone();
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|v| v.id == r.id)
        .unwrap();
    let ids = &g.columns[0].modules;
    rr.cabinets.retain(|c| !ids.contains(&c.id));
    rr.built_ins.retain(|v| v.id != g.id);
    if let Some(spans) = &mut rr.platform_spans {
        spans.retain(|s| !s.members.iter().any(|id| ids.contains(id)));
    }
    next.operating_clearances
        .retain(|c| !ids.contains(&c.cabinet_id));
    Ok(next)
}
pub fn duplicate(p: &Project, id: &str) -> Result<(Project, String), String> {
    let (_, r, g, root) = group(p, id).ok_or("Select a full-height unit.")?;
    let gap = layout::gaps(p, &r.id, g.row, Z, g.height)
        .into_iter()
        .find(|gap| gap.end - gap.start >= g.width)
        .ok_or("No full-height space fits a duplicate. Make room or lengthen this wall/island.")?;
    let mut modules = Vec::new();
    for id in &g.columns[0].modules {
        let mut c = p.cabinet(id).unwrap().2.clone();
        crate::application::renew_cabinet(&mut c);
        c.position_locked = false;
        c.offset = gap.start;
        modules.push(c);
    }
    let root_id = modules[0].id.clone();
    let mut copied = g.clone();
    copied.id = new_id("full-height");
    copied.name.push_str(" copy");
    copied.offset = gap.start;
    copied.construction_verified = false;
    copied.source.clear();
    copied.columns[0].modules = modules.iter().map(|c| c.id.clone()).collect();
    let mut next = p.clone();
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|v| v.id == r.id)
        .unwrap();
    rr.cabinets.extend(modules);
    rr.built_ins.push(copied);
    crate::layout::copy_platform(p, &mut next, &root.id, &root_id)?;
    Ok((finish(p, next, &r.id)?, root_id))
}
