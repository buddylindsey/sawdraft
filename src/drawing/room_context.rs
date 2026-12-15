//! Visual context for externally supplied counters, sinks and faucets. No fabrication parts.
use super::*;

pub(super) fn add(scene: &mut Scene, p: &Project, run: &Run, row: u8, margin: f64, ceiling: f64) {
    let mut spans: Vec<(Length, Length, Length)> = run
        .cabinets
        .iter()
        .filter(|c| {
            c.row == row
                && matches!(c.kind, CabinetKind::Base | CabinetKind::Sink)
                && crate::full_height::group(p, &c.id).is_none()
        })
        .map(|c| (c.offset, c.offset + c.width, c.mount_height + c.height))
        .collect();
    for opening in run.appliance_openings.iter().filter(|o| {
        o.row == row
            && !o.reserved_space
            && o.mount_height == Length::ZERO
            && matches!(
                o.kind,
                ApplianceKind::Dishwasher
                    | ApplianceKind::IceMachine
                    | ApplianceKind::WineCooler
                    | ApplianceKind::Other
            )
            && o.height <= run.base_cabinet_height() + Length::whole(1)
    }) {
        let neighbor = spans
            .iter()
            .find(|(a, b, _)| *a == opening.offset + opening.width || *b == opening.offset)
            .map(|(_, _, top)| *top)
            .unwrap_or(run.base_cabinet_height());
        spans.push((opening.offset, opening.offset + opening.width, neighbor));
    }
    spans.sort_by_key(|(start, _, top)| (*top, *start));
    let mut merged: Vec<(Length, Length, Length)> = vec![];
    for span in spans {
        if let Some(last) = merged.last_mut()
            && last.2 == span.2
            && last.1 == span.0
        {
            last.1 = span.1;
        } else {
            merged.push(span);
        }
    }
    if run.countertop_visible && run.external_top_thickness > Length::ZERO {
        let [red, green, blue] = run.countertop_color;
        let fill = format!("#{red:02x}{green:02x}{blue:02x}");
        for (start, end, top) in merged {
            scene.rect(
                margin + start.inches(),
                margin + ceiling - (top + run.external_top_thickness).inches(),
                (end - start).inches(),
                run.external_top_thickness.inches(),
                "Countertop preview · external supplier".into(),
                None,
                &fill,
            );
        }
    }
    for c in run
        .cabinets
        .iter()
        .filter(|c| c.row == row && !c.sinks.is_empty())
    {
        let surface = c.mount_height + c.height + run.external_top_thickness;
        let y = margin + ceiling - surface.inches();
        for sink in &c.sinks {
            let x = margin + c.offset.inches() + sink.center_x.inches();
            let width = sink.width.inches();
            if sink.shape == SinkShape::Round {
                let points = (0..24)
                    .map(|i| {
                        let angle = i as f64 * std::f64::consts::TAU / 24.;
                        [x + width / 2. * angle.cos(), y + 0.45 * angle.sin()]
                    })
                    .collect();
                scene.shapes.push(Shape::Polygon {
                    points,
                    label: "Round sink rim (schematic)".into(),
                    id: None,
                    fill: "#e5e9e7".into(),
                    stroke: INK.into(),
                });
            } else {
                scene.rect(
                    x - width / 2.,
                    y - 0.4,
                    width,
                    0.8,
                    "Sink rim (schematic)".into(),
                    None,
                    "#e5e9e7",
                );
            }
            for index in 0..sink.faucet_count {
                let fx =
                    x - width / 2. + width * (index as f64 + 1.) / (sink.faucet_count as f64 + 1.);
                match sink.faucet_style {
                    FaucetStyle::Gooseneck => {
                        scene.line(fx, y, fx, y - 7.);
                        let center = [fx + 2., y - 7.];
                        let mut previous = [fx, y - 7.];
                        for step in 1..=12 {
                            let angle =
                                std::f64::consts::PI + std::f64::consts::PI * step as f64 / 12.;
                            let next = [center[0] + 2. * angle.cos(), center[1] + 2. * angle.sin()];
                            scene.line(previous[0], previous[1], next[0], next[1]);
                            previous = next;
                        }
                        scene.line(fx + 4., y - 7., fx + 4., y - 6.);
                    }
                    FaucetStyle::Compact => {
                        scene.line(fx, y, fx, y - 3.);
                        scene.line(fx, y - 3., fx + 3., y - 3.);
                        scene.line(fx + 3., y - 3., fx + 3., y - 2.);
                    }
                }
                scene.line(fx - 0.8, y, fx + 0.8, y);
            }
        }
    }
}
