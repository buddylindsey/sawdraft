//! One visual divider per wall/island, using the existing scoped elevation scene.
use super::*;

pub(super) fn page_for(
    shown: &Project,
    p: &Project,
    d: &Design,
    room: &Room,
    run: &Run,
    aliases: &AliasMap,
) -> String {
    let island = run.kind == RunKind::Island;
    let mut c = page(
        shown,
        &format!(
            "{} layout - {} / {}",
            if island { "Island" } else { "Wall" },
            room.name,
            run.name
        ),
    );
    bold(
        &mut c,
        36.,
        522.,
        12.,
        &format!(
            "{} {} | {} wide | {} ceiling",
            run.cabinets.len(),
            if run.cabinets.len() == 1 {
                "cabinet"
            } else {
                "cabinets"
            },
            measure(run.length),
            measure(run.effective_ceiling(room.ceiling))
        ),
    );
    text_at(
        &mut c,
        36.,
        503.,
        10.,
        "Match these cabinet labels to the build pages that follow.",
    );
    if island {
        for face in 0..=1 {
            let x = 36. + face as f64 * 370.;
            bold(
                &mut c,
                x,
                477.,
                12.,
                if face == 0 { "Front face" } else { "Back face" },
            );
            elevation(&mut c, p, d, run, face, aliases, [x, 459., 350., 335.]);
        }
    } else {
        elevation(&mut c, p, d, run, 0, aliases, [36., 482., 720., 358.]);
    }
    let keys = run
        .cabinets
        .iter()
        .filter_map(|cab| aliases.cabinet(&cab.id))
        .collect::<Vec<_>>()
        .join(", ");
    c.push_str("0.90 0.93 0.85 rg 36 55 720 60 re f\n");
    bold(&mut c, 46., 98., 11., "Build pages in this section");
    lines(&mut c, 46., 82., 700., 10., &keys);
    text_at(
        &mut c,
        36.,
        36.,
        9.,
        "Layout reference only. Cut sizes and unresolved build checks are on the following cabinet pages.",
    );
    c
}
fn elevation(
    c: &mut String,
    p: &Project,
    d: &Design,
    run: &Run,
    face: u8,
    aliases: &AliasMap,
    area: [f64; 4],
) {
    let mut scene = drawing::elevation_scene(p, d, &run.id, face, None, false);
    // Preview geometry without editing gaps, dimension captions or a second title.
    scene.shapes.retain(|shape| match shape {
        Shape::Text {
            measurement: Some(_),
            ..
        } => false,
        Shape::Text { y, .. } if *y == 3. => false,
        Shape::Rect { id: Some(id), .. } if id.starts_with("gap:") => false,
        _ => true,
    });
    scene_in(c, &scene, area);
    let [left, top, width, height] = area;
    let scale = (width / scene.width.max(1.)).min(height / scene.height.max(1.));
    let ox = left + (width - scene.width * scale) / 2.;
    for cabinet in run.cabinets.iter().filter(|cab| cab.row == face) {
        let Some(key) = aliases.cabinet(&cabinet.id) else {
            continue;
        };
        // Find the cabinet envelope in the shared scene rather than reproducing
        // installed-height, toe-kick or stacked-box positioning rules here.
        let Some((x, y, w, h)) = scene.shapes.iter().find_map(|shape| match shape {
            Shape::Rect {
                id: Some(id),
                x,
                y,
                w,
                h,
                ..
            } if *id == cabinet.id => Some((*x, *y, *w, *h)),
            _ => None,
        }) else {
            continue;
        };
        let px = ox + (x + w / 2.) * scale;
        let py = top - (y + h / 2.) * scale;
        let label_width = key.chars().map(|ch| heading_advance(ch, 10.)).sum::<f64>() + 8.;
        c.push_str(&format!(
            "0.99 0.98 0.95 rg 0.15 0.15 0.15 RG 0.5 w {} {} {label_width} 18 re B\n",
            px - label_width / 2.,
            py - 9.
        ));
        bold(c, px - label_width / 2. + 4., py - 3.5, 10., key);
    }
}
