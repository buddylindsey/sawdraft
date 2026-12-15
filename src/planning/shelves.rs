//! Add a shelf without moving existing shelves or duplicating carcass geometry.
use crate::{engine, measure::Length, model::*};
const Z: Length = Length::ZERO;
const NO_SPACE: &str = "No room for another shelf without moving existing shelves.";

/// Undersides in largest free intervals first, with a lower-position tie break.
fn positions(
    lower: Length,
    upper: Length,
    t: Length,
    mut occupied: Vec<(Length, Length)>,
) -> Vec<Length> {
    if t <= Z || upper < lower {
        return vec![];
    }
    let ceiling = upper + t;
    occupied.sort();
    let mut cursor = lower;
    let mut gaps = vec![];
    for (a, b) in occupied {
        if b <= cursor || a >= ceiling {
            continue;
        }
        let end = a.min(ceiling);
        if end - cursor >= t {
            gaps.push((end - cursor, (cursor + end - t) / 2));
        }
        cursor = cursor.max(b);
    }
    if ceiling - cursor >= t {
        gaps.push((ceiling - cursor, (cursor + ceiling - t) / 2));
    }
    gaps.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    gaps.into_iter().map(|(_, z)| z).collect()
}
fn overlaps(a: Length, b: Length, x: Length, y: Length) -> bool {
    a < y && x < b
}

/// Derived parts supply the actual box/shelf envelope, including independent bases,
/// embedded material thicknesses, section partitions and structural middle panels.
/// Prototype errors are never accepted; only the final candidate can be committed.
pub fn add_shelf(p: &Project, cabinet_id: &str, section_id: &str) -> Result<Project, String> {
    let (_, run, c) = p.cabinet(cabinet_id).ok_or("Select a cabinet.")?;
    if crate::bookcase::is_member(run, cabinet_id) {
        return Err("Use the bookcase's shelf-count controls.".into());
    }
    if !c.sections.iter().any(|s| s.id == section_id) {
        return Err("Select an existing cabinet column.".into());
    }
    let before = engine::calculate(p);
    let probe_id = new_id("shelf-probe");
    let mut probe = p.clone();
    probe
        .cabinet_mut(cabinet_id)
        .unwrap()
        .sections
        .iter_mut()
        .find(|s| s.id == section_id)
        .unwrap()
        .shelves
        .push(Shelf {
            id: probe_id.clone(),
            kind: ShelfKind::Adjustable,
            elevation: Z,
            depth: c.depth,
        });
    let derived = engine::calculate(&probe);
    let suffix = format!("/{probe_id}");
    let shelf = derived
        .parts
        .iter()
        .find(|part| {
            part.cabinet_id == cabinet_id && part.role == "shelf" && part.id.ends_with(&suffix)
        })
        .ok_or("The selected construction method cannot size this shelf.")?;
    let h = derived
        .assemblies
        .iter()
        .find(|a| a.cabinet_id == cabinet_id)
        .ok_or("The cabinet box could not be sized.")?
        .carcass_height;
    let t = shelf.assembled_thickness();
    let depth = shelf.finished_length;
    if t <= Z || depth <= Z || shelf.finished_width <= Z {
        return Err("The cabinet needs positive usable shelf dimensions.".into());
    }
    let target = engine::part_zone(shelf);
    let occupied = derived
        .parts
        .iter()
        .filter(|part| {
            part.cabinet_id == cabinet_id
                && part.id != shelf.id
                && (matches!(part.role.as_str(), "shelf" | "fixed-shelf")
                    || part.role.starts_with("drawer-"))
        })
        .filter_map(|part| {
            let zone = engine::part_zone(part);
            (overlaps(
                target.x,
                target.x + target.width,
                zone.x,
                zone.x + zone.width,
            ) && overlaps(
                target.y,
                target.y + target.depth,
                zone.y,
                zone.y + zone.depth,
            ))
            .then_some((zone.z, zone.z + zone.height))
        })
        .collect();
    let mut lower = t;
    let mut upper = h - t * 2;
    // A bore's local ordinate depends on each support's actual bottom datum.
    if let Some(pin) = p
        .effective_hardware_id(c, HardwareKind::ShelfPin)
        .and_then(|id| p.hardware_item(id))
        .filter(|product| product.verified)
        .and_then(|product| product.pin.as_ref())
        .filter(|r| r.diameter > Z)
    {
        for support in derived.parts.iter().filter(|part| {
            part.cabinet_id == cabinet_id && matches!(part.role.as_str(), "case-side" | "partition")
        }) {
            lower = lower.max(support.origin[2] + pin.diameter / 2);
            upper = upper.min(support.origin[2] + support.finished_length - pin.diameter / 2);
        }
    }
    for elevation in positions(lower, upper, t, occupied) {
        let mut next = p.clone();
        let id = new_id("shelf");
        next.cabinet_mut(cabinet_id)
            .unwrap()
            .sections
            .iter_mut()
            .find(|s| s.id == section_id)
            .unwrap()
            .shelves
            .push(Shelf {
                id,
                kind: ShelfKind::Adjustable,
                elevation,
                depth,
            });
        crate::persistence::validate_references(&next)?;
        let after = engine::calculate(&next);
        if !after.issues.iter().any(|issue| {
            issue.severity == Severity::Error
                && !before.issues.iter().any(|old| {
                    old.severity == issue.severity
                        && old.entity_id == issue.entity_id
                        && old.field == issue.field
                        && old.message == issue.message
                })
        }) {
            return Ok(next);
        }
    }
    Err(NO_SPACE.into())
}
