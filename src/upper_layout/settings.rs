//! Height intent for managed small-top stacks; generic equal-split stacks stay independent.
use crate::{measure::Length, model::*};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopHeightScope {
    Cabinet,
    Room,
    Project,
}
pub fn small_top<'a>(p: &'a Project, id: &str) -> Option<&'a Cabinet> {
    let (_, run, c) = p.cabinet(id)?;
    let group = c.stack_group.as_ref()?;
    run.cabinets
        .iter()
        .find(|c| c.square_top_doors && c.stack_group.as_ref() == Some(group))
}
pub fn resolved_top_box_height(p: &Project, room: &Room, c: &Cabinet) -> Result<Length, String> {
    let square = super::square_top_height(p, c)?;
    let h = c
        .top_box_height
        .or(room.top_box_height)
        .or(p.top_box_height)
        .unwrap_or(square);
    let profile = p
        .profile(c)
        .ok_or("Choose a construction profile for the top cabinet.")?;
    if h <= Length::ZERO
        || h - profile.frame_width * 2 + profile.overlay * 2 <= profile.front_frame_width * 2
    {
        return Err("The top cabinet height leaves no panel inside its Shaker rails. Choose a taller top box.".into());
    }
    Ok(h)
}
/// Scope application is atomic: one candidate changes defaults and clears narrower exceptions.
pub fn set_top_box_height(
    p: &Project,
    id: &str,
    height: Option<Length>,
    scope: TopHeightScope,
) -> Result<Project, String> {
    if height.is_some_and(|h| h <= Length::ZERO) {
        return Err("Top cabinet height must be positive.".into());
    }
    let top = small_top(p, id).ok_or("Select a two-piece upper cabinet.")?;
    let top_id = top.id.clone();
    let room_id = p.cabinet(&top_id).unwrap().0.id.clone();
    let mut next = p.clone();
    match scope {
        TopHeightScope::Cabinet => next.cabinet_mut(&top_id).unwrap().top_box_height = height,
        TopHeightScope::Room => {
            let room = next.rooms.iter_mut().find(|r| r.id == room_id).unwrap();
            room.top_box_height = height;
            for c in room
                .runs
                .iter_mut()
                .flat_map(|r| &mut r.cabinets)
                .filter(|c| c.square_top_doors)
            {
                c.top_box_height = None;
            }
        }
        TopHeightScope::Project => {
            next.top_box_height = height;
            for room in &mut next.rooms {
                room.top_box_height = None;
                for c in room
                    .runs
                    .iter_mut()
                    .flat_map(|r| &mut r.cabinets)
                    .filter(|c| c.square_top_doors)
                {
                    c.top_box_height = None;
                }
            }
        }
    }
    let next = crate::application::prepare_geometry(p, next)?;
    crate::persistence::validate_references(&next)?;
    Ok(next)
}
