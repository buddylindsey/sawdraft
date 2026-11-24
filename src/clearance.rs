//! Sourced manual operating envelopes. Closed fit and operation remain distinct facts.
use crate::{measure::Length, model::*, placement};
const Z: Length = Length::ZERO;
fn hash(value: &impl serde::Serialize) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for b in serde_json::to_vec(value).expect("serializable clearance inputs") {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
pub fn verification_basis(p: &Project, reserve: &OperatingClearance) -> String {
    let mut input = reserve.clone();
    input.verified_input_basis = None;
    let context = p.cabinet(&reserve.cabinet_id);
    hash(&(
        &input,
        context,
        &p.hardware,
        &p.hardware_defaults,
        &p.profiles,
        &p.materials,
    ))
}
pub fn installed_interval(p: &Project, c: &Cabinet) -> (Length, Length) {
    (
        c.offset - placement::panel_thickness(p, c, c.surfaces.left) - c.scribe_left,
        c.offset + c.width + placement::panel_thickness(p, c, c.surfaces.right) + c.scribe_right,
    )
}
pub fn reserved_interval(p: &Project, c: &Cabinet) -> (Length, Length) {
    let (mut a, mut b) = installed_interval(p, c);
    let left = p
        .operating_clearances
        .iter()
        .filter(|r| r.cabinet_id == c.id && r.side == ClearanceSide::Left)
        .map(|r| r.reserved_width)
        .max()
        .unwrap_or(Z)
        .max(Z);
    let right = p
        .operating_clearances
        .iter()
        .filter(|r| r.cabinet_id == c.id && r.side == ClearanceSide::Right)
        .map(|r| r.reserved_width)
        .max()
        .unwrap_or(Z)
        .max(Z);
    a = a - left;
    b = b + right;
    (a, b)
}
fn overlaps(a: Length, b: Length, c: Length, d: Length) -> bool {
    a < d && c < b
}
fn zone_overlap(a: &Zone, b: &Zone) -> bool {
    overlaps(a.x, a.x + a.width, b.x, b.x + b.width)
        && overlaps(a.y, a.y + a.depth, b.y, b.y + b.depth)
        && overlaps(a.z, a.z + a.height, b.z, b.z + b.height)
}
fn world(r: &Run, zone: &Zone) -> Zone {
    let pts = [
        (zone.x, zone.y),
        (zone.x + zone.width, zone.y),
        (zone.x, zone.y + zone.depth),
        (zone.x + zone.width, zone.y + zone.depth),
    ]
    .map(|(x, y)| {
        let (x, y) = match r.rotation.rem_euclid(360) {
            90 => (-y, x),
            180 => (-x, -y),
            270 => (y, -x),
            _ => (x, y),
        };
        (r.x + x, r.y + y)
    });
    let x = pts.iter().map(|p| p.0).min().unwrap();
    let y = pts.iter().map(|p| p.1).min().unwrap();
    Zone {
        x,
        y,
        width: pts.iter().map(|p| p.0).max().unwrap() - x,
        depth: pts.iter().map(|p| p.1).max().unwrap() - y,
        ..zone.clone()
    }
}
fn reserve_zone(p: &Project, r: &Run, c: &Cabinet, record: &OperatingClearance) -> Zone {
    let mut zone = placement::envelope(p, r, c);
    let (a, b) = installed_interval(p, c);
    match record.side {
        ClearanceSide::Left => {
            zone.x = if c.row == 0 {
                a - record.reserved_width
            } else {
                r.length - a
            };
            zone.width = record.reserved_width;
        }
        ClearanceSide::Right => {
            zone.x = if c.row == 0 {
                b
            } else {
                r.length - b - record.reserved_width
            };
            zone.width = record.reserved_width;
        }
        ClearanceSide::Front => {
            zone.y = if c.row == 0 {
                zone.y - record.reserved_width
            } else {
                zone.y + zone.depth
            };
            zone.depth = record.reserved_width;
        }
    }
    zone
}
fn appliance_zones(p: &Project, r: &Run, o: &ApplianceOpening) -> Vec<Zone> {
    let [x, y] = placement::row_origin(p, r, o.row, o.offset, o.width, Z);
    let mut result = vec![Zone {
        name: o.name.clone(),
        x,
        y,
        z: o.mount_height,
        width: o.width,
        depth: o.depth,
        height: o.height,
    }];
    for zone in o.service_zones.iter().chain(&o.door_swing_zones) {
        let [x, y] = placement::row_origin(p, r, o.row, o.offset + zone.x, zone.width, Z);
        let y = if o.row == 0 {
            y + zone.y
        } else {
            y + o.depth - zone.y - zone.depth
        };
        result.push(Zone {
            x,
            y,
            z: o.mount_height + zone.z,
            ..zone.clone()
        });
    }
    for panel in &o.enclosure_panels {
        let t = p.material(&panel.material_id).map_or(Z, |m| m.thickness);
        let offset = if panel.side == Alignment::Left {
            o.offset - t
        } else {
            o.offset + o.width
        };
        let [x, y] = placement::row_origin(p, r, o.row, offset, t, Z);
        result.push(Zone {
            name: "Enclosure panel".into(),
            x,
            y,
            z: panel.mount_height,
            width: t,
            depth: panel.depth,
            height: panel.height,
        });
    }
    result
}
/// Geometry errors also constrain insertion/fit. End reserves may share filler/fitting space.
pub fn geometry_issues(p: &Project) -> Vec<Issue> {
    let mut out = vec![];
    for reserve in &p.operating_clearances {
        let Some((room, run, c)) = p.cabinet(&reserve.cabinet_id) else {
            continue;
        };
        let mut reasons = vec![];
        let (a, b) = installed_interval(p, c);
        let (lo, hi) = match reserve.side {
            ClearanceSide::Left => (a - reserve.reserved_width, a),
            ClearanceSide::Right => (b, b + reserve.reserved_width),
            ClearanceSide::Front => (a, b),
        };
        if reserve.side != ClearanceSide::Front && (lo < Z || hi > run.length) {
            reasons.push("extends beyond the measured run".into());
        }
        let zone = world(run, &reserve_zone(p, run, c, reserve));
        if zone.x < Z
            || zone.y < Z
            || zone.x + zone.width > room.width
            || zone.y + zone.depth > room.depth
        {
            reasons.push("extends beyond the room".into());
        }
        if reserve.reserved_width > Z {
            for other_run in &room.runs {
                for other in &other_run.cabinets {
                    if other.id != c.id
                        && zone_overlap(
                            &zone,
                            &world(other_run, &placement::envelope(p, other_run, other)),
                        )
                    {
                        reasons.push(format!("intersects {}", other.name));
                        out.push(Issue {
                            severity: Severity::Error,
                            entity_id: other.id.clone(),
                            field: "operating_clearance".into(),
                            message: format!(
                                "{} intersects {} {:?} operating reserve",
                                other.name, c.name, reserve.side
                            ),
                        });
                    }
                }
            }
            for o in &room.obstacles {
                let cl = o.clearance;
                let other = Zone {
                    name: o.name.clone(),
                    x: o.x - cl,
                    y: o.y - cl,
                    z: o.z - cl,
                    width: o.width + cl * 2,
                    depth: o.depth + cl * 2,
                    height: o.height + cl * 2,
                };
                if zone_overlap(&zone, &other) {
                    reasons.push(format!("intersects {}", o.name));
                }
            }
            for other_run in &room.runs {
                for opening in &other_run.appliance_openings {
                    if appliance_zones(p, other_run, opening)
                        .iter()
                        .any(|other| zone_overlap(&zone, &world(other_run, other)))
                    {
                        reasons.push(format!(
                            "intersects appliance {} or its service/swing/panel zone",
                            opening.name
                        ));
                        out.push(Issue {
                            severity: Severity::Error,
                            entity_id: opening.id.clone(),
                            field: "operating_clearance".into(),
                            message: format!(
                                "{} intersects {} {:?} operating reserve",
                                opening.name, c.name, reserve.side
                            ),
                        });
                    }
                }
            }
        }
        for reason in reasons {
            out.push(Issue {
                severity: Severity::Error,
                entity_id: c.id.clone(),
                field: "operating_clearance".into(),
                message: format!("{} {:?} operating reserve {reason}", c.name, reserve.side),
            });
        }
    }
    out
}
/// Checks needed for normal access and exposed ends of a straight wall run.
pub fn required_sides(p: &Project, c: &Cabinet) -> Vec<ClearanceSide> {
    let Some((_, run, _)) = p.cabinet(&c.id) else {
        return vec![];
    };
    let has_front = c.sections.iter().any(|s| {
        s.fronts.iter().any(|f| {
            matches!(
                f.kind,
                FrontKind::Drawer | FrontKind::Door | FrontKind::DoorPair
            )
        })
    });
    if !has_front {
        return vec![];
    }
    let mut sides = vec![ClearanceSide::Front];
    if run.kind == RunKind::Wall {
        let band: Vec<_> = run
            .cabinets
            .iter()
            .filter(|other| {
                other.row == c.row
                    && overlaps(
                        c.mount_height,
                        c.mount_height + c.height,
                        other.mount_height,
                        other.mount_height + other.height,
                    )
            })
            .collect();
        if band.iter().all(|other| other.offset >= c.offset) {
            sides.push(ClearanceSide::Left);
        }
        if band
            .iter()
            .all(|other| other.offset + other.width <= c.offset + c.width)
        {
            sides.push(ClearanceSide::Right);
        }
    }
    for o in &run.appliance_openings {
        if o.row == c.row
            && overlaps(
                c.mount_height,
                c.mount_height + c.height,
                o.mount_height,
                o.mount_height + o.height,
            )
        {
            let side = if o.offset + o.width <= c.offset {
                ClearanceSide::Left
            } else {
                ClearanceSide::Right
            };
            if !sides.contains(&side) {
                sides.push(side);
            }
        }
    }
    sides
}
pub fn issues(p: &Project) -> Vec<Issue> {
    let mut out = geometry_issues(p);
    for room in &p.rooms {
        for run in &room.runs {
            for c in &run.cabinets {
                let records: Vec<_> = p
                    .operating_clearances
                    .iter()
                    .filter(|r| r.cabinet_id == c.id)
                    .collect();
                for side in required_sides(p, c)
                    .into_iter()
                    .filter(|side| !records.iter().any(|r| r.side == *side))
                {
                    out.push(Issue{severity:Severity::Provisional,entity_id:c.id.clone(),field:"operating_clearance".into(),message:format!("{} {:?}: Operating clearance unverified — record the affected wall/end/access or appliance condition and applicable evidence",c.name,side)});
                }
                for r in records {
                    let reason = if r.reserved_width < r.required_gap + r.pull_projection {
                        Some(
                            "reserved width is less than required opening gap plus pull projection",
                        )
                    } else if r.source.trim().is_empty()
                        || r.applicability.trim().is_empty()
                        || r.site_condition.trim().is_empty()
                        || r.opening_degrees.is_none()
                    {
                        Some(
                            "source, applicability, site condition and intended opening angle are required",
                        )
                    } else if r.verified_input_basis.as_deref()
                        != Some(verification_basis(p, r).as_str())
                    {
                        Some("evidence is unconfirmed or its cabinet/hardware/site inputs changed")
                    } else {
                        None
                    };
                    if let Some(reason) = reason {
                        out.push(Issue {
                            severity: Severity::Provisional,
                            entity_id: c.id.clone(),
                            field: "operating_clearance".into(),
                            message: format!(
                                "{} {:?}: Operating clearance unverified — {reason}",
                                c.name, r.side
                            ),
                        });
                    }
                }
            }
        }
    }
    out
}
#[derive(Clone, Debug)]
pub struct WidthTerm {
    pub name: String,
    pub start: Length,
    pub end: Length,
}
#[derive(Clone, Debug)]
pub struct WidthChain {
    pub measured: Length,
    pub terms: Vec<WidthTerm>,
    pub occupied: Length,
    pub remaining: Length,
    pub conflicts: Vec<String>,
}
pub fn width_chain(
    p: &Project,
    run_id: &str,
    row: u8,
    z: Length,
    height: Length,
) -> Option<WidthChain> {
    let (_, r) = crate::layout::run(p, run_id)?;
    let mut terms = vec![];
    let mut add = |name: String, start: Length, end: Length| {
        if end > start {
            terms.push(WidthTerm { name, start, end });
        }
    };
    add("Left filler".into(), Z, r.filler_left);
    add("Right filler".into(), r.length - r.filler_right, r.length);
    add(
        "Fitting reserve · total at right end".into(),
        r.length - r.filler_right - r.fitting_allowance,
        r.length - r.filler_right,
    );
    for c in r.cabinets.iter().filter(|c| {
        c.row == row && overlaps(z, z + height, c.mount_height, c.mount_height + c.height)
    }) {
        add(format!("{} body", c.name), c.offset, c.offset + c.width);
        let (a, b) = installed_interval(p, c);
        let (l, h) = reserved_interval(p, c);
        add(
            format!("{} left panel / installed scribe", c.name),
            a,
            c.offset,
        );
        add(
            format!("{} right panel / installed scribe", c.name),
            c.offset + c.width,
            b,
        );
        add(format!("{} left operating reserve", c.name), l, a);
        add(format!("{} right operating reserve", c.name), b, h);
    }
    for o in r.appliance_openings.iter().filter(|o| {
        o.row == row && overlaps(z, z + height, o.mount_height, o.mount_height + o.height)
    }) {
        add(format!("{} opening", o.name), o.offset, o.offset + o.width);
    }
    let mut intervals: Vec<_> = terms
        .iter()
        .map(|t| (t.start.max(Z), t.end.min(r.length)))
        .collect();
    intervals.sort();
    let mut end = Z;
    let mut occupied = Z;
    for (a, b) in intervals {
        if b > a && b > end {
            occupied = occupied + b - a.max(end);
            end = b;
        }
    }
    Some(WidthChain {
        measured: r.length,
        terms,
        occupied,
        remaining: r.length - occupied,
        conflicts: crate::layout::conflicts(p, run_id)
            .into_iter()
            .map(|i| i.message)
            .collect(),
    })
}
