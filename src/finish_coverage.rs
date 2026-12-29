//! Read-only structural exposure. Finish choices and applied skins are deliberately
//! absent from these bounds; exact contact, rather than clearance, hides a face.
use crate::{construction::MaterialRole, measure::Length, model::*, placement};
use serde::Serialize;

const Z: Length = Length::ZERO;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishCoverageTarget {
    Cabinet,
    Kick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishCoverageFace {
    Front,
    Left,
    Right,
    Back,
}

/// `recommended` means covering the entire rectangular face, even when only a
/// portion is exposed. This is an explanation of Auto, not an effective override.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FinishCoverageSuggestion {
    pub cabinet_id: String,
    pub target: FinishCoverageTarget,
    pub face: FinishCoverageFace,
    pub recommended: bool,
    pub reason: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    lo: [Length; 3],
    hi: [Length; 3],
}
impl Bounds {
    fn valid(self) -> bool {
        (0..3).all(|i| self.lo[i] < self.hi[i])
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Body {
    cabinet_id: String,
    row: u8,
    target: FinishCoverageTarget,
    bounds: Bounds,
}

// Row 1 is a half-turn, not just a translated copy: left/right and front/back
// reverse while Z stays upright. All bodies use the same run-local axes.
fn bounds(
    run: &Run,
    rear: Length,
    row: u8,
    offset: Length,
    width: Length,
    y: [Length; 2],
    z: [Length; 2],
) -> Bounds {
    if row == 1 {
        Bounds {
            lo: [run.length - offset - width, rear + run.row_gap, z[0]],
            hi: [run.length - offset, rear + run.row_gap + y[1] - y[0], z[1]],
        }
    } else {
        Bounds {
            lo: [offset, y[0], z[0]],
            hi: [offset + width, y[1], z[1]],
        }
    }
}

pub(crate) fn suggestions(project: &Project) -> Vec<FinishCoverageSuggestion> {
    project
        .rooms
        .iter()
        .flat_map(|room| {
            room.runs
                .iter()
                .flat_map(|run| run_suggestions(project, room, run).as_ref().to_vec())
        })
        .collect()
}

/// Query the physical owner's run in the whole project, retaining obstacle and
/// logical-owner context. Saved modes are never replaced by these decisions.
pub(crate) fn recommended(
    project: &Project,
    cabinet: &Cabinet,
    target: FinishCoverageTarget,
) -> [bool; 4] {
    let Some((room, run, _)) = project.cabinet(&cabinet.id) else {
        // Without a proposed run there is no evidence of structural contact.
        // Placement operations insert a draft before measuring allowances so
        // this conservative fallback does not decide their position or width.
        return [true; 4];
    };
    let rows = run_suggestions(project, room, run);
    [
        FinishCoverageFace::Front,
        FinishCoverageFace::Left,
        FinishCoverageFace::Right,
        FinishCoverageFace::Back,
    ]
    .map(|face| {
        rows.iter().any(|s| {
            s.cabinet_id == cabinet.id && s.target == target && s.face == face && s.recommended
        })
    })
}

// Cache only exact structural inputs, never project identity/revision (drafts can
// share both). This bounded, thread-local memo survives repeated placement/parts
// queries while edits, scopes and catalog thickness changes cannot leave it stale.
// It is neither serialized nor attached to mutable user intent.
#[derive(PartialEq, Eq)]
struct ExposureInput {
    bodies: Vec<Body>,
    blockers: Vec<Bounds>,
}
type Rows = std::sync::Arc<[FinishCoverageSuggestion]>;
thread_local! {
    static EXPOSURE: std::cell::RefCell<std::collections::VecDeque<(ExposureInput, Rows)>> = const {
        std::cell::RefCell::new(std::collections::VecDeque::new())
    };
}

fn run_suggestions(project: &Project, room: &Room, run: &Run) -> Rows {
    let rear = placement::structural_island_rear_plane(project, run);
    let mut bodies = vec![];
    for c in &run.cabinets {
        if c.row > u8::from(run.kind == RunKind::Island) {
            continue;
        }
        if let Some(construction) = project.construction(c) {
            let profile = construction.profile();
            let frame = construction.planning_thickness(MaterialRole::Frame);
            let bottom = if c.kind == CabinetKind::Upper {
                c.mount_height
            } else {
                placement::base_height(run, c)
            };
            let top = if c.kind == CabinetKind::Upper {
                c.mount_height + c.height
            } else {
                c.height
            };
            // In front-facing coordinates the case starts behind the frame
            // and ends at nominal depth. Mirror around the structural rear.
            let mut b = bounds(
                run,
                rear,
                c.row,
                c.offset,
                c.width,
                [frame, c.depth],
                [bottom, top],
            );
            if c.row == 1 {
                b.lo[0] = b.lo[0] + profile.case_inset_right;
                b.hi[0] = b.hi[0] - profile.case_inset_left;
            } else {
                b.lo[0] = b.lo[0] + profile.case_inset_left;
                b.hi[0] = b.hi[0] - profile.case_inset_right;
            }
            if b.valid() {
                bodies.push(Body {
                    cabinet_id: c.id.clone(),
                    row: c.row,
                    target: FinishCoverageTarget::Cabinet,
                    bounds: b,
                });
            }
        }
        let Some(base) = placement::effective_platform(run, c).filter(|base| base.enabled) else {
            continue;
        };
        // Explicit independent bases retain their own accepted dimensions.
        let span = run
            .platform_spans
            .as_ref()
            .and_then(|spans| spans.iter().find(|s| s.members.contains(&c.id)));
        let (row, offset, width, depth) = span.map_or((c.row, c.offset, c.width, c.depth), |s| {
            (s.row, s.offset, s.width, s.depth)
        });
        let b = bounds(
            run,
            rear,
            row,
            offset,
            width,
            // Independent spans are rear-aligned to their cabinet owner, as
            // in placement::base_envelope and installed part transforms. A
            // shallower span moves its front, not its rear. `bounds` mirrors
            // this structural interval for row 1 without adding finish skins.
            [c.depth - depth + base.setback, c.depth],
            [Z, base.height],
        );
        if b.valid() {
            bodies.push(Body {
                cabinet_id: c.id.clone(),
                row,
                target: FinishCoverageTarget::Kick,
                bounds: b,
            });
        }
    }
    let blockers: Vec<_> = room
        .obstacles
        .iter()
        // An opening is a void; an appliance is not an obscuring cabinet.
        .filter(|o| !o.kind.is_wall_opening() && o.kind != ObstacleKind::Appliance)
        .filter(|o| {
            placement::obstacle_owner(project, o).is_some_and(|owner| owner.run_id == run.id)
        })
        .map(|o| {
            placement::room_to_local(
                run,
                &Zone {
                    name: o.name.clone(),
                    x: o.x,
                    y: o.y,
                    z: o.z,
                    width: o.width,
                    depth: o.depth,
                    height: o.height,
                },
            )
        })
        .map(|z| Bounds {
            lo: [z.x, z.y, z.z],
            hi: [z.x + z.width, z.y + z.depth, z.z + z.height],
        })
        .filter(|b| b.valid())
        .collect();
    let input = ExposureInput { bodies, blockers };
    EXPOSURE.with(|cache| {
        if let Some((_, rows)) = cache.borrow().iter().find(|(key, _)| key == &input) {
            return rows.clone();
        }
        let rows: Rows = resolve(&input).into();
        let mut cache = cache.borrow_mut();
        if cache.len() == 16 {
            cache.pop_front();
        }
        cache.push_back((input, rows.clone()));
        rows
    })
}

fn resolve(input: &ExposureInput) -> Vec<FinishCoverageSuggestion> {
    let ExposureInput { bodies, blockers } = input;
    let mut result = vec![];
    for (index, body) in bodies.iter().enumerate() {
        use FinishCoverageFace::*;
        let faces: &[FinishCoverageFace] = if body.target == FinishCoverageTarget::Kick {
            &[Front, Left, Right, Back]
        } else {
            &[Left, Right, Back]
        };
        for &face in faces {
            let axis = usize::from(matches!(face, Front | Back));
            let positive = matches!(face, Right | Back) ^ (body.row == 1);
            let target = rectangle(body.bounds, axis);
            let plane = if positive {
                body.bounds.hi[axis]
            } else {
                body.bounds.lo[axis]
            };
            let contacts: Vec<_> = bodies
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, b)| b.bounds)
                .chain(blockers.iter().copied())
                .filter(|b| {
                    if positive {
                        b.lo[axis] == plane
                    } else {
                        b.hi[axis] == plane
                    }
                })
                .map(|b| rectangle(b, axis))
                .collect();
            let front = body.target == FinishCoverageTarget::Kick && face == Front;
            let hidden = fully_covered(target, &contacts);
            result.push(FinishCoverageSuggestion {
                        cabinet_id: body.cabinet_id.clone(), target: body.target, face,
                        recommended: front || !hidden,
                        reason: if front {
                            "Auto always covers the kick front."
                        } else if hidden {
                            "Exact contacting structural bodies or measured site blockers cover the entire face."
                        } else {
                            "The face is exposed in whole or in part; cover the entire rectangular face."
                        }.into(),
                    });
        }
    }
    result
}

type Rectangle = [[Length; 2]; 2];
fn rectangle(b: Bounds, axis: usize) -> Rectangle {
    let other = 1 - axis;
    [[b.lo[other], b.hi[other]], [b.lo[2], b.hi[2]]]
}

/// Sweep exact horizontal slabs and merge vertical intervals. Summing projected
/// areas would count overlaps twice and could incorrectly conceal an exposed slit.
fn fully_covered(target: Rectangle, contacts: &[Rectangle]) -> bool {
    let clipped: Vec<Rectangle> = contacts
        .iter()
        .map(|r| {
            [
                [r[0][0].max(target[0][0]), r[0][1].min(target[0][1])],
                [r[1][0].max(target[1][0]), r[1][1].min(target[1][1])],
            ]
        })
        .filter(|r| r[0][0] < r[0][1] && r[1][0] < r[1][1])
        .collect();
    let mut edges = vec![target[0][0], target[0][1]];
    edges.extend(clipped.iter().flat_map(|r| r[0]));
    edges.sort();
    edges.dedup();
    edges.windows(2).all(|slab| {
        let mut intervals: Vec<_> = clipped
            .iter()
            .filter(|r| r[0][0] <= slab[0] && r[0][1] >= slab[1])
            .map(|r| r[1])
            .collect();
        intervals.sort();
        let mut end = target[1][0];
        for [lo, hi] in intervals {
            if lo > end {
                return false;
            }
            end = end.max(hi);
        }
        end >= target[1][1]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_cache_reuses_results_but_not_changed_draft_geometry() {
        let mut project = crate::defaults::legacy_project();
        project.rooms[0].obstacles.clear();
        let mut run = Run::new("Cache fixture", RunKind::Wall);
        for (id, offset) in [("a", 12), ("b", 42)] {
            let mut c = Cabinet::preset(CabinetKind::Upper, id);
            c.id = id.into();
            c.offset = Length::inch(offset, 1);
            c.width = Length::inch(30, 1);
            run.cabinets.push(c);
        }
        project.rooms[0].runs = vec![run];
        project.profiles[0].case_inset_left = Z;
        project.profiles[0].case_inset_right = Z;
        let query = |p: &Project| run_suggestions(p, &p.rooms[0], &p.rooms[0].runs[0]);
        let hidden_right = |rows: &Rows| {
            !rows
                .iter()
                .find(|s| {
                    s.cabinet_id == "a"
                        && s.target == FinishCoverageTarget::Cabinet
                        && s.face == FinishCoverageFace::Right
                })
                .unwrap()
                .recommended
        };
        let original = query(&project);
        assert!(hidden_right(&original));
        assert!(std::sync::Arc::ptr_eq(&original, &query(&project.clone())));
        // Same project identity and revision, but an inset opens a real gap.
        let mut draft = project.clone();
        draft.profiles[0].case_inset_right = Length::inch(1, 4);
        let changed = query(&draft);
        assert!(!hidden_right(&changed));
        assert!(!std::sync::Arc::ptr_eq(&original, &changed));
        assert!(hidden_right(&original));
        assert!(std::sync::Arc::ptr_eq(&original, &query(&project)));
    }
}
