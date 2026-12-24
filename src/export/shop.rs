//! Bench-readable pages and grouped, exact-value schedules.
use super::*;
use crate::build_packet::{AliasMap, BuildPacket, MeasurementKind, format_measurement};
use crate::measure::Length;
use crate::workshop::{self, WorkshopSummary};

fn bold_at(c: &mut String, x: f64, y: f64, size: f64, text: &str) {
    c.push_str(&format!(
        "0.12 0.18 0.20 rg BT /F2 {size:.2} Tf {x:.2} {y:.2} Td ({}) Tj ET\n",
        pdf_escape(text)
    ));
}
fn flow_text(c: &mut String, x: f64, y: f64, size: f64, text: &str, columns: usize) -> f64 {
    let leading = size + 2.;
    let mut next_y = y;
    for line in wrap(&plain(text), columns.max(1)) {
        text_at(c, x, next_y, size, &line);
        next_y -= leading;
    }
    next_y
}
// Conservative Helvetica widths keep wide names inside their cells without shrinking type.
fn glyph_width(c: char) -> f64 {
    match c {
        'W' | 'M' | '%' => 0.95,
        '@' => 1.02,
        'A'..='Z' | 'm' | 'w' => 0.85,
        'i' | 'l' | '!' | '|' | '\'' | '`' => 0.30,
        'f' | 'r' | 't' | 'j' => 0.40,
        '0'..='9' => 0.56,
        ' ' => 0.28,
        '&' => 0.75,
        _ => 0.60,
    }
}
pub(super) fn table_lines(text: &str, width: f64, size: f64) -> Vec<String> {
    let text = plain(text);
    let mut result = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        let mut used = 0.;
        for word in paragraph.split_whitespace() {
            let word_width = word.chars().map(glyph_width).sum::<f64>() * size;
            if !line.is_empty() && used + size * 0.28 + word_width > width {
                result.push(std::mem::take(&mut line));
                used = 0.;
            }
            if !line.is_empty() {
                line.push(' ');
                used += size * 0.28;
            }
            for c in word.chars() {
                let advance = glyph_width(c) * size;
                if !line.is_empty() && used + advance > width {
                    result.push(std::mem::take(&mut line));
                    used = 0.;
                }
                line.push(c);
                used += advance;
            }
        }
        if !line.is_empty() {
            result.push(line);
        }
    }
    result
}

pub(super) struct Writer<'a> {
    p: &'a Project,
    pages: &'a mut Vec<String>,
    title: String,
    content: String,
    y: f64,
    continuation: usize,
    context: String,
}
impl<'a> Writer<'a> {
    pub(super) fn new(p: &'a Project, title: &str, pages: &'a mut Vec<String>) -> Self {
        Self {
            p,
            pages,
            title: title.into(),
            content: page(p, title),
            y: 522.,
            continuation: 0,
            context: String::new(),
        }
    }
    fn next(&mut self) {
        self.pages.push(std::mem::take(&mut self.content));
        self.continuation += 1;
        self.content = page(
            self.p,
            &format!("{} - continued {}", self.title, self.continuation),
        );
        self.y = 522.;
        if !self.context.is_empty() {
            let lines = wrap(&plain(&self.context), 112);
            for (index, line) in lines.iter().take(2).enumerate() {
                let text = if index == 1 && lines.len() > 2 {
                    format!("{}... (full name in CSV)", &line[..line.len().min(83)])
                } else {
                    line.clone()
                };
                bold_at(&mut self.content, 36., self.y, 10., &text);
                self.y -= 14.;
            }
            self.y -= 7.;
        }
    }
    fn ensure(&mut self, height: f64) -> bool {
        if self.y - height < 42. {
            self.next();
            true
        } else {
            false
        }
    }
    pub(super) fn paragraph(&mut self, text: &str) {
        for line in wrap(&plain(text), 116) {
            self.ensure(15.);
            text_at(&mut self.content, 36., self.y, 10., &line);
            self.y -= 14.;
        }
        self.y -= 7.;
    }
    pub(super) fn section(&mut self, title: &str) {
        let lines = wrap(&plain(title), 88);
        self.ensure(65.);
        self.y -= 5.;
        for line in lines {
            self.ensure(20.);
            bold_at(&mut self.content, 36., self.y, 13., &line);
            self.y -= 16.;
        }
        self.y -= 6.;
    }
    fn table_header(&mut self, headers: &[&str], widths: &[f64]) {
        self.content.push_str(&format!(
            "0.91 0.94 0.93 rg 36 {:.2} 720 23 re f\n",
            self.y - 17.
        ));
        let mut x = 36.;
        for (header, width) in headers.iter().zip(widths) {
            bold_at(&mut self.content, x + 5., self.y - 9., 9., header);
            x += width;
        }
        self.y -= 29.;
    }
    pub(super) fn table(&mut self, headers: &[&str], widths: &[f64], rows: Vec<Vec<String>>) {
        self.ensure(65.);
        self.table_header(headers, widths);
        for row in rows {
            let cells: Vec<_> = row
                .iter()
                .zip(widths)
                .map(|(text, width)| table_lines(text, width - 12., 9.))
                .collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1);
            if height as f64 * 12. + 6. <= 410. && self.ensure(height as f64 * 12. + 6.) {
                self.table_header(headers, widths);
            }
            let mut offset = 0;
            while offset < height {
                if self.y < 68. {
                    self.next();
                    self.table_header(headers, widths);
                }
                let take = ((self.y - 46.) / 12.).floor().max(1.) as usize;
                let take = take.min(height - offset);
                let mut x = 36.;
                for (cell, width) in cells.iter().zip(widths) {
                    for (line, text) in cell.iter().skip(offset).take(take).enumerate() {
                        text_at(
                            &mut self.content,
                            x + 5.,
                            self.y - line as f64 * 12.,
                            9.,
                            text,
                        );
                    }
                    x += width;
                }
                self.y -= take as f64 * 12. + 6.;
                self.content.push_str(&format!(
                    "0.78 0.82 0.81 RG 0.3 w 36 {:.2} m 756 {:.2} l S\n",
                    self.y + 9.,
                    self.y + 9.
                ));
                offset += take;
            }
        }
        self.y -= 8.;
    }
    pub(super) fn finish(self) {
        self.pages.push(self.content);
    }
}
/// Compact grouped blank schedule using whole-project physical aliases.
pub(super) fn blank_pages_with_aliases(
    p: &Project,
    s: &WorkshopSummary<'_>,
    aliases: &AliasMap,
    pages: &mut Vec<String>,
) {
    let mut w = Writer::new(p, "Cut - grouped raw blank schedule", pages);
    w.context = "Bare values are inches; mm is explicit. L = lengthwise grain; fixed = no rotation. Each key names one physical blank.".into();
    w.paragraph(&format!("{} blanks have measured-stock map placements; {} are scheduled without an exact measured-board map; {} are not released. Bare values are inches; mm is explicit. Raw dimensions are before machining. Identical blanks are batched; every physical key is listed. Grain L/W = along length/width; fixed = no rotation, turn = rotation allowed. Build rows distinguish machining variants.", s.allocated_blanks, s.schedule_only_blanks, s.unallocated_blanks));
    for group in &s.blank_groups {
        w.section(&format!(
            "{} | required thickness {}",
            group.material.name,
            format_measurement(group.thickness, MeasurementKind::Ordinary)
        ));
        let rows = group
            .batches
            .iter()
            .map(|batch| {
                let mut names = std::collections::BTreeMap::<String, Vec<String>>::new();
                for member in &batch.members {
                    let keys = (1..=member.quantity).map(|i| {
                        aliases
                            .part(&member.part.id, i)
                            .unwrap_or("unlabeled")
                            .to_string()
                    });
                    names
                        .entry(member.part.name.clone())
                        .or_default()
                        .extend(keys);
                }
                let labels = names
                    .into_iter()
                    .map(|(name, keys)| format!("{}: {}", name, keys.join(", ")))
                    .collect::<Vec<_>>()
                    .join("\n");
                let allocated: u64 = batch
                    .members
                    .iter()
                    .map(|m| m.allocated_quantity as u64)
                    .sum();
                let scheduled: u64 = batch
                    .members
                    .iter()
                    .map(|m| m.schedule_only_quantity as u64)
                    .sum();
                let raw = format!("{} x {}", measure(batch.width), measure(batch.length));
                let mut sizes = if batch.width == batch.finished_width
                    && batch.length == batch.finished_length
                {
                    format!("{} raw = finished", raw)
                } else {
                    format!(
                        "{} raw\n{} x {} finished",
                        raw,
                        measure(batch.finished_width),
                        measure(batch.finished_length)
                    )
                };
                if batch.finished_thickness != group.thickness {
                    sizes.push_str(&format!(
                        "\nPlane to T {} finished",
                        measure(batch.finished_thickness)
                    ));
                }
                vec![
                    format!("{} / {}", allocated, scheduled),
                    sizes,
                    grain_key(batch.grain, batch.allow_rotation).into(),
                    labels,
                ]
            })
            .collect();
        w.table(
            &[
                "Map / sched.",
                "Raw / finished W x L",
                "Grain",
                "Part names and physical keys",
            ],
            &[65., 170., 65., 420.],
            rows,
        );
    }

    if !s.uncut.is_empty() {
        w.section("Not released");
        w.table(
            &["Qty", "Part", "Reason"],
            &[45., 300., 375.],
            s.uncut
                .iter()
                .map(|u| {
                    vec![
                        u.quantity.to_string(),
                        format!(
                            "{}: {}",
                            u.part.name,
                            (1..=u.part.quantity)
                                .filter(|instance| !s
                                    .stock_batches
                                    .iter()
                                    .flat_map(|b| &b.plans)
                                    .flat_map(|plan| &plan.placements)
                                    .any(|placed| placed.part_id == u.part.id
                                        && placed.instance == *instance))
                                .take(u.quantity as usize)
                                .filter_map(|n| aliases.part(&u.part.id, n))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                        u.reason.clone(),
                    ]
                })
                .collect(),
        );
    }
    w.finish();
}

/// Map and instance key share each page so a builder can resolve every placed blank locally.
pub(super) fn map_pages(
    p: &Project,
    cuts: &crate::cutting::CutPlan,
    aliases: &AliasMap,
    pages: &mut Vec<String>,
) {
    for plan in cuts.sheets.iter().chain(&cuts.boards) {
        let material = p
            .material(&plan.material_id)
            .map(|m| m.name.as_str())
            .unwrap_or("Unknown material");
        let mut c = page(
            p,
            &format!("Cut map - {} / {} x {}", material, plan.width, plan.length),
        );
        text_at(
            &mut c,
            36.,
            528.,
            10.,
            &format!(
                "Stock {} x {} x {}; map {}. Grain direction follows stock length.",
                plan.width, plan.length, plan.thickness, plan.id
            ),
        );
        let area = [42., 110., 430., 400.];
        let scale =
            (area[2] / plan.width.inches().max(0.01)).min(area[3] / plan.length.inches().max(0.01));
        c.push_str(&format!(
            "0.1 0.1 0.1 RG 1 w {:.2} {:.2} {:.2} {:.2} re S\n",
            area[0],
            area[1],
            plan.width.inches() * scale,
            plan.length.inches() * scale
        ));
        let mut y = 520.;
        text_at(&mut c, 490., y, 10., "Placed blanks / instance key");
        y -= 17.;
        let mut shown_keys = 0usize;
        let mut key_full = false;
        for placement in &plan.placements {
            let id = aliases
                .part_label(&placement.part_id, placement.instance)
                .unwrap_or_else(|| "unlabeled".into());
            let (x0, y0) = (
                area[0] + placement.x.inches() * scale,
                area[1] + placement.y.inches() * scale,
            );
            let (ww, hh) = (
                placement.width.inches() * scale,
                placement.length.inches() * scale,
            );
            c.push_str(&format!(
                "0.15 0.15 0.15 RG 0.5 w {x0:.2} {y0:.2} {ww:.2} {hh:.2} re S\n"
            ));
            let short_key = aliases
                .part(&placement.part_id, placement.instance)
                .unwrap_or("?");
            if ww >= short_key.len() as f64 * 4.5 + 4. && hh >= 16. {
                text_at(&mut c, x0 + 2., y0 + hh / 2., 8., short_key);
            }
            let key_height = wrap(&plain(&id), 48).len() as f64 * 11. + 28.;
            if !key_full && y - key_height > 100. {
                y = flow_text(&mut c, 490., y, 9., &id, 48);
                text_at(
                    &mut c,
                    500.,
                    y - 1.,
                    9.,
                    &format!(
                        "{} x {} raw",
                        format_measurement(placement.width, MeasurementKind::Ordinary),
                        format_measurement(placement.length, MeasurementKind::Ordinary)
                    ),
                );
                text_at(
                    &mut c,
                    500.,
                    y - 12.,
                    9.,
                    &format!(
                        "X {}, Y {}",
                        format_measurement(placement.x, MeasurementKind::Ordinary),
                        format_measurement(placement.y, MeasurementKind::Ordinary)
                    ),
                );
                y -= 28.;
                shown_keys += 1;
            } else {
                key_full = true;
            }
        }
        for leftover in &plan.leftovers {
            let x = area[0] + leftover.x.inches() * scale;
            let y0 = area[1] + leftover.y.inches() * scale;
            let w = leftover.width.inches() * scale;
            let h = leftover.length.inches() * scale;
            c.push_str(&format!("0.38 0.38 0.38 RG 0.45 w [{:.1} {:.1}] 0 d {x:.2} {y0:.2} {w:.2} {h:.2} re S [] 0 d\n", 2., 2.));
            if w > 25. && h > 10. {
                text_at(&mut c, x + 2., y0 + h / 2., 5., "reusable offcut");
            }
        }
        flow_text(
            &mut c,
            490.,
            78.,
            9.,
            "Map origin is lower-left: X across width, Y along length. Verify physical stock before cutting.",
            48,
        );
        pages.push(c);
        if shown_keys < plan.placements.len() {
            let mut key = Writer::new(p, &format!("Cut map key - {}", plan.id), pages);
            key.context = format!(
                "Paired with map {}: {} / {} x {} x {} stock",
                plan.id, material, plan.width, plan.length, plan.thickness
            );
            key.paragraph(&key.context.clone());
            key.table(
                &["Physical key and part name", "Raw W x L / map X, Y"],
                &[450., 270.],
                plan.placements[shown_keys..]
                    .iter()
                    .map(|placement| {
                        vec![
                            aliases
                                .part_label(&placement.part_id, placement.instance)
                                .unwrap_or_else(|| "unlabeled".into()),
                            format!(
                                "{} x {}\nX {}, Y {}",
                                format_measurement(placement.width, MeasurementKind::Ordinary),
                                format_measurement(placement.length, MeasurementKind::Ordinary),
                                format_measurement(placement.x, MeasurementKind::Ordinary),
                                format_measurement(placement.y, MeasurementKind::Ordinary)
                            ),
                        ]
                    })
                    .collect(),
            );
            key.finish();
        }
    }
}

fn measure(value: Length) -> String {
    format_measurement(value, MeasurementKind::Ordinary).replace(" in", "")
}
fn grain_key(grain: Grain, rotation: bool) -> &'static str {
    match (grain, rotation) {
        (Grain::AlongLength, false) => "L; fixed",
        (Grain::Any, true) => "Any; turn",
        (Grain::Any, false) => "Any; fixed",
        (Grain::AlongLength, true) => "L; turn",
    }
}

fn shop_note(note: &str) -> String {
    if let Some((prefix, instruction)) = note.split_once(": ")
        && prefix.contains('/')
    {
        return instruction.into();
    }
    note.into()
}

/// Shared recipes are printed once; cabinet rows retain every measured operation and instance.
pub(super) fn build_pages(p: &Project, d: &Design, aliases: &AliasMap, pages: &mut Vec<String>) {
    let descriptions = MaterialDescriptions::new(p, d);
    let packet = BuildPacket::new(p, d, aliases);
    let mut notes = Vec::<String>::new();
    for part in &d.parts {
        for operation in &part.machining {
            if !operation.note.is_empty() && !notes.contains(&operation.note) {
                notes.push(operation.note.clone());
            }
        }
    }
    let mut steps = Vec::<String>::new();
    for sheet in &packet.cabinet_sheets {
        if let Some(assembly) = sheet.assembly {
            for step in assembly.steps.iter().filter(|s| !s.trim().is_empty()) {
                if !steps.contains(step) {
                    steps.push(step.clone());
                }
            }
        }
    }
    let mut method = Writer::new(p, "Build - shared method and measurement key", pages);
    method.paragraph("Match physical keys to the Cut schedule and maps. Raw W x L is before machining; finished dimensions are after machining. Grain: L = along length, W = along width; fixed = no rotation. T = actual part thickness. Dimensions marked ~ are display approximations; exact rational source dimensions remain in the technical CSV. Bare numbers are inches; mm values control metric hardware fits. Raw equals finished unless a finished size is stated.");
    method.paragraph("Follow the cabinet's ordered assembly steps. Machine from each operation's named reference face/edge: x/y are offsets from its datum; W x L x D are operation width, length and depth. The numbered recipe notes below apply wherever N1, N2, etc. appear. Make only specified operations. Confirm flagged site and hardware details before releasing affected work.");
    method.paragraph(&format!(
        "Materials: {}.",
        p.materials
            .iter()
            .enumerate()
            .map(|(i, material)| format!("M{} {}", i + 1, material.name))
            .collect::<Vec<_>>()
            .join("; ")
    ));
    method.table(
        &[
            "Step",
            "Shared calculated assembly instruction (cabinet order follows on its sheet)",
        ],
        &[45., 675.],
        steps
            .iter()
            .enumerate()
            .map(|(i, step)| vec![format!("S{}", i + 1), step.clone()])
            .collect(),
    );
    method.table(
        &["Note", "Shared machining / assembly instruction"],
        &[45., 675.],
        notes
            .iter()
            .enumerate()
            .map(|(i, note)| vec![format!("N{}", i + 1), shop_note(note)])
            .collect(),
    );
    method.finish();
    for sheet in &packet.cabinet_sheets {
        let cab = sheet.cabinet;
        let label = aliases.cabinet(&cab.id).unwrap_or("X00");
        let mut w = Writer::new(p, &format!("Build - {} {}", label, cab.name), pages);
        w.context = format!(
            "{} {} | {} / {} / face {}",
            label,
            cab.name,
            sheet.room.name,
            sheet.run.name,
            cab.row + 1
        );
        w.paragraph(&format!(
            "{} / {} / face {} | W {} x H {} x D {}",
            sheet.room.name,
            sheet.run.name,
            cab.row + 1,
            measure(cab.width),
            measure(cab.height),
            measure(cab.depth)
        ));
        let top = w.y;
        let mut scene = drawing::cabinet_scene(p, d, &cab.id, View::Front, None, false);
        scene
            .shapes
            .retain(|shape| !matches!(shape, Shape::Text { .. }));
        scene_in(&mut w.content, &scene, [42., top, 180., 75.]);
        let mut step_y = top - 5.;
        if let Some(assembly) = sheet.assembly {
            step_y = flow_text(
                &mut w.content,
                245.,
                step_y,
                9.,
                &format!(
                    "Cabinet/frame width {} | Box height {} | Depth to face-frame front {}",
                    measure(assembly.width),
                    measure(assembly.carcass_height),
                    measure(assembly.depth)
                ),
                99,
            );
            let order = assembly
                .steps
                .iter()
                .enumerate()
                .filter(|(_, s)| !s.trim().is_empty())
                .filter_map(|(stage, step)| {
                    steps
                        .iter()
                        .position(|s| s == step)
                        .map(|i| format!("{}:S{}", stage + 1, i + 1))
                })
                .collect::<Vec<_>>()
                .join(" > ");
            flow_text(
                &mut w.content,
                245.,
                step_y - 8.,
                10.,
                &format!(
                    "Assembly order: {}. Use the shared step instructions.",
                    order
                ),
                88,
            );
        }
        w.y = top - 85.;
        let mut hardware = std::collections::BTreeMap::<&str, (&HardwareUse, u32)>::new();
        for usage in &sheet.hardware {
            let entry = hardware.entry(&usage.hardware_id).or_insert((usage, 0));
            entry.1 += usage.quantity;
        }
        if !hardware.is_empty() {
            w.paragraph(&format!(
                "Hardware: {}.",
                hardware
                    .values()
                    .map(|(usage, quantity)| format!(
                        "{} x{}{}",
                        p.hardware
                            .iter()
                            .find(|h| h.id == usage.hardware_id)
                            .map(|h| h.name.as_str())
                            .unwrap_or("Selected hardware"),
                        quantity,
                        if sheet
                            .hardware
                            .iter()
                            .any(|h| h.hardware_id == usage.hardware_id && !h.ready)
                        {
                            " (provisional; see checks)"
                        } else {
                            ""
                        }
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        for (usage, _) in hardware.values() {
            let selected = p.hardware.iter().find(|h| h.id == usage.hardware_id);
            if let Some(profile) = selected.and_then(|h| h.slide.as_ref()) {
                let metric = |v| format_measurement(v, MeasurementKind::MetricCritical);
                if profile.mount == SlideMount::SideMount {
                    let allowance = profile
                        .outside_width_deduction
                        .map(|v| format_measurement(v, MeasurementKind::Ordinary))
                        .unwrap_or_else(|| "unspecified".into());
                    w.paragraph(&format!("Side-mount slide: outside-width allowance {} from clear opening; inside box subtracts twice actual side thickness. Member length {}. No undermount notches or hook bores. Confirm backing, depth margin, front setback and fixing details before fabrication.", allowance, format_measurement(profile.drawer_length, MeasurementKind::Ordinary)));
                } else {
                    w.paragraph(&format!("Slide: inside-width deduction {}; drawer length {}; minimum depth {}; side thickness {} to {}; rear notch {} x {}; hook bore diameter {} / depth {}. Use the selected maker template.", metric(profile.inside_width_deduction), metric(profile.drawer_length), metric(profile.minimum_depth), metric(profile.min_side_thickness), metric(profile.max_side_thickness), metric(profile.notch_width), metric(profile.notch_height), metric(profile.hook_diameter), metric(profile.hook_depth)));
                }
            }
            if let Some(profile) = selected.and_then(|h| h.hinge.as_ref()) {
                let metric = |v| format_measurement(v, MeasurementKind::MetricCritical);
                let prefix = if usage.ready {
                    "Hinge"
                } else {
                    "Hinge reference only - not released for this cabinet"
                };
                w.paragraph(&format!("{prefix}: overlay {}; cup diameter {} / depth {}; cup center from edge {}; screw spacing {} / offset {}; opening {} degrees.", measure(profile.overlay), metric(profile.cup_diameter), metric(profile.cup_depth), metric(profile.cup_center_from_edge), metric(profile.screw_spacing), metric(profile.screw_offset), profile.opening_degrees));
            }
        }
        if !sheet.openings.is_empty() {
            w.table(
                &[
                    "Opening / full piece labels",
                    "Clear W x H / visible front W x H",
                    "Drawer inside / outside W / box H",
                ],
                &[280., 235., 205.],
                sheet
                    .openings
                    .iter()
                    .enumerate()
                    .map(|(i, opening)| {
                        let keys = d
                            .parts
                            .iter()
                            .filter(|part| {
                                part.cabinet_id == cab.id
                                    && part
                                        .id
                                        .split('/')
                                        .any(|component| component == opening.front_id)
                            })
                            .flat_map(|part| {
                                (1..=part.quantity.max(1)).filter_map(|n| aliases.part(&part.id, n))
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let metric = |v: Option<Length>| {
                            v.map(|v| format_measurement(v, MeasurementKind::MetricCritical))
                                .unwrap_or_else(|| "n/a".into())
                        };
                        vec![
                            format!("{}: {}", i + 1, keys),
                            format!(
                                "{} x {} clear\n{} x {} front",
                                measure(opening.width),
                                measure(opening.height),
                                measure(opening.front_width),
                                measure(opening.front_height)
                            ),
                            format!(
                                "{} / {} / {}",
                                metric(opening.drawer_inside_width),
                                metric(opening.drawer_outside_width),
                                metric(opening.drawer_box_height)
                            ),
                        ]
                    })
                    .collect(),
            );
        }
        w.paragraph(&format!("Full piece labels below include {}-. Material M keys, grain, machining N notes and assembly S steps use the shared guide. Sizes are raw = finished unless stated; T = thickness.", label));
        let mut part_rows = Vec::new();
        for chunk in &sheet.chunks {
            let rows: Vec<_> = chunk
                .grouped_parts()
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    let part = item.part;
                    let mut members = std::collections::BTreeMap::<String, Vec<String>>::new();
                    for source in &item.sources {
                        members
                            .entry(
                                source
                                    .name
                                    .replace("independent kick plate ", "")
                                    .replace("drawer front ", "front "),
                            )
                            .or_default()
                            .extend(
                                (1..=source.quantity.max(1))
                                    .filter_map(|n| aliases.part(&source.id, n).map(str::to_owned)),
                            );
                    }
                    let members = members
                        .into_iter()
                        .map(|(name, keys)| format!("{}: {}", name, keys.join(", ")))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let members = if index == 0 {
                        format!("{}\n{}", chunk.title.to_uppercase(), members)
                    } else {
                        members
                    };
                    let description = descriptions.get(part);
                    let material = p
                        .materials
                        .iter()
                        .position(|m| m.id == part.material_id)
                        .map(|i| format!("M{} {}", i + 1, description.compact))
                        .unwrap_or_else(|| description.compact.clone());
                    let mut dimensions = format!(
                        "{}; T {}; {}\n{} x {}",
                        material,
                        description.actual,
                        grain_key(part.grain, part.allow_rotation),
                        measure(part.width),
                        measure(part.length)
                    );
                    if !part.ready {
                        dimensions.push_str("\nHELD - illustrative; do not machine");
                    }
                    if part.width != part.finished_width || part.length != part.finished_length {
                        dimensions.push_str(&format!(
                            " raw\n{} x {} finished",
                            measure(part.finished_width),
                            measure(part.finished_length)
                        ));
                    }
                    if part.finished_thickness.is_some() {
                        dimensions
                            .push_str(&format!("\nPlane to T {} finished", description.finished));
                    }
                    let machining = part
                        .machining
                        .iter()
                        .map(|m| {
                            let note = notes
                                .iter()
                                .position(|note| note == &m.note)
                                .map(|n| format!(" [N{}]", n + 1))
                                .unwrap_or_default();
                            format!("{}{}", crate::build_packet::format_machining(part, m), note)
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    vec![
                        members,
                        dimensions,
                        description.hold_reason(&if machining.is_empty() {
                            "No machining specified".into()
                        } else {
                            machining
                        }),
                    ]
                })
                .collect();
            part_rows.extend(rows);
        }
        w.table(
            &[
                "Chunk / part / physical keys",
                "Material; T; grain / W x L",
                "Machining: reference face; x/y; W x L x D",
            ],
            &[190., 160., 370.],
            part_rows,
        );
        let mut checks = std::collections::BTreeMap::<String, Vec<String>>::new();
        for check in &sheet.local_checks {
            if let Some((context, message)) = check.rsplit_once(": ") {
                checks
                    .entry(message.into())
                    .or_default()
                    .push(context.replace(&format!("{} ", cab.name), ""));
            } else {
                checks.entry(check.clone()).or_default();
            }
        }
        for (message, contexts) in checks {
            w.paragraph(&format!(
                "LOCAL CHECK - {}{}{}",
                contexts.join("; "),
                if contexts.is_empty() { "" } else { ": " },
                message
            ));
        }
        // Keep drawings together with their cabinet dimensions, rather than spending a mostly blank page per detail.
        w.ensure(175.);
        w.section("Joint and drawer details");
        let top = w.y;
        for (index, (title, selector)) in [
            ("Bottom rabbet", "rabbet"),
            ("Back groove", "groove"),
            ("Drawer detail", "drawer"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 36. + index as f64 * 240.;
            bold_at(&mut w.content, x + 4., top, 10., title);
            let found = sheet
                .chunks
                .iter()
                .flat_map(|chunk| &chunk.parts)
                .find_map(|item| {
                    let part = item.part;
                    match selector {
                        "rabbet" | "groove"
                            if part.role.to_ascii_lowercase().contains("case-side") =>
                        {
                            part.machining
                                .iter()
                                .find(|m| m.kind.to_ascii_lowercase().contains(selector))
                                .map(|m| (part, Some(m)))
                        }
                        "drawer" if part.role == "drawer-side" => Some((part, None)),
                        _ => None,
                    }
                });
            if let Some((part, machining)) = found {
                if !part.ready {
                    flow_text(
                        &mut w.content,
                        x + 4.,
                        top - 20.,
                        9.,
                        "HELD - illustrative geometry only. Resolve requirements in the part schedule before machining.",
                        40,
                    );
                    continue;
                }
                text_at(
                    &mut w.content,
                    x + 4.,
                    top - 14.,
                    9.,
                    aliases.part(&part.id, 1).unwrap_or("part"),
                );
                let mut scene = machining
                    .map(|m| crate::build_packet::joint_scene(part, m))
                    .unwrap_or_else(|| crate::build_packet::drawer_joint_scene(part));
                scene
                    .shapes
                    .retain(|shape| !matches!(shape, Shape::Text { .. }));
                scene.width = 220.;
                scene.height = 130.;
                scene_in(&mut w.content, &scene, [x + 4., top - 22., 228., 80.]);
                let dimensions = if let Some(m) = machining {
                    format!(
                        "T {}; cut depth {}\n{} edge offset {}; cut {}\nRuns {} along part; inside face",
                        measure(part.thickness),
                        measure(m.depth),
                        if selector == "rabbet" {
                            "Bottom"
                        } else {
                            "Rear"
                        },
                        measure(if selector == "rabbet" { m.y } else { m.x }),
                        measure(if selector == "rabbet" {
                            m.length
                        } else {
                            m.width
                        }),
                        measure(if selector == "rabbet" {
                            m.width
                        } else {
                            m.length
                        })
                    )
                } else if let Some(groove) = part.machining.iter().find(|m| m.kind == "groove") {
                    format!(
                        "Side T {}; groove W {} / depth {}\nBottom edge offset {}; runs {}\nInside face; see box and hook datums above",
                        measure(part.thickness),
                        measure(groove.width),
                        measure(groove.depth),
                        measure(groove.x),
                        measure(groove.length)
                    )
                } else {
                    "No groove specified".into()
                };
                flow_text(&mut w.content, x + 4., top - 112., 9., &dimensions, 44);
            } else {
                text_at(&mut w.content, x + 4., top - 20., 9., "Not applicable");
            }
        }
        w.y = top - 160.;
        w.finish();
    }
}
pub(super) fn csv_summaries(
    p: &Project,
    descriptions: &MaterialDescriptions,
    s: &WorkshopSummary<'_>,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut rows = vec![];
    for (kind, description, pieces, existing, new_bf, owned_bf, reserve) in [
        (
            "total_sheet_goods",
            "Total physical sheets to buy",
            s.total_new_sheets,
            s.total_existing_sheets,
            0.,
            0.,
            0.,
        ),
        (
            "total_hardwood",
            "New purchased boards and separately estimated reserve",
            s.total_new_boards,
            s.hardwood.iter().map(|g| g.existing_pieces).sum(),
            s.new_hardwood_board_feet,
            s.existing_hardwood_board_feet,
            s.reserve_board_feet,
        ),
    ] {
        let mut row = vec![String::new(); 17];
        row[0] = kind.into();
        row[7] = description.into();
        row[8] = pieces.to_string();
        row[10] = existing.to_string();
        row[13] = new_bf.to_string();
        row[14] = owned_bf.to_string();
        row[15] = reserve.to_string();
        row[16] = "physical pieces".into();
        rows.push(row);
    }
    for (kind, groups) in [("sheet_goods", &s.sheet_goods), ("lumber", &s.hardwood)] {
        for group in groups {
            for buy in &group.purchases {
                let bf = if group.material.kind == MaterialKind::Hardwood {
                    group.width.inches() * group.length.inches() * group.thickness.inches() / 144.
                } else {
                    0.
                };
                rows.push(vec![
                    kind.into(),
                    group.material.id.clone(),
                    group.material.name.clone(),
                    group.thickness.to_string(),
                    group.width.to_string(),
                    group.length.to_string(),
                    buy.stock.id.clone(),
                    buy.stock.name.clone(),
                    buy.purchased_pieces.to_string(),
                    buy.allocated_new_pieces.to_string(),
                    buy.existing_pieces.to_string(),
                    buy.line.purchase_quantity.to_string(),
                    optional(buy.line.purchase_cost_cents),
                    (bf * buy.purchased_pieces as f64).to_string(),
                    (bf * buy.existing_pieces as f64).to_string(),
                    "0".into(),
                    "physical pieces".into(),
                ]);
            }
        }
    }
    for line in s.hardware.iter().chain(s.reserves.iter()) {
        rows.push(vec![
            line.kind.clone(),
            String::new(),
            line.name.clone(),
            String::new(),
            String::new(),
            String::new(),
            line.id.clone(),
            workshop::buy_label(p, line),
            String::new(),
            line.required.to_string(),
            String::new(),
            line.purchase_quantity.to_string(),
            optional(line.purchase_cost_cents),
            "0".into(),
            "0".into(),
            if line.kind == "estimated_allowance" {
                line.billed_quantity.to_string()
            } else {
                "0".into()
            },
            line.unit.clone(),
        ]);
    }
    write_csv(
        dir,
        "stock-allocation-reference.csv",
        vec![
            "section",
            "material_id",
            "material",
            "actual_thickness_in",
            "stock_width_in",
            "stock_length_in",
            "stock_or_product_id",
            "description",
            "physical_pieces_to_buy",
            "new_pieces_allocated_or_required_units",
            "owned_pieces_allocated",
            "priced_units_to_buy",
            "purchase_cost_cents",
            "new_purchase_board_feet",
            "owned_allocated_board_feet",
            "additional_estimated_reserve_board_feet",
            "quantity_unit",
        ],
        rows,
        p,
        out,
    )?;
    let mut rows = vec![];
    for group in &s.blank_groups {
        for batch in &group.batches {
            for member in &batch.members {
                let part = member.part;
                let mut append_row = |status: &str, quantity: u32, maps: String, reason: String| {
                    if quantity == 0 {
                        return;
                    }
                    rows.push(vec![
                        status.into(),
                        group.material.id.clone(),
                        group.material.name.clone(),
                        group.thickness.to_string(),
                        batch.width.to_string(),
                        batch.length.to_string(),
                        batch.finished_width.to_string(),
                        batch.finished_length.to_string(),
                        quantity.to_string(),
                        workshop::grain_label(batch.grain, batch.allow_rotation).into(),
                        part.id.clone(),
                        part.name.clone(),
                        workshop::cabinet_name(p, part).into(),
                        maps,
                        reason,
                        part.assembled_thickness().to_string(),
                    ]);
                };
                append_row(
                    "allocated",
                    member.allocated_quantity,
                    member.plan_ids.join("; "),
                    String::new(),
                );
                append_row(
                    "scheduled",
                    member.schedule_only_quantity,
                    String::new(),
                    "Scheduled without exact measured-stock placement geometry".into(),
                );
            }
        }
    }
    for u in &s.uncut {
        let part = u.part;
        let description = descriptions.get(part);
        rows.push(vec![
            "unreleased".into(),
            part.material_id.clone(),
            description.full.clone(),
            description.actual.clone(),
            part.width.to_string(),
            part.length.to_string(),
            part.finished_width.to_string(),
            part.finished_length.to_string(),
            u.quantity.to_string(),
            workshop::grain_label(part.grain, part.allow_rotation).into(),
            part.id.clone(),
            part.name.clone(),
            workshop::cabinet_name(p, part).into(),
            String::new(),
            description.hold_reason(&u.reason),
            description.finished.clone(),
        ]);
    }
    write_csv(
        dir,
        "cut-list-grouped.csv",
        vec![
            "status",
            "material_id",
            "material",
            "actual_thickness_in",
            "raw_width_in",
            "raw_length_in",
            "finished_width_in",
            "finished_length_in",
            "quantity",
            "grain_and_rotation",
            "part_id",
            "part_name",
            "cabinet",
            "cutting_maps",
            "reason_not_released",
            "finished_thickness_in",
        ],
        rows,
        p,
        out,
    )
}

pub(super) fn hardwood_reference(p: &Project, s: &WorkshopSummary<'_>, pages: &mut Vec<String>) {
    if s.hardwood_usage.is_empty() {
        return;
    }
    let mut w = Writer::new(
        p,
        "Hardwood volume reference - purchasing and milling",
        pages,
    );
    w.paragraph("Board feet use cubic inches divided by 144. Finished demand uses finished part sizes; rough blank demand uses raw W x L and rough stock thickness. New selected boards enter the cutting maps; purchased boards can include package spares. Owned boards and extra estimated reserve are separate. This reference does not release excluded work.");
    w.paragraph("Lumber maps use rough stock thickness. Mill to the schedule's required part thickness and follow each part's machining notes before assembly.");
    w.table(
        &[
            "Material",
            "Finished BF",
            "Rough BF",
            "New selected BF",
            "Owned BF",
            "New bought BF",
            "Extra reserve BF",
        ],
        &[190., 75., 75., 100., 80., 100., 100.],
        s.hardwood_usage
            .iter()
            .map(|u| {
                vec![
                    u.material.name.clone(),
                    format!("{:.3}", u.demand.finished_board_feet),
                    format!("{:.3}", u.demand.rough_required_board_feet),
                    format!("{:.3}", u.new_selected_board_feet),
                    format!("{:.3}", u.existing_board_feet),
                    format!("{:.3}", u.new_purchased_board_feet),
                    format!("{:.3}", u.reserve_board_feet),
                ]
            })
            .collect(),
    );
    w.finish();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_map_draws_every_placement_after_its_key_column_fills() {
        use crate::cutting::{CutPlan, Placement, StockPlan};
        let project = crate::defaults::demo_project();
        let mut design = crate::application::calculate_safely(&project);
        design.parts.truncate(1);
        design.parts[0].quantity = 40;
        let aliases = AliasMap::new(&project, &design);
        let part = &design.parts[0];
        let placements = (0..40)
            .map(|i| Placement {
                part_id: part.id.clone(),
                instance: i + 1,
                x: Length::inch(i64::from(i % 8) * 6, 1),
                y: Length::inch(i64::from(i / 8) * 8, 1),
                width: Length::inch(6, 1),
                length: Length::inch(8, 1),
                rotated: false,
            })
            .collect();
        let cuts = CutPlan {
            project_id: project.id.clone(),
            revision: project.revision,
            sheets: vec![StockPlan {
                id: "dense-map".into(),
                stock_id: "stock".into(),
                material_id: part.material_id.clone(),
                width: Length::inch(48, 1),
                length: Length::inch(96, 1),
                thickness: part.thickness,
                existing: false,
                placements,
                cuts: vec![],
                leftovers: vec![],
                waste_area: 0.,
            }],
            boards: vec![],
            schedule_only: vec![],
            exclusions: vec![],
            issues: vec![],
        };
        let mut pages = vec![];
        map_pages(&project, &cuts, &aliases, &mut pages);
        assert!(pages.len() > 1, "Dense map needs paired key pages");
        assert_eq!(
            pages[0].matches(" re S\n").count(),
            41,
            "All forty placement rectangles plus the stock border must be drawn"
        );
        let text = pages.concat();
        for (_, _, alias) in aliases.part_rows() {
            assert!(text.contains(alias), "Missing physical key {alias}");
        }
    }
}
