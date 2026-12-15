//! Island-local projections. No legacy room coordinates or invented counter overhangs.
use super::*;
use crate::{layout, placement};
const Z: Length = Length::ZERO;
const M: f64 = 18.;
const MY: f64 = 12.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandView {
    Top,
    Left,
    Right,
}
#[derive(Clone)]
struct Item {
    id: String,
    name: String,
    row: u8,
    zone: Zone,
    fill: &'static str,
}
fn items(p: &Project, r: &Run) -> Vec<Item> {
    let mut out = r
        .cabinets
        .iter()
        .map(|c| Item {
            id: c.id.clone(),
            name: c.name.clone(),
            row: c.row,
            zone: placement::envelope(p, r, c),
            fill: WOOD,
        })
        .collect::<Vec<_>>();
    for o in &r.appliance_openings {
        out.push(Item {
            id: o.id.clone(),
            name: o.name.clone(),
            row: o.row,
            zone: placement::appliance_envelope(p, r, o),
            fill: if o.reserved_space {
                "#eeede4"
            } else {
                "#d6e2e7"
            },
        });
        for panel in &o.enclosure_panels {
            let t = p.material(&panel.material_id).map_or(Z, |m| m.thickness);
            let offset = if panel.side == Alignment::Left {
                o.offset - t
            } else {
                o.offset + o.width
            };
            let [x, y] = placement::row_origin(p, r, o.row, offset, t, Z);
            out.push(Item {
                id: o.id.clone(),
                name: "Enclosure panel".into(),
                row: o.row,
                zone: Zone {
                    name: panel.id.clone(),
                    x,
                    y,
                    z: panel.mount_height,
                    width: t,
                    depth: panel.depth,
                    height: panel.height,
                },
                fill: PANEL,
            });
        }
    }
    out
}
fn polygon(s: &mut Scene, x: f64, y: f64, w: f64, h: f64, item: &Item, selected: Option<&str>) {
    s.shapes.push(Shape::Polygon {
        points: vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
        label: item.name.clone(),
        id: Some(item.id.clone()),
        fill: if selected == Some(item.id.as_str()) {
            SELECTED
        } else {
            item.fill
        }
        .into(),
        stroke: if selected == Some(item.id.as_str()) {
            "#226535"
        } else {
            INK
        }
        .into(),
    });
}

fn depth_dimension(s: &mut Scene, x: f64, y: f64, h: f64, value: Length) {
    s.line(x, y, x, y + h);
    s.line(x - 0.7, y, x + 0.7, y);
    s.line(x - 0.7, y + h, x + 0.7, y + h);
    s.measurement(0.5, y + h * 0.5, vec![value], vec!["", ""], 1.3);
}

/// Cabinet and reserved-appliance envelopes, not a countertop fabrication plan.
pub fn island_scene(
    p: &Project,
    design: &Design,
    run_id: &str,
    view: IslandView,
    selected: Option<&str>,
    dimensions: bool,
    upper_band: bool,
) -> Scene {
    let Some((room, r)) = layout::run(p, run_id).filter(|(_, r)| r.kind == RunKind::Island) else {
        return Scene::new(100., 60.);
    };
    let mut all = items(p, r);
    if view != IslandView::Top {
        let mut seen = std::collections::BTreeSet::new();
        for part in design
            .parts
            .iter()
            .filter(|part| part.run_id == r.id && part.role == "platform")
        {
            if !seen.insert(&part.id) {
                continue;
            }
            let Some((_, _, c)) = p.cabinet(&part.cabinet_id) else {
                continue;
            };
            let local = crate::engine::part_zone(part);
            let [x, y] = placement::body_origin(p, r, c);
            let zone = Zone {
                name: part.name.clone(),
                x: if c.row == 0 {
                    x + local.x
                } else {
                    x + c.width - local.x - local.width
                },
                y: if c.row == 0 {
                    y + c.depth - local.y - local.depth
                } else {
                    y + local.y
                },
                z: placement::base_height(r, c) + local.z,
                width: local.width,
                depth: local.depth,
                height: local.height,
            };
            all.push(Item {
                id: c.id.clone(),
                name: part.name.clone(),
                row: c.row,
                zone,
                fill: "#675240",
            });
        }
    }
    let floor_items = all
        .iter()
        .filter(|i| i.zone.z < r.counter_height && i.zone.z + i.zone.height > Z)
        .collect::<Vec<_>>();
    let actual_min = floor_items.iter().map(|i| i.zone.y).min().unwrap_or(Z);
    let actual_max = floor_items
        .iter()
        .map(|i| i.zone.y + i.zone.depth)
        .max()
        .unwrap_or(Z);
    let rear = placement::island_rear_plane(p, r);
    if view == IslandView::Top {
        let z = if upper_band {
            r.counter_height + r.upper_gap
        } else {
            Z
        };
        let band_h = if upper_band {
            r.effective_ceiling(room.ceiling) - z - r.ceiling_allowance
        } else {
            r.base_cabinet_height()
        };
        let visible = all
            .iter()
            .filter(|i| i.zone.z < z + band_h && z < i.zone.z + i.zone.height)
            .collect::<Vec<_>>();
        let lane_front = visible
            .iter()
            .filter(|i| i.row == 0)
            .map(|i| i.zone.depth)
            .max()
            .unwrap_or(Length::whole(24));
        let lane_back = visible
            .iter()
            .filter(|i| i.row == 1)
            .map(|i| i.zone.depth)
            .max()
            .unwrap_or(Length::whole(24));
        let front_y = visible
            .iter()
            .filter(|i| i.row == 0)
            .map(|i| i.zone.y)
            .min()
            .unwrap_or(if rear == Z { -lane_front } else { Z });
        let back_y = rear + r.row_gap;
        let min_y = visible
            .iter()
            .map(|i| i.zone.y)
            .chain([front_y, actual_min])
            .min()
            .unwrap();
        let max_y = visible
            .iter()
            .map(|i| i.zone.y + i.zone.depth)
            .chain([back_y + lane_back, actual_max])
            .max()
            .unwrap();
        let min_x = all.iter().map(|i| i.zone.x).chain([Z]).min().unwrap();
        let max_x = all
            .iter()
            .map(|i| i.zone.x + i.zone.width)
            .chain([r.length])
            .max()
            .unwrap();
        let dx = |x: Length| M + (x - min_x).inches();
        let dy = |y: Length| MY + (y - min_y).inches();
        let mut s = Scene::new(
            (max_x - min_x).inches() + M * 2.,
            (max_y - min_y).inches() + MY * 2. + 8.,
        );
        s.text(dx(Z), dy(front_y) - 5., "FRONT SIDE  ↑", 1.5);
        s.text(
            dx(Z),
            dy(back_y + lane_back) + 4.,
            "BACK SIDE  ↓  · mirrored from its elevation",
            1.3,
        );
        if dimensions {
            s.hdim(dx(Z), 2., r.length.inches(), r.length);
        }
        for row in [0, 1] {
            let (y, depth) = if row == 0 {
                (front_y, lane_front)
            } else {
                (back_y, lane_back)
            };
            for gap in layout::gaps(p, run_id, row, z, band_h) {
                let width = gap.end - gap.start;
                let [x, _] = placement::row_origin(p, r, row, gap.start, width, Z);
                let item = Item {
                    id: gap_id(&gap),
                    name: format!("Empty space {}", width),
                    row,
                    zone: Zone {
                        name: String::new(),
                        x,
                        y,
                        z,
                        width,
                        depth,
                        height: band_h,
                    },
                    fill: "#f0f2e8",
                };
                polygon(
                    &mut s,
                    dx(x),
                    dy(y),
                    width.inches(),
                    depth.inches(),
                    &item,
                    selected,
                );
                s.text(
                    dx(x) + 1.,
                    dy(y) + depth.inches() / 2. - 2.,
                    if width < Length::whole(18) {
                        "+"
                    } else {
                        "+ Add here"
                    },
                    1.3,
                );
                s.measurement(
                    dx(x) + 1.,
                    dy(y) + depth.inches() / 2. + 2.,
                    vec![width],
                    if width < Length::whole(18) {
                        vec!["", ""]
                    } else {
                        vec!["", " free"]
                    },
                    1.2,
                );
            }
        }
        for item in &visible {
            let b = &item.zone;
            polygon(
                &mut s,
                dx(b.x),
                dy(b.y),
                b.width.inches(),
                b.depth.inches(),
                item,
                selected,
            );
            let edge = if item.row == 0 { b.y } else { b.y + b.depth };
            // The extra parallel stroke marks the front-facing edge, not another panel.
            s.line(dx(b.x), dy(edge), dx(b.x + b.width), dy(edge));
            s.line(
                dx(b.x),
                dy(edge) + if item.row == 0 { 1. } else { -1. },
                dx(b.x + b.width),
                dy(edge) + if item.row == 0 { 1. } else { -1. },
            );
        }
        // Sink envelopes use the cabinet's actual mirrored local axes; symbols are schematic.
        for c in r
            .cabinets
            .iter()
            .filter(|c| c.kind != CabinetKind::Upper && !upper_band)
        {
            let [x, y] = placement::body_origin(p, r, c);
            for sink in &c.sinks {
                let sx = if c.row == 0 {
                    x + sink.center_x - sink.width / 2
                } else {
                    x + c.width - sink.center_x - sink.width / 2
                };
                let sy = if c.row == 0 {
                    y + c.depth - sink.center_y - sink.depth / 2
                } else {
                    y + sink.center_y - sink.depth / 2
                };
                if sink.shape == SinkShape::Round {
                    s.shapes.push(Shape::Circle {
                        x: dx(sx + sink.width / 2),
                        y: dy(sy + sink.depth / 2),
                        r: sink.width.inches() / 2.,
                        fill: "#c4dfe8".into(),
                        stroke: INK.into(),
                    });
                } else {
                    s.rect(
                        dx(sx),
                        dy(sy),
                        sink.width.inches(),
                        sink.depth.inches(),
                        String::new(),
                        None,
                        "#c4dfe8",
                    );
                }
            }
        }
        let visible_bounds = visible
            .iter()
            .map(|i| (i.zone.y, i.zone.y + i.zone.depth))
            .collect::<Vec<_>>();
        for item in visible {
            let b = &item.zone;
            if b.width >= Length::whole(8) && b.depth >= Length::whole(6) {
                let y = dy(b.y) + b.depth.inches() / 2.;
                s.text(dx(b.x) + 1., y - 4., &item.name, 1.4);
                if dimensions {
                    s.measurement(dx(b.x) + 1., y, vec![b.width], vec!["W ", ""], 1.3);
                    s.measurement(dx(b.x) + 1., y + 4., vec![b.depth], vec!["D ", ""], 1.3);
                }
            }
        }
        let shown_min = visible_bounds.iter().map(|z| z.0).min().unwrap_or(Z);
        let shown_max = visible_bounds.iter().map(|z| z.1).max().unwrap_or(Z);
        if dimensions && shown_max > shown_min {
            depth_dimension(
                &mut s,
                4.,
                dy(shown_min),
                (shown_max - shown_min).inches(),
                shown_max - shown_min,
            );
        }
        if dimensions && r.row_gap > Z {
            s.measurement(
                dx(r.length / 2),
                dy(front_y) - 5.,
                vec![r.row_gap],
                if upper_band {
                    vec!["Base back gap: ", ""]
                } else {
                    vec!["Between backs: ", ""]
                },
                1.2,
            );
        }
        s
    } else {
        if all.is_empty() {
            let mut s = Scene::new(100., 40.);
            s.text(
                10.,
                15.,
                "No cabinets or appliances on this island yet.",
                1.5,
            );
            s.text(10., 22., "Use Front, Back or Top down to add them.", 1.3);
            return s;
        }
        let min_y = all.iter().map(|i| i.zone.y).min().unwrap_or(Z);
        let max_y = all
            .iter()
            .map(|i| i.zone.y + i.zone.depth)
            .max()
            .unwrap_or(Length::whole(24));
        let h = all
            .iter()
            .map(|i| i.zone.z + i.zone.height)
            .max()
            .unwrap_or(r.base_cabinet_height());
        let depth = max_y - min_y;
        let px = |b: &Zone| {
            if view == IslandView::Left {
                M + (max_y - b.y - b.depth).inches()
            } else {
                M + (b.y - min_y).inches()
            }
        };
        let mut s = Scene::new(depth.inches() + M * 2., h.inches() + MY * 2. + 5.);
        let mut ordered = all;
        ordered.sort_by_key(|i| {
            if view == IslandView::Left {
                -i.zone.x
            } else {
                i.zone.x + i.zone.width
            }
        });
        for item in ordered {
            let b = &item.zone;
            let x = px(b);
            let y = MY + (h - b.z - b.height).inches();
            polygon(
                &mut s,
                x,
                y,
                b.depth.inches(),
                b.height.inches(),
                &item,
                selected,
            );
            if b.depth >= Length::whole(8) && b.height >= Length::whole(8) {
                let mid = y + b.height.inches() / 2.;
                s.text(x + 1., mid - 4., &item.name, 1.4);
                if dimensions {
                    s.measurement(x + 1., mid, vec![b.depth], vec!["D ", ""], 1.2);
                    s.measurement(x + 1., mid + 4., vec![b.height], vec!["Box ", ""], 1.2);
                }
            }
        }
        s.line(M, MY + h.inches(), M + depth.inches(), MY + h.inches());
        if dimensions {
            s.hdim(M, 2., depth.inches(), depth);
            depth_dimension(&mut s, 4., MY, h.inches(), h);
        }
        let (left, right) = if view == IslandView::Left {
            ("BACK SIDE", "FRONT SIDE")
        } else {
            ("FRONT SIDE", "BACK SIDE")
        };
        s.text(M, MY + h.inches() + 4., left, 1.2);
        s.text(
            M + (depth.inches() - 12.).max(12.),
            MY + h.inches() + 4.,
            right,
            1.2,
        );
        s
    }
}
