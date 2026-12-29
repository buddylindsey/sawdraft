//! Exact, transactional run-layout operations shared by the GUI and headless clients.
use crate::{measure::Length, model::*};
mod island;
mod reorder;
pub use island::{island_back_matches, match_island_back};
pub use reorder::move_or_reorder_item;
const Z: Length = Length::ZERO;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub run_id: String,
    pub row: u8,
    pub z: Length,
    pub height: Length,
    pub start: Length,
    pub end: Length,
}
pub fn run<'a>(p: &'a Project, id: &str) -> Option<(&'a Room, &'a Run)> {
    p.rooms
        .iter()
        .find_map(|room| room.runs.iter().find(|r| r.id == id).map(|r| (room, r)))
}
pub fn appliance<'a>(
    p: &'a Project,
    id: &str,
) -> Option<(&'a Room, &'a Run, &'a ApplianceOpening)> {
    p.rooms.iter().find_map(|room| {
        room.runs.iter().find_map(|run| {
            run.appliance_openings
                .iter()
                .find(|o| o.id == id)
                .map(|o| (room, run, o))
        })
    })
}
fn run_mut<'a>(p: &'a mut Project, id: &str) -> Result<&'a mut Run, String> {
    p.rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .find(|r| r.id == id)
        .ok_or_else(|| "Select an existing run".into())
}
fn intersects(a: Length, b: Length, c: Length, d: Length) -> bool {
    a < d && c < b
}
fn vertical(c: &Cabinet) -> (Length, Length) {
    if c.kind == CabinetKind::Upper {
        (c.mount_height, c.mount_height + c.height)
    } else {
        (Z, c.height)
    }
}
fn installed_horizontal(p: &Project, c: &Cabinet) -> (Length, Length) {
    crate::clearance::installed_interval(p, c)
}
fn horizontal(p: &Project, c: &Cabinet) -> (Length, Length) {
    crate::clearance::reserved_interval(p, c)
}
/// Full run-elevation footprint, including reserves above or below the opening body.
pub(crate) fn opening_footprints(
    p: &Project,
    o: &ApplianceOpening,
) -> Vec<(Length, Length, Length, Length)> {
    let mut footprints = vec![(
        o.offset,
        o.offset + o.width,
        o.mount_height,
        o.mount_height + o.height,
    )];
    for zone in o.service_zones.iter().chain(&o.door_swing_zones) {
        footprints.push((
            o.offset + zone.x,
            o.offset + zone.x + zone.width,
            o.mount_height + zone.z,
            o.mount_height + zone.z + zone.height,
        ));
    }
    for panel in &o.enclosure_panels {
        let t = p
            .material(&panel.material_id)
            .map(|m| m.thickness)
            .unwrap_or(Z);
        let x = match panel.side {
            Alignment::Left => o.offset - t,
            Alignment::Right => o.offset + o.width,
            Alignment::Center => o.offset,
        };
        footprints.push((
            x,
            x + t,
            panel.mount_height,
            panel.mount_height + panel.height,
        ));
    }
    footprints
}
fn opening_intervals(
    p: &Project,
    r: &Run,
    row: u8,
    z: Length,
    height: Length,
) -> Vec<(Length, Length)> {
    r.appliance_openings
        .iter()
        .filter(|o| o.row == row)
        .flat_map(|o| opening_footprints(p, o))
        .filter_map(|(left, right, bottom, top)| {
            intersects(z, z + height, bottom, top).then_some((left, right))
        })
        .collect()
}
/// Union occupied intervals at the requested vertical band. Touching edges are legal.
pub fn gaps(p: &Project, run_id: &str, row: u8, z: Length, height: Length) -> Vec<Gap> {
    gaps_with_intervals(p, run_id, row, z, height, |c| horizontal(p, c))
}

// Keep the selected run's occupancy, obstacles and reserves separate from the
// exposure context: a proposed cabinet affects neighboring skins, but is not
// itself an obstacle when measuring the interval available to it.
fn gaps_with_intervals(
    p: &Project,
    run_id: &str,
    row: u8,
    z: Length,
    height: Length,
    interval: impl Fn(&Cabinet) -> (Length, Length),
) -> Vec<Gap> {
    let Some((room, r)) = run(p, run_id) else {
        return vec![];
    };
    if height <= Z || row > 1 || (row == 1 && r.kind != RunKind::Island) {
        return vec![];
    }
    let lo = r.filler_left;
    let hi = r.length - r.filler_right - r.fitting_allowance;
    if hi <= lo {
        return vec![];
    }
    let mut spans = opening_intervals(p, r, row, z, height);
    let [_, origin] = crate::placement::row_origin(p, r, row, Z, Z, Z);
    let depth_start = r
        .cabinets
        .iter()
        .filter(|c| {
            c.row == row && {
                let (bottom, top) = vertical(c);
                intersects(z, z + height, bottom, top)
            }
        })
        .map(|c| crate::placement::envelope(p, r, c).y)
        .min()
        .unwrap_or(origin);
    let depth = r
        .cabinets
        .iter()
        .filter(|c| {
            c.row == row && {
                let (bottom, top) = vertical(c);
                intersects(z, z + height, bottom, top)
            }
        })
        .map(|c| {
            let envelope = crate::placement::envelope(p, r, c);
            envelope.y + envelope.depth - origin
        })
        .chain(
            r.appliance_openings
                .iter()
                .filter(|o| {
                    o.row == row
                        && intersects(z, z + height, o.mount_height, o.mount_height + o.height)
                })
                .map(|o| o.depth),
        )
        .max()
        .unwrap_or_else(|| {
            if z >= r.counter_height + r.upper_gap {
                Length::whole(12)
            } else {
                Length::whole(24)
            }
        })
        + origin
        - depth_start;
    spans.extend(room.obstacles.iter().filter_map(|obstacle| {
        let o = crate::placement::obstacle_in_run(p, r, row, obstacle)?;
        (intersects(z, z + height, o.z, o.z + o.height)
            && crate::placement::obstacle_depth_intersects(obstacle, &o, depth_start, depth))
        .then_some((o.x, o.x + o.width))
    }));
    spans.extend(r.cabinets.iter().filter(|c| c.row == row).filter_map(|c| {
        let (a, b) = vertical(c);
        intersects(z, z + height, a, b).then(|| interval(c))
    }));
    spans.sort();
    let mut cursor = lo;
    let mut result = vec![];
    for (a, b) in spans {
        let a = a.max(lo);
        let b = b.min(hi);
        if b <= cursor || b <= a {
            continue;
        }
        if a > cursor {
            result.push(Gap {
                run_id: run_id.into(),
                row,
                z,
                height,
                start: cursor,
                end: a,
            });
        }
        cursor = cursor.max(b);
    }
    if cursor < hi {
        result.push(Gap {
            run_id: run_id.into(),
            row,
            z,
            height,
            start: cursor,
            end: hi,
        });
    }
    result
}
fn issue(id: &str, message: impl Into<String>) -> Issue {
    Issue {
        severity: Severity::Error,
        entity_id: id.into(),
        field: "layout".into(),
        message: message.into(),
    }
}
pub fn conflicts(p: &Project, run_id: &str) -> Vec<Issue> {
    let Some((room, r)) = run(p, run_id) else {
        return vec![issue(run_id, "Run does not exist")];
    };
    let mut errors = vec![];
    if r.kind == RunKind::Island && r.row_gap < Z {
        errors.push(issue(
            &r.id,
            "Space between backs must be zero or positive.",
        ));
    }
    // Opposing island faces share one physical object. Independent walls do not.
    if r.kind == RunKind::Island {
        let mut envelopes = r
            .cabinets
            .iter()
            .map(|c| {
                (
                    &c.id,
                    &c.name,
                    c.row,
                    crate::placement::installed_zones(p, r, c),
                )
            })
            .collect::<Vec<_>>();
        envelopes.extend(r.appliance_openings.iter().map(|o| {
            (
                &o.id,
                &o.name,
                o.row,
                crate::clearance::appliance_zones(p, r, o),
            )
        }));
        for (i, (id, name, row, zones)) in envelopes.iter().enumerate() {
            for (other_id, other_name, other_row, other_zones) in envelopes.iter().skip(i + 1) {
                if row != other_row
                    && zones.iter().any(|a| {
                        other_zones
                            .iter()
                            .any(|b| crate::clearance::zone_overlap(a, b))
                    })
                {
                    errors.push(issue(
                        id,
                        format!(
                            "{name} overlaps {other_name} on the opposite side of this island."
                        ),
                    ));
                    errors.push(issue(
                        other_id,
                        format!(
                            "{other_name} overlaps {name} on the opposite side of this island."
                        ),
                    ));
                }
            }
        }
    }
    if r.effective_ceiling(room.ceiling) <= Z {
        errors.push(issue(&r.id, "Ceiling height must be positive"));
    }
    if r.length <= Z
        || r.filler_left < Z
        || r.filler_right < Z
        || r.fitting_allowance < Z
        || r.filler_left + r.filler_right + r.fitting_allowance >= r.length
    {
        errors.push(issue(&r.id,"Run length must leave positive usable space after nonnegative fillers and fitting allowance"));
    }
    let lo = r.filler_left;
    let hi = r.length - r.filler_right - r.fitting_allowance;
    for (i, c) in r.cabinets.iter().enumerate() {
        if !crate::placement::cabinet_within_run(p, r, c) {
            errors.push(issue(&c.id, format!("{} extends beyond this wall or island. Adjust its position, width or the measured area length.", c.name)));
        }
        let (a, b) = installed_horizontal(p, c);
        let (z, top) = vertical(c);
        if c.width <= Z
            || c.height <= Z
            || c.depth <= Z
            || a < lo
            || b > hi
            || z < Z
            || top > r.effective_ceiling(room.ceiling)
            || c.row > 1
            || (c.row == 1 && r.kind != RunKind::Island)
        {
            errors.push(issue(
                &c.id,
                format!(
                    "{} must fit within its run and floor/ceiling bounds",
                    c.name
                ),
            ));
        }
        for other in r.cabinets.iter().skip(i + 1).filter(|o| o.row == c.row) {
            let (x, y) = installed_horizontal(p, other);
            let (v, w) = vertical(other);
            if intersects(a, b, x, y) && intersects(z, top, v, w) {
                errors.push(issue(&c.id, format!("{} overlaps {}", c.name, other.name)));
                errors.push(issue(
                    &other.id,
                    format!("{} overlaps {}", other.name, c.name),
                ));
            }
        }
        for opening in r.appliance_openings.iter().filter(|o| o.row == c.row) {
            if opening_footprints(p, opening)
                .iter()
                .any(|(x, y, bottom, end)| {
                    intersects(a, b, *x, *y) && intersects(z, top, *bottom, *end)
                })
            {
                errors.push(issue(
                    &c.id,
                    format!(
                        "{} overlaps an appliance opening, enclosure or clearance zone",
                        c.name
                    ),
                ));
                errors.push(issue(
                    &opening.id,
                    format!("{} overlaps cabinet {}", opening.name, c.name),
                ));
            }
        }
        for obstacle in &room.obstacles {
            if let Some(o) = crate::placement::obstacle_in_run(p, r, c.row, obstacle)
                && intersects(a, b, o.x, o.x + o.width)
                && intersects(z, top, o.z, o.z + o.height)
                && {
                    let envelope = crate::placement::envelope(p, r, c);
                    crate::placement::obstacle_depth_intersects(
                        obstacle,
                        &o,
                        envelope.y,
                        envelope.depth,
                    )
                }
            {
                errors.push(issue(
                    &c.id,
                    format!("{} overlaps {}", c.name, obstacle.name),
                ));
            }
        }
    }
    let finish_issue = |id: &str, message: String| {
        let mut error = issue(id, message);
        error.field = "finish_base".into();
        error
    };
    for c in &r.cabinets {
        let Some(base) = crate::placement::finished_base_envelope(p, r, c) else {
            continue;
        };
        if base.x < r.filler_left
            || base.x + base.width > r.length - r.filler_right - r.fitting_allowance
        {
            errors.push(finish_issue(
                &c.id,
                "Finished kick covering extends beyond the usable run bounds.".into(),
            ));
        }
        for other in r.cabinets.iter().filter(|other| other.id != c.id) {
            if std::iter::once(crate::placement::cabinet_envelope(p, r, other))
                .chain(crate::placement::base_envelope(p, r, other))
                .any(|zone| {
                    intersects(base.x, base.x + base.width, zone.x, zone.x + zone.width)
                        && intersects(base.y, base.y + base.depth, zone.y, zone.y + zone.depth)
                        && intersects(base.z, base.z + base.height, zone.z, zone.z + zone.height)
                })
            {
                errors.push(finish_issue(
                    &c.id,
                    format!("Finished kick covering overlaps {}.", other.name),
                ));
            }
        }
        for opening in &r.appliance_openings {
            if crate::clearance::appliance_zones(p, r, opening)
                .iter()
                .any(|zone| {
                    intersects(base.x, base.x + base.width, zone.x, zone.x + zone.width)
                        && intersects(base.y, base.y + base.depth, zone.y, zone.y + zone.depth)
                        && intersects(base.z, base.z + base.height, zone.z, zone.z + zone.height)
                })
            {
                errors.push(finish_issue(&c.id, "Finished kick covering overlaps an appliance opening, enclosure or clearance zone.".into()));
            }
        }
    }
    for (i, o) in r.appliance_openings.iter().enumerate() {
        if o.offset < lo
            || o.offset + o.width > hi
            || o.mount_height < Z
            || o.mount_height + o.height > r.effective_ceiling(room.ceiling)
            || o.width <= Z
            || o.height <= Z
            || o.depth <= Z
            || o.row > 1
            || (o.row == 1 && r.kind != RunKind::Island)
        {
            errors.push(issue(&o.id,"Appliance opening must have positive dimensions within the run and floor/ceiling bounds"));
        }
        let [_, y] = crate::placement::row_origin(p, r, o.row, o.offset, o.width, Z);
        for obstacle in &room.obstacles {
            if let Some(wall) = crate::placement::obstacle_in_run(p, r, o.row, obstacle)
                && opening_footprints(p, o).iter().any(|(a, b, z, top)| {
                    intersects(*a, *b, wall.x, wall.x + wall.width)
                        && intersects(*z, *top, wall.z, wall.z + wall.height)
                })
                && crate::placement::obstacle_depth_intersects(obstacle, &wall, y, o.depth)
            {
                errors.push(issue(
                    &o.id,
                    format!("{} overlaps {}", o.name, obstacle.name),
                ));
            }
        }
        for other in r
            .appliance_openings
            .iter()
            .skip(i + 1)
            .filter(|v| v.row == o.row)
        {
            let footprints = opening_footprints(p, o);
            let other_footprints = opening_footprints(p, other);
            if footprints.iter().any(|&(left, right, bottom, top)| {
                other_footprints.iter().any(
                    |&(other_left, other_right, other_bottom, other_top)| {
                        intersects(left, right, other_left, other_right)
                            && intersects(bottom, top, other_bottom, other_top)
                    },
                )
            }) {
                errors.push(issue(&o.id, format!("{} overlaps {}", o.name, other.name)));
                errors.push(issue(
                    &other.id,
                    format!("{} overlaps {}", other.name, o.name),
                ));
            }
        }
    }
    for o in &r.appliance_openings {
        if !o.valid_plain_reservation() {
            errors.push(issue(&o.id,"Plain reserved space cannot contain appliance metadata, clearance zones or enclosure panels"));
        }
        let dimensions = [o.body_width, o.body_height, o.body_depth];
        let clearances = [
            o.clearance_left,
            o.clearance_right,
            o.clearance_top,
            o.clearance_back,
        ];
        if dimensions.iter().flatten().any(|v| *v <= Z)
            || clearances.iter().flatten().any(|v| *v < Z)
        {
            errors.push(issue(
                &o.id,
                "Appliance body dimensions must be positive and clearances nonnegative",
            ));
        }
        if o.body_width.is_some_and(|w| {
            w + o.clearance_left.unwrap_or(Z) + o.clearance_right.unwrap_or(Z) > o.width
        }) || o
            .body_height
            .is_some_and(|h| h + o.clearance_top.unwrap_or(Z) > o.height)
            || o.body_depth
                .is_some_and(|d| d + o.clearance_back.unwrap_or(Z) > o.depth)
        {
            errors.push(issue(
                &o.id,
                "Appliance body and supplied clearances exceed the reserved opening",
            ));
        }
        for zone in o.service_zones.iter().chain(&o.door_swing_zones) {
            if zone.width <= Z
                || zone.height <= Z
                || zone.depth <= Z
                || o.mount_height + zone.z < Z
                || o.mount_height + zone.z + zone.height > r.effective_ceiling(room.ceiling)
            {
                errors.push(issue(&o.id,"Appliance clearance zones need positive dimensions within the floor/ceiling envelope"));
            }
        }
        for panel in &o.enclosure_panels {
            let t = p
                .material(&panel.material_id)
                .map(|m| m.thickness)
                .unwrap_or(Z);
            let x = match panel.side {
                Alignment::Left => o.offset - t,
                Alignment::Right => o.offset + o.width,
                Alignment::Center => o.offset,
            };
            if panel.side == Alignment::Center
                || t <= Z
                || panel.depth <= Z
                || panel.height <= Z
                || panel.mount_height < Z
                || panel.mount_height + panel.height > r.effective_ceiling(room.ceiling)
                || x < lo
                || x + t > hi
            {
                errors.push(issue(&o.id,"Enclosure panels require left/right sides and positive dimensions within the run and ceiling"));
            }
        }
        if !o.reserved_space
            && !o.kind.is_misc_element()
            && (!o.clearances_verified
                || o.model.trim().is_empty()
                || o.source.trim().is_empty()
                || dimensions.iter().any(Option::is_none)
                || clearances.iter().any(Option::is_none))
        {
            errors.push(Issue{severity:Severity::Provisional,entity_id:o.id.clone(),field:"appliance".into(),message:format!("{} needs the selected model, manufacturer source, body dimensions and verified installation clearances",o.name)});
        }
    }
    if let Some(spans) = &r.platform_spans {
        for (i, span) in spans.iter().enumerate().filter(|(_, s)| s.platform.enabled) {
            let owner = span.members.first().map(String::as_str).unwrap_or(&span.id);
            let a = span.offset;
            let b = a + span.width;
            let top = span.platform.height;
            if span.members.len() != 1
                || !r
                    .cabinets
                    .iter()
                    .any(|c| c.id == owner && c.kind != CabinetKind::Upper)
                || a < lo
                || b > hi
                || span.width <= Z
                || span.depth <= Z
                || top <= Z
                || top > r.effective_ceiling(room.ceiling)
                || span.row > 1
                || (span.row == 1 && r.kind != RunKind::Island)
            {
                errors.push(issue(owner,"Each independent cabinet platform needs one owner and positive dimensions within the run and ceiling"));
            }
            if opening_intervals(p, r, span.row, Z, top)
                .iter()
                .any(|(x, y)| intersects(a, b, *x, *y))
            {
                errors.push(issue(
                    owner,
                    "Cabinet platform overlaps an appliance opening, enclosure or clearance zone",
                ));
            }
            if spans.iter().skip(i + 1).any(|s| {
                s.platform.enabled
                    && s.row == span.row
                    && intersects(a, b, s.offset, s.offset + s.width)
            }) {
                errors.push(issue(owner,"Independent cabinet platforms overlap; correct their individual dimensions or positions"));
            }
            for c in r
                .cabinets
                .iter()
                .filter(|c| c.row == span.row && c.id != owner)
            {
                let body = crate::placement::envelope(p, r, c);
                let (x, y) = installed_horizontal(p, c);
                if intersects(Z, top, body.z, body.z + body.height) && intersects(a, b, x, y) {
                    errors.push(issue(
                        owner,
                        format!("Cabinet platform overlaps the body of {}", c.name),
                    ));
                }
            }
        }
    }
    for g in &r.built_ins {
        if !g.construction_verified || g.source.trim().is_empty() {
            errors.push(Issue{severity:Severity::Provisional,entity_id:g.id.clone(),field:"built_in".into(),message:format!("{} is a planning group; verify module limits, joints, wall mounting and installation from a documented construction source",g.name)});
        }
    }
    errors.extend(
        crate::clearance::geometry_issues(p)
            .into_iter()
            .filter(|i| {
                r.cabinets.iter().any(|c| c.id == i.entity_id)
                    || r.appliance_openings.iter().any(|o| o.id == i.entity_id)
            }),
    );
    errors
}
pub(crate) fn checked(
    previous: &Project,
    mut next: Project,
    run_id: &str,
) -> Result<Project, String> {
    next = crate::application::prepare_geometry(previous, next)?;
    let prior = conflicts(previous, run_id);
    let platforms_changed = run(previous, run_id).map(|(_, r)| &r.platform_spans)
        != run(&next, run_id).map(|(_, r)| &r.platform_spans);
    if let Some(e) = conflicts(&next, run_id).iter().find(|e| {
        e.severity == Severity::Error
            && (platforms_changed
                || previous.cabinet(&e.entity_id).map(|(_, _, c)| c)
                    != next.cabinet(&e.entity_id).map(|(_, _, c)| c)
                || appliance(previous, &e.entity_id).map(|(_, _, o)| o)
                    != appliance(&next, &e.entity_id).map(|(_, _, o)| o)
                || !prior
                    .iter()
                    .any(|old| old.entity_id == e.entity_id && old.message == e.message))
    }) {
        return Err(e.message.clone());
    }
    Ok(next)
}
fn platform_span(r: &Run, c: &Cabinet) -> PlatformSpan {
    PlatformSpan {
        id: format!("platform-{}", c.id),
        part_prefix: c.id.clone(),
        platform: r.platform.clone(),
        row: c.row,
        offset: c.offset,
        width: c.width,
        depth: c.depth,
        profile_id: c.profile_id.clone(),
        profile_override: c.profile_override.clone(),
        members: vec![c.id.clone()],
    }
}
/// Save independent cabinet bases, retaining already explicit singleton edits.
pub fn materialize_platforms(p: &mut Project) {
    for r in p.rooms.iter_mut().flat_map(|r| &mut r.runs) {
        materialize_run_platforms(r);
    }
}
fn materialize_run_platforms(r: &mut Run) {
    let Some(old) = r.platform_spans.clone() else {
        r.platform_spans = Some(
            r.cabinets
                .iter()
                .filter(|c| c.kind != CabinetKind::Upper && r.platform.enabled)
                .map(|c| platform_span(r, c))
                .collect(),
        );
        return;
    };
    let mut spans = vec![];
    for span in old {
        if span.members.len() == 1 {
            if r.cabinets.iter().any(|c| span.members[0] == c.id) {
                spans.push(span);
            }
        } else {
            for c in r
                .cabinets
                .iter()
                .filter(|c| c.kind != CabinetKind::Upper && span.members.contains(&c.id))
            {
                let mut own = platform_span(r, c);
                own.platform = span.platform.clone();
                spans.push(own);
            }
        }
    }
    r.platform_spans = Some(spans);
}
pub fn add_platform_for_cabinet(p: &mut Project, id: &str) -> Result<(), String> {
    let (_, r, c) = p.cabinet(id).ok_or("Cabinet does not exist")?;
    if c.kind == CabinetKind::Upper || !r.platform.enabled || r.platform_spans.is_none() {
        return Ok(());
    }
    let run_id = r.id.clone();
    let span = platform_span(r, c);
    let spans = run_mut(p, &run_id)?
        .platform_spans
        .as_mut()
        .expect("explicit spans");
    if !spans.iter().any(|s| s.members.iter().any(|m| m == id)) {
        spans.push(span);
    }
    Ok(())
}
pub(crate) fn copy_platform(
    previous: &Project,
    next: &mut Project,
    old_id: &str,
    new_id: &str,
) -> Result<(), String> {
    crate::layout::materialize_platforms(next);
    crate::layout::add_platform_for_cabinet(next, new_id)?;
    let (_, original_run, old) = previous.cabinet(old_id).ok_or("Missing source cabinet")?;
    let mut old_run = original_run.clone();
    materialize_run_platforms(&mut old_run);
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
    } else {
        let run = run_mut(next, &old_run.id)?;
        if let Some(spans) = &mut run.platform_spans {
            // New-cabinet preparation adds a default span when one is absent.
            // Keep an explicit off record so a source without a base stays that way.
            for span in spans.iter_mut().filter(|s| s.members == [new_id]) {
                span.platform.enabled = false;
            }
        }
    }
    Ok(())
}

fn sync_platform(p: &mut Project, id: &str, old: &Cabinet) {
    let Some((_, r, c)) = p.cabinet(id) else {
        return;
    };
    let r_id = r.id.clone();
    let c = c.clone();
    if let Ok(r) = run_mut(p, &r_id)
        && let Some(spans) = &mut r.platform_spans
    {
        for s in spans.iter_mut().filter(|s| s.members == [id]) {
            s.offset = s.offset + c.offset - old.offset;
            s.row = c.row;
            s.width = s.width + c.width - old.width;
            s.depth = s.depth + c.depth - old.depth;
        }
    }
}
pub fn delete_cabinet(p: &Project, id: &str) -> Result<Project, String> {
    if crate::full_height::group(p, id).is_some() {
        return crate::full_height::remove(p, id);
    }
    if crate::bookcase::group(p, id).is_some() {
        return crate::bookcase::remove(p, id);
    }
    let (_, r, _) = p.cabinet(id).ok_or("Select a cabinet to delete")?;
    let run_id = r.id.clone();
    let mut next = p.clone();
    materialize_platforms(&mut next);
    let r = run_mut(&mut next, &run_id)?;
    r.cabinets.retain(|c| c.id != id);
    if let Some(spans) = &mut r.platform_spans {
        spans.retain(|s| !s.members.iter().any(|m| m == id));
    }
    for g in &mut r.built_ins {
        for col in &mut g.columns {
            col.modules.retain(|m| m != id);
        }
    }
    crate::planning::sync_stacks(&mut next, Some(p))?;
    crate::application::prepare_geometry(p, next)
}
pub fn move_cabinet(p: &Project, id: &str, offset: Length) -> Result<Project, String> {
    if crate::full_height::group(p, id).is_some() {
        return crate::full_height::move_group(p, id, offset);
    }
    if crate::bookcase::group(p, id).is_some() {
        return crate::bookcase::move_group(p, id, offset);
    }
    let (_, r, c) = p.cabinet(id).ok_or("Select a cabinet to move")?;
    if c.above_appliance.is_some() && c.offset != offset {
        return Err("Use refrigerator-upper alignment controls or detach the link before moving this cabinet".into());
    }
    if c.position_locked && c.offset != offset {
        return Err(format!("{} has a locked position", c.name));
    }
    let r_id = r.id.clone();
    let old = c.clone();
    let mut next = p.clone();
    next.cabinet_mut(id).unwrap().offset = offset;
    sync_platform(&mut next, id, &old);
    checked(p, next, &r_id)
}
/// One pure candidate for drag preview and drop. Free movement is preferred; crossing
/// cabinet centers reorders only the smallest intervening block in the same band.
/// This cabinet-only operation treats appliances as fixed. Intentional mixed drags
/// use `move_or_reorder_item`; automatic fit retains its existing reservations.
pub fn move_or_reorder_cabinet(p: &Project, id: &str, offset: Length) -> Result<Project, String> {
    let free = move_cabinet(p, id, offset);
    if free.is_ok() {
        return free;
    }
    let (room, r, c) = p.cabinet(id).ok_or("Select a cabinet to move")?;
    if c.position_locked || c.above_appliance.is_some() {
        return free;
    }
    let (installed_left, installed_right) = installed_horizontal(p, c);
    if offset - (c.offset - installed_left) < r.filler_left
        || offset + (installed_right - c.offset) > r.length - r.filler_right - r.fitting_allowance
    {
        return free;
    }
    let (bottom, top) = vertical(c);
    let mut band: Vec<_> = r
        .cabinets
        .iter()
        .filter(|other| {
            let (z, end) = vertical(other);
            other.row == c.row && intersects(bottom, top, z, end)
        })
        .collect();
    band.sort_by(|a, b| (a.offset, &a.id).cmp(&(b.offset, &b.id)));
    let from = band.iter().position(|v| v.id == id).unwrap();
    let center = offset + c.width / 2;
    let to = band
        .iter()
        .filter(|v| {
            v.id != id && {
                let other_center = v.offset + v.width / 2;
                other_center < center || (other_center == center && offset > c.offset)
            }
        })
        .count();
    if from == to {
        return free;
    }
    let (first, last) = (from.min(to), from.max(to));
    let block = &band[first..=last];
    let lo = installed_horizontal(p, block[0]).0;
    let hi = installed_horizontal(p, block[block.len() - 1]).1;
    if block.iter().any(|v| {
        v.position_locked
            || v.above_appliance.is_some()
            || v.stack_group.is_some()
            || r.built_ins
                .iter()
                .any(|g| g.columns.iter().any(|col| col.modules.contains(&v.id)))
    }) {
        return Err("The crossed cabinets include a locked, stacked or linked assembly".into());
    }
    if opening_intervals(p, r, c.row, bottom, top - bottom)
        .iter()
        .any(|(a, b)| intersects(lo, hi, *a, *b))
        || room
            .obstacles
            .iter()
            .filter_map(|obstacle| {
                crate::placement::obstacle_in_run(p, r, c.row, obstacle).map(|o| (obstacle, o))
            })
            .any(|(obstacle, o)| {
                intersects(lo, hi, o.x, o.x + o.width)
                    && intersects(bottom, top, o.z, o.z + o.height)
                    && block.iter().any(|cabinet| {
                        let envelope = crate::placement::envelope(p, r, cabinet);
                        crate::placement::obstacle_depth_intersects(
                            obstacle,
                            &o,
                            envelope.y,
                            envelope.depth,
                        )
                    })
            })
    {
        return Err("Reordering cannot cross an appliance or measured wall opening".into());
    }
    let gaps: Vec<_> = block
        .windows(2)
        .map(|pair| installed_horizontal(p, pair[1]).0 - installed_horizontal(p, pair[0]).1)
        .collect();
    if gaps.iter().any(|gap| *gap < Z) {
        return Err("Correct overlapping cabinets before reordering".into());
    }
    let mut order = block.to_vec();
    let moving = order.remove(from - first);
    order.insert(to - first, moving);
    let mut next = p.clone();
    materialize_run_platforms(run_mut(&mut next, &r.id)?);
    let mut cursor = lo;
    for (i, old) in order.iter().enumerate() {
        let (a, b) = installed_horizontal(p, old);
        if i > 0 {
            let previous = order[i - 1];
            let right_reserve = horizontal(p, previous).1 - installed_horizontal(p, previous).1;
            let left_reserve = a - horizontal(p, old).0;
            cursor = cursor + gaps[i - 1].max(right_reserve.max(left_reserve));
        }
        next.cabinet_mut(&old.id).unwrap().offset = cursor + old.offset - a;
        cursor = cursor + b - a;
        sync_platform(&mut next, &old.id, old);
    }
    if cursor > hi {
        return Err(
            "The reordered cabinets and their operating reserves do not fit in this space".into(),
        );
    }
    checked(p, next, &r.id)
}
/// Add a measured opening on a run's wall plane. A zero-depth plane records no
/// unmeasured wall thickness, casing or door swing.
#[allow(clippy::too_many_arguments)]
pub fn add_wall_opening(
    p: &Project,
    run_id: &str,
    row: u8,
    kind: ObstacleKind,
    name: &str,
    offset: Length,
    width: Length,
    height: Length,
    sill: Length,
) -> Result<Project, String> {
    let (room, r) = run(p, run_id).ok_or("Select a run")?;
    let id = new_id("obstacle");
    let [x, y] = crate::placement::row_origin(p, r, row, offset, width, Z);
    let world = crate::placement::local_to_room(
        r,
        &Zone {
            name: name.into(),
            x,
            y,
            z: sill,
            width,
            depth: Z,
            height,
        },
    );
    let mut next = p.clone();
    next.rooms
        .iter_mut()
        .find(|v| v.id == room.id)
        .unwrap()
        .obstacles
        .push(Obstacle {
            wall_face: Some(WallFace {
                run_id: run_id.into(),
                row,
            }),
            id: id.clone(),
            name: name.into(),
            kind,
            x: world.x,
            y: world.y,
            z: sill,
            width: world.width,
            depth: world.depth,
            height,
            clearance: Z,
        });
    let candidate = edit_wall_opening(&next, &r.id, row, &id, offset, width, height, sill)?;
    for run in &room.runs {
        checked(p, candidate.clone(), &run.id)?;
    }
    Ok(candidate)
}
/// Edit the actual room obstacle through run coordinates, preserving source identity
/// and any already measured depth/clearance.
#[allow(clippy::too_many_arguments)]
pub fn edit_wall_opening(
    p: &Project,
    run_id: &str,
    row: u8,
    obstacle_id: &str,
    offset: Length,
    width: Length,
    height: Length,
    sill: Length,
) -> Result<Project, String> {
    let (room, r) = run(p, run_id).ok_or("Select a run")?;
    let old = room
        .obstacles
        .iter()
        .find(|o| o.id == obstacle_id)
        .ok_or("Select a wall opening")?;
    if !old.kind.is_wall_opening() {
        return Err("Select a room door, pass-through doorway or window".into());
    }
    if old
        .wall_face
        .as_ref()
        .is_some_and(|face| face.run_id != run_id || face.row != row)
    {
        return Err("This opening belongs to another wall or island face. Select its original wall to edit it.".into());
    }
    if width <= Z
        || height <= Z
        || sill < Z
        || offset < Z
        || offset + width > r.length
        || sill + height > r.effective_ceiling(room.ceiling)
        || row > 1
        || (row == 1 && r.kind != RunKind::Island)
        || (old.kind.is_floor_opening() && sill != Z)
    {
        return Err("Wall opening dimensions must fit the measured run and ceiling; a doorway starts at the floor".into());
    }
    let local = crate::placement::room_to_local(
        r,
        &Zone {
            name: old.name.clone(),
            x: old.x,
            y: old.y,
            z: old.z,
            width: old.width,
            depth: old.depth,
            height: old.height,
        },
    );
    let [x, _] = crate::placement::row_origin(p, r, row, offset, width, Z);
    let world = crate::placement::local_to_room(
        r,
        &Zone {
            name: old.name.clone(),
            x,
            y: local.y,
            z: sill,
            width,
            depth: local.depth,
            height,
        },
    );
    let mut next = p.clone();
    let obstacle = next
        .rooms
        .iter_mut()
        .find(|v| v.id == room.id)
        .unwrap()
        .obstacles
        .iter_mut()
        .find(|o| o.id == obstacle_id)
        .unwrap();
    obstacle.wall_face = Some(WallFace {
        run_id: run_id.into(),
        row,
    });
    obstacle.x = world.x;
    obstacle.y = world.y;
    obstacle.z = sill;
    obstacle.width = world.width;
    obstacle.depth = world.depth;
    obstacle.height = height;
    // The opening can intersect other runs in this room too.
    for run in &room.runs {
        checked(p, next.clone(), &run.id)?;
    }
    Ok(next)
}
pub fn move_wall_opening(
    p: &Project,
    run_id: &str,
    row: u8,
    obstacle_id: &str,
    offset: Length,
) -> Result<Project, String> {
    let (room, r) = run(p, run_id).ok_or("Select a run")?;
    let old = room
        .obstacles
        .iter()
        .find(|o| o.id == obstacle_id)
        .ok_or("Select a wall opening")?;
    let local = crate::placement::room_to_local(
        r,
        &Zone {
            name: old.name.clone(),
            x: old.x,
            y: old.y,
            z: old.z,
            width: old.width,
            depth: old.depth,
            height: old.height,
        },
    );
    edit_wall_opening(
        p,
        run_id,
        row,
        obstacle_id,
        offset,
        local.width,
        old.height,
        old.z,
    )
}
pub fn delete_wall_opening(p: &Project, obstacle_id: &str) -> Result<Project, String> {
    if !p
        .rooms
        .iter()
        .flat_map(|room| &room.obstacles)
        .any(|o| o.id == obstacle_id && o.kind.is_wall_opening())
    {
        return Err("Select a room door, pass-through doorway or window".into());
    }
    let mut next = p.clone();
    for room in &mut next.rooms {
        room.obstacles.retain(|o| o.id != obstacle_id);
    }
    for reserve in &mut next.operating_clearances {
        if reserve.adjacent_object_id.as_deref() == Some(obstacle_id) {
            reserve.adjacent_object_id = None;
            reserve.verified_input_basis = None;
        }
    }
    Ok(next)
}
pub fn align_cabinet(
    p: &Project,
    id: &str,
    target: &str,
    alignment: Alignment,
) -> Result<Project, String> {
    let (_, r, c) = p.cabinet(id).ok_or("Select a cabinet to align")?;
    if let Some(link) = &c.above_appliance {
        if link.opening_id != target {
            return Err("Align a linked upper with its refrigerator opening, or detach the refrigerator link first".into());
        }
        let run_id = r.id.clone();
        let mut next = p.clone();
        next.cabinet_mut(id)
            .unwrap()
            .above_appliance
            .as_mut()
            .unwrap()
            .alignment = alignment;
        update_linked_uppers(&mut next, &run_id)?;
        return Ok(next);
    }
    let (x, w) = r
        .cabinets
        .iter()
        .find(|o| o.id == target && o.id != id)
        .map(|o| (o.offset, o.width))
        .or_else(|| {
            r.appliance_openings
                .iter()
                .find(|o| o.id == target)
                .map(|o| (o.offset, o.width))
        })
        .ok_or("Choose another cabinet or opening in this run")?;
    move_cabinet(
        p,
        id,
        match alignment {
            Alignment::Left => x,
            Alignment::Center => x + (w - c.width) / 2,
            Alignment::Right => x + w - c.width,
        },
    )
}
pub fn snap_offset(
    p: &Project,
    id: &str,
    candidate: Length,
    tolerance: Length,
) -> (Length, Option<String>) {
    let (r, row, width, old_offset, locked) = if let Some((_, r, c)) = p.cabinet(id) {
        (r, c.row, c.width, c.offset, c.position_locked)
    } else if let Some((_, r, o)) = appliance(p, id) {
        (
            r,
            o.row,
            o.width,
            o.offset,
            o.reserved_space
                || r.cabinets.iter().any(|c| {
                    c.above_appliance
                        .as_ref()
                        .is_some_and(|link| link.opening_id == id)
                }),
        )
    } else {
        return (candidate, None);
    };
    if locked {
        return (old_offset, Some("Position locked or linked".into()));
    }
    let mut adjacent = reorder::neighbor_snap_targets(p, id);
    adjacent.sort_by_key(|x| (*x - candidate).abs());
    if let Some(offset) = adjacent
        .into_iter()
        .find(|x| (*x - candidate).abs() <= tolerance && move_or_reorder_item(p, id, *x).is_ok())
    {
        return (offset, Some("Snapped to neighboring edge".into()));
    }
    let mut targets = vec![
        r.filler_left,
        r.length - r.filler_right - r.fitting_allowance - width,
    ];
    for (x, w) in r
        .cabinets
        .iter()
        .filter(|o| o.id != id && o.row == row)
        .map(|o| (o.offset, o.width))
        .chain(
            r.appliance_openings
                .iter()
                .filter(|o| o.id != id && o.row == row)
                .map(|o| (o.offset, o.width)),
        )
    {
        targets.extend([x - width, x + w, x, x + (w - width) / 2, x + w - width]);
    }
    targets.sort_by_key(|x| (*x - candidate).abs());
    match targets.into_iter().find(|x| {
        (*x - candidate).abs() <= tolerance / 2 && move_or_reorder_item(p, id, *x).is_ok()
    }) {
        Some(x) => (x, Some("Aligned edge or center".into())),
        None => (candidate, None),
    }
}
fn current_gap(p: &Project, g: &Gap) -> Result<(), String> {
    if !gaps(p, &g.run_id, g.row, g.z, g.height).contains(g) {
        return Err("This gap changed; select an available gap again".into());
    }
    Ok(())
}
pub fn suggest_gap(p: &Project, g: &Gap, custom: bool) -> Result<Project, String> {
    current_gap(p, g)?;
    let (_, r) = run(p, &g.run_id).ok_or("Select a run")?;
    let mut next = p.clone();
    let mut cursor = g.start;
    let mut remaining = g.end - g.start;
    let standards = [36, 33, 30, 27, 24, 21, 18, 15, 12, 9];
    while remaining >= Length::whole(9) {
        let width = if custom {
            if remaining > Length::whole(60) && remaining < Length::whole(69) {
                remaining / 2
            } else {
                remaining.min(Length::whole(60))
            }
        } else {
            standards
                .iter()
                .map(|n| Length::whole(*n))
                .find(|w| {
                    *w <= remaining
                        && (remaining - *w >= Length::whole(9) || remaining - *w < Length::whole(3))
                })
                .ok_or("Gap is too narrow for a supported cabinet")?
        };
        let mut c = Cabinet::preset(
            if g.z >= r.counter_height {
                CabinetKind::Upper
            } else {
                CabinetKind::Base
            },
            "Gap suggestion",
        );
        c.offset = cursor;
        c.row = g.row;
        c.width = width;
        c.width_locked = !custom;
        if c.kind == CabinetKind::Upper {
            c.mount_height = g.z;
            c.height = g.height;
            c.depth = Length::whole(12);
        } else {
            c.height = r.counter_height - r.external_top_thickness;
        }
        let id = c.id.clone();
        run_mut(&mut next, &g.run_id)?.cabinets.push(c);
        add_platform_for_cabinet(&mut next, &id)?;
        cursor = cursor + width;
        remaining = remaining - width;
    }
    if cursor == g.start {
        return Err("Gap is narrower than the supported 9-inch minimum".into());
    }
    checked(p, next, &g.run_id)
}
/// An existing source-model item proposed for one explicitly selected empty interval.
#[derive(Clone, Debug)]
pub enum GapItem {
    Cabinet(Box<Cabinet>),
    Opening(Box<ApplianceOpening>),
}
impl GapItem {
    pub fn cabinet(value: Cabinet) -> Self {
        Self::Cabinet(Box::new(value))
    }
    pub fn opening(value: ApplianceOpening) -> Self {
        Self::Opening(Box::new(value))
    }
    pub fn id(&self) -> &str {
        match self {
            Self::Cabinet(c) => &c.id,
            Self::Opening(o) => &o.id,
        }
    }
}
fn insertion_gap(
    p: &Project,
    g: &Gap,
    interval: impl Fn(&Cabinet) -> (Length, Length),
) -> Result<Gap, String> {
    gaps_with_intervals(p, &g.run_id, g.row, g.z, g.height, interval)
        .into_iter()
        .find(|candidate| intersects(g.start, g.end, candidate.start, candidate.end))
        .ok_or_else(|| "No space remains in the selected gap after finish allowances".into())
}

/// Size a complete new cabinet to the selected interval, retaining its construction and identity.
/// The cabinet body excludes applied side treatments, so both width and offset must change.
pub fn fit_cabinet_to_gap(p: &Project, g: &Gap, c: &Cabinet) -> Result<Cabinet, String> {
    current_gap(p, g)?;
    // Start at structural contact, then resolve allowances against each proposed
    // position. Scribes/reserves can expose an initially hidden Auto face, so
    // the final geometry must agree with the allowances used to fit it.
    // Nominal bounds are only a contact probe, never an accepted fit. Every
    // iteration below restores explicit treatments, scribes and reserves using
    // the shared construction resolver with both existing and new bodies present.
    let structural = insertion_gap(p, g, |neighbor| {
        (neighbor.offset, neighbor.offset + neighbor.width)
    })?;
    let mut fitted = c.clone();
    fitted.offset = structural.start;
    fitted.width = structural.end - structural.start;
    let mut visited = Vec::new();
    loop {
        let geometry = (fitted.offset, fitted.width);
        if visited.contains(&geometry) {
            return Err(
                "Finish allowances do not settle in this gap; adjust width or position".into(),
            );
        }
        visited.push(geometry);
        let mut context = p.clone();
        run_mut(&mut context, &g.run_id)?
            .cabinets
            .push(fitted.clone());
        add_platform_for_cabinet(&mut context, &fitted.id)?;
        let available = insertion_gap(p, g, |neighbor| horizontal(&context, neighbor))?;
        let (left, right) = horizontal(&context, &fitted);
        let left_allowance = fitted.offset - left;
        let right_allowance = right - fitted.offset - fitted.width;
        let width = available.end - available.start - left_allowance - right_allowance;
        if width <= Z {
            return Err("No positive cabinet width remains after panels and scribes".into());
        }
        let offset = available.start + left_allowance;
        if geometry == (offset, width) {
            break;
        }
        fitted.offset = offset;
        fitted.width = width;
    }
    crate::planning::sync_sink_positions(&mut fitted, c);
    place_in_gap(p, g, &GapItem::cabinet(fitted.clone()))?;
    Ok(fitted)
}
pub fn place_in_gap(p: &Project, g: &Gap, item: &GapItem) -> Result<Project, String> {
    current_gap(p, g)?;
    let (_, r) = run(p, &g.run_id).ok_or("Select an existing run")?;
    let mut next = p.clone();
    match item {
        GapItem::Cabinet(c) => {
            run_mut(&mut next, &r.id)?.cabinets.push((**c).clone());
            add_platform_for_cabinet(&mut next, &c.id)?;
            let (left, right) = horizontal(&next, c);
            if c.row != g.row
                || (c.kind == CabinetKind::Upper && c.mount_height != g.z)
                || (c.kind != CabinetKind::Upper && (g.z != Z || c.mount_height != Z))
            {
                return Err("Choose a cabinet for this row and height band".into());
            }
            let available = insertion_gap(p, g, |neighbor| horizontal(&next, neighbor))?;
            if left < available.start || right > available.end {
                return Err(format!(
                    "Proposed cabinet footprint {} to {} must stay inside selected {} to {} (including panels/scribes). Adjust width or position.",
                    left.display(),
                    right.display(),
                    available.start.display(),
                    available.end.display()
                ));
            }
        }
        GapItem::Opening(o) => {
            if o.row != g.row || o.mount_height != g.z {
                return Err("Choose empty space at this appliance's bottom height and row".into());
            }
            let spans = opening_footprints(p, o);
            let left = spans
                .iter()
                .map(|(a, _, _, _)| *a)
                .min()
                .unwrap_or(o.offset);
            let right = spans
                .iter()
                .map(|(_, b, _, _)| *b)
                .max()
                .unwrap_or(o.offset + o.width);
            if left < g.start || right > g.end {
                return Err(format!(
                    "Proposed item spans {} to {}; selected empty space runs from {} to {}. Adjust width or position.",
                    left.display(),
                    right.display(),
                    g.start.display(),
                    g.end.display()
                ));
            }
            run_mut(&mut next, &r.id)?
                .appliance_openings
                .push((**o).clone());
        }
    }
    crate::persistence::validate_references(&next)?;
    checked(p, next, &r.id)
}
pub fn close_gap(p: &Project, g: &Gap) -> Result<Project, String> {
    current_gap(p, g)?;
    let (_, r) = run(p, &g.run_id).ok_or("Select a run")?;
    let distance = g.end - g.start;
    let mut members: Vec<_> = r
        .cabinets
        .iter()
        .filter(|c| {
            c.row == g.row && c.offset >= g.end && {
                let (a, b) = vertical(c);
                intersects(g.z, g.z + g.height, a, b)
            }
        })
        .cloned()
        .collect();
    members.sort_by_key(|c| c.offset);
    if members.is_empty() {
        return Err("There is no cabinet to the right of this gap to move".into());
    }
    let stop = opening_intervals(p, r, g.row, g.z, g.height)
        .into_iter()
        .filter(|(a, _)| *a >= g.end)
        .map(|(a, _)| a)
        .min();
    let mut next = p.clone();
    let mut moved = false;
    for old in members {
        if stop.is_some_and(|x| old.offset >= x) {
            break;
        }
        if old.position_locked {
            break;
        }
        next.cabinet_mut(&old.id).unwrap().offset = old.offset - distance;
        sync_platform(&mut next, &old.id, &old);
        moved = true;
    }
    if !moved {
        return Err("An appliance reservation blocks closing this gap".into());
    }
    checked(p, next, &g.run_id)
}
fn distribute(cabinets: &[Cabinet], available: Length) -> Result<Vec<Length>, String> {
    let mut widths: Vec<_> = cabinets
        .iter()
        .map(|c| if c.width_locked { c.width } else { c.min_width })
        .collect();
    if cabinets.iter().any(|c| {
        c.min_width <= Z
            || c.max_width < c.min_width
            || (!c.width_locked && (c.width < c.min_width || c.width > c.max_width))
    }) {
        return Err("Correct cabinet width ranges before fitting".into());
    }
    let mut remaining = available - widths.iter().copied().fold(Z, |a, b| a + b);
    if remaining < Z {
        return Err("Locked widths and minimum cabinet widths exceed the available segment".into());
    }
    let mut adjustable: Vec<_> = cabinets
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.width_locked)
        .map(|(i, _)| i)
        .collect();
    while remaining > Z && !adjustable.is_empty() {
        let share = remaining / adjustable.len() as i64;
        let before = remaining;
        for &i in &adjustable {
            let add = share.min(cabinets[i].max_width - widths[i]);
            widths[i] = widths[i] + add;
            remaining = remaining - add;
        }
        adjustable.retain(|i| widths[*i] < cabinets[*i].max_width);
        if remaining == before {
            break;
        }
    }
    if remaining > Z && cabinets.iter().any(|c| !c.width_locked) {
        return Err("Cabinet maximum widths cannot fill the available segment".into());
    }
    Ok(widths)
}
/// Explicitly pack each vertical band around fixed reservations and position locks.
pub fn fit_run(p: &Project, run_id: &str) -> Result<Project, String> {
    let (_, r) = run(p, run_id).ok_or("Select a run to fit")?;
    let mut next = p.clone();
    let mut bands: Vec<_> = r
        .cabinets
        .iter()
        .filter(|c| {
            c.above_appliance.is_none()
                && !r
                    .built_ins
                    .iter()
                    .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
        })
        .map(|c| {
            let (a, b) = vertical(c);
            (c.row, a, b)
        })
        .collect();
    bands.sort();
    bands.dedup();
    for (row, z, top) in bands {
        let (_, r) = run(&next, run_id).unwrap();
        let mut candidates: Vec<_> = r
            .cabinets
            .iter()
            .filter(|c| {
                c.row == row
                    && vertical(c) == (z, top)
                    && c.above_appliance.is_none()
                    && !r
                        .built_ins
                        .iter()
                        .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
            })
            .cloned()
            .collect();
        candidates.sort_by_key(|c| c.offset);
        let mut occupied = opening_intervals(&next, r, row, z, top - z);
        for c in r.cabinets.iter().filter(|c| c.row == row) {
            let (a, b) = vertical(c);
            if intersects(z, top, a, b)
                && (c.position_locked || !candidates.iter().any(|v| v.id == c.id))
            {
                occupied.push(horizontal(&next, c));
            }
        }
        occupied.sort();
        let lo = r.filler_left;
        let hi = r.length - r.filler_right - r.fitting_allowance;
        let mut cursor = lo;
        let mut slots = vec![];
        for (a, b) in occupied {
            if a > cursor {
                slots.push((cursor, a.min(hi)));
            }
            cursor = cursor.max(b);
        }
        if cursor < hi {
            slots.push((cursor, hi));
        }
        let mut assigned = vec![Vec::new(); slots.len()];
        for c in candidates.into_iter().filter(|c| !c.position_locked) {
            let index = slots
                .iter()
                .position(|(_, end)| c.offset < *end)
                .or_else(|| slots.len().checked_sub(1))
                .ok_or("No available segment remains between fixed items")?;
            assigned[index].push(c);
        }
        for ((start, end), cabinets) in slots.into_iter().zip(assigned) {
            if cabinets.is_empty() {
                continue;
            }
            let (_, current_run) = run(&next, run_id).unwrap();
            let shapes: Vec<_> = cabinets
                .iter()
                .map(|c| {
                    let (a, b) = horizontal(&next, c);
                    let (ia, ib) = installed_horizontal(&next, c);
                    (c.offset - ia, ib - c.offset - c.width, ia - a, b - ib)
                })
                .collect();
            let left_shared = if start == current_run.filler_left {
                start
            } else {
                current_run
                    .cabinets
                    .iter()
                    .filter(|c| {
                        c.row == row
                            && {
                                let (a, b) = vertical(c);
                                intersects(z, top, a, b)
                            }
                            && horizontal(&next, c).1 == start
                    })
                    .map(|c| horizontal(&next, c).1 - installed_horizontal(&next, c).1)
                    .max()
                    .unwrap_or(Z)
            };
            let right_shared = if end
                == current_run.length - current_run.filler_right - current_run.fitting_allowance
            {
                current_run.length - end
            } else {
                current_run
                    .cabinets
                    .iter()
                    .filter(|c| {
                        c.row == row
                            && {
                                let (a, b) = vertical(c);
                                intersects(z, top, a, b)
                            }
                            && horizontal(&next, c).0 == end
                    })
                    .map(|c| installed_horizontal(&next, c).0 - horizontal(&next, c).0)
                    .max()
                    .unwrap_or(Z)
            };
            let allowances: Vec<_> = shapes
                .iter()
                .enumerate()
                .map(|(i, (li, ri, lr, rr))| {
                    let left = *li
                        + if i == 0 {
                            (*lr - left_shared).max(Z)
                        } else {
                            (*lr).max(shapes[i - 1].3)
                        };
                    let right = *ri
                        + if i + 1 == shapes.len() {
                            (*rr - right_shared).max(Z)
                        } else {
                            Z
                        };
                    (left, right)
                })
                .collect();
            let extra = allowances
                .iter()
                .fold(Z, |sum, (left, right)| sum + *left + *right);
            let widths = distribute(&cabinets, end - start - extra)?;
            let mut x = start;
            for ((old, width), (left, right)) in cabinets.iter().zip(widths).zip(allowances) {
                let c = next.cabinet_mut(&old.id).unwrap();
                c.offset = x + left;
                c.width = width;
                x = c.offset + width + right;
                sync_platform(&mut next, &old.id, old);
            }
        }
    }
    if let Some(error) = conflicts(&next, run_id)
        .iter()
        .find(|e| e.severity == Severity::Error)
    {
        return Err(error.message.clone());
    }
    Ok(next)
}
/// Add a linked upper above a refrigerator or upright freezer's clear opening.
/// The historical function/link names remain part of the existing API.
pub fn add_fridge_upper(p: &Project, opening_id: &str) -> Result<Project, String> {
    let (room, r, o) = p
        .rooms
        .iter()
        .find_map(|room| {
            room.runs.iter().find_map(|r| {
                r.appliance_openings
                    .iter()
                    .find(|o| o.id == opening_id)
                    .map(|o| (room, r, o))
            })
        })
        .ok_or("Select a refrigerator or upright freezer opening")?;
    if !o.supports_linked_upper() {
        return Err("Only a refrigerator or upright freezer opening supports this action".into());
    }
    if r.cabinets.iter().any(|c| {
        c.above_appliance
            .as_ref()
            .is_some_and(|f| f.opening_id == opening_id)
    }) {
        return Err("This appliance already has a linked cabinet".into());
    }
    let mut c = Cabinet::preset(
        CabinetKind::Upper,
        if o.kind == ApplianceKind::Freezer {
            "Above upright freezer"
        } else {
            "Above refrigerator"
        },
    );
    c.row = o.row;
    c.offset = o.offset;
    c.width = o.width;
    c.mount_height = o.mount_height + o.height;
    c.height = r.effective_ceiling(room.ceiling) - r.ceiling_allowance - c.mount_height;
    if c.height <= Z {
        return Err(
            "The appliance opening leaves no upper-cabinet height below the ceiling allowance"
                .into(),
        );
    }
    c.above_appliance = Some(FridgeLink {
        gap_above_opening: Z,
        opening_id: opening_id.into(),
        alignment: Alignment::Left,
        auto_height: true,
        top_height: None,
        ceiling_allowance: r.ceiling_allowance,
    });
    let mut next = p.clone();
    run_mut(&mut next, &r.id)?.cabinets.push(c);
    checked(p, next, &r.id)
}
/// Propagate opening references atomically, preserving independently chosen widths/depths.
pub fn update_linked_uppers(p: &mut Project, run_id: &str) -> Result<(), String> {
    let mut next = p.clone();
    update_linked_upper_geometry(&mut next, run_id)?;
    *p = checked(p, next, run_id)?;
    Ok(())
}
pub(crate) fn update_linked_upper_geometry(p: &mut Project, run_id: &str) -> Result<(), String> {
    let mut next = p.clone();
    let (room, r) = run(p, run_id).ok_or("Select a run")?;
    for old in r.cabinets.iter().filter(|c| c.above_appliance.is_some()) {
        let link = old.above_appliance.as_ref().unwrap();
        let o = r
            .appliance_openings
            .iter()
            .find(|o| o.id == link.opening_id && o.supports_linked_upper())
            .ok_or("Linked refrigerator or upright freezer opening is missing")?;
        if link.gap_above_opening < Z {
            return Err("Extra gap above the appliance opening cannot be negative.".into());
        }
        let mount = o.mount_height + o.height + link.gap_above_opening;
        let top = link.top_height.unwrap_or(r.effective_ceiling(room.ceiling))
            - link.ceiling_allowance
            - crate::crown::height(old.crown.as_ref());
        let offset = match link.alignment {
            Alignment::Left => o.offset,
            Alignment::Center => o.offset + (o.width - old.width) / 2,
            Alignment::Right => o.offset + o.width - old.width,
        };
        if top <= mount {
            return Err("Appliance opening and ceiling references leave no cabinet height".into());
        }
        if old.position_locked
            && (old.offset != offset || old.mount_height != mount || old.row != o.row)
        {
            return Err(format!("{} has a locked position", old.name));
        }
        let height = if link.auto_height && !old.height_locked {
            top - mount
        } else {
            old.height
        };
        if height <= Z || mount + height > top {
            return Err(format!(
                "{} does not fit above the appliance with its locked/manual height",
                old.name
            ));
        }
        let c = next.cabinet_mut(&old.id).unwrap();
        c.offset = offset;
        c.row = o.row;
        c.mount_height = mount;
        resize_height(c, height)?;
    }
    *p = next;
    Ok(())
}
fn resize_height(c: &mut Cabinet, height: Length) -> Result<(), String> {
    if c.height <= Z || height <= Z {
        return Err("Cabinet modules need positive heights".into());
    }
    for shelf in c.sections.iter_mut().flat_map(|s| &mut s.shelves) {
        if shelf.elevation <= Z || shelf.elevation >= c.height {
            return Err(format!(
                "Correct shelves outside {} before resizing",
                c.name
            ));
        }
        shelf.elevation = Length(shelf.elevation.0 * height.0 / c.height.0);
    }
    c.height = height;
    Ok(())
}
fn group<'a>(p: &'a Project, id: &str) -> Option<(&'a Room, &'a Run, &'a BuiltInGroup)> {
    p.rooms.iter().find_map(|room| {
        room.runs.iter().find_map(|r| {
            r.built_ins
                .iter()
                .find(|g| g.id == id)
                .map(|g| (room, r, g))
        })
    })
}
pub fn add_built_in(p: &Project, run_id: &str) -> Result<Project, String> {
    let (room, r) = run(p, run_id).ok_or("Select a run for the built-in")?;
    let gap = gaps(p, run_id, 0, Z, r.effective_ceiling(room.ceiling))
        .into_iter()
        .find(|g| g.end - g.start >= Length::whole(12))
        .ok_or("No floor-to-ceiling gap fits a built-in")?;
    let width = (gap.end - gap.start).min(Length::whole(48));
    let mut lower = Cabinet::preset(CabinetKind::Base, "Built-in lower module");
    lower.width_locked = false;
    lower.width = width;
    lower.offset = gap.start;
    lower.height = Length::whole(36);
    let mut upper = Cabinet::preset(CabinetKind::Upper, "Built-in upper module");
    upper.width_locked = false;
    upper.width = width;
    upper.offset = gap.start;
    upper.mount_height = lower.height;
    upper.height = Length::whole(36);
    upper.depth = lower.depth;
    let g = BuiltInGroup {
        full_height: None,
        crown: None,
        id: new_id("builtin"),
        name: "Floor-to-ceiling built-in".into(),
        row: 0,
        offset: gap.start,
        width,
        depth: lower.depth,
        height: r.effective_ceiling(room.ceiling),
        base_height: if r.platform.enabled {
            r.platform.height
        } else {
            Z
        },
        top_trim: Length::whole(2),
        ceiling_allowance: Length::whole(1),
        side_allowance: Z,
        auto_height: true,
        construction_verified: false,
        source: String::new(),
        columns: vec![BuiltInColumn {
            width: None,
            modules: vec![lower.id.clone(), upper.id.clone()],
        }],
    };
    let g_id = g.id.clone();
    let mut next = p.clone();
    let rr = run_mut(&mut next, run_id)?;
    rr.cabinets.extend([lower, upper]);
    rr.built_ins.push(g);
    resize_built_in(&next, &g_id)
}
pub fn resize_built_in(p: &Project, id: &str) -> Result<Project, String> {
    let next = resize_built_in_geometry(p, id)?;
    let rid = group(p, id).ok_or("Select a built-in group")?.1.id.clone();
    checked(p, next, &rid)
}
pub(crate) fn resize_built_in_geometry(p: &Project, id: &str) -> Result<Project, String> {
    let (room, r, g) = group(p, id).ok_or("Select a built-in group")?;
    let mut next = p.clone();
    materialize_platforms(&mut next);
    let height = if g.auto_height {
        r.effective_ceiling(room.ceiling)
    } else {
        g.height
    };
    let clear_height = height
        - g.base_height
        - g.top_trim
        - g.ceiling_allowance
        - crate::crown::height(g.crown.as_ref());
    let clear_width = g.width - g.side_allowance * 2;
    if g.offset < Z
        || g.offset + g.width > r.length
        || g.row > 1
        || (g.row == 1 && r.kind != RunKind::Island)
        || g.depth <= Z
        || clear_height <= Z
        || clear_width <= Z
        || height > r.effective_ceiling(room.ceiling)
        || g.base_height < Z
        || g.top_trim < Z
        || g.ceiling_allowance < Z
        || g.side_allowance < Z
        || g.columns.is_empty()
    {
        return Err("Built-in dimensions and allowances must leave positive module space within the measured run and ceiling".into());
    }
    let fixed = g
        .columns
        .iter()
        .filter_map(|c| c.width)
        .fold(Z, |a, b| a + b);
    let free = g.columns.iter().filter(|c| c.width.is_none()).count();
    if fixed > clear_width || (free == 0 && fixed != clear_width) {
        return Err("Built-in column widths do not fill the available width".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut x = g.offset + g.side_allowance;
    for col in &g.columns {
        let width = col
            .width
            .unwrap_or_else(|| (clear_width - fixed) / free as i64);
        if width <= Z || col.modules.is_empty() {
            return Err("Each built-in column needs positive width and at least one module".into());
        }
        let modules: Vec<_> = col
            .modules
            .iter()
            .map(|id| {
                if !seen.insert(id) {
                    return Err("A module may belong to only one built-in column".to_owned());
                }
                r.cabinets
                    .iter()
                    .find(|c| &c.id == id)
                    .cloned()
                    .ok_or_else(|| "Built-in module is missing".into())
            })
            .collect::<Result<_, String>>()?;
        let locked = modules
            .iter()
            .filter(|c| c.height_locked)
            .map(|c| {
                if c.kind == CabinetKind::Upper {
                    c.height
                } else {
                    c.height - g.base_height
                }
            })
            .fold(Z, |a, b| a + b);
        let previous = modules
            .iter()
            .filter(|c| !c.height_locked)
            .map(|c| {
                if c.kind == CabinetKind::Upper {
                    c.height
                } else {
                    c.height - crate::placement::base_height(r, c)
                }
            })
            .fold(Z, |a, b| a + b);
        let available = clear_height - locked;
        if available < Z || (previous == Z && available != Z) {
            return Err("Locked built-in module heights do not fit".into());
        }
        let mut z = g.base_height;
        for (old, index) in modules.iter().zip(0..) {
            if index > 0 && old.kind != CabinetKind::Upper {
                return Err("Only the first built-in module can include a floor platform".into());
            }
            let old_box = if old.kind == CabinetKind::Upper {
                old.height
            } else {
                old.height - crate::placement::base_height(r, old)
            };
            let h = if old.height_locked {
                if old.kind == CabinetKind::Upper {
                    old.height
                } else {
                    old.height - g.base_height
                }
            } else {
                if previous <= Z {
                    return Err("Built-in modules need positive box heights".into());
                }
                Length(old_box.0 * available.0 / previous.0)
            };
            let target_height = if old.kind == CabinetKind::Upper {
                h
            } else {
                h + g.base_height
            };
            let mount = if old.kind == CabinetKind::Upper { z } else { Z };
            if h <= Z
                || width < old.min_width
                || width > old.max_width
                || (old.width_locked && old.width != width)
                || (old.depth_locked && old.depth != g.depth)
                || (old.position_locked
                    && (old.offset != x || old.mount_height != mount || old.row != g.row))
            {
                return Err(format!(
                    "{} has locked dimensions or position that prevent the group resize",
                    old.name
                ));
            }
            let c = next.cabinet_mut(&old.id).unwrap();
            c.width = width;
            c.depth = g.depth;
            c.offset = x;
            c.mount_height = mount;
            c.row = g.row;
            resize_height(c, target_height)?;
            sync_platform(&mut next, &old.id, old);
            z = z + h;
            if old.kind != CabinetKind::Upper {
                add_platform_for_cabinet(&mut next, &old.id)?;
                let rr = run_mut(&mut next, &r.id)?;
                if let Some(spans) = &mut rr.platform_spans {
                    for s in spans.iter_mut().filter(|s| s.members == [old.id.clone()]) {
                        s.platform.height = g.base_height;
                    }
                }
            }
        }
        x = x + width;
    }
    let rr = run_mut(&mut next, &r.id)?;
    rr.built_ins.iter_mut().find(|v| v.id == id).unwrap().height = height;
    Ok(next)
}
fn renewed(mut c: Cabinet) -> Cabinet {
    c.id = new_id("cab");
    c.stack_group = None;
    c.square_top_doors = false;
    c.top_box_height = None;
    c.above_appliance = None;
    c.width_locked = false;
    c.height_locked = false;
    c.depth_locked = false;
    c.position_locked = false;
    for s in &mut c.sections {
        s.id = new_id("section");
        for f in &mut s.fronts {
            f.id = new_id("front");
            f.height = None;
            f.opening_height = None;
        }
        for shelf in &mut s.shelves {
            shelf.id = new_id("shelf");
        }
    }
    for sink in &mut c.sinks {
        sink.id = new_id("sink");
    }
    c
}
pub fn add_built_in_column(p: &Project, id: &str) -> Result<Project, String> {
    let (_, r, g) = group(p, id).ok_or("Select a built-in group")?;
    let source = g.columns.last().ok_or("Built-in has no columns")?;
    let mut modules = vec![];
    let mut ids = vec![];
    for module in &source.modules {
        let c = renewed(
            r.cabinets
                .iter()
                .find(|c| &c.id == module)
                .ok_or("Built-in module is missing")?
                .clone(),
        );
        ids.push(c.id.clone());
        modules.push(c);
    }
    let mut next = p.clone();
    let rr = run_mut(&mut next, &r.id)?;
    rr.cabinets.extend(modules);
    rr.built_ins
        .iter_mut()
        .find(|g| g.id == id)
        .unwrap()
        .columns
        .push(BuiltInColumn {
            width: None,
            modules: ids.clone(),
        });
    for module in ids {
        add_platform_for_cabinet(&mut next, &module)?;
    }
    resize_built_in(&next, id)
}
pub fn split_built_in_module(p: &Project, id: &str, module_id: &str) -> Result<Project, String> {
    let (_, r, g) = group(p, id).ok_or("Select a built-in group")?;
    if !g
        .columns
        .iter()
        .any(|c| c.modules.iter().any(|m| m == module_id))
    {
        return Err("Select a module in this group".into());
    }
    let old = r
        .cabinets
        .iter()
        .find(|c| c.id == module_id)
        .ok_or("Built-in module is missing")?;
    if old.height_locked || old.position_locked {
        return Err("Unlock module height and position before dividing it".into());
    }
    let base = if old.kind == CabinetKind::Upper {
        Z
    } else {
        g.base_height
    };
    let half = (old.height - base) / 2;
    if half <= Z {
        return Err("Module has no positive box height to divide".into());
    }
    let mut upper = renewed(old.clone());
    upper.kind = CabinetKind::Upper;
    upper.name.push_str(" · upper module");
    upper.height = half;
    upper.mount_height = if old.kind == CabinetKind::Upper {
        old.mount_height + half
    } else {
        base + half
    };
    let upper_id = upper.id.clone();
    let mut next = p.clone();
    let lower = next.cabinet_mut(module_id).unwrap();
    lower.height = base + half;
    for (lower_section, upper_section) in lower.sections.iter_mut().zip(&mut upper.sections) {
        let shelves = lower_section.shelves.clone();
        lower_section.shelves.clear();
        upper_section.shelves.clear();
        for shelf in shelves {
            if shelf.elevation <= Z || shelf.elevation >= old.height {
                return Err("Correct shelves outside this module before dividing it".into());
            }
            if shelf.elevation < base + half {
                lower_section.shelves.push(shelf);
            } else if shelf.elevation > base + half {
                let mut top_shelf = shelf;
                top_shelf.id = new_id("shelf");
                top_shelf.elevation = top_shelf.elevation - base - half;
                upper_section.shelves.push(top_shelf);
            }
        }
        for f in &mut lower_section.fronts {
            f.height = None;
            f.opening_height = None;
        }
    }
    let rr = run_mut(&mut next, &r.id)?;
    rr.cabinets.push(upper);
    let gg = rr.built_ins.iter_mut().find(|g| g.id == id).unwrap();
    let col = gg
        .columns
        .iter_mut()
        .find(|c| c.modules.iter().any(|m| m == module_id))
        .unwrap();
    let pos = col.modules.iter().position(|m| m == module_id).unwrap();
    col.modules.insert(pos + 1, upper_id);
    resize_built_in(&next, id)
}
pub fn remove_built_in_module(p: &Project, id: &str, module_id: &str) -> Result<Project, String> {
    let (_, r, g) = group(p, id).ok_or("Select a built-in group")?;
    let col = g
        .columns
        .iter()
        .find(|c| c.modules.iter().any(|m| m == module_id))
        .ok_or("Select a module in this group")?;
    if col.modules.len() == 1 && g.columns.len() == 1 {
        return Err("Keep one module, or delete the whole built-in group".into());
    }
    let mut next = delete_cabinet(p, module_id)?;
    let rr = run_mut(&mut next, &r.id)?;
    rr.built_ins
        .iter_mut()
        .find(|g| g.id == id)
        .unwrap()
        .columns
        .retain(|c| !c.modules.is_empty());
    resize_built_in(&next, id)
}

/// Attribute legacy site records only when exactly one existing elevation can own them.
/// Call before adding another wall, so its coincident default origin cannot claim old windows.
/// Loading an older project never invokes this operation or changes its geometry/source basis.
pub fn pin_unambiguous_site_records(p: &mut Project, room_id: &str) {
    let assignments: Vec<_> = p
        .rooms
        .iter()
        .filter(|room| room.id == room_id)
        .flat_map(|room| {
            room.obstacles
                .iter()
                .filter(|o| o.wall_face.is_none())
                .filter_map(|o| {
                    crate::placement::obstacle_owner(p, o).map(|face| (o.id.clone(), face))
                })
        })
        .collect();
    for (id, face) in assignments {
        if let Some(o) = p
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.obstacles)
            .find(|o| o.id == id)
        {
            o.wall_face = Some(face);
        }
    }
}
/// Assign a legacy site record without changing its coordinates, depth or clearance.
pub fn assign_site_record(p: &Project, run_id: &str, row: u8, id: &str) -> Result<Project, String> {
    let (room, run) = run(p, run_id).ok_or("Select an existing wall.")?;
    let record = room
        .obstacles
        .iter()
        .find(|o| o.id == id)
        .ok_or("Select a site record in this room.")?;
    if row > 1 || row == 1 && run.kind != RunKind::Island {
        return Err("Choose a valid wall or island face.".into());
    }
    if record
        .wall_face
        .as_ref()
        .is_some_and(|f| f.run_id != run.id || f.row != row)
    {
        return Err("This record belongs to another wall or island face.".into());
    }
    let mut body = record.clone();
    body.clearance = Z;
    let mut zone = crate::placement::room_to_local(
        run,
        &Zone {
            name: body.name.clone(),
            x: body.x,
            y: body.y,
            z: body.z,
            width: body.width,
            depth: body.depth,
            height: body.height,
        },
    );
    if row == 1 {
        zone.x = run.length - zone.x - zone.width;
    }
    if zone.x < Z
        || zone.x + zone.width > run.length
        || zone.z < Z
        || zone.z + zone.height > run.effective_ceiling(room.ceiling)
        || record.kind.is_wall_opening()
            && crate::placement::project_obstacle_in_run(p, run, row, &body).is_none()
    {
        return Err("This record does not fit the selected wall or island face.".into());
    }
    let mut next = p.clone();
    next.rooms
        .iter_mut()
        .find(|r| r.id == room.id)
        .unwrap()
        .obstacles
        .iter_mut()
        .find(|o| o.id == id)
        .unwrap()
        .wall_face = Some(WallFace {
        run_id: run_id.into(),
        row,
    });
    checked(p, next, run_id)
}
/// Opening-specific entry point retained for callers editing windows/doorways.
pub fn assign_wall_opening(
    p: &Project,
    run_id: &str,
    row: u8,
    id: &str,
) -> Result<Project, String> {
    let (room, _) = run(p, run_id).ok_or("Select an existing wall.")?;
    if !room
        .obstacles
        .iter()
        .any(|o| o.id == id && o.kind.is_wall_opening())
    {
        return Err("Select a room door, pass-through doorway or window.".into());
    }
    assign_site_record(p, run_id, row, id)
}
