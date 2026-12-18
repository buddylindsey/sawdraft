//! PDF-only grouping and dimensioned drawings. Cut lengths remain source values.
use super::*;

pub(super) struct FrameKit<'a> {
    /// Each frame is left stile, right stile, bottom rail, top rail.
    pub members: Vec<[&'a Part; 4]>,
    status: CutDisposition,
    drawer: bool,
    face: bool,
}
fn suffix(part: &Part) -> Option<(&str, usize)> {
    let (root, tail) = part.id.rsplit_once('/')?;
    let index = match (part.role.as_str(), tail) {
        ("front-stile", "stile-left") | ("frame-stile", "frame-left") => 0,
        ("front-stile", "stile-right") | ("frame-stile", "frame-right") => 1,
        ("front-rail", "rail-bottom") | ("frame-rail", "frame-bottom") => 2,
        ("front-rail", "rail-top") | ("frame-rail", "frame-top") => 3,
        _ => return None,
    };
    Some((root, index))
}
fn same_cut(a: &Part, b: &Part) -> bool {
    a.material_id == b.material_id
        && a.width == b.width
        && a.length == b.length
        && a.thickness == b.thickness
        && a.finished_width == b.finished_width
        && a.finished_length == b.finished_length
        && a.assembled_thickness() == b.assembled_thickness()
        && a.grain == b.grain
        && a.allow_rotation == b.allow_rotation
        && a.axes == b.axes
        && a.ready == b.ready
}
pub(super) fn kits<'a>(chunk: &BuildChunk<'a>, index: &CutIndex) -> Vec<FrameKit<'a>> {
    let mut roots: std::collections::BTreeMap<&str, [Option<&Part>; 4]> =
        std::collections::BTreeMap::new();
    for item in &chunk.parts {
        if let Some((root, slot)) = suffix(item.part) {
            roots.entry(root).or_insert([None; 4])[slot] = Some(item.part);
        }
    }
    let mut result: Vec<FrameKit<'_>> = vec![];
    for slots in roots.values() {
        let [Some(left), Some(right), Some(bottom), Some(top)] = *slots else {
            continue;
        };
        let parts = [left, right, bottom, top];
        if !same_cut(left, right)
            || !same_cut(bottom, top)
            || left.material_id != bottom.material_id
            || parts.iter().any(|p| {
                p.quantity != 1
                    || p.width <= Length::ZERO
                    || p.length <= Length::ZERO
                    || p.width != p.finished_width
                    || p.length != p.finished_length
                    || p.thickness != p.assembled_thickness()
            })
        {
            continue;
        }
        // A combined assembly needs the same readiness/allocation status throughout.
        let status = index.instances(left)[0].1;
        if parts.iter().any(|p| index.instances(p)[0].1 != status) {
            continue;
        }
        if left.axes != [Axis::X, Axis::Z]
            || bottom.axes != [Axis::Z, Axis::X]
            || left.origin[1] != right.origin[1]
            || left.origin[1] != bottom.origin[1]
            || left.origin[1] != top.origin[1]
            || left.origin[2] != right.origin[2]
            || bottom.origin[0] != top.origin[0]
            || bottom.origin[2] != left.origin[2]
            || top.origin[2] + top.finished_width != left.origin[2] + left.finished_length
            || right.origin[0] <= left.origin[0]
        {
            continue;
        }
        let drawer = left.id.contains("/front/");
        let face = left.role == "frame-stile";
        let matching = result.iter_mut().find(|kit| {
            kit.members.len() < 3
                && kit.drawer == drawer
                && kit.face == face
                && kit.status == status
                && parts.iter().enumerate().all(|(i, part)| {
                    let first = kit.members[0];
                    same_cut(first[i], part)
                        && (0..3).all(|a| {
                            first[i].origin[a] - first[0].origin[a]
                                == part.origin[a] - left.origin[a]
                        })
                })
        });
        if let Some(kit) = matching {
            kit.members.push(parts);
        } else {
            result.push(FrameKit {
                members: vec![parts],
                status,
                drawer,
                face,
            });
        }
    }
    for kit in &mut result {
        kit.members.sort_by(|a, b| {
            b[0].origin[2]
                .cmp(&a[0].origin[2])
                .then(a[0].origin[0].cmp(&b[0].origin[0]))
                .then(a[0].id.cmp(&b[0].id))
        });
    }
    result.sort_by(|a, b| {
        b.members[0][0].origin[2]
            .cmp(&a.members[0][0].origin[2])
            .then(a.members[0][0].origin[0].cmp(&b.members[0][0].origin[0]))
    });
    result
}

fn stroke(c: &mut String, x1: f64, y1: f64, x2: f64, y2: f64) {
    c.push_str(&format!(
        "0.19 0.26 0.23 RG 0.5 w {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"
    ));
}
/// Long dimensions break around the text; short dimensions put text outside the ticks.
pub(super) fn horizontal(c: &mut String, x: f64, end: f64, y: f64, value: &str) {
    let tw = value.chars().map(|ch| heading_advance(ch, 9.)).sum::<f64>();
    let mid = (x + end) / 2.;
    for at in [x, end] {
        stroke(c, at, y - 3., at, y + 3.);
    }
    if end - x > tw + 16. {
        stroke(c, x, y, mid - tw / 2. - 4., y);
        stroke(c, mid + tw / 2. + 4., y, end, y);
        text_at(c, mid - tw / 2., y - 3., 9., value);
    } else {
        stroke(c, x, y, end, y);
        text_at(c, x, y + 7., 9., value);
    }
}
pub(super) fn vertical(
    c: &mut String,
    x: f64,
    bottom: f64,
    top: f64,
    value: &str,
    outside_right: bool,
) {
    let tw = value.chars().map(|ch| heading_advance(ch, 9.)).sum::<f64>();
    for at in [bottom, top] {
        stroke(c, x - 3., at, x + 3., at);
    }
    let mid = (bottom + top) / 2.;
    if top - bottom > tw + 16. {
        stroke(c, x, bottom, x, mid - tw / 2. - 4.);
        stroke(c, x, mid + tw / 2. + 4., x, top);
        c.push_str(&format!("q 0 1 -1 0 {} {} cm\n", x + 3., mid - tw / 2.));
        text_at(c, 0., 0., 9., value);
        c.push_str("Q\n");
    } else {
        stroke(c, x, bottom, x, top);
        if outside_right {
            text_at(c, x + 7., mid - 3., 9., value);
        } else {
            c.push_str(&format!("q 0 1 -1 0 {} {} cm\n", x - 5., mid - tw / 2.));
            text_at(c, 0., 0., 9., value);
            c.push_str("Q\n");
        }
    }
}

pub(super) fn height(kit: &FrameKit<'_>, _: &AliasMap) -> f64 {
    244. + if kit.status == CutDisposition::Held {
        16.
    } else {
        0.
    }
}
pub(super) fn row(
    c: &mut String,
    kit: &FrameKit<'_>,
    _whole: &BuildChunk<'_>,
    aliases: &AliasMap,
    materials: &MaterialLegend,
    top: f64,
) {
    let [left, right, bottom, upper] = kit.members[0];
    let title = if kit.face {
        "Face frame"
    } else if kit.drawer {
        "Drawer fronts"
    } else {
        "Doors"
    };
    c.push_str(&format!("0.90 0.93 0.85 rg 36 {} 720 25 re f\n", top - 25.));
    bold(
        c,
        45.,
        top - 17.,
        12.,
        &format!(
            "{title} - {} {}",
            kit.members.len(),
            if kit.members.len() == 1 {
                "frame"
            } else {
                "frames"
            }
        ),
    );
    text_at(
        c,
        45.,
        top - 42.,
        10.,
        &format!(
            "{} stiles + {} rails | {}",
            kit.members.len() * 2,
            kit.members.len() * 2,
            materials.name(left)
        ),
    );
    if kit.status == CutDisposition::Held {
        bold(c, 45., top - 58., 10., "HOLD - resolve before cutting");
    }
    let top = top
        - if kit.status == CutDisposition::Held {
            16.
        } else {
            0.
        };
    let width = (right.origin[0] + right.finished_width - left.origin[0]).inches();
    let scale = (200. / width.max(0.01)).min(140. / left.length.inches().max(0.01));
    let x = 98. + (200. - width * scale) / 2.;
    let y = top - 216.;
    for part in [bottom, upper, left, right] {
        let rail = part.axes == [Axis::Z, Axis::X];
        let w = if rail { part.length } else { part.width };
        let h = if rail { part.width } else { part.length };
        let px = x + (part.origin[0] - left.origin[0]).inches() * scale;
        let py = y + (part.origin[2] - left.origin[2]).inches() * scale;
        c.push_str(&format!(
            "0.74 0.65 0.54 rg 0.15 0.15 0.15 RG 0.6 w {px} {py} {} {} re B\n",
            w.inches() * scale,
            h.inches() * scale
        ));
    }
    for part in [left, right] {
        let key = aliases.part(&part.id, 1).unwrap_or("unlabeled");
        let tw = key.chars().map(|ch| heading_advance(ch, 8.)).sum::<f64>();
        let px = x + (part.origin[0] - left.origin[0]).inches() * scale;
        if part.length.inches() * scale > tw + 4. {
            c.push_str(&format!(
                "q 0 1 -1 0 {} {} cm\n",
                px + part.width.inches() * scale / 2. + 3.,
                y + (part.length.inches() * scale - tw) / 2.
            ));
            bold(c, 0., 0., 8., key);
            c.push_str("Q\n");
        }
    }
    let rail_x = x + (bottom.origin[0] - left.origin[0]).inches() * scale;
    horizontal(
        c,
        rail_x,
        rail_x + bottom.length.inches() * scale,
        y - 15.,
        &format!("{} rail cut", measure(bottom.length)),
    );
    vertical(
        c,
        x - 17.,
        y,
        y + left.length.inches() * scale,
        &measure(left.length),
        false,
    );
    horizontal(
        c,
        x,
        x + left.width.inches() * scale,
        y + left.length.inches() * scale + 14.,
        &measure(left.width),
    );
    vertical(
        c,
        x + width * scale + 16.,
        y,
        y + bottom.width.inches() * scale,
        &measure(bottom.width),
        true,
    );
    let mut key_y = top - 57.;
    for (slot, name) in [
        (0, "Left stile"),
        (1, "Right stile"),
        (2, "Bottom rail"),
        (3, "Top rail"),
    ] {
        bold(c, 350., key_y, 10., name);
        key_y -= 13.;
        let keys = kit
            .members
            .iter()
            .filter_map(|set| aliases.part(&set[slot].id, 1))
            .collect::<Vec<_>>()
            .join(", ");
        key_y = lines(c, 350., key_y, 190., 9., &keys);
        key_y -= 3.;
    }
    let tenon = bottom
        .machining
        .iter()
        .find(|m| m.kind == "tenon" && m.face == "both_ends");
    if let Some(m) = tenon.filter(|m| {
        kit.members.iter().all(|set| {
            [set[2], set[3]].iter().all(|rail| {
                rail.machining
                    .iter()
                    .find(|op| op.kind == "tenon" && op.face == "both_ends")
                    == Some(*m)
            })
        }) && m.length > Length::ZERO
            && m.depth > Length::ZERO
            && m.depth * 2 < bottom.assembled_thickness()
            && m.note.starts_with("Centered tongue;")
            && m.length * 2 < bottom.length
    }) {
        bold(c, 578., top - 76., 11., "Rail tenons - side detail");
        let k = (38. / bottom.assembled_thickness().inches()).min(42. / m.length.inches());
        let shortened = bottom.length.inches() * k > 154.;
        let (l, t, e, tongue) = (
            (bottom.length.inches() * k).min(154.),
            bottom.assembled_thickness().inches() * k,
            m.length.inches() * k,
            (bottom.assembled_thickness() - m.depth * 2).inches() * k,
        );
        let (rx, ry) = (590., top - 142.);
        let a = (t - tongue) / 2.;
        c.push_str(&format!("0.74 0.65 0.54 rg 0.15 0.15 0.15 RG 0.6 w {rx} {} m {} {} l {} {} l {} {} l {} {} l {} {} l {} {} l {} {} l {} {} l {} {} l {} {} l {rx} {} l h B\n",ry+a,rx+e,ry+a,rx+e,ry,rx+l-e,ry,rx+l-e,ry+a,rx+l,ry+a,rx+l,ry+a+tongue,rx+l-e,ry+a+tongue,rx+l-e,ry+t,rx+e,ry+t,rx+e,ry+a+tongue,ry+a+tongue));
        if shortened {
            // A conventional break enlarges the joint while shortening only the
            // middle of the rail. Dimensions always retain source values.
            c.push_str(&format!(
                "0.99 0.98 0.95 rg {} {} 7 {} re f\n",
                rx + l / 2. - 3.,
                ry - 2.,
                t + 4.
            ));
            stroke(c, rx + l / 2. - 4., ry - 2., rx + l / 2. + 1., ry + t + 2.);
            stroke(c, rx + l / 2. + 1., ry - 2., rx + l / 2. + 6., ry + t + 2.);
        }
        horizontal(c, rx, rx + l, ry + t + 13., &measure(bottom.length));
        text_at(
            c,
            578.,
            top - 174.,
            9.,
            &format!("Each end: {} long", measure(m.length)),
        );
        text_at(
            c,
            578.,
            top - 188.,
            9.,
            &format!(
                "Tenon: {} thick",
                measure(bottom.assembled_thickness() - m.depth * 2)
            ),
        );
        lines(
            c,
            578.,
            top - 203.,
            178.,
            9.,
            &format!(
                "{} between shoulders",
                measure(bottom.length - m.length * 2)
            ),
        );
    } else {
        lines(
            c,
            578.,
            top - 76.,
            178.,
            10.,
            if kit.face {
                "Rails between stiles. See the recorded joint method in machining reference."
            } else {
                "See machining reference for this joint; no standard tenon assumed."
            },
        );
    }
}
