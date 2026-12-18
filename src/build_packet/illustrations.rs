//! Shared shop drawings: raw blanks and labeled, calculated assembly locations.
use super::*;
use crate::{
    cutting::CutPlan,
    drawing::{Scene, Shape},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutDisposition {
    Mapped,
    ScheduleOnly,
    Held,
}
impl CutDisposition {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mapped => "On cut map",
            Self::ScheduleOnly => "Bulk hardwood - select suitable board",
            Self::Held => "HOLD - resolve before cutting",
        }
    }
}
/// Match physical instances to allocation, then reserve unmapped instances for bulk
/// schedules. All remaining instances are held; never imply that an excluded unit fits.
#[derive(Clone, Debug, Default)]
pub struct CutIndex {
    mapped: BTreeMap<String, BTreeSet<u32>>,
    scheduled: BTreeMap<String, u32>,
}
impl CutIndex {
    pub fn new(cuts: &CutPlan) -> Self {
        let mut index = Self::default();
        for item in cuts
            .sheets
            .iter()
            .chain(&cuts.boards)
            .flat_map(|s| &s.placements)
        {
            index
                .mapped
                .entry(item.part_id.clone())
                .or_default()
                .insert(item.instance);
        }
        for item in &cuts.schedule_only {
            *index.scheduled.entry(item.part_id.clone()).or_default() += item.quantity;
        }
        index
    }
    pub fn instances(&self, part: &Part) -> Vec<(u32, CutDisposition)> {
        let mut scheduled = self.scheduled.get(&part.id).copied().unwrap_or(0);
        (1..=part.quantity)
            .map(|n| {
                let status = if !part.ready {
                    CutDisposition::Held
                } else if self.mapped.get(&part.id).is_some_and(|m| m.contains(&n)) {
                    CutDisposition::Mapped
                } else if scheduled > 0 {
                    scheduled -= 1;
                    CutDisposition::ScheduleOnly
                } else {
                    CutDisposition::Held
                };
                (n, status)
            })
            .collect()
    }
}
pub fn cut_instances(part: &Part, cuts: &CutPlan) -> Vec<(u32, CutDisposition)> {
    CutIndex::new(cuts).instances(part)
}

/// A cut rectangle, not a finished-face machining diagram. Text uses exact shop
/// formatting; this scene never rounds the calculated part to a different cut size.
pub fn blank_scene(part: &Part) -> Scene {
    blank_scene_in_units(part, crate::measure::DisplayUnits::Inches)
}

pub fn format_cut_measurement(value: Length, units: crate::measure::DisplayUnits) -> String {
    super::format_fabrication_measurement(value, units, MeasurementKind::Ordinary)
}

pub fn blank_scene_in_units(part: &Part, units: crate::measure::DisplayUnits) -> Scene {
    let mut scene = Scene::new(240., 136.);
    let w = part.width.inches().max(0.01);
    let l = part.length.inches().max(0.01);
    // Length runs horizontally, matching the grain arrow and a board on the bench.
    let scale = (164. / l).min(58. / w);
    let rw = l * scale;
    let rh = w * scale;
    let x = 32. + (164. - rw) / 2.;
    let y = 34. + (58. - rh) / 2.;
    scene.rect(
        x,
        y,
        rw,
        rh,
        part.name.clone(),
        Some(part.id.clone()),
        "#eee5d5",
    );
    scene.line(x, y + rh + 7., x + rw, y + rh + 7.);
    scene.line(x, y + rh + 4., x, y + rh + 10.);
    scene.line(x + rw, y + rh + 4., x + rw, y + rh + 10.);
    scene.text(
        20.,
        112.,
        format!("L {}", format_cut_measurement(part.length, units)),
        15.,
    );
    scene.text(
        5.,
        14.,
        format!("W {}", format_cut_measurement(part.width, units)),
        15.,
    );
    scene.line(x - 7., y, x - 7., y + rh);
    scene.line(x - 10., y, x - 4., y);
    scene.line(x - 10., y + rh, x - 4., y + rh);
    if part.grain == Grain::AlongLength && rw >= 25. && rh >= 10. {
        let ay = y + rh / 2.;
        let ax = x + rw * 0.2;
        let bx = x + rw * 0.8;
        scene.line(ax, ay, bx, ay);
        scene.line(bx, ay, bx - 5., ay - 3.);
        scene.line(bx, ay, bx - 5., ay + 3.);
    }
    scene
}

/// Leader labels refer to actual projected rectangles. Hidden focused members are
/// outlined over the context for identification; no exploded positions are invented.
pub fn labelled_assembly_scene(chunk: &BuildChunk<'_>, view: View, focus: &[&str]) -> Scene {
    let parts: Vec<_> = chunk.parts.iter().map(|p| p.part).collect();
    let mut scene = drawing::parts_scene(&parts, view);
    let mut targets = vec![];
    for shape in &mut scene.shapes {
        if let Shape::Rect {
            id: Some(id),
            x,
            y,
            w,
            h,
            fill,
            ..
        } = shape
        {
            *fill = "none".into();
            if focus.contains(&id.as_str()) {
                targets.push((id.clone(), [*x, *y, *w, *h]));
            }
        }
    }
    // Each source gets its own leader, preserving left/right and repeated drawers.
    targets.sort_by(|a, b| {
        (a.1[1] + a.1[3] / 2.)
            .total_cmp(&(b.1[1] + b.1[3] / 2.))
            .then(a.1[0].total_cmp(&b.1[0]))
    });
    let mut label_y = 12.;
    for (id, [x, y, w, h]) in targets {
        let item = chunk.parts.iter().find(|p| p.part.id == id).unwrap();
        scene.rect(x, y, w, h, item.part.name.clone(), Some(id), "#dce6d4");
        let mut lines = Vec::new();
        let mut line = String::new();
        for key in &item.aliases {
            if !line.is_empty() && line.len() + key.len() + 2 > 23 {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push_str(", ");
            }
            line.push_str(key);
        }
        if !line.is_empty() {
            lines.push(line);
        }
        let anchor_y = label_y + 1.;
        scene.line(x + w / 2., y + h / 2., 95., anchor_y);
        scene.line(95., anchor_y, 99., anchor_y);
        for line in lines {
            scene.text(100., label_y, line, 4.);
            label_y += 6.;
        }
        label_y += 3.;
    }
    scene.width = 158.;
    scene.height = scene.height.max(label_y + 4.);
    scene
}

/// Stable geometry and direct highlights for the everyday guide. Full keys live
/// beside the view, so changing selection cannot shrink the cabinet drawing.
pub fn assembly_preview_scene(chunk: &BuildChunk<'_>, view: View, focus: &[&str]) -> Scene {
    let parts: Vec<_> = chunk.parts.iter().map(|p| p.part).collect();
    let mut scene = drawing::parts_scene(&parts, view);
    let mut highlights = vec![];
    for shape in &mut scene.shapes {
        if let Shape::Rect {
            id: Some(id),
            x,
            y,
            w,
            h,
            fill,
            ..
        } = shape
        {
            *fill = "#f6f2e9".into();
            if focus.contains(&id.as_str()) {
                highlights.push((id.clone(), [*x, *y, *w, *h]));
            }
        }
    }
    for (id, [x, y, w, h]) in highlights {
        let item = chunk.parts.iter().find(|p| p.part.id == id).unwrap();
        scene.rect(x, y, w, h, item.part.name.clone(), Some(id), "#dce6d4");
    }
    scene
}
