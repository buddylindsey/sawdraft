//! Source-derived orthographic placements with direct full labels, never leaders.
use super::*;
fn axis(a: Axis) -> usize {
    match a {
        Axis::X => 0,
        Axis::Y => 1,
        Axis::Z => 2,
    }
}
fn extents(p: &Part) -> ([f64; 3], [f64; 3]) {
    let o = p.origin.map(|v| v.inches());
    let mut s = [p.assembled_thickness().inches(); 3];
    s[axis(p.axes[0])] = p.finished_width.inches();
    s[axis(p.axes[1])] = p.finished_length.inches();
    (o, s)
}
pub(super) fn view(
    c: &mut String,
    parts: &[&Part],
    focus: &[&str],
    aliases: &AliasMap,
    view: View,
    area: [f64; 4],
) {
    if parts.is_empty() {
        return;
    }
    let axes = match view {
        View::Top => [0, 1],
        View::Right => [1, 2],
        _ => [0, 2],
    };
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for p in parts {
        let (o, s) = extents(p);
        for n in 0..2 {
            lo[n] = lo[n].min(o[axes[n]]);
            hi[n] = hi[n].max(o[axes[n]] + s[axes[n]]);
        }
    }
    let [x, top, w, h] = area;
    let scale = (w / (hi[0] - lo[0]).max(0.01)).min(h / (hi[1] - lo[1]).max(0.01));
    let x = x + (w - (hi[0] - lo[0]) * scale) / 2.;
    let y = top - h + (h - (hi[1] - lo[1]) * scale) / 2.;
    let mut labels: Vec<([f64; 4], String)> = Vec::new();
    // Context first; selected parts stay visible when a back/panel shares a plane.
    for selected in [false, true] {
        for p in parts {
            if focus.contains(&p.id.as_str()) != selected {
                continue;
            }
            let (o, s) = extents(p);
            let px = x + (o[axes[0]] - lo[0]) * scale;
            let py = if view == View::Top {
                y + (hi[1] - o[axes[1]] - s[axes[1]]) * scale
            } else {
                y + (o[axes[1]] - lo[1]) * scale
            };
            let pw = s[axes[0]] * scale;
            let ph = s[axes[1]] * scale;
            c.push_str(&format!(
                "{} rg 0.22 0.22 0.22 RG 0.5 w {px} {py} {pw} {ph} re B\n",
                if selected {
                    "0.90 0.93 0.85"
                } else {
                    "0.97 0.97 0.95"
                }
            ));
            if !selected {
                continue;
            }
            let Some(key) = aliases.part(&p.id, 1) else {
                continue;
            };
            let tw = key.chars().map(|ch| heading_advance(ch, 8.)).sum::<f64>();
            let mut label = String::new();
            let bounds = if ph >= 10. && pw >= tw + 3. {
                let lx = px + (pw - tw) / 2.;
                let ly = py + ph / 2. - 3.;
                bold(&mut label, lx, ly, 8., key);
                [lx, ly - 2., lx + tw, ly + 8.]
            } else if pw >= 10. && ph >= tw + 3. {
                let lx = px + pw / 2. + 3.;
                let ly = py + (ph - tw) / 2.;
                label.push_str(&format!("q 0 1 -1 0 {lx} {ly} cm\n"));
                bold(&mut label, 0., 0., 8., key);
                label.push_str("Q\n");
                [lx - 8., ly, lx + 2., ly + tw]
            } else {
                continue;
            };
            // Several physical pieces can coincide in this projection. Keep
            // one readable locator; the complete cut-key list remains below.
            if !labels.iter().any(|(b, _)| {
                bounds[0] < b[2] && bounds[2] > b[0] && bounds[1] < b[3] && bounds[3] > b[1]
            }) {
                labels.push((bounds, label));
            }
        }
    }
    for (_, label) in labels {
        c.push_str(&label);
    }
}
fn friendly(g: &GroupedBuildPart<'_>) -> String {
    match g.part.role.as_str() {
        "finish-panel" if g.sources.iter().all(|p| !p.id.ends_with("/finish-back")) => {
            "Cabinet side coverings".into()
        }
        "finish-panel" => "Cabinet back covering".into(),
        "kick-finish-panel"
            if g.sources
                .iter()
                .all(|p| p.id.ends_with("/finish-left") || p.id.ends_with("/finish-right")) =>
        {
            "Kick-base side returns".into()
        }
        "kick-finish-panel" => "Kick-base front / back coverings".into(),
        "brace" if g.names.iter().all(|s| s.starts_with("top-")) => {
            "Top front & back braces".into()
        }
        "platform" if g.names.iter().all(|s| s.contains("cross")) => "Toe-kick crosspieces".into(),
        "platform" => "Toe-kick ends".into(),
        "case-back" => "Cabinet back".into(),
        "case-bottom" => "Cabinet bottom".into(),
        "case-side" => "Cabinet sides".into(),
        "drawer-box-end" | "drawer-back" | "drawer-front" => "Drawer box ends".into(),
        "drawer-side" => "Drawer sides".into(),
        "front-spacer" => "Pull spacer".into(),
        "front-panel" => "Front panels".into(),
        _ => g.label(),
    }
}

fn is_finish(p: &Part) -> bool {
    matches!(p.role.as_str(), "finish-panel" | "kick-finish-panel")
}

/// Paper typography around the same fitted views used by native Plans. The
/// complete face keys stay together even when individual blank cards paginate.
pub(super) fn finish_assembly(writer: &mut pagination::CabinetPages<'_>, chunk: &BuildChunk<'_>) {
    let panels: Vec<_> = chunk.parts.iter().filter(|p| is_finish(p.part)).collect();
    if panels.is_empty() {
        return;
    }
    let focus: Vec<_> = panels.iter().map(|p| p.part.id.as_str()).collect();
    let keys: Vec<_> = panels
        .iter()
        .map(|p| format!("{}: {}", p.aliases.join(", "), p.part.name))
        .collect();
    let key_height: usize = keys
        .iter()
        .map(|s| shop::table_lines(s, 720., 9.).len())
        .sum();
    writer.place(chunk_name(chunk.title), 244. + key_height as f64 * 12., |c, top| {
        bold(c, 36., top - 14., 11., "Finish coverings - fitted assembly");
        text_at(c, 36., top - 30., 9., "Highlighted coverings meet at their finished edges. Dimensions = assembled size; cut blanks are listed separately.");
        for (i, view) in [View::Front, View::Top].into_iter().enumerate() {
            let scene = bp::assembly_preview_scene(chunk, view, &focus);
            scene_in(c, &scene, [36. + i as f64 * 370., top - 40., 350., 190.]);
        }
        let mut y = top - 238.;
        for key in &keys {
            y = lines(c, 36., y, 720., 9., key);
        }
    });
}
pub(super) fn tile(
    c: &mut String,
    g: &GroupedBuildPart<'_>,
    whole: &BuildChunk<'_>,
    index: &CutIndex,
    aliases: &AliasMap,
    materials: &MaterialLegend,
    position: (f64, f64),
) {
    let (x, top) = position;
    let p = g.part;
    c.push_str(&format!(
        "0.90 0.93 0.85 rg {x} {} 350 25 re f\n",
        top - 25.
    ));
    bold(
        c,
        x + 9.,
        top - 17.,
        11.,
        &bounded_heading(&friendly(g), 11., 330.),
    );
    lines(
        c,
        x + 9.,
        top - 42.,
        330.,
        10.,
        &format!("Cut {} | {}", g.aliases.len(), materials.name(p)),
    );
    let top = top - material_extra(g, materials);
    let held = g.sources.iter().any(|p| {
        index.instances(p).iter().any(|(n, s)| {
            *s == CutDisposition::Held
                && aliases
                    .part(&p.id, *n)
                    .is_some_and(|a| g.aliases.iter().any(|b| a == b))
        })
    });
    if held {
        bold(c, x + 9., top - 58., 9., "DO NOT CUT - held");
    }
    let scale = (145. / p.length.inches().max(0.01)).min(60. / p.width.inches().max(0.01));
    let w = p.length.inches() * scale;
    let h = p.width.inches() * scale;
    let px = x + 38. + (145. - w) / 2.;
    let py = top - 125. + (60. - h) / 2.;
    c.push_str(&format!(
        "0.96 0.95 0.91 rg 0.2 0.2 0.2 RG 0.7 w {px} {py} {w} {h} re B\n"
    ));
    frame::horizontal(c, px, px + w, py - 14., &measure(p.length));
    frame::vertical(c, px - 15., py, py + h, &measure(p.width), false);
    let focus: Vec<_> = g.sources.iter().map(|p| p.id.as_str()).collect();
    let projection = if is_finish(p) {
        let scene = bp::assembly_preview_scene(whole, View::Front, &focus);
        scene_in(c, &scene, [x + 210., top - 64., 130., 80.]);
        View::Front
    } else {
        let (_, projection) = position_scene(whole, &focus);
        let parts: Vec<_> = whole.parts.iter().map(|p| p.part).collect();
        view(
            c,
            &parts,
            &focus,
            aliases,
            projection,
            [x + 220., top - 64., 110., 64.],
        );
        projection
    };
    text_at(
        c,
        x + 220.,
        top - 145.,
        8.,
        &format!("{} view", projection.label()),
    );
    let mut y = top - 163.;
    y = lines(c, x + 9., y, 330., 9., &g.aliases.join(", "));
    if is_finish(p) {
        for caption in [
            format!("Cut blank {} x {}", measure(p.width), measure(p.length)),
            format!(
                "Trim to {} x {}",
                measure(p.finished_width),
                measure(p.finished_length)
            ),
            crate::workshop::grain_label(p.grain, p.allow_rotation).into(),
        ] {
            y = lines(c, x + 9., y - 3., 330., 9., &caption);
        }
    } else if p.width != p.finished_width || p.length != p.finished_length {
        y = lines(
            c,
            x + 9.,
            y - 3.,
            330.,
            9.,
            &format!(
                "Finish: {} x {}",
                measure(p.finished_width),
                measure(p.finished_length)
            ),
        );
    }
    if p.thickness != p.assembled_thickness() {
        lines(
            c,
            x + 9.,
            y - 3.,
            330.,
            9.,
            &format!("Plane to {}", measure(p.assembled_thickness())),
        );
    }
}
fn material_extra(g: &GroupedBuildPart<'_>, materials: &MaterialLegend) -> f64 {
    (shop::table_lines(
        &format!("Cut {} | {}", g.aliases.len(), materials.name(g.part)),
        330.,
        10.,
    )
    .len()
    .saturating_sub(1)) as f64
        * 13.
}
pub(super) fn tile_height(g: &GroupedBuildPart<'_>, materials: &MaterialLegend) -> f64 {
    164. + shop::table_lines(&g.aliases.join(", "), 330., 9.).len() as f64 * 12.
        + material_extra(g, materials)
        + if is_finish(g.part) {
            48.
        } else if g.part.width != g.part.finished_width || g.part.length != g.part.finished_length {
            24.
        } else {
            0.
        }
        + if g.part.thickness != g.part.assembled_thickness() {
            24.
        } else {
            0.
        }
}
pub(super) fn braces(
    c: &mut String,
    groups: &[GroupedBuildPart<'_>],
    whole: &BuildChunk<'_>,
    aliases: &AliasMap,
    materials: &MaterialLegend,
    top: f64,
) {
    let g = &groups[0];
    let p = g.part;
    bold(
        c,
        36.,
        top - 15.,
        12.,
        "Braces - matching blanks, different positions",
    );
    text_at(
        c,
        36.,
        top - 33.,
        10.,
        &format!(
            "Cut {} | {}",
            groups.iter().map(|g| g.aliases.len()).sum::<usize>(),
            materials.name(p)
        ),
    );
    let scale = (165. / p.width.inches().max(0.01)).min(85. / p.length.inches().max(0.01));
    let w = p.width.inches() * scale;
    let h = p.length.inches() * scale;
    let x = 75.;
    let y = top - 157.;
    c.push_str(&format!(
        "0.90 0.93 0.85 rg 0.2 0.2 0.2 RG 0.7 w {x} {y} {w} {h} re B\n"
    ));
    frame::horizontal(c, x, x + w, y - 15., &measure(p.width));
    frame::vertical(c, x - 15., y, y + h, &measure(p.length), false);
    for (i, (view_kind, title, needle)) in [
        (View::Top, "Top front / top back", "brace-top-"),
        (View::Front, "Rear upper / rear lower", "brace-rear-"),
    ]
    .iter()
    .enumerate()
    {
        let focus: Vec<_> = groups
            .iter()
            .flat_map(|g| &g.sources)
            .filter(|p| {
                p.id.rsplit('/')
                    .next()
                    .is_some_and(|s| s.starts_with(needle))
            })
            .map(|p| p.id.as_str())
            .collect();
        let parts: Vec<_> = whole
            .parts
            .iter()
            .filter(|p| p.part.role == "case-side" || focus.contains(&p.part.id.as_str()))
            .map(|p| p.part)
            .collect();
        let x = 320. + i as f64 * 220.;
        bold(c, x, top - 15., 11., title);
        view(
            c,
            &parts,
            &focus,
            aliases,
            *view_kind,
            [x, top - 35., 170., 135.],
        );
        let mut y = top - 187.;
        for p in groups
            .iter()
            .flat_map(|g| &g.sources)
            .filter(|p| focus.contains(&p.id.as_str()))
        {
            for n in 1..=p.quantity {
                if let Some(key) = aliases.part(&p.id, n) {
                    y = lines(c, x, y, 200., 9., key);
                }
            }
        }
    }
    let mut notes = BTreeSet::new();
    for g in groups {
        for p in &g.sources {
            for m in &p.machining {
                if m.kind == "groove" {
                    notes.insert(format!(
                        "{}: groove {} wide x {} deep; {} face; offset {} / {}",
                        aliases.part(&p.id, 1).unwrap_or(""),
                        measure(m.width.min(m.length)),
                        measure(m.depth),
                        m.face,
                        measure(m.x),
                        measure(m.y)
                    ));
                }
            }
        }
    }
    let mut y = top - 226.;
    for note in notes {
        y = lines(c, 36., y, 720., 9., &note);
    }
}
