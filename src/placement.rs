//! One elevation-coordinate contract for drawing, collisions and local bounds.
//! A body rectangle starts at the front-side edge of row 0 and rear-side edge of row 1.
use crate::construction::MaterialRole;
use crate::{measure::Length, model::*};
const Z: Length = Length::ZERO;

/// Independent elevations have no established relationship to another run's X/Y.
/// Opposing faces on the same island still share one installed space.
pub fn same_elevation(a: &Run, b: &Run) -> bool {
    a.id == b.id
}
/// Exact quarter-turn transformation of a run-local rectangle into room coordinates.
pub fn local_to_room(run: &Run, zone: &Zone) -> Zone {
    transform_rect(zone, |x, y| {
        let (x, y) = match run.rotation.rem_euclid(360) {
            90 => (-y, x),
            180 => (-x, -y),
            270 => (y, -x),
            _ => (x, y),
        };
        (run.x + x, run.y + y)
    })
}
/// Complete installed envelope must fit its own measured elevation.
pub fn cabinet_within_run(p: &Project, run: &Run, cabinet: &Cabinet) -> bool {
    let local = envelope(p, run, cabinet);
    local.x >= Z && local.x + local.width <= run.length
}

/// Inverse of `local_to_room`, without floating-point drawing conversions.
pub fn room_to_local(run: &Run, zone: &Zone) -> Zone {
    transform_rect(zone, |x, y| {
        let (x, y) = (x - run.x, y - run.y);
        match run.rotation.rem_euclid(360) {
            90 => (y, -x),
            180 => (-x, -y),
            270 => (-y, x),
            _ => (x, y),
        }
    })
}
fn transform_rect(zone: &Zone, point: impl Fn(Length, Length) -> (Length, Length)) -> Zone {
    let points = [
        (zone.x, zone.y),
        (zone.x + zone.width, zone.y),
        (zone.x, zone.y + zone.depth),
        (zone.x + zone.width, zone.y + zone.depth),
    ]
    .map(|(x, y)| point(x, y));
    let x = points.iter().map(|p| p.0).min().unwrap();
    let y = points.iter().map(|p| p.1).min().unwrap();
    Zone {
        x,
        y,
        width: points.iter().map(|p| p.0).max().unwrap() - x,
        depth: points.iter().map(|p| p.1).max().unwrap() - y,
        ..zone.clone()
    }
}
/// Geometric candidates for an older unassigned site record. This deliberately
/// ignores ownership so attribution never depends on its own result.
pub fn obstacle_face_candidates(p: &Project, obstacle: &Obstacle) -> Vec<WallFace> {
    let Some(room) = p
        .rooms
        .iter()
        .find(|r| r.obstacles.iter().any(|o| o.id == obstacle.id))
    else {
        return vec![];
    };
    let mut body = obstacle.clone();
    body.clearance = Z;
    room.runs
        .iter()
        .flat_map(|run| {
            let body = &body;
            (0..=u8::from(run.kind == RunKind::Island)).filter_map(move |row| {
                let zone = project_obstacle_projection(p, run, row, body, true)?;
                (zone.x >= Z
                    && zone.x + zone.width <= run.length
                    && zone.z >= Z
                    && zone.z + zone.height <= run.effective_ceiling(room.ceiling))
                .then(|| WallFace {
                    run_id: run.id.clone(),
                    row,
                })
            })
        })
        .collect()
}
/// Explicit ownership wins. Legacy geometry is attributed only when unambiguous,
/// without mutating saved data or choosing among coincident walls.
pub fn obstacle_owner(p: &Project, obstacle: &Obstacle) -> Option<WallFace> {
    if let Some(face) = &obstacle.wall_face {
        return Some(face.clone());
    }
    let mut candidates = obstacle_face_candidates(p, obstacle).into_iter();
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}
/// Site records constrain only their own elevation. Measured volumes can still
/// intersect the opposing face of the same island.
pub fn obstacle_affects_face(p: &Project, run: &Run, row: u8, obstacle: &Obstacle) -> bool {
    let Some(face) = obstacle_owner(p, obstacle) else {
        return false;
    };
    if face.run_id != run.id {
        return false;
    }
    if face.row == row {
        return true;
    }
    let raw = room_to_local(
        run,
        &Zone {
            name: obstacle.name.clone(),
            x: obstacle.x,
            y: obstacle.y,
            z: obstacle.z,
            width: obstacle.width,
            depth: obstacle.depth,
            height: obstacle.height,
        },
    );
    obstacle.clearance != Z || raw.depth != Z
}
/// Measured obstacle in a face's horizontal coordinates. Remote room obstacles do not
/// consume this run; only their intersecting depth footprint participates in its elevation.
pub fn obstacle_in_run(p: &Project, run: &Run, row: u8, obstacle: &Obstacle) -> Option<Zone> {
    if !obstacle_affects_face(p, run, row, obstacle) {
        return None;
    }
    project_obstacle_in_run(p, run, row, obstacle)
}
/// Geometry-only projection, used to discover/explicitly assign legacy ownership.
pub fn project_obstacle_in_run(
    p: &Project,
    run: &Run,
    row: u8,
    obstacle: &Obstacle,
) -> Option<Zone> {
    project_obstacle_projection(p, run, row, obstacle, false)
}

fn project_obstacle_projection(
    p: &Project,
    run: &Run,
    row: u8,
    obstacle: &Obstacle,
    ownership: bool,
) -> Option<Zone> {
    if row > 1 || (row == 1 && run.kind != RunKind::Island) {
        return None;
    }
    let cl = obstacle.clearance.max(Z);
    let mut zone = room_to_local(
        run,
        &Zone {
            name: obstacle.name.clone(),
            x: obstacle.x - cl,
            y: obstacle.y - cl,
            z: obstacle.z - cl,
            width: obstacle.width + cl * 2,
            depth: obstacle.depth + cl * 2,
            height: obstacle.height + cl * 2,
        },
    );
    // Auto needs ownership to resolve exposure. Attribute legacy records using
    // existing panels/fronts, excluding the new skins to avoid that dependency cycle.
    let origin = if ownership {
        if row == 0 {
            Z
        } else {
            rear_plane(p, run, |p, c| panel_thickness(p, c, c.surfaces.back)) + run.row_gap
        }
    } else {
        row_origin(p, run, row, Z, Z, Z)[1]
    };
    // Collision projection contains installed front/back/panel envelopes;
    // attribution retains legacy depths without Auto skins. Callers narrow the projection
    // to the actual candidate's vertical/depth band.
    let envelopes = run
        .cabinets
        .iter()
        .filter(|c| c.row == row)
        .map(|c| {
            if ownership {
                let front = p
                    .construction(c)
                    .and_then(|v| v.material(MaterialRole::Frame))
                    .map(|m| m.thickness)
                    .unwrap_or(Z);
                let back = panel_thickness(p, c, c.surfaces.back);
                Zone {
                    name: c.name.clone(),
                    x: c.offset,
                    y: if row == 0 { origin - front } else { origin },
                    z: c.mount_height,
                    width: c.width,
                    depth: c.depth + front + back,
                    height: c.height,
                }
            } else {
                envelope(p, run, c)
            }
        })
        .collect::<Vec<_>>();
    let start = envelopes
        .iter()
        .map(|z| z.y)
        .chain(std::iter::once(origin))
        .min()
        .unwrap();
    let end = envelopes
        .iter()
        .map(|z| z.y + z.depth)
        .chain(
            run.appliance_openings
                .iter()
                .filter(|o| o.row == row)
                .map(|o| origin + o.depth),
        )
        .chain(std::iter::once(origin + Length::whole(24)))
        .max()
        .unwrap();
    if !obstacle_depth_intersects(obstacle, &zone, start, end - start) {
        return None;
    }
    if row == 1 {
        zone.x = run.length - zone.x - zone.width;
    }
    Some(zone)
}
/// Owner-aware opening body for drawing/editing, excluding clearance from drawn size.
pub fn raw_obstacle_in_run(p: &Project, run: &Run, row: u8, obstacle: &Obstacle) -> Option<Zone> {
    let face = obstacle_owner(p, obstacle)?;
    if face.run_id != run.id || face.row != row {
        return None;
    }
    let mut body = obstacle.clone();
    body.clearance = Z;
    obstacle_in_run(p, run, row, &body)
}
/// New doors/windows can be measured wall-opening planes, without invented wall
/// thickness. Their baseline contact deliberately applies to the elevation.
/// Volumetric obstacles retain strict actual depth overlap.
pub fn obstacle_depth_intersects(
    obstacle: &Obstacle,
    local: &Zone,
    origin: Length,
    depth: Length,
) -> bool {
    if local.depth == Z && obstacle.kind.is_wall_opening() {
        local.y >= origin && local.y <= origin + depth
    } else {
        local.y < origin + depth && origin < local.y + local.depth
    }
}
/// Independent cabinet base, with run settings as defaults for older/unsnapshotted designs.
pub fn effective_platform<'a>(run: &'a Run, cabinet: &Cabinet) -> Option<&'a Platform> {
    if cabinet.kind == CabinetKind::Upper {
        return None;
    }
    match &run.platform_spans {
        Some(spans) => spans
            .iter()
            .find(|s| s.members.contains(&cabinet.id))
            .map(|s| &s.platform),
        None => Some(&run.platform),
    }
}
pub fn base_height(run: &Run, cabinet: &Cabinet) -> Length {
    effective_platform(run, cabinet)
        .filter(|base| base.enabled)
        .map(|base| base.height)
        .unwrap_or(Z)
}
/// Known physical extension for both placement and engine fit checks. Unresolved
/// panels add no invented thickness to the envelope; their missing material keeps
/// production provisional until a physical variant establishes the complete fit.
pub fn panel_thickness(p: &Project, c: &Cabinet, s: Surface) -> Length {
    if !matches!(s, Surface::PlainPanel | Surface::DecorativePanel) {
        return Z;
    }
    if let Some(id) = c.surfaces.panel_material.as_deref() {
        return p.material(id).map(|m| m.thickness).unwrap_or(Z);
    }
    p.construction(c)
        .map(|v| v.thickness(MaterialRole::Case).known())
        .unwrap_or(Z)
}
/// Installed rear extension shared by row spacing, body placement and fit.
fn back_overhang(p: &Project, c: &Cabinet) -> Length {
    panel_thickness(p, c, c.surfaces.back).max(
        p.construction(c)
            .filter(|view| view.finish_back())
            .map(|view| view.thickness(MaterialRole::Finish).known())
            .unwrap_or(Z),
    )
}

/// Rear of the front floor-level row. Overhead appliances do not establish the
/// back-to-back spacing datum; appliance openings already include rear clearance.
pub fn island_rear_plane(p: &Project, r: &Run) -> Length {
    rear_plane(p, r, back_overhang)
}

/// Structural spacing datum, independent of existing or proposed finish skins.
pub fn structural_island_rear_plane(p: &Project, r: &Run) -> Length {
    rear_plane(p, r, |_, _| Z)
}

fn rear_plane(p: &Project, r: &Run, back: impl Fn(&Project, &Cabinet) -> Length) -> Length {
    r.cabinets
        .iter()
        .filter(|c| c.row == 0 && c.kind != CabinetKind::Upper)
        .map(|c| c.depth + back(p, c))
        .chain(
            r.appliance_openings
                .iter()
                .filter(|o| o.row == 0)
                .flat_map(|o| {
                    let body = (o.mount_height < r.counter_height && o.mount_height + o.height > Z)
                        .then_some(o.depth);
                    body.into_iter().chain(
                        o.enclosure_panels
                            .iter()
                            .filter(|panel| {
                                panel.mount_height < r.counter_height
                                    && panel.mount_height + panel.height > Z
                            })
                            .map(|panel| panel.depth),
                    )
                }),
        )
        .max()
        .unwrap_or(Z)
}

/// Reserved appliance body in the shared local island axes, without swing zones.
pub fn appliance_envelope(p: &Project, r: &Run, o: &ApplianceOpening) -> Zone {
    let [x, y] = row_origin(p, r, o.row, o.offset, o.width, Z);
    Zone {
        name: o.name.clone(),
        x,
        y,
        z: o.mount_height,
        width: o.width,
        depth: o.depth,
        height: o.height,
    }
}

pub fn row_origin(
    p: &Project,
    r: &Run,
    row: u8,
    offset: Length,
    width: Length,
    back: Length,
) -> [Length; 2] {
    if row == 0 {
        return [offset, Z];
    }
    let rear_plane = island_rear_plane(p, r);
    [r.length - offset - width, rear_plane + r.row_gap + back]
}
pub fn body_origin(p: &Project, r: &Run, c: &Cabinet) -> [Length; 2] {
    row_origin(p, r, c.row, c.offset, c.width, back_overhang(p, c))
}
/// Installed side growth beyond the nominal frame, in cabinet-facing coordinates.
pub(crate) fn side_overhangs(p: &Project, c: &Cabinet) -> [Length; 2] {
    let extensions = p
        .construction(c)
        .map(|v| v.finish_extensions())
        .unwrap_or([Z; 2]);
    [
        panel_thickness(p, c, c.surfaces.left).max(extensions[0]),
        panel_thickness(p, c, c.surfaces.right).max(extensions[1]),
    ]
}

/// Complete closed cabinet/front/end/back-panel envelope, before run rotation.
pub(crate) fn cabinet_envelope(p: &Project, r: &Run, c: &Cabinet) -> Zone {
    let [x, y] = body_origin(p, r, c);
    let front = p
        .construction(c)
        .and_then(|v| v.material(MaterialRole::Frame))
        .map(|m| m.thickness)
        .unwrap_or(Z);
    let [left, right] = side_overhangs(p, c);
    let back = back_overhang(p, c);
    let (z, height) = if c.kind == CabinetKind::Upper {
        (c.mount_height, c.height)
    } else {
        let base = base_height(r, c);
        (base, c.height - base)
    };
    Zone {
        name: c.name.clone(),
        x: if c.row == 1 { x - right } else { x - left },
        y: if c.row == 1 { y - back } else { y - front },
        z,
        width: c.width + left + right,
        depth: c.depth + front + back,
        height,
    }
}

/// Finished base volume, separate from the cabinet body above the toe space.
/// Only selected supported finish faces extend the existing structural base.
pub(crate) fn finished_base_envelope(p: &Project, r: &Run, c: &Cabinet) -> Option<Zone> {
    p.construction(c)?
        .finish_base_faces()
        .into_iter()
        .any(|v| v)
        .then(|| base_envelope(p, r, c))
        .flatten()
}

pub(crate) fn base_envelope(p: &Project, r: &Run, c: &Cabinet) -> Option<Zone> {
    let base = effective_platform(r, c).filter(|base| base.enabled)?;
    let view = p.construction(c)?;
    let faces = view.finish_base_faces();
    let span = r
        .platform_spans
        .as_ref()
        .and_then(|spans| spans.iter().find(|s| s.members.contains(&c.id)));
    let (offset, width, depth) = span.map_or((c.offset, c.width, c.depth), |s| {
        (s.offset, s.width, s.depth)
    });
    let t = view.thickness(MaterialRole::Finish).known();
    let left = if faces[1] { t } else { Z };
    let right = if faces[2] { t } else { Z };
    // Explicit platform parts retain rear-origin Y coordinates relative to their
    // cabinet owner, even when the span depth differs. Match the installed part
    // transform (including the mirrored owner's existing back-panel offset).
    let [owner_x, owner_y] = body_origin(p, r, c);
    let delta = offset - c.offset;
    let x = if c.row == 1 {
        owner_x + c.width - delta - width - right
    } else {
        owner_x + delta - left
    };
    let y = if c.row == 1 {
        owner_y
    } else {
        owner_y + c.depth - depth + base.setback
    };
    Some(Zone {
        name: format!("{} finished kick base", c.name),
        x,
        y,
        z: Z,
        width: width + left + right,
        depth: depth - base.setback,
        height: base.height,
    })
}

pub(crate) fn installed_zones(p: &Project, r: &Run, c: &Cabinet) -> Vec<Zone> {
    let mut zones = vec![cabinet_envelope(p, r, c)];
    zones.extend(finished_base_envelope(p, r, c));
    zones
}

/// Overall installed horizontal extent for dimensions and wall bounds. Collision
/// callers use the separate installed volumes, preserving the recessed toe space.
pub fn envelope(p: &Project, r: &Run, c: &Cabinet) -> Zone {
    let mut body = cabinet_envelope(p, r, c);
    if let Some(base) = finished_base_envelope(p, r, c) {
        let end = (body.x + body.width).max(base.x + base.width);
        body.x = body.x.min(base.x);
        body.width = end - body.x;
    }
    body
}
