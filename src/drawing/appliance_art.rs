//! Shared dimension-scaled appliance details for native and printed elevations.
use super::*;

pub(crate) fn appliance_art(o: &ApplianceOpening, x: f64, y: f64, w: f64, h: f64) -> Vec<Shape> {
    let mut s = Scene::new(w, h);
    if o.reserved_space {
        return s.shapes;
    }
    let dark = "#303837";
    let mut face = Face {
        scene: &mut s,
        x,
        y,
        w,
        h,
    };
    match o.kind {
        ApplianceKind::Range | ApplianceKind::WallOven => {
            face.rect(0.08, 0.34, 0.84, 0.51, dark, "Oven window");
            face.rect(0.13, 0.40, 0.74, 0.37, "#46504f", "Oven inner glass");
            face.line(0.18, 0.26, 0.82, 0.26);
            for i in 0..4 {
                face.knob(0.2 + i as f64 * 0.2, 0.13, w * 0.033);
            }
        }
        ApplianceKind::Dishwasher => {
            face.rect(0.05, 0.04, 0.9, 0.075, dark, "Dishwasher controls");
            face.line(0.24, 0.19, 0.76, 0.19);
            face.line(0.06, 0.92, 0.94, 0.92);
        }
        ApplianceKind::Refrigerator => {
            face.line(0., 0.72, 1., 0.72);
            face.line(0.5, 0., 0.5, 0.72);
            face.line(0.44, 0.32, 0.44, 0.53);
            face.line(0.56, 0.32, 0.56, 0.53);
            face.line(0.24, 0.8, 0.76, 0.8);
        }
        ApplianceKind::Freezer => {
            face.line(0.09, 0.3, 0.09, 0.56);
            face.rect(0.07, 0.1, 0.2, 0.045, dark, "Freezer display");
            for i in 0..3 {
                face.line(0.07, 0.91 + i as f64 * 0.02, 0.93, 0.91 + i as f64 * 0.02);
            }
        }
        ApplianceKind::RangeHood => {
            // The enclosing rectangle remains the measured installation envelope.
            face.rect(0., 0., 1., 1., "#fcfbf7", "Hood envelope background");
            face.rect(0.34, 0., 0.32, 0.54, "#dce0de", "Hood chimney");
            face.scene.shapes.push(Shape::Polygon {
                points: vec![
                    [x + w * 0.34, y + h * 0.5],
                    [x + w * 0.66, y + h * 0.5],
                    [x + w * 0.98, y + h * 0.83],
                    [x + w * 0.02, y + h * 0.83],
                ],
                label: "Hood canopy".into(),
                id: None,
                fill: "#cdd2d0".into(),
                stroke: INK.into(),
            });
            face.rect(0.02, 0.83, 0.96, 0.14, "#626c68", "Hood vent");
            for i in 0..3 {
                face.knob(0.43 + i as f64 * 0.07, 0.9, h * 0.018);
            }
        }
        ApplianceKind::Cooktop => {
            face.rect(0., 0.05, 1., 0.9, "#444e4b", "Cooktop edge");
            for i in 0..4 {
                face.knob(0.59 + i as f64 * 0.1, 0.5, (h * 0.28).min(w * 0.018));
            }
        }
        ApplianceKind::Microwave => {
            face.rect(0.06, 0.12, 0.7, 0.76, "#303d3a", "Microwave window");
            face.line(0.72, 0.25, 0.72, 0.75);
            face.rect(0.81, 0.15, 0.14, 0.16, "#607f6e", "Microwave display");
            for i in 0..3 {
                for j in 0..3 {
                    face.knob(0.82 + j as f64 * 0.055, 0.45 + i as f64 * 0.16, w * 0.009);
                }
            }
        }
        ApplianceKind::WineCooler => face.cooler(),
        ApplianceKind::IceMachine => {
            face.rect(0.06, 0.04, 0.88, 0.14, dark, "Ice machine controls");
            face.line(0.22, 0.29, 0.78, 0.29);
            for i in 0..4 {
                face.line(0.06, 0.84 + i as f64 * 0.035, 0.94, 0.84 + i as f64 * 0.035);
            }
        }
        ApplianceKind::Other => {
            let name = o.name.to_lowercase();
            if ["fridge", "refrigerator", "beverage"]
                .iter()
                .any(|word| name.contains(word))
            {
                face.cooler();
            } else {
                face.line(0.24, 0.14, 0.76, 0.14);
            }
        }
    }
    s.shapes
}

struct Face<'a> {
    scene: &'a mut Scene,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
impl Face<'_> {
    #[allow(clippy::too_many_arguments)]
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, label: &str) {
        self.scene.rect(
            self.x + x * self.w,
            self.y + y * self.h,
            w * self.w,
            h * self.h,
            label.into(),
            None,
            fill,
        );
    }
    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        self.scene.line(
            self.x + x1 * self.w,
            self.y + y1 * self.h,
            self.x + x2 * self.w,
            self.y + y2 * self.h,
        );
    }
    fn knob(&mut self, x: f64, y: f64, radius: f64) {
        self.scene.shapes.push(Shape::Circle {
            x: self.x + x * self.w,
            y: self.y + y * self.h,
            r: radius.min(self.h * 0.15),
            fill: "#aab4af".into(),
            stroke: INK.into(),
        });
    }
    fn cooler(&mut self) {
        self.rect(0.1, 0.09, 0.8, 0.78, "#40504d", "Cooler glass");
        for i in 1..5 {
            self.line(0.13, 0.12 + i as f64 * 0.14, 0.87, 0.12 + i as f64 * 0.14);
        }
        self.line(0.05, 0.22, 0.05, 0.58);
        self.line(0.09, 0.94, 0.91, 0.94);
    }
}
