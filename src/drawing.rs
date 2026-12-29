//! Shared, headless vector drawings. Native GUI and printed reports consume these scenes.
mod appliance_art;
pub(crate) use appliance_art::appliance_art;
pub(crate) const APPLIANCE_CAPTION: &str = "Appliance caption background";
mod island;
mod parts;
pub use island::{IslandView, island_scene};
mod room_context;
use crate::{measure::Length, model::*};
pub use parts::parts_scene;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    Section,
}
impl View {
    pub const ALL: [View; 7] = [
        Self::Front,
        Self::Back,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::Section,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Back => "Back",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Section => "Internal section",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub width: f64,
    pub height: f64,
    pub shapes: Vec<Shape>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Shape {
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        label: String,
        id: Option<String>,
        fill: String,
        stroke: String,
    },
    Polygon {
        points: Vec<[f64; 2]>,
        label: String,
        id: Option<String>,
        fill: String,
        stroke: String,
    },
    Circle {
        x: f64,
        y: f64,
        r: f64,
        fill: String,
        stroke: String,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke: String,
    },
    Text {
        x: f64,
        y: f64,
        text: String,
        size: f64,
        #[serde(default)]
        measurement: Option<DimensionText>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DimensionText {
    pub values: Vec<Length>,
    pub labels: Vec<String>,
}
impl DimensionText {
    fn format(&self, units: crate::measure::DisplayUnits) -> String {
        let mut text = self.labels.first().cloned().unwrap_or_default();
        for (index, value) in self.values.iter().enumerate() {
            text.push_str(&units.format(*value));
            if let Some(label) = self.labels.get(index + 1) {
                text.push_str(label);
            }
        }
        text
    }
}
const INK: &str = "#264653";
const WOOD: &str = "#e8d6b9";
const PANEL: &str = "#f0e8d9";
const SELECTED: &str = "#b6e2d3";
impl Scene {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            shapes: vec![],
        }
    }
    pub fn text(&mut self, x: f64, y: f64, text: impl Into<String>, size: f64) {
        self.shapes.push(Shape::Text {
            x,
            y,
            text: text.into(),
            size,
            measurement: None,
        });
    }
    pub fn measurement(
        &mut self,
        x: f64,
        y: f64,
        values: Vec<Length>,
        labels: Vec<&str>,
        size: f64,
    ) {
        let measurement = DimensionText {
            values,
            labels: labels.into_iter().map(str::to_owned).collect(),
        };
        self.shapes.push(Shape::Text {
            x,
            y,
            text: measurement.format(crate::measure::DisplayUnits::Inches),
            size,
            measurement: Some(measurement),
        });
    }
    pub fn present(mut self, units: crate::measure::DisplayUnits) -> Self {
        for shape in &mut self.shapes {
            if let Shape::Text {
                text,
                measurement: Some(value),
                ..
            } = shape
            {
                *text = value.format(units);
            }
        }
        self
    }
    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.shapes.push(Shape::Line {
            x1,
            y1,
            x2,
            y2,
            stroke: INK.into(),
        });
    }
    #[allow(clippy::too_many_arguments)] // Primitive rectangle coordinates and labels.
    pub fn rect(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        label: String,
        id: Option<String>,
        fill: &str,
    ) {
        self.shapes.push(Shape::Rect {
            x,
            y,
            w: w.max(0.05),
            h: h.max(0.05),
            label,
            id,
            fill: fill.into(),
            stroke: INK.into(),
        });
    }
    fn hdim(&mut self, x: f64, y: f64, w: f64, value: Length) {
        self.line(x, y, x + w, y);
        self.line(x, y - 0.7, x, y + 0.7);
        self.line(x + w, y - 0.7, x + w, y + 0.7);
        self.measurement(x + w * 0.2, y - 0.7, vec![value], vec!["", ""], 1.3);
    }
    fn vdim(&mut self, x: f64, y: f64, h: f64, value: Length) {
        self.line(x, y, x, y + h);
        self.line(x - 0.7, y, x + 0.7, y);
        self.line(x - 0.7, y + h, x + 0.7, y + h);
        self.measurement(x + 0.8, y + h * 0.5, vec![value], vec!["", ""], 1.3);
    }
}
fn extents(p: &Part) -> [f64; 3] {
    let mut d = [p.assembled_thickness().inches(); 3];
    d[axis(p.axes[0])] = p.finished_width.inches();
    d[axis(p.axes[1])] = p.finished_length.inches();
    d
}
fn axis(a: Axis) -> usize {
    match a {
        Axis::X => 0,
        Axis::Y => 1,
        Axis::Z => 2,
    }
}
fn color(p: &Part, selected: Option<&str>) -> &'static str {
    if selected == Some(p.id.as_str()) {
        SELECTED
    } else if !p.ready {
        "#f4d5aa"
    } else if p.role.contains("frame") || p.role.contains("rail") || p.role.contains("stile") {
        WOOD
    } else {
        PANEL
    }
}
fn project(point: [f64; 3], view: View, w: f64, d: f64, h: f64) -> [f64; 2] {
    let [x, y, z] = point;
    match view {
        View::Front | View::Section => [x, h - z],
        View::Back => [w - x, h - z],
        View::Left => [d - y, h - z],
        View::Right => [y, h - z],
        View::Top => [x, d - y],
        View::Bottom => [x, y],
    }
}
pub fn cabinet_scene(
    p: &Project,
    design: &Design,
    id: &str,
    view: View,
    selected: Option<&str>,
    dimensions: bool,
) -> Scene {
    let Some((_, run, c)) = p.cabinet(id) else {
        let mut s = Scene::new(60., 40.);
        s.text(3., 5., "Select a cabinet", 2.);
        return s;
    };
    let w = c.width.inches();
    let d = c.depth.inches();
    let h = c.height.inches();
    let local_base = crate::placement::base_height(run, c).inches();
    let margin = 9.;
    let mut scene = Scene::new(
        if matches!(view, View::Left | View::Right) {
            d + margin * 2.
        } else {
            w + margin * 2.
        },
        if matches!(view, View::Top | View::Bottom) {
            d + margin * 2. + 6.
        } else {
            h + margin * 2. + 12.
        },
    );
    scene.text(2., 2.2, format!("{} | {}", c.name, view.label()), 1.7);
    let orientation = match view {
        View::Back => "Looking from the back; horizontal direction is mirrored",
        View::Top => "Looking down; cabinet front is at the top of this view",
        View::Bottom => "Looking up; cabinet front is at the bottom of this view",
        View::Left => "Looking from the left; front is at the left edge",
        View::Right => "Looking from the right; front is at the right edge",
        View::Section => "Front section; fronts/back omitted to expose the interior",
        View::Front => "Looking at the cabinet fronts",
    };
    scene.text(2., 4.2, orientation, 1.0);
    let mut parts: Vec<_> = design.parts.iter().filter(|a| a.cabinet_id == id).collect();
    parts.sort_by(|a, b| a.origin[1].cmp(&b.origin[1]));
    if view == View::Back {
        parts.reverse();
    }
    for part in parts {
        if view == View::Section
            && (part.role.contains("front")
                || part.role.contains("door")
                || part.role.contains("back")
                || part.role.contains("face_frame"))
        {
            continue;
        }
        let mut origin = part.origin.map(Length::inches);
        origin[2] += local_base;
        let dims = extents(part);
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for dx in [0., dims[0]] {
            for dy in [0., dims[1]] {
                for dz in [0., dims[2]] {
                    let point = project(
                        [origin[0] + dx, origin[1] + dy, origin[2] + dz],
                        view,
                        w,
                        d,
                        h,
                    );
                    for k in 0..2 {
                        low[k] = low[k].min(point[k]);
                        high[k] = high[k].max(point[k]);
                    }
                }
            }
        }
        scene.rect(
            margin + low[0],
            margin + 3. + low[1],
            high[0] - low[0],
            high[1] - low[1],
            part.name.clone(),
            Some(part.id.clone()),
            color(part, selected),
        );
    }
    if matches!(view, View::Front | View::Section) {
        for o in design.openings.iter().filter(|o| o.cabinet_id == id) {
            let x = margin + o.x.inches();
            let y = margin + 3. + h - local_base - o.z.inches() - o.height.inches();
            if view == View::Front
                && c.sections
                    .iter()
                    .flat_map(|s| &s.fronts)
                    .any(|f| f.id == o.front_id && f.kind == FrontKind::Open)
            {
                scene.rect(
                    x,
                    y,
                    o.width.inches(),
                    o.height.inches(),
                    "Open section".into(),
                    Some(o.front_id.clone()),
                    "none",
                );
            } else if view == View::Front {
                let overlay = p.profile(c).map(|p| p.overlay.inches()).unwrap_or(0.);
                scene.rect(
                    x - overlay,
                    y - overlay,
                    o.front_width.inches(),
                    o.front_height.inches(),
                    "Cabinet front".into(),
                    Some(o.front_id.clone()),
                    if selected == Some(o.front_id.as_str()) {
                        SELECTED
                    } else {
                        WOOD
                    },
                );
                let front = c
                    .sections
                    .iter()
                    .flat_map(|s| &s.fronts)
                    .find(|f| f.id == o.front_id);
                let kind = front.map_or(FrontKind::Open, |f| f.kind);
                let profile = p.profile(c);
                let rail = profile.map_or(0., |p| p.front_frame_width.inches());
                let horizontal_rail = front.zip(profile).map_or(rail, |(front, profile)| {
                    front
                        .horizontal_rail_width(profile, o.front_height)
                        .inches()
                });
                let gap = profile.map_or(0., |p| p.door_gap.inches());
                let count = if kind == FrontKind::DoorPair { 2 } else { 1 };
                let dw = (o.front_width.inches() - gap * (count - 1) as f64) / count as f64;
                for n in 0..count {
                    let fx = x - overlay + n as f64 * (dw + gap);
                    if count == 2 {
                        scene.rect(
                            fx,
                            y - overlay,
                            dw,
                            o.front_height.inches(),
                            String::new(),
                            None,
                            "none",
                        );
                    }
                    if kind != FrontKind::Apron
                        && dw > rail * 2.
                        && o.front_height.inches() > horizontal_rail * 2.
                    {
                        scene.rect(
                            fx + rail,
                            y - overlay + horizontal_rail,
                            dw - rail * 2.,
                            o.front_height.inches() - horizontal_rail * 2.,
                            String::new(),
                            None,
                            "none",
                        );
                    }
                }
            }
            if dimensions {
                scene.measurement(
                    x + 0.4,
                    y + o.height.inches() / 2.,
                    vec![o.width, o.height],
                    vec!["Opening ", " × ", ""],
                    0.95,
                );
            }
        }
    }
    for sink in &c.sinks {
        let bw = sink.bowl_width.unwrap_or(sink.width).inches();
        let bd = sink.bowl_front_back.unwrap_or(sink.depth).inches();
        let bh = sink.bowl_depth.unwrap_or(Length::whole(10)).inches();
        if matches!(view, View::Top | View::Bottom) {
            if sink.shape == SinkShape::Round {
                scene.shapes.push(Shape::Circle {
                    x: margin + sink.center_x.inches(),
                    y: margin + 3. + d - sink.center_y.inches(),
                    r: sink.width.inches() / 2.,
                    fill: "#b9d8e4".into(),
                    stroke: INK.into(),
                });
            } else {
                scene.rect(
                    margin + sink.center_x.inches() - bw / 2.,
                    margin + 3. + d - sink.center_y.inches() - bd / 2.,
                    bw,
                    bd,
                    "Sink envelope".into(),
                    Some(sink.id.clone()),
                    "#b9d8e4",
                );
            }
        } else if view == View::Section || (view == View::Front && sink.mount == SinkMount::Apron) {
            scene.rect(
                margin + sink.center_x.inches() - bw / 2.,
                margin + 3.,
                bw,
                bh,
                if view == View::Front {
                    "Apron envelope - confirm sink specification"
                } else {
                    "Basin envelope"
                }
                .into(),
                Some(sink.id.clone()),
                "#c4dfe8",
            );
        }
    }
    if dimensions {
        let horizontal = if matches!(view, View::Left | View::Right) {
            c.depth
        } else {
            c.width
        };
        let vertical = if matches!(view, View::Top | View::Bottom) {
            c.depth
        } else {
            c.height
        };
        scene.hdim(
            margin,
            margin + 3. + vertical.inches() + 3.,
            horizontal.inches(),
            horizontal,
        );
        scene.vdim(2., margin + 3., vertical.inches(), vertical);
        scene.measurement(
            margin,
            scene.height - 1.5,
            vec![c.depth],
            vec!["Depth to frame: ", "; fronts project separately"],
            1.1,
        );
        if !matches!(view, View::Top | View::Bottom) && local_base > 0. {
            scene.measurement(
                margin,
                scene.height - 3.,
                vec![crate::placement::base_height(run, c)],
                vec!["Installed height includes ", " independent kick plate"],
                1.0,
            );
        }
    }
    scene
}
fn transform(run: &Run, x: f64, y: f64) -> [f64; 2] {
    let a = (run.rotation as f64).to_radians();
    [
        run.x.inches() + x * a.cos() - y * a.sin(),
        run.y.inches() + x * a.sin() + y * a.cos(),
    ]
}
pub fn gap_id(gap: &crate::layout::Gap) -> String {
    format!(
        "gap:{}:{}:{}:{}:{}",
        gap.run_id, gap.row, gap.z, gap.start, gap.end
    )
}
pub fn plan_scene(
    p: &Project,
    design: &Design,
    room_id: &str,
    selected: Option<&str>,
    dimensions: bool,
) -> Scene {
    plan_scene_band(p, design, room_id, selected, dimensions, false)
}
pub fn plan_scene_band(
    p: &Project,
    _design: &Design,
    room_id: &str,
    selected: Option<&str>,
    dimensions: bool,
    upper_band: bool,
) -> Scene {
    let Some(room) = p.rooms.iter().find(|r| r.id == room_id) else {
        return Scene::new(120., 90.);
    };
    let margin = 14.;
    let mut s = Scene::new(
        room.width.inches() + margin * 2.,
        room.depth.inches() + margin * 2. + 8.,
    );
    s.text(
        2.,
        3.,
        format!(
            "{} | Legacy coordinate schematic | ceiling {}",
            room.name,
            room.ceiling.display()
        ),
        2.,
    );
    s.rect(
        margin,
        margin,
        room.width.inches(),
        room.depth.inches(),
        String::new(),
        None,
        "#faf8f3",
    );
    for run in &room.runs {
        let z = if upper_band {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let band_height = if upper_band {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        for row in [0, 1] {
            if row == 1 && run.kind != RunKind::Island {
                continue;
            }
            for gap in crate::layout::gaps(p, &run.id, row, z, band_height) {
                let width = gap.end - gap.start;
                let [x, y] =
                    crate::placement::row_origin(p, run, row, gap.start, width, Length::ZERO);
                let depth = if upper_band { 12. } else { 24. };
                let points = [
                    (x.inches(), y.inches()),
                    (x.inches() + width.inches(), y.inches()),
                    (x.inches() + width.inches(), y.inches() + depth),
                    (x.inches(), y.inches() + depth),
                ]
                .into_iter()
                .map(|(x, y)| {
                    let q = transform(run, x, y);
                    [q[0] + margin, q[1] + margin]
                })
                .collect();
                let id = gap_id(&gap);
                s.shapes.push(Shape::Polygon {
                    points,
                    label: format!("Empty space {}", width),
                    id: Some(id.clone()),
                    fill: if selected == Some(id.as_str()) {
                        SELECTED
                    } else {
                        "#eeede4"
                    }
                    .into(),
                    stroke: "#9caa9e".into(),
                });
                let q = transform(
                    run,
                    x.inches() + width.inches() / 2.,
                    y.inches() + depth / 2.,
                );
                s.measurement(
                    q[0] + margin,
                    q[1] + margin,
                    vec![width],
                    vec!["Empty space ", ""],
                    1.1,
                );
            }
        }
        for opening in &run.appliance_openings {
            let [x, y] = crate::placement::row_origin(
                p,
                run,
                opening.row,
                opening.offset,
                opening.width,
                Length::ZERO,
            );
            let points = [
                (x.inches(), y.inches()),
                (x.inches() + opening.width.inches(), y.inches()),
                (
                    x.inches() + opening.width.inches(),
                    y.inches() + opening.depth.inches(),
                ),
                (x.inches(), y.inches() + opening.depth.inches()),
            ]
            .into_iter()
            .map(|(x, y)| {
                let q = transform(run, x, y);
                [q[0] + margin, q[1] + margin]
            })
            .collect();
            s.shapes.push(Shape::Polygon {
                points,
                label: opening.name.clone(),
                id: Some(opening.id.clone()),
                fill: if selected == Some(opening.id.as_str()) {
                    SELECTED
                } else if opening.reserved_space {
                    "#eeede4"
                } else {
                    "#d6e2e7"
                }
                .into(),
                stroke: INK.into(),
            });
            let q = transform(run, x.inches() + 1., y.inches() + 3.);
            s.text(
                q[0] + margin,
                q[1] + margin,
                format!("{} · {}", opening.name, opening.width),
                1.2,
            );
        }
        for opening in &run.appliance_openings {
            for zone in opening
                .service_zones
                .iter()
                .chain(&opening.door_swing_zones)
            {
                let offset = opening.offset + zone.x;
                let [x, y] = crate::placement::row_origin(
                    p,
                    run,
                    opening.row,
                    offset,
                    zone.width,
                    Length::ZERO,
                );
                let y = if opening.row == 0 {
                    y + zone.y
                } else {
                    y + opening.depth - zone.y - zone.depth
                };
                let points = [
                    (x, y),
                    (x + zone.width, y),
                    (x + zone.width, y + zone.depth),
                    (x, y + zone.depth),
                ]
                .into_iter()
                .map(|(x, y)| {
                    let q = transform(run, x.inches(), y.inches());
                    [q[0] + margin, q[1] + margin]
                })
                .collect();
                s.shapes.push(Shape::Polygon {
                    points,
                    label: format!("Reserved {}", zone.name),
                    id: Some(opening.id.clone()),
                    fill: "none".into(),
                    stroke: "#bb762f".into(),
                });
            }
            for panel in &opening.enclosure_panels {
                let t = p
                    .material(&panel.material_id)
                    .map(|m| m.thickness)
                    .unwrap_or(Length::ZERO);
                let offset = if panel.side == Alignment::Left {
                    opening.offset - t
                } else {
                    opening.offset + opening.width
                };
                let [x, y] =
                    crate::placement::row_origin(p, run, opening.row, offset, t, Length::ZERO);
                let points = [
                    (x, y),
                    (x + t, y),
                    (x + t, y + panel.depth),
                    (x, y + panel.depth),
                ]
                .into_iter()
                .map(|(x, y)| {
                    let q = transform(run, x.inches(), y.inches());
                    [q[0] + margin, q[1] + margin]
                })
                .collect();
                s.shapes.push(Shape::Polygon {
                    points,
                    label: "Enclosure panel".into(),
                    id: Some(opening.id.clone()),
                    fill: PANEL.into(),
                    stroke: INK.into(),
                });
            }
        }
        for group in &run.built_ins {
            let [x, y] = crate::placement::row_origin(
                p,
                run,
                group.row,
                group.offset,
                group.width,
                Length::ZERO,
            );
            let points = [
                (x, y),
                (x + group.width, y),
                (x + group.width, y + group.depth),
                (x, y + group.depth),
            ]
            .into_iter()
            .map(|(x, y)| {
                let q = transform(run, x.inches(), y.inches());
                [q[0] + margin, q[1] + margin]
            })
            .collect();
            s.shapes.push(Shape::Polygon {
                points,
                label: group.name.clone(),
                id: Some(group.id.clone()),
                fill: if selected == Some(group.id.as_str()) {
                    SELECTED
                } else {
                    "none"
                }
                .into(),
                stroke: INK.into(),
            });
        }
        for c in &run.cabinets {
            let [body_x, body_y] = crate::placement::body_origin(p, run, c);
            let x = body_x.inches();
            let y = body_y.inches();
            let corners = vec![
                transform(run, x, y),
                transform(run, x + c.width.inches(), y),
                transform(run, x + c.width.inches(), y + c.depth.inches()),
                transform(run, x, y + c.depth.inches()),
            ];
            let points: Vec<_> = corners
                .into_iter()
                .map(|q| [q[0] + margin, q[1] + margin])
                .collect();
            s.shapes.push(Shape::Polygon {
                points,
                label: c.name.clone(),
                id: Some(c.id.clone()),
                fill: if selected == Some(c.id.as_str()) {
                    SELECTED
                } else if c.kind == CabinetKind::Upper {
                    "#d0dfdf"
                } else {
                    WOOD
                }
                .into(),
                stroke: INK.into(),
            });
            let center = transform(run, x + c.width.inches() / 2., y + c.depth.inches() / 2.);
            if dimensions {
                s.measurement(
                    center[0] + margin - c.width.inches() * 0.3,
                    center[1] + margin,
                    vec![c.width],
                    vec![&format!("{} | ", c.name), ""],
                    1.6,
                );
            } else {
                s.text(
                    center[0] + margin - c.width.inches() * 0.3,
                    center[1] + margin,
                    c.name.clone(),
                    1.6,
                );
            }
            for sink in &c.sinks {
                let sx = sink.center_x.inches() - sink.width.inches() / 2.;
                let sy = sink.center_y.inches() - sink.depth.inches() / 2.;
                let mut points = vec![];
                for (dx, dy) in [
                    (0., 0.),
                    (sink.width.inches(), 0.),
                    (sink.width.inches(), sink.depth.inches()),
                    (0., sink.depth.inches()),
                ] {
                    let lx = if c.row == 1 {
                        x + c.width.inches() - sx - dx
                    } else {
                        x + sx + dx
                    };
                    let ly = if c.row == 1 {
                        y + sy + dy
                    } else {
                        c.depth.inches() - sy - dy
                    };
                    let q = transform(run, lx, ly);
                    points.push([q[0] + margin, q[1] + margin]);
                }
                s.shapes.push(Shape::Polygon {
                    points,
                    label: "Sink footprint".into(),
                    id: Some(c.id.clone()),
                    fill: "#b9d8e4".into(),
                    stroke: INK.into(),
                });
            }
        }
        let q = transform(run, 0., -4.);
        s.text(
            q[0] + margin,
            q[1] + margin,
            format!("{} ({})", run.name, run.length.display()),
            1.6,
        );
    }
    for o in &room.obstacles {
        s.rect(
            margin + o.x.inches(),
            margin + o.y.inches(),
            o.width.inches(),
            o.depth.inches(),
            o.name.clone(),
            Some(o.id.clone()),
            "#edc8bb",
        );
        s.text(
            margin + o.x.inches() + 1.,
            margin + o.y.inches() + 3.,
            format!("{:?}: {}", o.kind, o.name),
            1.4,
        );
    }
    if dimensions {
        s.hdim(
            margin,
            margin + room.depth.inches() + 6.,
            room.width.inches(),
            room.width,
        );
        s.vdim(3., margin, room.depth.inches(), room.depth);
    }
    s
}
pub fn elevation_scene(
    p: &Project,
    design: &Design,
    run_id: &str,
    row: u8,
    selected: Option<&str>,
    dimensions: bool,
) -> Scene {
    elevation_scene_band(p, design, run_id, row, selected, dimensions, false)
}
pub fn elevation_scene_band(
    p: &Project,
    design: &Design,
    run_id: &str,
    row: u8,
    selected: Option<&str>,
    dimensions: bool,
    _upper_band: bool,
) -> Scene {
    let Some((room, run)) = p.rooms.iter().find_map(|room| {
        room.runs
            .iter()
            .find(|run| run.id == run_id)
            .map(|run| (room, run))
    }) else {
        return Scene::new(120., 90.);
    };
    let margin = 8.;
    let h = run.effective_ceiling(room.ceiling).inches();
    let mut s = Scene::new(run.length.inches() + margin * 2., h + margin * 2. + 12.);
    s.text(
        2.,
        3.,
        format!("{} | elevation face {} | {}", run.name, row + 1, room.name),
        2.,
    );
    s.line(margin, margin + h, margin + run.length.inches(), margin + h);
    s.line(margin, margin, margin + run.length.inches(), margin);
    for gap in [false, true].into_iter().flat_map(|upper| {
        let z = if upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let height = if upper {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        crate::layout::gaps(p, &run.id, row, z, height)
    }) {
        let z = gap.z;
        let band_height = gap.height;
        let id = gap_id(&gap);
        s.rect(
            margin + gap.start.inches(),
            margin + h - z.inches() - band_height.inches(),
            (gap.end - gap.start).inches(),
            band_height.inches(),
            format!("Empty space {}", gap.end - gap.start),
            Some(id.clone()),
            if selected == Some(id.as_str()) {
                SELECTED
            } else {
                "#eeede4"
            },
        );
        s.measurement(
            margin + gap.start.inches() + 0.5,
            margin + h - z.inches() - band_height.inches() / 2.,
            vec![gap.end - gap.start],
            vec!["Empty space ", ""],
            1.1,
        );
    }
    for opening in run.appliance_openings.iter().filter(|o| o.row == row) {
        let x = margin + opening.offset.inches();
        let y = margin + h - opening.mount_height.inches() - opening.height.inches();
        s.rect(
            x,
            y,
            opening.width.inches(),
            opening.height.inches(),
            opening.name.clone(),
            Some(opening.id.clone()),
            if selected == Some(opening.id.as_str()) {
                SELECTED
            } else if opening.reserved_space {
                "#eeede4"
            } else {
                "#d6e2e7"
            },
        );
        s.shapes.extend(appliance_art(
            opening,
            x,
            y,
            opening.width.inches(),
            opening.height.inches(),
        ));
        if opening.height < l("4") {
            s.text(x + 0.5, y - 1.5, opening.name.clone(), 1.2);
        } else {
            let caption_y = y + opening.height.inches() / 2. - 1.4;
            let width = (opening.width.inches() - 1.2).max(0.1);
            s.rect(
                x + 0.6,
                caption_y - 1.2,
                width,
                if dimensions { 4.6 } else { 2.5 },
                APPLIANCE_CAPTION.into(),
                None,
                "#fcfbf7",
            );
            let max_chars = (width / 0.7).max(1.) as usize;
            let name = if opening.name.chars().count() > max_chars {
                format!(
                    "{}...",
                    opening
                        .name
                        .chars()
                        .take(max_chars.saturating_sub(3))
                        .collect::<String>()
                )
            } else {
                opening.name.clone()
            };
            s.text(x + 1., caption_y, name, 1.1);
            if dimensions {
                s.measurement(
                    x + 1.,
                    caption_y + 2.,
                    vec![opening.width, opening.height],
                    vec![
                        if opening.reserved_space {
                            "Reserved "
                        } else {
                            "Opening "
                        },
                        " × ",
                        "",
                    ],
                    0.75,
                );
            }
        }
    }

    for opening in run.appliance_openings.iter().filter(|o| o.row == row) {
        for panel in &opening.enclosure_panels {
            let t = p
                .material(&panel.material_id)
                .map(|m| m.thickness)
                .unwrap_or(Length::ZERO);
            let offset = if panel.side == Alignment::Left {
                opening.offset - t
            } else {
                opening.offset + opening.width
            };
            s.rect(
                margin + offset.inches(),
                margin + h - panel.mount_height.inches() - panel.height.inches(),
                t.inches(),
                panel.height.inches(),
                "Enclosure panel".into(),
                Some(opening.id.clone()),
                PANEL,
            );
        }
        for zone in opening
            .service_zones
            .iter()
            .chain(&opening.door_swing_zones)
        {
            s.rect(
                margin + (opening.offset + zone.x).inches(),
                margin + h - (opening.mount_height + zone.z + zone.height).inches(),
                zone.width.inches(),
                zone.height.inches(),
                format!("Reserved {}", zone.name),
                Some(opening.id.clone()),
                "none",
            );
        }
    }
    for group in run.built_ins.iter().filter(|g| g.row == row) {
        s.rect(
            margin + group.offset.inches(),
            margin + h - group.height.inches(),
            group.width.inches(),
            group.height.inches(),
            group.name.clone(),
            Some(group.id.clone()),
            if selected == Some(group.id.as_str()) {
                SELECTED
            } else {
                "none"
            },
        );
        if group.full_height.is_none() {
            s.text(
                margin + group.offset.inches(),
                margin + h - group.height.inches() - 1.,
                group.name.clone(),
                1.2,
            );
        }
    }
    for obstacle in room.obstacles.iter().filter(|o| o.kind.is_wall_opening()) {
        let Some(zone) = crate::placement::raw_obstacle_in_run(p, run, row, obstacle) else {
            // Measured volumes/clearances can still constrain a neighboring wall.
            // Show a named reserve, without making its opening editable on this face.
            if let Some(zone) = crate::placement::obstacle_in_run(p, run, row, obstacle)
                && zone.x < run.length
                && zone.x + zone.width > Length::ZERO
            {
                let x = margin + zone.x.inches();
                let y = margin + h - zone.z.inches() - zone.height.inches();
                s.rect(
                    x,
                    y,
                    zone.width.inches(),
                    zone.height.inches(),
                    format!("Room clearance · {}", obstacle.name),
                    None,
                    "#f6ead1",
                );
                let owner_name = obstacle
                    .wall_face
                    .as_ref()
                    .and_then(|f| room.runs.iter().find(|r| r.id == f.run_id))
                    .map(|r| r.name.as_str())
                    .unwrap_or("another wall");
                let max_chars = ((zone.width.inches() - 2.) / 0.7).max(1.) as usize;
                s.text(
                    x + 1.,
                    y + 3.,
                    "Room clearance".chars().take(max_chars).collect::<String>(),
                    1.2,
                );
                s.text(
                    x + 1.,
                    y + 13.,
                    format!("On {owner_name}")
                        .chars()
                        .take(max_chars)
                        .collect::<String>(),
                    1.2,
                );
            }
            continue;
        };
        let ox = margin + zone.x.inches();
        let oy = margin + h - zone.z.inches() - zone.height.inches();
        let ow = zone.width.inches();
        let oh = zone.height.inches();
        s.rect(
            ox,
            oy,
            ow,
            oh,
            obstacle.name.clone(),
            Some(obstacle.id.clone()),
            if obstacle.kind == ObstacleKind::PassThrough {
                "#fcfbf7"
            } else if obstacle.kind == ObstacleKind::Window {
                "#e9f0ed"
            } else {
                "#f6f1e9"
            },
        );
        if obstacle.kind == ObstacleKind::PassThrough {
            let inset = 0.6_f64.min(ow / 4.).min(oh / 4.);
            // Jambs and header only: no leaf, handle, glazing or invented swing.
            s.line(ox + inset, oy + oh, ox + inset, oy + inset);
            s.line(ox + inset, oy + inset, ox + ow - inset, oy + inset);
            s.line(ox + ow - inset, oy + inset, ox + ow - inset, oy + oh);
        } else {
            s.rect(
                ox + 0.6,
                oy + 0.6,
                (ow - 1.2).max(0.),
                (oh - 1.2).max(0.),
                String::new(),
                None,
                "none",
            );
        }
        if obstacle.kind == ObstacleKind::Window {
            s.line(ox + ow / 2., oy, ox + ow / 2., oy + oh);
            s.line(ox, oy + oh / 2., ox + ow, oy + oh / 2.);
        } else if obstacle.kind == ObstacleKind::Door {
            s.line(ox + ow - 2., oy + oh / 2., ox + ow - 4., oy + oh / 2.);
        }
        s.text(ox + 1., oy + 3., obstacle.name.clone(), 1.2);
        if dimensions {
            s.measurement(
                ox + 1.,
                oy + 6.,
                vec![zone.width, zone.height],
                vec!["", " × ", ""],
                1.1,
            );
        }
    }
    for c in run.cabinets.iter().filter(|c| c.row == row) {
        let x = margin + c.offset.inches();
        let y = margin + h - c.mount_height.inches() - c.height.inches();
        let case_elevation = if c.kind == CabinetKind::Upper {
            c.mount_height.inches()
        } else {
            crate::placement::base_height(run, c).inches()
        };
        s.rect(
            x,
            y,
            c.width.inches(),
            c.height.inches(),
            c.name.clone(),
            Some(c.id.clone()),
            if selected == Some(c.id.as_str()) {
                SELECTED
            } else {
                WOOD
            },
        );
        for opening in design.openings.iter().filter(|a| a.cabinet_id == c.id) {
            let profile = p.profile(c);
            let overlay = profile.map_or(0., |p| p.overlay.inches());
            let fx = x + opening.x.inches() - overlay;
            let fy = margin + h
                - case_elevation
                - opening.z.inches()
                - opening.height.inches()
                - overlay;
            let glass = c
                .sections
                .iter()
                .flat_map(|s| &s.fronts)
                .any(|f| f.id == opening.front_id && f.infill == DoorInfill::Glass);
            let front = c
                .sections
                .iter()
                .flat_map(|s| &s.fronts)
                .find(|f| f.id == opening.front_id);
            let kind = front.map_or(FrontKind::Open, |f| f.kind);
            let width = opening.front_width.inches();
            let height = opening.front_height.inches();
            s.rect(
                fx,
                fy,
                width,
                height,
                String::new(),
                Some(opening.front_id.clone()),
                if kind == FrontKind::Open {
                    "none"
                } else {
                    "#f7efe0"
                },
            );
            if kind != FrontKind::Open {
                let rail = profile.map_or(2., |p| p.front_frame_width.inches());
                let horizontal_rail = front.zip(profile).map_or(rail, |(front, profile)| {
                    front
                        .horizontal_rail_width(profile, opening.front_height)
                        .inches()
                });
                let gap = profile.map_or(0., |p| p.door_gap.inches());
                let count = if kind == FrontKind::DoorPair { 2 } else { 1 };
                let dw = (width - gap * (count - 1) as f64) / count as f64;
                for n in 0..count {
                    let dx = fx + n as f64 * (dw + gap);
                    if count == 2 {
                        s.rect(dx, fy, dw, height, String::new(), None, "none");
                    }
                    if dw > rail * 2. && height > horizontal_rail * 2. {
                        s.rect(
                            dx + rail,
                            fy + horizontal_rail,
                            dw - rail * 2.,
                            height - horizontal_rail * 2.,
                            String::new(),
                            None,
                            if glass { "#dbeae7" } else { "none" },
                        );
                    }
                }
            }
        }
        // Open fronts expose the actual editable shelf parts in print elevations too.
        for section in c
            .sections
            .iter()
            .filter(|s| s.fronts.iter().all(|f| f.kind == FrontKind::Open))
        {
            for shelf in &section.shelves {
                let part_id =
                    crate::bookcase::part_id(run, c, &format!("{}/{}", section.id, shelf.id));
                if let Some(part) = design.parts.iter().find(|p| p.id == part_id) {
                    let opening = design
                        .openings
                        .iter()
                        .find(|o| o.cabinet_id == c.id && o.section_id == section.id);
                    let left = opening.map_or(part.origin[0], |o| part.origin[0].max(o.x));
                    let right = opening.map_or(part.origin[0] + part.finished_width, |o| {
                        (part.origin[0] + part.finished_width).min(o.x + o.width)
                    });
                    s.rect(
                        x + left.inches(),
                        margin + h - case_elevation - (part.origin[2] + part.thickness).inches(),
                        (right - left).inches(),
                        part.thickness.inches(),
                        part.name.clone(),
                        Some(shelf.id.clone()),
                        WOOD,
                    );
                }
            }
        }
        let base = crate::placement::base_height(run, c);
        if base > Length::ZERO {
            let span = run
                .platform_spans
                .as_ref()
                .and_then(|v| v.iter().find(|s| s.members == [c.id.clone()]));
            let bx = span.map(|s| s.offset).unwrap_or(c.offset).inches();
            let bw = span.map(|s| s.width).unwrap_or(c.width).inches();
            let part = design.parts.iter().find(|part| {
                part.cabinet_id == c.id && part.role == "platform" && part.name.contains("front")
            });
            let finish = design.parts.iter().find(|part| {
                part.cabinet_id == c.id
                    && part.role == "kick-finish-panel"
                    && part.id.ends_with("/finish-front")
            });
            let zone = finish.map(crate::engine::part_zone);
            s.rect(
                margin
                    + zone
                        .as_ref()
                        .map_or(bx, |z| c.offset.inches() + z.x.inches()),
                margin + h
                    - base.inches()
                    - zone.as_ref().map_or(0., |z| (z.z + z.height).inches()),
                zone.as_ref().map_or(bw, |z| z.width.inches()),
                zone.as_ref().map_or(base.inches(), |z| z.height.inches()),
                format!("{} independent kick plate", c.name),
                finish.or(part).map(|p| p.id.clone()),
                "#c3b59d",
            );
        }
        if selected == Some(c.id.as_str()) {
            s.text(x + 1., margin + h + 12., c.name.clone(), 1.4);
        }
        if dimensions {
            let envelope = crate::placement::envelope(p, run, c);
            s.hdim(
                margin
                    + if c.row == 0 {
                        envelope.x.inches()
                    } else {
                        (run.length - envelope.x - envelope.width).inches()
                    },
                margin + h + 4.,
                envelope.width.inches(),
                envelope.width,
            );
        }
    }
    for crown in design
        .crowns
        .iter()
        .filter(|c| c.run_id == run_id && c.row == row)
    {
        let bands = crate::crown::profile_bands(crown.spec.style);
        for (index, (a, b, pa, pb)) in bands.iter().copied().enumerate() {
            let left = margin + crown.offset.inches();
            let right = left + crown.width.inches();
            let screen_y =
                |z: f64| margin + h - crown.bottom.inches() - crown.spec.height.inches() * z;
            let is_cove = crown.spec.style == CrownStyle::SoftCove;
            let curve_end = bands.len() - 1;
            if is_cove && index > 1 && index < curve_end {
                continue;
            }
            let points = if is_cove && index == 1 {
                // One continuous face avoids PDF hairline seams between curved tessellation bands.
                let mut lefts = vec![[left - crown.left_extension.inches() * pa, screen_y(a)]];
                let mut rights = vec![[right + crown.right_extension.inches() * pa, screen_y(a)]];
                for (_, z, _, projection) in &bands[1..curve_end] {
                    lefts.push([
                        left - crown.left_extension.inches() * projection,
                        screen_y(*z),
                    ]);
                    rights.push([
                        right + crown.right_extension.inches() * projection,
                        screen_y(*z),
                    ]);
                }
                lefts.extend(rights.into_iter().rev());
                lefts
            } else {
                vec![
                    [left - crown.left_extension.inches() * pa, screen_y(a)],
                    [right + crown.right_extension.inches() * pa, screen_y(a)],
                    [right + crown.right_extension.inches() * pb, screen_y(b)],
                    [left - crown.left_extension.inches() * pb, screen_y(b)],
                ]
            };
            s.shapes.push(Shape::Polygon {
                points,
                label: format!("Crown {} band {}", crown.spec.style.label(), index),
                id: Some(format!("crown:{}", crown.owner_id)),
                fill: if is_cove && index == 1 {
                    "#b48a61"
                } else if index % 2 == 0 {
                    "#a87849"
                } else {
                    "#bc9269"
                }
                .into(),
                stroke: "#68472e".into(),
            });
        }
    }
    room_context::add(&mut s, p, run, row, margin, h);
    if dimensions {
        s.hdim(margin, margin - 3., run.length.inches(), run.length);
        s.text(
            margin + run.length.inches() + 1.,
            margin + 2.,
            format!(
                "Ceiling {}",
                if run.effective_ceiling(room.ceiling).inches() % 12. == 0. {
                    format!(
                        "{:.0} ft",
                        run.effective_ceiling(room.ceiling).inches() / 12.
                    )
                } else {
                    run.effective_ceiling(room.ceiling).display()
                }
            ),
            1.2,
        );
        s.vdim(2., margin, h, run.effective_ceiling(room.ceiling));
    }
    s
}
pub fn part_scene(p: &Project, design: &Design, part_id: &str, dimensions: bool) -> Scene {
    let Some(part) = design.parts.iter().find(|part| part.id == part_id) else {
        return Scene::new(60., 40.);
    };
    let w = part.width.inches();
    let h = part.length.inches();
    let m = 9.;
    let mut s = Scene::new((w + 2. * m).max(65.), (h + 2. * m + 20.).max(55.));
    s.text(2., 2.5, format!("{} | {}", part.name, part.id), 1.5);
    s.rect(m, m, w, h, String::new(), Some(part.id.clone()), PANEL);
    for machining in &part.machining {
        let x = m + machining.x.inches();
        let y = m + h - machining.y.inches();
        if machining.kind.contains("bore")
            || machining.kind.contains("hole")
            || machining.kind.contains("cup")
        {
            s.shapes.push(Shape::Circle {
                x,
                y,
                r: machining.width.inches() / 2.,
                fill: "#a6c4cb".into(),
                stroke: INK.into(),
            });
        } else {
            s.rect(
                x,
                y - machining.length.inches(),
                machining.width.inches(),
                machining.length.inches(),
                String::new(),
                None,
                "#b9cbd1",
            );
        }
    }
    if dimensions {
        s.hdim(m, m + h + 3., w, part.width);
        s.vdim(2., m, h, part.length);
    }
    let mat = p
        .material(&part.material_id)
        .map(|m| m.name.as_str())
        .unwrap_or("Unknown material");
    let mut y = m + h + 7.;
    for text in [
        format!(
            "Material: {mat}; actual thickness {}",
            part.thickness.display()
        ),
        format!(
            "RAW {} x {} | FINISHED {} x {}",
            part.width.display(),
            part.length.display(),
            part.finished_width.display(),
            part.finished_length.display()
        ),
        format!(
            "Grain: {:?}; quantity {}; assembly step {}",
            part.grain, part.quantity, part.assembly_step
        ),
        format!(
            "Status: {}",
            if part.ready {
                "Ready to cut"
            } else {
                "PROVISIONAL - not in ready-to-cut plan"
            }
        ),
    ] {
        s.text(m, y, text, 1.15);
        y += 2.;
    }
    for op in &part.machining {
        s.text(
            m,
            y,
            format!(
                "{} / {}: x {}, y {}, depth {}. {}",
                op.kind,
                op.face,
                op.x.display(),
                op.y.display(),
                op.depth.display(),
                op.note
            ),
            1.0,
        );
        y += 2.;
    }
    for note in &part.notes {
        s.text(m, y, note.clone(), 1.0);
        y += 2.;
    }
    s.height = s.height.max(y + 3.);
    s
}
pub fn scene_svg(scene: &Scene) -> String {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"1200\" height=\"900\"><rect width=\"100%\" height=\"100%\" fill=\"#faf8f3\"/>",
        scene.width, scene.height
    );
    for shape in &scene.shapes {
        match shape {
            Shape::Rect {
                x,
                y,
                w,
                h,
                label,
                fill,
                stroke,
                ..
            } => {
                svg += &format!(
                    "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"0.15\"><title>{}</title></rect>",
                    escape(label)
                );
            }
            Shape::Polygon {
                points,
                label,
                fill,
                stroke,
                ..
            } => {
                let coords = points
                    .iter()
                    .map(|p| format!("{},{}", p[0], p[1]))
                    .collect::<Vec<_>>()
                    .join(" ");
                svg += &format!(
                    "<polygon points=\"{coords}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"0.15\"><title>{}</title></polygon>",
                    escape(label)
                );
            }
            Shape::Circle {
                x,
                y,
                r,
                fill,
                stroke,
            } => {
                svg += &format!(
                    "<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"0.1\"/>"
                )
            }
            Shape::Line {
                x1,
                y1,
                x2,
                y2,
                stroke,
            } => {
                svg += &format!(
                    "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"{stroke}\" stroke-width=\"0.12\"/>"
                )
            }
            Shape::Text {
                x, y, text, size, ..
            } => {
                svg += &format!(
                    "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" font-family=\"sans-serif\" fill=\"{INK}\">{}</text>",
                    escape(text)
                )
            }
        }
    }
    svg + "</svg>"
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
