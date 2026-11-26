//! Bookcase intent over ordinary, independently built cabinet boxes.
//! BuiltInGroup owns the envelope/members; shelves remain real Section records.
use crate::{measure::Length, model::*};
use std::collections::BTreeSet;
const Z: Length = Length::ZERO;

pub fn group<'a>(
    p: &'a Project,
    id: &str,
) -> Option<(&'a Room, &'a Run, &'a BuiltInGroup, &'a Cabinet)> {
    p.rooms.iter().find_map(|room| {
        room.runs.iter().find_map(|run| {
            run.built_ins.iter().find_map(|g| {
                let root = run.cabinets.iter().find(|c| {
                    g.columns.first().and_then(|col| col.modules.first()) == Some(&c.id)
                        && c.bookcase.is_some()
                })?;
                (g.id == id
                    || g.columns
                        .iter()
                        .any(|col| col.modules.iter().any(|member| member == id)))
                .then_some((room, run, g, root))
            })
        })
    })
}
pub fn is_member(run: &Run, id: &str) -> bool {
    run.built_ins.iter().any(|g| {
        g.columns
            .first()
            .and_then(|c| c.modules.first())
            .and_then(|id| run.cabinets.iter().find(|c| &c.id == id))
            .is_some_and(|c| c.bookcase.is_some())
            && g.columns.iter().any(|c| c.modules.iter().any(|m| m == id))
    })
}
/// Physical shelf identity follows the bookcase, even when a shelf moves between boxes.
/// The suffix covers dependent parts such as front edging as well as the shelf blank.
pub fn part_id(run: &Run, c: &Cabinet, key: &str) -> String {
    if is_member(run, &c.id)
        && let Some(g) = run
            .built_ins
            .iter()
            .find(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
    {
        for section in &c.sections {
            for shelf in &section.shelves {
                let local = format!("{}/{}", section.id, shelf.id);
                if key == local
                    || key
                        .strip_prefix(&local)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                {
                    return format!("{}/shelf/{}{}", g.id, shelf.id, &key[local.len()..]);
                }
            }
        }
    }

    format!("{}/{}", c.id, key)
}
pub fn validate(p: &Project) -> Result<(), String> {
    let mut supports = BTreeSet::new();
    for room in &p.rooms {
        for run in &room.runs {
            for root in run.cabinets.iter().filter(|c| c.bookcase.is_some()) {
                let spec = root.bookcase.as_ref().unwrap();
                let groups: Vec<_> = run
                    .built_ins
                    .iter()
                    .filter(|g| g.columns.iter().any(|col| col.modules.contains(&root.id)))
                    .collect();
                if groups.len() != 1 {
                    return Err("A bookcase must belong to exactly one built-in group".into());
                }
                let g = groups[0];
                if g.columns.len() != 1 || g.columns[0].modules.first() != Some(&root.id) {
                    return Err(
                        "Bookcases need one column with their intent on the first module".into(),
                    );
                }
                if g.columns[0].modules.len() > 16 {
                    return Err("A bookcase supports at most 16 stacked boxes".into());
                }
                for (i, id) in g.columns[0].modules.iter().enumerate() {
                    let c = run
                        .cabinets
                        .iter()
                        .find(|c| &c.id == id)
                        .ok_or("Bookcase module is missing from its run")?;
                    if i > 0 && c.bookcase.is_some() {
                        return Err("Only the first bookcase module owns placement settings".into());
                    }
                    if c.above_appliance.is_some()
                        || c.stack_group.is_some()
                        || c.sections.len() != 1
                        || c.sections[0].fronts.len() != 1
                        || c.sections[0].fronts[0].kind != FrontKind::Open
                    {
                        return Err("Bookcase modules must have one open section without competing stack or appliance links".into());
                    }
                    if run
                        .built_ins
                        .iter()
                        .filter(|other| other.columns.iter().any(|col| col.modules.contains(id)))
                        .count()
                        != 1
                    {
                        return Err("A bookcase module cannot belong to multiple groups".into());
                    }
                    if (i > 0 || spec.base_cabinet_id.is_some()) && c.kind != CabinetKind::Upper {
                        return Err(
                            "Raised bookcase modules must use upper-box construction".into()
                        );
                    }
                }
                if spec.base_cabinet_id.is_none() && root.kind != CabinetKind::Tall {
                    return Err("A floor-standing bookcase needs a tall bottom module".into());
                }
                if let Some(id) = &spec.base_cabinet_id {
                    let base = run
                        .cabinets
                        .iter()
                        .find(|c| &c.id == id)
                        .ok_or("Bookcase support must be an existing base in the same run")?;
                    if base.kind != CabinetKind::Base
                        || !base.sinks.is_empty()
                        || base.bookcase.is_some()
                        || run
                            .built_ins
                            .iter()
                            .any(|g| g.columns.iter().any(|col| col.modules.contains(&base.id)))
                        || base.stack_group.is_some()
                    {
                        return Err("Choose an independent base cabinet without a sink to support the bookcase".into());
                    }
                    if !supports.insert(base.id.clone()) {
                        return Err("A base can support only one bookcase".into());
                    }
                }
            }
        }
    }
    Ok(())
}
/// Normalize links and existing boxes atomically. Never silently add/delete modules.
pub fn normalize(p: &mut Project, old: Option<&Project>) -> Result<(), String> {
    let mut next = p.clone();
    // Removing a supporting base removes its dependent bookcase with the same transaction.
    let orphaned: Vec<_> = next
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| {
            r.cabinets.iter().filter_map(move |c| {
                c.bookcase
                    .as_ref()
                    .and_then(|b| b.base_cabinet_id.as_ref())
                    .filter(|base| !r.cabinets.iter().any(|c| &c.id == *base))
                    .and_then(|base| {
                        old.filter(|p| p.cabinet(base).is_some())
                            .map(|_| c.id.clone())
                    })
            })
        })
        .collect();
    for id in orphaned {
        remove_in_place(&mut next, &id)?;
    }
    validate(&next)?;
    for c in next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.cabinets)
        .filter(|c| c.bookcase.is_some())
    {
        c.omit_tall_middle_shelf = true;
    }
    let roots: Vec<_> = next
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .filter(|c| c.bookcase.is_some())
        .map(|c| c.id.clone())
        .collect();
    for id in roots {
        let (_, run, g, root) = group(&next, &id).ok_or("Bookcase group is missing")?;
        let spec = root.bookcase.as_ref().unwrap();
        let mut target = g.clone();
        if let Some(base_id) = &spec.base_cabinet_id {
            let base = run.cabinets.iter().find(|c| &c.id == base_id).unwrap();
            target.offset = base.offset;
            target.row = base.row;
            target.base_height = base.height + run.external_top_thickness;
            if spec.match_base_width {
                target.width = base.width;
            }
            if target.depth > base.depth || target.width > base.width {
                return Err("The bookcase must fit the supporting base's width and depth".into());
            }
            if !target.auto_height
                && let Some((_, _, prior, _)) = old.and_then(|p| group(p, &id))
                && prior.base_height != target.base_height
                && prior.height == target.height
            {
                target.height = target.base_height + (prior.height - prior.base_height);
            }
        } else {
            target.base_height = crate::placement::base_height(run, root);
        }
        let rid = run.id.clone();
        let gid = g.id.clone();
        *next
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == rid)
            .unwrap()
            .built_ins
            .iter_mut()
            .find(|g| g.id == gid)
            .unwrap() = target;
        next = crate::layout::resize_built_in_geometry(&next, &gid)?;
        let ids = group(&next, &id).unwrap().2.columns[0].modules.clone();
        for cid in ids {
            let c = next.cabinet(&cid).unwrap().2;
            let profile = next
                .profile(c)
                .ok_or("Bookcase construction profile is missing")?;
            let ft = next
                .material(&profile.frame_material)
                .ok_or("Bookcase frame material is missing")?
                .thickness;
            let bt = next
                .material(&profile.back_material)
                .ok_or("Bookcase back material is missing")?
                .thickness;
            let max_depth = c.depth - ft - profile.back_setback - bt;
            if max_depth <= Z {
                return Err("Bookcase depth leaves no usable shelf depth".into());
            }
            for shelf in next
                .cabinet_mut(&cid)
                .unwrap()
                .sections
                .iter_mut()
                .flat_map(|s| &mut s.shelves)
            {
                shelf.depth = shelf.depth.min(max_depth);
            }
        }
    }
    // Loading and direct project edits use this same collision check as GUI shelf edits.
    for run in next.rooms.iter().flat_map(|r| &r.runs) {
        for c in run.cabinets.iter().filter(|c| is_member(run, &c.id)) {
            let t = next
                .profile(c)
                .and_then(|profile| next.material(&profile.case_material))
                .ok_or("Missing bookcase case material")?
                .thickness;
            let shelves = &c.sections[0].shelves;
            if shelves.iter().enumerate().any(|(i, a)| {
                shelves
                    .iter()
                    .skip(i + 1)
                    .any(|b| a.elevation < b.elevation + t && b.elevation < a.elevation + t)
            }) {
                return Err("Shelves overlap; leave room for the actual shelf thickness".into());
            }
        }
    }
    *p = next;
    Ok(())
}
fn finish(previous: &Project, mut next: Project) -> Result<Project, String> {
    next = crate::application::prepare_geometry(previous, next)?;
    let ids: BTreeSet<_> = next
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| {
            r.built_ins
                .iter()
                .filter(|g| {
                    g.columns
                        .first()
                        .and_then(|col| col.modules.first())
                        .is_some_and(|id| is_member(r, id))
                })
                .flat_map(|g| g.columns.iter().flat_map(|col| col.modules.clone()))
        })
        .collect();
    let design = crate::engine::calculate_safely(&next);
    if let Some(issue) = design
        .issues
        .iter()
        .find(|i| i.severity == Severity::Error && ids.contains(&i.entity_id))
    {
        return Err(issue.message.clone());
    }
    Ok(next)
}
fn box_limit(p: &Project, c: &Cabinet) -> Result<Length, String> {
    let profile = p
        .profile(c)
        .ok_or("Bookcase needs a construction profile")?;
    let material = p
        .material(&profile.case_material)
        .ok_or("Bookcase case material is missing")?;
    let trim = if material.kind == MaterialKind::Sheet {
        p.cutting.trim
    } else {
        p.cutting.lumber_trim
    };
    let ft = p
        .material(&profile.frame_material)
        .ok_or("Bookcase frame material missing")?
        .thickness;
    let raw_depth = c.depth - ft + profile.edge_allowance.max(Z) * 2;
    let length = p
        .stocks
        .iter()
        .filter(|s| {
            s.material_id == material.id
                && s.available != Some(0)
                && (s.width - trim * 2).min(p.cutting.max_panel_width) >= raw_depth
        })
        .map(|s| {
            (s.length - trim * 2).min(p.cutting.max_panel_length)
                - profile.edge_allowance.max(Z) * 2
        })
        .max()
        .ok_or("Add compatible stock wide enough for the bookcase sides before splitting")?;
    let limit = length.min(Length::whole(84));
    if limit < Length::whole(6) {
        return Err("Usable stock length is too short for a bookcase box".into());
    }
    Ok(limit)
}
fn blank_module(kind: CabinetKind, width: Length, depth: Length, name: &str) -> Cabinet {
    let mut c = Cabinet::preset(kind, name);
    c.width = width;
    c.depth = depth;
    c.omit_tall_middle_shelf = kind == CabinetKind::Tall;
    c.width_locked = false;
    c.min_width = Length::whole(6);
    c.max_width = Length::whole(120);
    c.sections = vec![Section {
        id: new_id("section"),
        width: None,
        fronts: vec![Front::new(FrontKind::Open)],
        shelves: vec![],
    }];
    c.slide_id.clear();
    c.hinge_id.clear();
    c.pull_id = Some(String::new());
    c
}
pub fn add(
    p: &Project,
    run_id: &str,
    row: u8,
    offset: Length,
    width: Length,
    base_id: Option<&str>,
) -> Result<(Project, String), String> {
    let (room, run) = crate::layout::run(p, run_id).ok_or("Choose a run for the bookcase")?;
    let base = base_id
        .map(|id| {
            run.cabinets
                .iter()
                .find(|c| c.id == id)
                .ok_or("Choose a base in this run")
        })
        .transpose()?;
    let bottom = base.map_or(
        if run.platform.enabled {
            run.platform.height
        } else {
            Z
        },
        |c| c.height + run.external_top_thickness,
    );
    let total = run.effective_ceiling(room.ceiling) - bottom;
    if total <= Z {
        return Err("No room remains above the base for a bookcase".into());
    }
    let mut root = blank_module(
        if base.is_some() {
            CabinetKind::Upper
        } else {
            CabinetKind::Tall
        },
        base.map_or(width, |c| c.width),
        Length::whole(12),
        "Bookcase",
    );
    if let Some(profile) = p.profiles.first() {
        root.profile_id = profile.id.clone();
    }
    root.bookcase = Some(BookcaseSpec {
        base_cabinet_id: base_id.map(str::to_owned),
        match_base_width: true,
    });
    let limit = box_limit(p, &root)?;
    let count = (total.inches() / limit.inches()).ceil() as usize;
    if !(1..=16).contains(&count) {
        return Err("The bookcase needs more than 16 stacked boxes".into());
    }
    let box_height = total / count as i64;
    root.height = box_height + if base.is_none() { bottom } else { Z };
    root.mount_height = if base.is_some() { bottom } else { Z };
    root.offset = base.map_or(offset, |c| c.offset);
    root.row = base.map_or(row, |c| c.row);
    let root_id = root.id.clone();
    let mut modules = vec![root];
    for index in 1..count {
        let mut c = blank_module(
            CabinetKind::Upper,
            width,
            Length::whole(12),
            &format!("Bookcase · box {}", index + 1),
        );
        c.profile_id = modules[0].profile_id.clone();
        c.height = box_height;
        c.mount_height = bottom + box_height * index as i64;
        modules.push(c);
    }
    let g = BuiltInGroup {
        crown: None,
        id: new_id("bookcase"),
        name: "Bookcase".into(),
        row: base.map_or(row, |c| c.row),
        offset: base.map_or(offset, |c| c.offset),
        width: base.map_or(width, |c| c.width),
        depth: Length::whole(12),
        height: run.effective_ceiling(room.ceiling),
        base_height: bottom,
        top_trim: Z,
        ceiling_allowance: Z,
        side_allowance: Z,
        auto_height: true,
        construction_verified: false,
        source: String::new(),
        columns: vec![BuiltInColumn {
            width: None,
            modules: modules.iter().map(|c| c.id.clone()).collect(),
        }],
    };
    let mut next = p.clone();
    let target = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run_id)
        .unwrap();
    target.cabinets.extend(modules);
    target.built_ins.push(g);
    crate::layout::materialize_platforms(&mut next);
    if base_id.is_none() {
        crate::layout::add_platform_for_cabinet(&mut next, &root_id)?;
    }
    normalize(&mut next, None)?;
    next = set_shelf_count(&next, &root_id, 4, ShelfKind::Adjustable)?;
    let next = finish(p, next)?;
    Ok((next, root_id))
}
pub fn configure(
    p: &Project,
    id: &str,
    width: Length,
    depth: Length,
    height: Option<Length>,
    base_id: Option<String>,
    match_width: bool,
) -> Result<Project, String> {
    let (_, run, g, root) = group(p, id).ok_or("Select a bookcase")?;
    if width <= Z || depth <= Z || height.is_some_and(|v| v <= Z) {
        return Err("Bookcase width, depth and height must be positive".into());
    }
    let bottom = if let Some(base) = &base_id {
        run.cabinets
            .iter()
            .find(|c| &c.id == base)
            .ok_or("Choose a supporting base in this run")?
            .height
            + run.external_top_thickness
    } else {
        Z
    };
    let mut next = p.clone();
    let rid = root.id.clone();
    let gid = g.id.clone();
    {
        let root = next.cabinet_mut(&rid).unwrap();
        root.bookcase = Some(BookcaseSpec {
            base_cabinet_id: base_id.clone(),
            match_base_width: match_width,
        });
        root.omit_tall_middle_shelf = true;
        root.kind = if base_id.is_some() {
            CabinetKind::Upper
        } else {
            CabinetKind::Tall
        };
    }
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run.id)
        .unwrap();
    let gg = rr.built_ins.iter_mut().find(|g| g.id == gid).unwrap();
    gg.width = width;
    gg.depth = depth;
    gg.auto_height = height.is_none();
    if let Some(h) = height {
        gg.height = bottom + h;
    }
    // A placement change alters only the first module's platform membership.
    if base_id.is_some() {
        if let Some(spans) = &mut rr.platform_spans {
            spans.retain(|s| !s.members.contains(&rid));
        }
    } else {
        crate::layout::materialize_platforms(&mut next);
        crate::layout::add_platform_for_cabinet(&mut next, &rid)?;
    }
    finish(p, next)
}
pub fn shelves(p: &Project, id: &str) -> Vec<(String, Length, ShelfKind)> {
    let Some((_, run, g, _)) = group(p, id) else {
        return vec![];
    };
    let mut result = vec![];
    for cid in &g.columns[0].modules {
        if let Some(c) = run.cabinets.iter().find(|c| &c.id == cid) {
            let z = if c.kind == CabinetKind::Upper {
                c.mount_height - g.base_height
            } else {
                Z
            };
            for sh in c.sections.iter().flat_map(|s| &s.shelves) {
                result.push((sh.id.clone(), z + sh.elevation, sh.kind));
            }
        }
    }
    result.sort_by_key(|(_, z, _)| *z);
    result
}
pub fn set_shelf_count(
    p: &Project,
    id: &str,
    count: usize,
    kind: ShelfKind,
) -> Result<Project, String> {
    if count > 64 {
        return Err("Choose 0–64 bookcase shelves".into());
    }
    let previous = shelves(p, id);
    let mut keys = previous.iter().map(|s| s.0.clone()).collect::<Vec<_>>();
    keys.truncate(count);
    while keys.len() < count {
        keys.push(new_id("shelf"));
    }
    let mut next = distribute(p, id, &keys, kind)?;
    restore_shelf_kinds(&mut next, &previous);
    finish(p, next)
}
fn restore_shelf_kinds(p: &mut Project, previous: &[(String, Length, ShelfKind)]) {
    for c in p
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.cabinets)
    {
        for shelf in c.sections.iter_mut().flat_map(|s| &mut s.shelves) {
            if let Some((_, _, kind)) = previous.iter().find(|s| s.0 == shelf.id) {
                shelf.kind = *kind;
            }
        }
    }
}
pub fn space_evenly(p: &Project, id: &str) -> Result<Project, String> {
    let shelves = shelves(p, id);
    let keys: Vec<_> = shelves.iter().map(|s| s.0.clone()).collect();
    let kind = shelves.first().map_or(ShelfKind::Adjustable, |s| s.2);
    let mut next = distribute(p, id, &keys, kind)?;
    restore_shelf_kinds(&mut next, &shelves);
    finish(p, next)
}
fn distribute(p: &Project, id: &str, keys: &[String], kind: ShelfKind) -> Result<Project, String> {
    let (_, run, g, _) = group(p, id).ok_or("Select a bookcase")?;
    let modules = g.columns[0].modules.clone();
    let mut next = p.clone();
    let mut remaining = keys.len();
    let mut at = 0;
    for (index, cid) in modules.iter().enumerate() {
        let c = run.cabinets.iter().find(|c| &c.id == cid).unwrap();
        let profile = p.profile(c).ok_or("Missing profile")?;
        let t = p
            .material(&profile.case_material)
            .ok_or("Missing case material")?
            .thickness;
        let h = c.height
            - if c.kind == CabinetKind::Upper {
                Z
            } else {
                crate::placement::base_height(run, c)
            };
        let count = remaining / (modules.len() - index);
        remaining -= count;
        let gap = (h - t * 2 - t * count as i64) / (count + 1) as i64;
        if gap <= Z && count > 0 {
            return Err("The requested shelves do not fit these boxes".into());
        }
        let depth = c.depth
            - p.material(&profile.frame_material).unwrap().thickness
            - profile.back_setback
            - p.material(&profile.back_material).unwrap().thickness;
        let values = (0..count)
            .map(|i| Shelf {
                id: keys[at + i].clone(),
                kind,
                elevation: t + gap + (t + gap) * i as i64,
                depth,
            })
            .collect();
        at += count;
        next.cabinet_mut(cid).unwrap().sections[0].shelves = values;
    }
    finish(p, next)
}
pub fn edit_shelf(
    p: &Project,
    id: &str,
    shelf_id: &str,
    elevation: Length,
    kind: ShelfKind,
) -> Result<Project, String> {
    let (_, run, g, _) = group(p, id).ok_or("Select a bookcase")?;
    let mut next = p.clone();
    let mut found = None;
    for cid in &g.columns[0].modules {
        let c = run.cabinets.iter().find(|c| &c.id == cid).unwrap();
        if let Some(sh) = c.sections[0].shelves.iter().find(|s| s.id == shelf_id) {
            found = Some(sh.clone());
        }
    }
    let mut shelf = found.ok_or("Select a shelf in this bookcase")?;
    shelf.kind = kind;
    let mut destination = None;
    for cid in &g.columns[0].modules {
        let c = run.cabinets.iter().find(|c| &c.id == cid).unwrap();
        let bottom = if c.kind == CabinetKind::Upper {
            c.mount_height - g.base_height
        } else {
            Z
        };
        let h = c.height - crate::placement::base_height(run, c);
        let t = p
            .material(&p.profile(c).unwrap().case_material)
            .unwrap()
            .thickness;
        if elevation >= bottom + t && elevation + t <= bottom + h - t {
            destination = Some((cid.clone(), elevation - bottom));
        }
        next.cabinet_mut(cid).unwrap().sections[0]
            .shelves
            .retain(|s| s.id != shelf_id);
    }
    let (cid, z) = destination
        .ok_or("Keep the shelf inside a box, clear of its top/bottom and any module seam")?;
    shelf.elevation = z;
    next.cabinet_mut(&cid).unwrap().sections[0]
        .shelves
        .push(shelf);
    finish(p, next)
}
pub fn split(p: &Project, id: &str) -> Result<Project, String> {
    let (_, run, g, root) = group(p, id).ok_or("Select a bookcase")?;
    let limit = box_limit(p, root)?;
    let total = g.height
        - g.base_height
        - g.top_trim
        - g.ceiling_allowance
        - crate::crown::height(g.crown.as_ref());
    let count = ((total.inches() / limit.inches()).ceil() as usize).max(g.columns[0].modules.len());
    if count > 16 {
        return Err("At most 16 bookcase boxes are supported".into());
    }
    if g.columns[0].modules.iter().any(|id| {
        p.cabinet(id)
            .is_some_and(|(_, _, c)| c.height_locked || c.position_locked)
    }) {
        return Err("Unlock bookcase module height and position before splitting".into());
    }
    let old_shelves = shelves(p, id);
    let mut next = p.clone();
    let mut ids = g.columns[0].modules.clone();
    while ids.len() < count {
        let mut c = blank_module(
            CabinetKind::Upper,
            g.width,
            g.depth,
            &format!("Bookcase · box {}", ids.len() + 1),
        );
        c.profile_id = root.profile_id.clone();
        c.profile_override = root.profile_override.clone();
        c.height = total / count as i64;
        ids.push(c.id.clone());
        next.rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == run.id)
            .unwrap()
            .cabinets
            .push(c);
    }
    for (index, cid) in ids.iter().enumerate() {
        let c = next.cabinet_mut(cid).unwrap();
        c.height = total / count as i64
            + if index == 0 && root.kind != CabinetKind::Upper {
                g.base_height
            } else {
                Z
            };
        c.sections[0].shelves.clear();
    }
    next.rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.built_ins)
        .find(|v| v.id == g.id)
        .unwrap()
        .columns[0]
        .modules = ids;
    normalize(&mut next, None)?;
    let keys = old_shelves.iter().map(|s| s.0.clone()).collect::<Vec<_>>();
    next = distribute(
        &next,
        id,
        &keys,
        old_shelves.first().map_or(ShelfKind::Adjustable, |s| s.2),
    )?;
    restore_shelf_kinds(&mut next, &old_shelves);
    finish(p, next)
}
pub fn set_verification(
    p: &Project,
    id: &str,
    source: String,
    verified: bool,
) -> Result<Project, String> {
    let gid = group(p, id).ok_or("Select a bookcase")?.2.id.clone();
    if verified && source.trim().is_empty() {
        return Err(
            "Record the construction/mounting source before confirming the bookcase method".into(),
        );
    }
    let mut next = p.clone();
    let g = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.built_ins)
        .find(|g| g.id == gid)
        .unwrap();
    g.source = source;
    g.construction_verified = verified;
    finish(p, next)
}
fn remove_in_place(p: &mut Project, id: &str) -> Result<(), String> {
    let (_, run, g, _) = group(p, id).ok_or("Select a bookcase")?;
    let rid = run.id.clone();
    let gid = g.id.clone();
    let ids = g.columns[0].modules.clone();
    let r = p
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == rid)
        .unwrap();
    r.cabinets.retain(|c| !ids.contains(&c.id));
    r.built_ins.retain(|g| g.id != gid);
    if let Some(spans) = &mut r.platform_spans {
        spans.retain(|s| !s.members.iter().any(|id| ids.contains(id)));
    }
    Ok(())
}
pub fn remove(p: &Project, id: &str) -> Result<Project, String> {
    let mut next = p.clone();
    remove_in_place(&mut next, id)?;
    Ok(next)
}
pub fn move_group(p: &Project, id: &str, offset: Length) -> Result<Project, String> {
    let (_, _, g, root) = group(p, id).ok_or("Select a bookcase")?;
    if let Some(base) = root.bookcase.as_ref().unwrap().base_cabinet_id.as_ref() {
        return crate::layout::move_or_reorder_item(p, base, offset);
    }
    let mut next = p.clone();
    next.rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| &mut r.built_ins)
        .find(|v| v.id == g.id)
        .unwrap()
        .offset = offset;
    finish(p, next)
}

fn copied(mut c: Cabinet) -> Cabinet {
    c.id = new_id("cab");
    c.bookcase = None;
    c.above_appliance = None;
    c.stack_group = None;
    c.square_top_doors = false;
    c.stack_order = 0;
    c.position_locked = false;
    for section in &mut c.sections {
        section.id = new_id("section");
        for f in &mut section.fronts {
            f.id = new_id("front");
        }
        for shelf in &mut section.shelves {
            shelf.id = new_id("shelf");
        }
    }
    for sink in &mut c.sinks {
        sink.id = new_id("sink");
    }
    c
}

fn copy_platform(
    previous: &Project,
    next: &mut Project,
    old_id: &str,
    new_id: &str,
) -> Result<(), String> {
    crate::layout::materialize_platforms(next);
    crate::layout::add_platform_for_cabinet(next, new_id)?;
    let (_, old_run, old) = previous.cabinet(old_id).ok_or("Missing source cabinet")?;
    let source = old_run
        .platform_spans
        .as_ref()
        .and_then(|spans| spans.iter().find(|s| s.members == [old_id]));
    if let Some(source) = source {
        let (_, _, new) = next.cabinet(new_id).ok_or("Missing duplicate cabinet")?;
        let mut span = source.clone();
        span.id = crate::model::new_id("platform");
        span.part_prefix = new_id.to_owned();
        span.members = vec![new_id.to_owned()];
        span.offset = span.offset + new.offset - old.offset;
        span.row = new.row;
        let run_id = old_run.id.clone();
        let run = next
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == run_id)
            .unwrap();
        let spans = run.platform_spans.as_mut().unwrap();
        spans.retain(|s| !s.members.iter().any(|id| id == new_id));
        spans.push(span);
    }
    Ok(())
}

/// Duplicate a whole bookcase. A raised bookcase copies its supporting base too.
pub fn duplicate(p: &Project, id: &str) -> Result<(Project, String), String> {
    let (_, run, g, root) = group(p, id).ok_or("Select a bookcase")?;
    let support = root
        .bookcase
        .as_ref()
        .unwrap()
        .base_cabinet_id
        .as_ref()
        .and_then(|id| run.cabinets.iter().find(|c| &c.id == id));
    let width = support.map_or(g.width, |c| c.width);
    let gap = crate::layout::gaps(p, &run.id, g.row, Z, g.height)
        .into_iter()
        .find(|gap| gap.end - gap.start >= width)
        .ok_or("No full-height empty space fits the duplicated bookcase assembly")?;
    let mut next = p.clone();
    let mut modules = Vec::new();
    let mut support_id = None;
    if let Some(base) = support {
        let mut c = copied(base.clone());
        c.offset = gap.start;
        c.name.push_str(" copy");
        support_id = Some(c.id.clone());
        next.rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == run.id)
            .unwrap()
            .cabinets
            .push(c);
        copy_platform(p, &mut next, &base.id, support_id.as_ref().unwrap())?;
    }
    for cid in &g.columns[0].modules {
        let mut c = copied(run.cabinets.iter().find(|c| &c.id == cid).unwrap().clone());
        c.offset = gap.start;
        modules.push(c);
    }
    let new_id = modules[0].id.clone();
    modules[0].bookcase = Some(BookcaseSpec {
        base_cabinet_id: support_id,
        match_base_width: root.bookcase.as_ref().unwrap().match_base_width,
    });
    let mut new_group = g.clone();
    new_group.id = crate::model::new_id("bookcase");
    new_group.offset = gap.start;
    new_group.name.push_str(" copy");
    new_group.construction_verified = false;
    new_group.source.clear();
    new_group.columns[0].modules = modules.iter().map(|c| c.id.clone()).collect();
    let rr = next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == run.id)
        .unwrap();
    rr.cabinets.extend(modules);
    rr.built_ins.push(new_group);
    if support.is_none() {
        copy_platform(p, &mut next, &root.id, &new_id)?;
    }
    Ok((finish(p, next)?, new_id))
}

/// Change support style without partially committing a multi-module shelf edit.
pub fn set_shelf_kind(p: &Project, id: &str, kind: ShelfKind) -> Result<Project, String> {
    let modules = group(p, id).ok_or("Select a bookcase")?.2.columns[0]
        .modules
        .clone();
    let mut next = p.clone();
    for cid in modules {
        for sh in next
            .cabinet_mut(&cid)
            .unwrap()
            .sections
            .iter_mut()
            .flat_map(|s| &mut s.shelves)
        {
            sh.kind = kind;
        }
    }
    finish(p, next)
}
