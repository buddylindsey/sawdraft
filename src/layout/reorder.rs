//! Intentional mixed-item drags, separate from automatic run fitting.
use super::*;

#[derive(Clone, Copy)]
enum Item<'a> {
    Cabinet(&'a Cabinet),
    Appliance(&'a ApplianceOpening),
}
impl<'a> Item<'a> {
    fn id(self) -> &'a str {
        match self {
            Self::Cabinet(c) => &c.id,
            Self::Appliance(o) => &o.id,
        }
    }
    fn offset(self) -> Length {
        match self {
            Self::Cabinet(c) => c.offset,
            Self::Appliance(o) => o.offset,
        }
    }
    fn width(self) -> Length {
        match self {
            Self::Cabinet(c) => c.width,
            Self::Appliance(o) => o.width,
        }
    }
    fn top(self, r: &Run) -> Length {
        match self {
            Self::Cabinet(c) => r
                .built_ins
                .iter()
                .filter(|g| {
                    g.columns
                        .first()
                        .and_then(|col| col.modules.first())
                        .and_then(|id| r.cabinets.iter().find(|root| &root.id == id))
                        .is_some_and(|root| {
                            root.bookcase.as_ref().is_some_and(|b| {
                                root.id == c.id
                                    || b.base_cabinet_id.as_deref() == Some(c.id.as_str())
                            })
                        })
                })
                .map(|g| g.height)
                .max()
                .unwrap_or_else(|| vertical(c).1),
            Self::Appliance(o) => o.mount_height + o.height,
        }
    }
    fn installed(self, p: &Project) -> (Length, Length) {
        match self {
            Self::Cabinet(c) => installed_horizontal(p, c),
            Self::Appliance(o) => {
                let mut left = o.offset;
                let mut right = o.offset + o.width;
                for panel in &o.enclosure_panels {
                    let t = p.material(&panel.material_id).map_or(Z, |m| m.thickness);
                    match panel.side {
                        Alignment::Left => left = left.min(o.offset - t),
                        Alignment::Right => right = right.max(o.offset + o.width + t),
                        Alignment::Center => {}
                    }
                }
                (left, right)
            }
        }
    }
    fn reserved(self, p: &Project) -> (Length, Length) {
        match self {
            Self::Cabinet(c) => horizontal(p, c),
            Self::Appliance(o) => opening_footprints(p, o)
                .iter()
                .fold(self.installed(p), |(a, b), (x, y, _, _)| {
                    (a.min(*x), b.max(*y))
                }),
        }
    }
    fn fixed(self, r: &Run) -> bool {
        match self {
            Self::Cabinet(c) => {
                c.position_locked
                    || c.above_appliance.is_some()
                    || c.stack_group.is_some()
                    || r.built_ins.iter().any(|g| {
                        g.columns.iter().any(|col| col.modules.contains(&c.id))
                            && (c.bookcase.is_none()
                                || g.columns.iter().flat_map(|col| &col.modules).any(|id| {
                                    r.cabinets
                                        .iter()
                                        .any(|member| &member.id == id && member.position_locked)
                                }))
                    })
            }
            Self::Appliance(o) => {
                o.reserved_space
                    || r.cabinets.iter().any(|c| {
                        c.above_appliance
                            .as_ref()
                            .is_some_and(|f| f.opening_id == o.id)
                    })
            }
        }
    }
    fn depth(self, p: &Project, r: &Run) -> (Length, Length) {
        match self {
            Self::Cabinet(c) => {
                let e = crate::placement::envelope(p, r, c);
                (e.y, e.depth)
            }
            Self::Appliance(o) => (
                crate::placement::row_origin(p, r, o.row, o.offset, o.width, Z)[1],
                o.depth,
            ),
        }
    }
}

/// Compatible adjacency targets use installed edges plus the larger facing reserve.
pub(super) fn neighbor_snap_targets(p: &Project, id: &str) -> Vec<Length> {
    let (run, row, moving) = if let Some((_, r, c)) = p.cabinet(id) {
        (r, c.row, Item::Cabinet(c))
    } else if let Some((_, r, o)) = appliance(p, id) {
        (r, o.row, Item::Appliance(o))
    } else {
        return vec![];
    };
    let bottom = |v: Item<'_>| match v {
        Item::Cabinet(c) => vertical(c).0,
        Item::Appliance(o) => o.mount_height,
    };
    let (a, b) = moving.installed(p);
    let (ra, rb) = moving.reserved(p);
    let mut targets = vec![
        run.filler_left + moving.offset() - ra,
        run.length - run.filler_right - run.fitting_allowance + moving.offset() - rb,
    ];
    for other in run
        .cabinets
        .iter()
        .filter(|c| c.row == row)
        .map(Item::Cabinet)
        .chain(
            run.appliance_openings
                .iter()
                .filter(|o| o.row == row)
                .map(Item::Appliance),
        )
        .filter(|v| {
            v.id() != id && intersects(bottom(moving), moving.top(run), bottom(*v), v.top(run))
        })
    {
        let (x, y) = other.installed(p);
        let (rx, ry) = other.reserved(p);
        targets.push(x - (rb - b).max(x - rx) - b + moving.offset());
        targets.push(y + (a - ra).max(ry - y) - a + moving.offset());
    }
    targets
}

/// One pure candidate serves snapping, drawing preview and drop for deliberate drags.
pub fn move_or_reorder_item(p: &Project, id: &str, offset: Length) -> Result<Project, String> {
    if crate::full_height::group(p, id).is_some() {
        return crate::full_height::move_group(p, id, offset);
    }
    if let Some((_, _, _, root)) = crate::bookcase::group(p, id) {
        let anchor = root
            .bookcase
            .as_ref()
            .and_then(|b| b.base_cabinet_id.as_deref())
            .unwrap_or(&root.id);
        if anchor != id {
            return move_or_reorder_item(p, anchor, offset);
        }
    }
    let (room, r, row, free) = if let Some((room, r, c)) = p.cabinet(id) {
        let free = move_or_reorder_cabinet(p, id, offset);
        if free.is_ok() || c.kind == CabinetKind::Upper {
            return free;
        }
        (room, r, c.row, free)
    } else if let Some((room, r, o)) = appliance(p, id) {
        if Item::Appliance(o).fixed(r) {
            return Err("This reservation or linked appliance must stay in place; edit its assembly explicitly.".into());
        }
        let mut next = p.clone();
        run_mut(&mut next, &r.id)?
            .appliance_openings
            .iter_mut()
            .find(|o| o.id == id)
            .unwrap()
            .offset = offset;
        let free = checked(p, next, &r.id);
        if free.is_ok() || o.mount_height != Z {
            return free;
        }
        (room, r, o.row, free)
    } else {
        return Err("Select a cabinet or appliance to move".into());
    };

    let mut band: Vec<_> = r
        .cabinets
        .iter()
        .filter(|c| c.row == row && c.kind != CabinetKind::Upper)
        .map(Item::Cabinet)
        .chain(
            r.appliance_openings
                .iter()
                .filter(|o| o.row == row && o.mount_height == Z)
                .map(Item::Appliance),
        )
        .collect();
    band.sort_by(|a, b| (a.offset(), a.id()).cmp(&(b.offset(), b.id())));
    let from = band
        .iter()
        .position(|v| v.id() == id)
        .ok_or("Select a floor-level item to reorder")?;
    let moving = band[from];
    let center = offset + moving.width() / 2;
    if center < r.filler_left || center > r.length - r.filler_right - r.fitting_allowance {
        return free;
    }
    let to = band
        .iter()
        .filter(|v| {
            v.id() != id && {
                let other = v.offset() + v.width() / 2;
                other < center || (other == center && offset > moving.offset())
            }
        })
        .count();
    if from == to {
        return free;
    }
    let (first, last) = (from.min(to), from.max(to));
    let block = &band[first..=last];
    if block.iter().any(|v| v.fixed(r)) {
        return Err("The crossed items include a fixed reservation, locked cabinet or linked/grouped assembly.".into());
    }
    let lo = block[0].installed(p).0;
    let hi = block[block.len() - 1].installed(p).1;
    let top = block.iter().map(|v| v.top(r)).max().unwrap_or(Z);
    if r.appliance_openings
        .iter()
        .filter(|o| o.row == row && !block.iter().any(|v| v.id() == o.id))
        .any(|o| {
            opening_footprints(p, o)
                .iter()
                .any(|(a, b, z, end)| intersects(lo, hi, *a, *b) && intersects(Z, top, *z, *end))
        })
        || room
            .obstacles
            .iter()
            .filter_map(|o| crate::placement::obstacle_in_run(p, r, row, o).map(|z| (o, z)))
            .any(|(o, z)| {
                intersects(lo, hi, z.x, z.x + z.width)
                    && intersects(Z, top, z.z, z.z + z.height)
                    && block.iter().any(|v| {
                        let (y, d) = v.depth(p, r);
                        crate::placement::obstacle_depth_intersects(o, &z, y, d)
                    })
            })
    {
        return Err(
            "Reordering cannot cross a measured wall opening or fixed appliance reserve.".into(),
        );
    }
    let gaps: Vec<_> = block
        .windows(2)
        .map(|pair| pair[1].installed(p).0 - pair[0].installed(p).1)
        .collect();
    if gaps.iter().any(|g| *g < Z) {
        return Err("Correct overlapping items before reordering.".into());
    }
    let mut order = block.to_vec();
    let moved = order.remove(from - first);
    order.insert(to - first, moved);
    let mut next = p.clone();
    if block.iter().any(|v| matches!(v, Item::Cabinet(_))) {
        materialize_run_platforms(run_mut(&mut next, &r.id)?);
    }
    let mut cursor = lo;
    for (i, item) in order.iter().enumerate() {
        let (a, b) = item.installed(p);
        if i > 0 {
            let previous = order[i - 1];
            let right = previous.reserved(p).1 - previous.installed(p).1;
            let left = a - item.reserved(p).0;
            cursor = cursor + gaps[i - 1].max(right.max(left));
        }
        let next_offset = cursor + item.offset() - a;
        match item {
            Item::Cabinet(c) => {
                next.cabinet_mut(&c.id).unwrap().offset = next_offset;
                if let Some((_, _, group, _)) = crate::bookcase::group(p, &c.id) {
                    let group_id = group.id.clone();
                    run_mut(&mut next, &r.id)?
                        .built_ins
                        .iter_mut()
                        .find(|g| g.id == group_id)
                        .unwrap()
                        .offset = next_offset;
                }
                sync_platform(&mut next, &c.id, c);
            }
            Item::Appliance(o) => {
                run_mut(&mut next, &r.id)?
                    .appliance_openings
                    .iter_mut()
                    .find(|v| v.id == o.id)
                    .unwrap()
                    .offset = next_offset
            }
        }
        cursor = cursor + b - a;
    }
    if cursor > hi {
        return Err(
            "The reordered items and their operating reserves do not fit in this space.".into(),
        );
    }
    checked(p, next, &r.id)
}
