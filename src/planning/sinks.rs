//! Sink placement defaults; stored centers remain the authoritative editable dimensions.
use super::*;
use crate::construction::MaterialRole;

fn center(width: Length, i: usize, count: usize) -> Length {
    width * (2 * i + 1) as i64 / (2 * count) as i64
}

pub fn evenly_spaced_sinks(c: &Cabinet) -> bool {
    c.sinks
        .iter()
        .enumerate()
        .all(|(i, s)| s.center_x == center(c.width, i, c.sinks.len()))
}

/// Deliberate horizontal spacing only: no partitions or plumbing geometry are invented.
pub fn distribute_sinks(c: &mut Cabinet) {
    let count = c.sinks.len();
    for (i, sink) in c.sinks.iter_mut().enumerate() {
        let x = center(c.width, i, count);
        if sink.center_x != x {
            sink.center_x = x;
            sink.installation_verified = false;
        }
    }
}

/// Follow a default arrangement through resizing/count changes, retaining explicit edits.
pub fn sync_sink_positions(c: &mut Cabinet, before: &Cabinet) {
    if c.width == before.width && c.sinks.len() == before.sinks.len() {
        return;
    }
    if evenly_spaced_sinks(before)
        && c.sinks.iter().all(|s| {
            before
                .sinks
                .iter()
                .find(|old| old.id == s.id)
                .is_none_or(|old| old.center_x == s.center_x)
        })
    {
        distribute_sinks(c);
    }
}

/// A new sink may reuse product dimensions, but never another sink's site records.
pub fn add_sink(c: &mut Cabinet, mut sink: Sink) {
    let before = c.clone();
    sink.id = new_id("sink");
    sink.installation_verified = false;
    sink.plumbing.clear();
    sink.support = None;
    sink.apron = None;
    sink.center_x = center(c.width, c.sinks.len(), c.sinks.len() + 1);
    c.sinks.push(sink);
    sync_sink_positions(c, &before);
}

pub fn remove_sink(c: &mut Cabinet, id: &str) {
    let before = c.clone();
    c.sinks.retain(|s| s.id != id);
    sync_sink_positions(c, &before);
}

/// A sizing suggestion, not installation approval. The caller reviews through Session.
pub struct SinkSizeProposal {
    pub cabinet: Cabinet,
    pub explanation: Vec<String>,
}
pub fn propose_sink_size(project: &Project, input: &Cabinet) -> Result<SinkSizeProposal, String> {
    if input.sinks.is_empty() {
        return Err("Add a sink before requesting a cabinet size proposal.".into());
    }
    let mut cabinet = input.clone();
    if cabinet.sinks.iter().any(|sink| {
        sink.minimum_cabinet.is_none()
            || sink.bowl_width.is_none()
            || sink.bowl_front_back.is_none()
            || sink.bowl_depth.is_none()
    }) {
        return Err("Enter manufacturer minimum and bowl width, front-to-back and depth before requesting a sink proposal.".into());
    }
    let Some(construction) = project.construction(&cabinet) else {
        return Err("Choose a construction method before sizing the sink cabinet.".into());
    };
    let before = cabinet.clone();
    let back_t = construction
        .material(MaterialRole::Back)
        .map_or(l("1/4"), |m| m.thickness);
    let frame_t = construction
        .material(MaterialRole::Frame)
        .map_or(l("3/4"), |m| m.thickness);
    let inner_back = construction.profile().back_setback + back_t;
    let centered_y = cabinet.sinks.len() == 1 && cabinet.sinks[0].center_y == cabinet.depth / 2;
    cabinet.width = cabinet
        .width
        .max(crate::planning::sink_cabinet_width(project, &cabinet));
    let required_depth = cabinet
        .sinks
        .iter()
        .map(|sink| {
            let bowl_depth = sink.bowl_front_back.expect("checked above");
            let clear_depth = inner_back + bowl_depth + sink.clearance * 2 + frame_t;
            let positioned_front = if centered_y {
                clear_depth
            } else {
                sink.center_y + bowl_depth / 2 + sink.clearance + frame_t
            };
            clear_depth.max(positioned_front)
        })
        .max()
        .unwrap_or(cabinet.depth);
    cabinet.depth = cabinet.depth.max(required_depth);
    crate::planning::sync_sink_positions(&mut cabinet, &before);
    if centered_y {
        cabinet.sinks[0].center_y = (inner_back + cabinet.depth - frame_t) / 2;
    }
    let explanation=cabinet.sinks.iter().map(|sink| format!(
        "{}: proposed center {} from left / {} from rear. Evenly spaced sinks follow the width; custom positions are retained.",
        sink.name,sink.center_x.display(),sink.center_y.display()
    )).collect();
    Ok(SinkSizeProposal {
        cabinet,
        explanation,
    })
}
