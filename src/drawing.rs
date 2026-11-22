//! Shared, headless vector drawings. Native GUI and printed reports consume these scenes.
use crate::{measure::Length, model::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    Exploded,
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    Section,
}
impl View {
    pub const ALL: [View; 8] = [
        Self::Exploded,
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
            Self::Exploded => "Exploded assembly",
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
    },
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
        });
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
    fn hdim(&mut self, x: f64, y: f64, w: f64, text: String) {
        self.line(x, y, x + w, y);
        self.line(x, y - 0.7, x, y + 0.7);
        self.line(x + w, y - 0.7, x + w, y + 0.7);
        self.text(x + w * 0.2, y - 0.7, text, 1.3);
    }
    fn vdim(&mut self, x: f64, y: f64, h: f64, text: String) {
        self.line(x, y, x, y + h);
        self.line(x - 0.7, y, x + 0.7, y);
        self.line(x - 0.7, y + h, x + 0.7, y + h);
        self.text(x + 0.8, y + h * 0.5, text, 1.3);
    }
}
fn extents(p: &Part) -> [f64; 3] {
    let mut d = [p.thickness.inches(); 3];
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
        View::Exploded => [x + 0.60 * y, h - z + 0.35 * y],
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
    let local_base = if c.kind != CabinetKind::Upper && run.platform.enabled {
        run.platform.height.inches()
    } else {
        0.
    };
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
            h + margin * 2. + 6.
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
        View::Exploded => "Exploded projection; numbered pieces retain their assembly relationship",
    };
    scene.text(2., 4.2, orientation, 1.0);
    if view == View::Exploded {
        let parts: Vec<_> = design
            .parts
            .iter()
            .filter(|part| part.cabinet_id == id)
            .collect();
        let mut polygons = vec![];
        let mut min = [0f64; 2];
        let mut max = [w + d * 0.6, h + d * 0.35];
        for (i, part) in parts.iter().enumerate() {
            let dims = extents(part);
            let mut origin = part.origin.map(Length::inches);
            origin[2] += local_base;
            let center = [w / 2., d / 2., h / 2.];
            for a in 0..3 {
                origin[a] += (origin[a] + dims[a] / 2. - center[a]) * 0.30;
            }
            let lower = part.role.to_lowercase();
            if lower.contains("back") {
                origin[1] -= 8.;
            }
            if lower.contains("front") || lower.contains("frame") || lower.contains("door") {
                origin[1] += 8.;
            }
            if lower.contains("drawer") {
                origin[1] += 12.;
            }
            let a = axis(part.axes[0]);
            let b = axis(part.axes[1]);
            let mut corners = vec![];
            for (da, db) in [(0., 0.), (dims[a], 0.), (dims[a], dims[b]), (0., dims[b])] {
                let mut point = origin;
                point[a] += da;
                point[b] += db;
                let q = project(point, view, w, d, h);
                for k in 0..2 {
                    min[k] = min[k].min(q[k]);
                    max[k] = max[k].max(q[k]);
                }
                corners.push(q);
            }
            polygons.push((corners, part, i + 1));
        }
        let shift = [margin - min[0], margin + 3. - min[1]];
        scene.width = max[0] - min[0] + 2. * margin + 22.;
        scene.height = (max[1] - min[1] + 2. * margin + 6.).max(20. + parts.len() as f64 * 1.9);
        for (mut points, part, n) in polygons {
            for q in &mut points {
                q[0] += shift[0];
                q[1] += shift[1];
            }
            let center = [
                points.iter().map(|x| x[0]).sum::<f64>() / 4.,
                points.iter().map(|x| x[1]).sum::<f64>() / 4.,
            ];
            scene.shapes.push(Shape::Polygon {
                points,
                label: format!("{n}"),
                id: Some(part.id.clone()),
                fill: color(part, selected).into(),
                stroke: INK.into(),
            });
            scene.text(center[0], center[1], n.to_string(), 1.3);
            let x = scene.width - 22.;
            let y = 8. + n as f64 * 1.9;
            scene.text(x, y, format!("{n}. {}", part.name), 1.);
        }
        scene.text(
            3.,
            scene.height - 3.,
            "Select a numbered piece for its cut dimensions, joints and assembly step.",
            1.2,
        );
        if let Some(assembly) = design.assemblies.iter().find(|a| a.cabinet_id == id)
            && let Some(step) = assembly.steps.first()
        {
            scene.text(3., scene.height - 1., step.clone(), 1.0);
        }
        return scene;
    }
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
            if dimensions {
                scene.text(
                    x + 0.4,
                    y + o.height.inches() / 2.,
                    format!("{} x {}", o.width.display(), o.height.display()),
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
            scene.rect(
                margin + sink.center_x.inches() - bw / 2.,
                margin + 3. + d - sink.center_y.inches() - bd / 2.,
                bw,
                bd,
                "Sink envelope".into(),
                Some(sink.id.clone()),
                "#b9d8e4",
            );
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
            horizontal.display(),
        );
        scene.vdim(2., margin + 3., vertical.inches(), vertical.display());
        scene.text(
            margin,
            scene.height - 1.5,
            format!(
                "Depth to frame: {}; fronts project separately",
                c.depth.display()
            ),
            1.1,
        );
        if !matches!(view, View::Top | View::Bottom)
            && run.platform.enabled
            && c.kind != CabinetKind::Upper
        {
            scene.text(
                margin,
                scene.height - 3.,
                format!(
                    "Installed height includes {} platform",
                    run.platform.height.display()
                ),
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
pub fn plan_scene(
    p: &Project,
    _design: &Design,
    room_id: &str,
    selected: Option<&str>,
    dimensions: bool,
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
            "{} | Floor plan | ceiling {}",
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
        let first_depth = run
            .cabinets
            .iter()
            .filter(|c| c.row == 0 && c.kind != CabinetKind::Upper)
            .map(|c| c.depth.inches())
            .fold(0., f64::max);
        for c in &run.cabinets {
            let x = if c.row == 1 {
                run.length.inches() - c.offset.inches() - c.width.inches()
            } else {
                c.offset.inches()
            };
            let y = if c.row == 1 {
                first_depth + run.row_gap.inches()
            } else {
                0.
            };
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
            s.text(
                center[0] + margin - c.width.inches() * 0.3,
                center[1] + margin,
                if dimensions {
                    format!("{} | {}", c.name, c.width.display())
                } else {
                    c.name.clone()
                },
                1.6,
            );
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
            room.width.display(),
        );
        s.vdim(3., margin, room.depth.inches(), room.depth.display());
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
    let Some((room, run)) = p.rooms.iter().find_map(|room| {
        room.runs
            .iter()
            .find(|run| run.id == run_id)
            .map(|run| (room, run))
    }) else {
        return Scene::new(120., 90.);
    };
    let margin = 12.;
    let h = room.ceiling.inches();
    let mut s = Scene::new(run.length.inches() + margin * 2., h + margin * 2. + 6.);
    s.text(
        2.,
        3.,
        format!("{} | elevation face {} | {}", run.name, row + 1, room.name),
        2.,
    );
    s.line(margin, margin + h, margin + run.length.inches(), margin + h);
    s.line(margin, margin, margin + run.length.inches(), margin);
    for c in run.cabinets.iter().filter(|c| c.row == row) {
        let x = margin + c.offset.inches();
        let y = margin + h - c.mount_height.inches() - c.height.inches();
        let case_elevation = if c.kind == CabinetKind::Upper {
            c.mount_height.inches()
        } else if run.platform.enabled {
            run.platform.height.inches()
        } else {
            0.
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
            let fx = x + opening.x.inches() - 0.5;
            let fy =
                margin + h - case_elevation - opening.z.inches() - opening.height.inches() - 0.5;
            s.rect(
                fx,
                fy,
                opening.front_width.inches(),
                opening.front_height.inches(),
                String::new(),
                Some(c.id.clone()),
                "#f7efe0",
            );
            if c.sections
                .iter()
                .flat_map(|section| section.fronts.iter())
                .any(|front| front.id == opening.front_id && front.kind == FrontKind::DoorPair)
            {
                s.line(
                    fx + opening.front_width.inches() / 2.,
                    fy,
                    fx + opening.front_width.inches() / 2.,
                    fy + opening.front_height.inches(),
                );
            }
        }
        s.text(x + 1., y + 3., c.name.clone(), 1.4);
        if dimensions {
            s.text(
                x + 1.,
                y + 6.,
                format!("{} x {}", c.width.display(), c.height.display()),
                1.2,
            );
        }
    }
    if dimensions {
        s.hdim(
            margin,
            margin + h + 6.,
            run.length.inches(),
            run.length.display(),
        );
        s.vdim(2., margin, h, room.ceiling.display());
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
        s.hdim(m, m + h + 3., w, part.width.display());
        s.vdim(2., m, h, part.length.display());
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
            Shape::Text { x, y, text, size } => {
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
