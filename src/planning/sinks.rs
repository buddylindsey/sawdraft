//! Sink placement defaults; stored centers remain the authoritative editable dimensions.
use super::*;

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
