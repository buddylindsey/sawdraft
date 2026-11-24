//! One run-coordinate contract for drawing, collisions and room bounds.
//! A body rectangle starts at the front-side edge of row 0 and rear-side edge of row 1.
use crate::{measure::Length, model::*};
const Z: Length = Length::ZERO;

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
/// Measured obstacle in a face's horizontal coordinates. Remote room obstacles do not
/// consume this run; only their intersecting depth footprint participates in its elevation.
pub fn obstacle_in_run(p: &Project, run: &Run, row: u8, obstacle: &Obstacle) -> Option<Zone> {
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
    let [_, origin] = row_origin(p, run, row, Z, Z, Z);
    // The broad projection must contain every installed front/back/panel envelope.
    // Callers narrow this to the actual candidate's vertical/depth band.
    let envelopes = run
        .cabinets
        .iter()
        .filter(|c| c.row == row)
        .map(|c| envelope(p, run, c))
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
/// Opening body for drawing and editing; the measured clearance is not part of its size.
pub fn raw_obstacle_in_run(p: &Project, run: &Run, row: u8, obstacle: &Obstacle) -> Option<Zone> {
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
    if local.depth == Z && matches!(obstacle.kind, ObstacleKind::Door | ObstacleKind::Window) {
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
pub fn panel_thickness(p: &Project, c: &Cabinet, s: Surface) -> Length {
    if !matches!(s, Surface::PlainPanel | Surface::DecorativePanel) {
        return Z;
    }
    c.surfaces
        .panel_material
        .as_deref()
        .and_then(|id| p.material(id))
        .or_else(|| {
            p.profile(c)
                .and_then(|profile| p.material(&profile.case_material))
        })
        .map(|m| m.thickness)
        .unwrap_or(Z)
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
    let rear_plane = r
        .cabinets
        .iter()
        .filter(|c| c.row == 0 && c.kind != CabinetKind::Upper)
        .map(|c| c.depth + panel_thickness(p, c, c.surfaces.back))
        .max()
        .unwrap_or(Z);
    [r.length - offset - width, rear_plane + r.row_gap + back]
}
pub fn body_origin(p: &Project, r: &Run, c: &Cabinet) -> [Length; 2] {
    row_origin(
        p,
        r,
        c.row,
        c.offset,
        c.width,
        panel_thickness(p, c, c.surfaces.back),
    )
}
/// Complete closed cabinet/front/end/back-panel envelope, before run rotation.
pub fn envelope(p: &Project, r: &Run, c: &Cabinet) -> Zone {
    let [x, y] = body_origin(p, r, c);
    let front = p
        .profile(c)
        .and_then(|profile| p.material(&profile.frame_material))
        .map(|m| m.thickness)
        .unwrap_or(Z);
    let left = panel_thickness(p, c, c.surfaces.left);
    let right = panel_thickness(p, c, c.surfaces.right);
    let back = panel_thickness(p, c, c.surfaces.back);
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
