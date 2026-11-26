//! One crown owner and installed envelope for editing, sizing, drawing and trim requirements.
use crate::{measure::Length, model::*};
const Z: Length = Length::ZERO;
pub fn height(spec: Option<&CrownSpec>) -> Length {
    spec.map_or(Z, |s| s.height)
}
#[derive(Clone, Debug)]
pub struct Owner {
    pub id: String,
    pub cabinet_id: String,
    pub group: bool,
}
pub fn owner(p: &Project, id: &str) -> Option<Owner> {
    for run in p.rooms.iter().flat_map(|r| &r.runs) {
        if let Some(g) = run.built_ins.iter().find(|g| {
            g.id == id
                || g.columns
                    .iter()
                    .any(|col| col.modules.iter().any(|m| m == id))
        }) {
            let top = g.columns.first()?.modules.last()?;
            return Some(Owner {
                id: g.id.clone(),
                cabinet_id: top.clone(),
                group: true,
            });
        }
        if let Some(c) = run.cabinets.iter().find(|c| {
            c.id == id
                && (c.kind == CabinetKind::Upper
                    || c.kind == CabinetKind::Tall && c.omit_tall_middle_shelf)
        }) {
            let top = c
                .stack_group
                .as_ref()
                .and_then(|group| {
                    run.cabinets
                        .iter()
                        .filter(|m| m.stack_group.as_ref() == Some(group))
                        .max_by_key(|m| m.stack_order)
                })
                .unwrap_or(c);
            return Some(Owner {
                id: top.id.clone(),
                cabinet_id: top.id.clone(),
                group: false,
            });
        }
    }
    None
}
pub fn spec<'a>(p: &'a Project, owner: &Owner) -> Option<&'a CrownSpec> {
    if owner.group {
        p.rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.built_ins)
            .find(|g| g.id == owner.id)?
            .crown
            .as_ref()
    } else {
        p.cabinet(&owner.id)?.2.crown.as_ref()
    }
}
pub fn validate(p: &Project) -> Result<(), String> {
    let valid = |s: &CrownSpec| s.height > Z && s.projection >= Z;
    for r in p.rooms.iter().flat_map(|r| &r.runs) {
        for g in &r.built_ins {
            if g.crown.as_ref().is_some_and(|s| !valid(s)) {
                return Err(
                    "Crown needs positive installed height and nonnegative projection".into(),
                );
            }
        }
        for c in r.cabinets.iter().filter(|c| c.crown.is_some()) {
            let o = owner(p, &c.id).ok_or("Crown belongs on a bookcase or upper cabinet")?;
            if o.group || o.id != c.id {
                return Err(
                    "Only the top upper owns crown; built-in/bookcase trim belongs to the group"
                        .into(),
                );
            }
            if !valid(c.crown.as_ref().unwrap()) {
                return Err(
                    "Crown needs positive installed height and nonnegative projection".into(),
                );
            }
        }
    }
    Ok(())
}
/// Change one resolved assembly, then use the existing resizing and physical-work preview seam.
pub fn configure(p: &Project, id: &str, crown: Option<CrownSpec>) -> Result<Project, String> {
    let o = owner(p, id).ok_or("Select a bookcase or upper cabinet for crown")?;
    let mut next = p.clone();
    let run_id = p
        .cabinet(&o.cabinet_id)
        .ok_or("Missing crown top module")?
        .1
        .id
        .clone();
    if o.group {
        next.rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .flat_map(|r| &mut r.built_ins)
            .find(|g| g.id == o.id)
            .unwrap()
            .crown = crown;
    } else {
        next.cabinet_mut(&o.id).unwrap().crown = crown;
    }
    validate(&next)?;
    if o.group {
        next = crate::layout::resize_built_in_geometry(&next, &o.id)?;
        crate::bookcase::normalize(&mut next, Some(p))?;
    } else {
        let (_, run, c) = next.cabinet(&o.id).unwrap();
        if c.above_appliance.is_some() {
            crate::layout::update_linked_uppers(&mut next, &run_id)?;
        } else if run.auto_upper_height {
            crate::upper_layout::resize_uppers(&mut next, &run_id)?;
            crate::planning::sync_stacks(&mut next, Some(p))?;
        }
    }
    let old_errors = crate::engine::calculate_safely(p).issues;
    let calculated = crate::engine::calculate_safely(&next);
    if let Some(issue) = calculated.issues.iter().find(|i| {
        i.severity == Severity::Error
            && !old_errors.iter().any(|old| {
                old.severity == Severity::Error
                    && old.entity_id == i.entity_id
                    && old.field == i.field
                    && old.message == i.message
            })
    }) {
        return Err(issue.message.clone());
    }
    Ok(next)
}
fn overlaps(a: Length, b: Length, c: Length, d: Length) -> bool {
    a < d && c < b
}
pub fn requirements(p: &Project) -> Vec<CrownRequirement> {
    let mut out = vec![];
    for run in p.rooms.iter().flat_map(|r| &r.runs) {
        for g in &run.built_ins {
            let Some(spec) = &g.crown else {
                continue;
            };
            let Some(top) = g.columns.first().and_then(|col| col.modules.last()) else {
                continue;
            };
            out.push(CrownRequirement {
                id: format!("{}/crown", g.id),
                owner_id: g.id.clone(),
                cabinet_id: top.clone(),
                run_id: run.id.clone(),
                name: g.name.clone(),
                spec: spec.clone(),
                row: g.row,
                offset: g.offset,
                width: g.width,
                depth: g.depth,
                bottom: g.height - g.ceiling_allowance - g.top_trim - spec.height,
                left_extension: Z,
                right_extension: Z,
                left_return: false,
                right_return: false,
                coverage: Z,
            });
        }
        for c in &run.cabinets {
            if let Some(spec) = &c.crown {
                out.push(CrownRequirement {
                    id: format!("{}/crown", c.id),
                    owner_id: c.id.clone(),
                    cabinet_id: c.id.clone(),
                    run_id: run.id.clone(),
                    name: c.name.clone(),
                    spec: spec.clone(),
                    row: c.row,
                    offset: c.offset,
                    width: c.width,
                    depth: c.depth,
                    bottom: c.mount_height + c.height,
                    left_extension: Z,
                    right_extension: Z,
                    left_return: false,
                    right_return: false,
                    coverage: Z,
                });
            }
        }
    }
    // Return only exposed ends. Matching neighbors share their front line; bounded run ends
    // receive a fitted termination rather than an invented overhang through the boundary.
    for crown in &mut out {
        let Some((_, run)) = crate::layout::run(p, &crown.run_id) else {
            continue;
        };
        let mut left = (crown.offset - run.filler_left).max(Z);
        let mut right = (run.length - run.filler_right - crown.offset - crown.width).max(Z);
        for c in run
            .cabinets
            .iter()
            .filter(|c| c.row == crown.row && c.id != crown.cabinet_id)
        {
            let member = run.built_ins.iter().any(|g| {
                g.id == crown.owner_id && g.columns.iter().any(|col| col.modules.contains(&c.id))
            });
            if member {
                continue;
            }
            let z = if c.kind == CabinetKind::Upper {
                c.mount_height
            } else {
                Z
            };
            // Include other owners' crown envelopes too, preventing doubled internal returns.
            let top = z + c.height + height(c.crown.as_ref());
            if overlaps(crown.bottom, crown.bottom + crown.spec.height, z, top) {
                if c.offset + c.width <= crown.offset {
                    left = left.min(crown.offset - c.offset - c.width);
                }
                if c.offset >= crown.offset + crown.width {
                    right = right.min(c.offset - crown.offset - crown.width);
                }
            }
        }
        // Group crowns are not stored on individual top modules.
        for g in run
            .built_ins
            .iter()
            .filter(|g| g.id != crown.owner_id && g.row == crown.row && g.crown.is_some())
        {
            if overlaps(
                crown.bottom,
                crown.bottom + crown.spec.height,
                g.height - g.top_trim - g.ceiling_allowance - height(g.crown.as_ref()),
                g.height - g.top_trim - g.ceiling_allowance,
            ) {
                if g.offset + g.width <= crown.offset {
                    left = left.min(crown.offset - g.offset - g.width);
                }
                if g.offset >= crown.offset + crown.width {
                    right = right.min(g.offset - crown.offset - crown.width);
                }
            }
        }
        crown.left_extension = left.min(crown.spec.projection);
        crown.right_extension = right.min(crown.spec.projection);
        crown.left_return = left > Z;
        crown.right_return = right > Z;
        crown.coverage = crown.width
            + crown.left_extension
            + crown.right_extension
            + (crown.depth + crown.spec.projection)
                * (i64::from(crown.left_return) + i64::from(crown.right_return));
    }
    out
}
pub fn note(c: &CrownRequirement) -> String {
    format!(
        "{} · {}: {} installed height, {} face projection; approx. {:.2} linear ft front/returns. Choose matching profile/species, backing and installation; allow separately for miters, stock lengths and waste. Crown is not included in ready cut parts or priced buying totals.",
        c.name,
        c.spec.style.label(),
        c.spec.height,
        c.spec.projection,
        c.coverage.inches() / 12.
    )
}
fn local_envelope(p: &Project, run: &Run, c: &CrownRequirement) -> Zone {
    let origin = crate::placement::row_origin(p, run, c.row, c.offset, c.width, Z);
    Zone {
        name: c.name.clone(),
        x: if c.row == 0 {
            origin[0] - c.left_extension
        } else {
            origin[0] - c.right_extension
        },
        y: if c.row == 0 {
            origin[1] - c.spec.projection
        } else {
            origin[1]
        },
        z: c.bottom,
        width: c.width + c.left_extension + c.right_extension,
        depth: c.depth + c.spec.projection,
        height: c.spec.height,
    }
}
fn intersect_zones(a: &Zone, b: &Zone) -> bool {
    overlaps(a.x, a.x + a.width, b.x, b.x + b.width)
        && overlaps(a.y, a.y + a.depth, b.y, b.y + b.depth)
        && overlaps(a.z, a.z + a.height, b.z, b.z + b.height)
}
pub fn issues(p: &Project, requirements: &[CrownRequirement]) -> Vec<Issue> {
    let mut issues = vec![];
    if let Err(message) = validate(p) {
        issues.push(Issue {
            severity: Severity::Error,
            entity_id: p.id.clone(),
            field: "crown".into(),
            message,
        });
    }
    for c in requirements {
        issues.push(Issue {
            severity: Severity::Provisional,
            entity_id: c.id.clone(),
            field: "crown".into(),
            message: note(c),
        });
        let Some((room, run)) = crate::layout::run(p, &c.run_id) else {
            continue;
        };
        let top = c.bottom + c.spec.height;
        if c.bottom < Z || top > run.effective_ceiling(room.ceiling) - run.ceiling_allowance {
            issues.push(Issue{severity:Severity::Error,entity_id:c.id.clone(),field:"crown.fit".into(),message:format!("{} crown exceeds the ceiling envelope. Reduce case/crown height or use automatic upper sizing.",c.name)});
        }
        let local = local_envelope(p, run, c);
        let world = crate::placement::local_to_room(run, &local);
        if world.x < Z
            || world.y < Z
            || world.x + world.width > room.width
            || world.y + world.depth > room.depth
        {
            issues.push(Issue {
                severity: Severity::Error,
                entity_id: c.id.clone(),
                field: "crown.fit".into(),
                message: format!(
                    "{} crown projection exceeds the measured room bounds.",
                    c.name
                ),
            });
        }
        for other_run in &room.runs {
            for other in &other_run.cabinets {
                let own = other.id == c.cabinet_id
                    || (other_run.id == run.id
                        && run.built_ins.iter().any(|g| {
                            g.id == c.owner_id
                                && g.columns.iter().any(|col| col.modules.contains(&other.id))
                        }));
                if own {
                    continue;
                }
                let zone = crate::placement::local_to_room(
                    other_run,
                    &crate::placement::envelope(p, other_run, other),
                );
                if intersect_zones(&world, &zone) {
                    issues.push(Issue {
                        severity: Severity::Error,
                        entity_id: c.id.clone(),
                        field: "crown.fit".into(),
                        message: format!(
                            "{} crown overlaps {}. Adjust the top finish or neighboring cabinet.",
                            c.name, other.name
                        ),
                    });
                }
            }
        }
        for opening in run.appliance_openings.iter().filter(|o| o.row == c.row) {
            if crate::layout::opening_footprints(p, opening)
                .iter()
                .any(|(a, b, z, end)| {
                    overlaps(
                        c.offset - c.left_extension,
                        c.offset + c.width + c.right_extension,
                        *a,
                        *b,
                    ) && overlaps(local.z, top, *z, *end)
                })
            {
                issues.push(Issue {
                    severity: Severity::Error,
                    entity_id: c.id.clone(),
                    field: "crown.fit".into(),
                    message: format!(
                        "{} crown overlaps the {} opening or service reserve.",
                        c.name, opening.name
                    ),
                });
            }
        }
        for obstacle in &room.obstacles {
            if let Some(z) = crate::placement::obstacle_in_run(p, run, c.row, obstacle)
                && overlaps(
                    c.offset - c.left_extension,
                    c.offset + c.width + c.right_extension,
                    z.x,
                    z.x + z.width,
                )
                && overlaps(local.z, top, z.z, z.z + z.height)
                && crate::placement::obstacle_depth_intersects(obstacle, &z, local.y, local.depth)
            {
                issues.push(Issue {
                    severity: Severity::Error,
                    entity_id: c.id.clone(),
                    field: "crown.fit".into(),
                    message: format!(
                        "{} crown crosses the measured {} opening or clearance.",
                        c.name, obstacle.name
                    ),
                });
            }
        }
    }
    for (i, a) in requirements.iter().enumerate() {
        let Some((room, ra)) = crate::layout::run(p, &a.run_id) else {
            continue;
        };
        let za = crate::placement::local_to_room(ra, &local_envelope(p, ra, a));
        for b in requirements.iter().skip(i + 1) {
            let Some((other_room, rb)) = crate::layout::run(p, &b.run_id) else {
                continue;
            };
            if room.id != other_room.id {
                continue;
            }
            let zb = crate::placement::local_to_room(rb, &local_envelope(p, rb, b));
            if intersect_zones(&za, &zb) {
                issues.push(Issue {severity:Severity::Error,entity_id:a.id.clone(),field:"crown.fit".into(),message:format!("{} and {} crown envelopes overlap. Reduce projection or leave space between the finishes.",a.name,b.name)});
            }
        }
    }
    issues
}

/// Schematic front/return profile bands: normalized installed height and outward projection.
/// These are presentation geometry, never a router/compound-miter template.
pub fn profile_bands(style: CrownStyle) -> Vec<(f64, f64, f64, f64)> {
    match style {
        CrownStyle::SquareStepped => vec![
            (0., 0.6, 0.15, 0.15),
            (0.6, 0.82, 0.6, 0.6),
            (0.82, 1., 1., 1.),
        ],
        CrownStyle::AngledShaker => vec![
            (0., 0.12, 0.15, 0.15),
            (0.12, 0.86, 0.15, 1.),
            (0.86, 1., 1., 1.),
        ],
        CrownStyle::SoftCove => {
            let mut bands = vec![(0., 0.12, 0.15, 0.15)];
            for i in 0..12 {
                let a = i as f64 / 12.;
                let b = (i + 1) as f64 / 12.;
                let curve = |t: f64| 0.15 + 0.85 * (1. - (1. - t * t).sqrt());
                bands.push((0.12 + a * 0.74, 0.12 + b * 0.74, curve(a), curve(b)));
            }
            bands.push((0.86, 1., 1., 1.));
            bands
        }
    }
}
