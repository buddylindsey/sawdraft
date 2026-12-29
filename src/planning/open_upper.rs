//! An ordinary upper with doors above a clear, fixed lower compartment.
//! These helpers recognize geometry, not a cabinet name or hidden appliance type.
use crate::{measure::Length, model::*};

pub fn microwave_upper(cabinet: &mut Cabinet, frame_width: Length) {
    cabinet.depth = Length::whole(20);
    cabinet.height_locked = true;
    let mut opening = Front::new(FrontKind::Open);
    opening.opening_height = Some(Length::whole(17));
    cabinet.sections = vec![Section {
        id: new_id("section"),
        width: None,
        fronts: vec![Front::new(FrontKind::DoorPair), opening],
        shelves: vec![Shelf {
            id: new_id("shelf"),
            kind: ShelfKind::Fixed,
            elevation: frame_width + Length::whole(17),
            depth: cabinet.depth - Length::whole(2),
        }],
    }];
}

/// Return the lower face-frame aperture and its uniquely aligned fixed divider.
/// Custom or ambiguous layouts stay under the ordinary layout editor.
pub fn lower_open_compartment(c: &Cabinet, frame_width: Length) -> Option<(Length, usize)> {
    if c.kind != CabinetKind::Upper || c.sections.len() != 1 || c.above_appliance.is_some() {
        return None;
    }
    let s = &c.sections[0];
    if s.width.is_some() || s.fronts.len() != 2 {
        return None;
    }
    let (top, bottom) = (&s.fronts[0], &s.fronts[1]);
    if !matches!(top.kind, FrontKind::Door | FrontKind::DoorPair)
        || top.height.is_some()
        || top.opening_height.is_some()
        || bottom.kind != FrontKind::Open
        || bottom.height.is_some()
    {
        return None;
    }
    let height = bottom.opening_height?;
    let mut dividers = s.shelves.iter().enumerate().filter(|(_, shelf)| {
        shelf.kind == ShelfKind::Fixed && shelf.elevation == frame_width + height
    });
    let index = dividers.next()?.0;
    if dividers.next().is_some() {
        return None;
    }
    Some((height, index))
}

/// Change the opening and its existing divider together; Session validates fit.
pub fn set_lower_open_compartment(c: &mut Cabinet, frame_width: Length, height: Length) -> bool {
    let Some((_, divider)) = lower_open_compartment(c, frame_width) else {
        return false;
    };
    c.sections[0].fronts[1].opening_height = Some(height);
    c.sections[0].shelves[divider].elevation = frame_width + height;
    true
}
