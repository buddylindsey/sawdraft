//! One run-coordinate contract for drawing, collisions and room bounds.
//! A body rectangle starts at the front-side edge of row 0 and rear-side edge of row 1.
use crate::{measure::Length, model::*};
const Z: Length = Length::ZERO;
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
