//! Orthographic assembly views of explicit calculated parts, without cabinet overlays.
use super::*;

/// Bounds and dimensions describe the finished assembly envelope of these parts.
/// Opaque projections show the visible members; the parts schedule lists every member.
pub fn parts_scene(parts: &[&Part], view: View) -> Scene {
    let mut scene = Scene::new(96., 80.);
    if parts.is_empty() {
        scene.text(8., 18., "No calculated parts in this section", 3.);
        return scene;
    }
    let axes = match view {
        View::Right | View::Left => [1, 2],
        View::Top | View::Bottom => [0, 1],
        _ => [0, 2],
    };
    let mut low = parts[0].origin;
    let mut high = parts[0].origin;
    for part in parts {
        let mut size = [part.assembled_thickness(); 3];
        size[axis(part.axes[0])] = part.finished_width;
        size[axis(part.axes[1])] = part.finished_length;
        for k in 0..3 {
            low[k] = low[k].min(part.origin[k]);
            high[k] = high[k].max(part.origin[k] + size[k]);
        }
    }
    let width = high[axes[0]] - low[axes[0]];
    let height = high[axes[1]] - low[axes[1]];
    // Use a common engineering sheet scale so labels stay legible for thin assemblies.
    let scale = (62. / width.inches().max(1.)).min(52. / height.inches().max(1.));
    let x = 12.;
    let y = 12.;
    scene.text(5., 5., format!("{} · assembled parts", view.label()), 2.8);
    let mut sorted = parts.to_vec();
    let depth_axis = if matches!(view, View::Top | View::Bottom) {
        2
    } else if axes[0] == 0 {
        1
    } else {
        0
    };
    sorted.sort_by_key(|p| p.origin[depth_axis]);
    if matches!(view, View::Back | View::Left | View::Bottom) {
        sorted.reverse();
    }
    for part in sorted {
        let size = extents(part);
        let px = (part.origin[axes[0]] - low[axes[0]]).inches();
        let px = if matches!(view, View::Back | View::Left) {
            width.inches() - px - size[axes[0]]
        } else {
            px
        };
        let py = (high[axes[1]] - part.origin[axes[1]]).inches() - size[axes[1]];
        let py = if view == View::Bottom {
            (part.origin[axes[1]] - low[axes[1]]).inches()
        } else {
            py
        };
        scene.rect(
            x + px * scale,
            y + py * scale,
            size[axes[0]] * scale,
            size[axes[1]] * scale,
            part.name.clone(),
            Some(part.id.clone()),
            color(part, None),
        );
    }
    scene.hdim(
        x,
        y + height.inches() * scale + 5.,
        width.inches() * scale,
        width,
    );
    scene.vdim(
        x + width.inches() * scale + 4.,
        y,
        height.inches() * scale,
        height,
    );
    for shape in &mut scene.shapes {
        if let Shape::Text {
            size,
            measurement: Some(_),
            ..
        } = shape
        {
            *size = 3.4;
        }
    }
    scene
}
