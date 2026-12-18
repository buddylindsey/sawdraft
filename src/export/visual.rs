//! The everyday bench packet: draw the cut piece, write its key, match its location.
//! Detailed coordinates remain in the separately named machining reference.
use super::*;
mod assembled;
mod frame;
mod pagination;
mod shopping;
mod wall;
use crate::build_packet::{
    self as bp, AliasMap, BuildChunk, BuildPacket, BuildPart, CutDisposition, CutIndex,
    GroupedBuildPart, MeasurementKind,
};
use crate::measure::Length;
use std::collections::BTreeSet;

fn measure(n: Length) -> String {
    bp::format_measurement(n, MeasurementKind::Ordinary)
}
fn bold(c: &mut String, x: f64, y: f64, size: f64, s: &str) {
    c.push_str(&format!(
        "0.15 0.15 0.15 rg BT /F2 {size} Tf {x} {y} Td ({}) Tj ET\n",
        pdf_escape(s)
    ));
}
fn lines(c: &mut String, x: f64, mut y: f64, width: f64, size: f64, s: &str) -> f64 {
    for line in shop::table_lines(s, width, size) {
        text_at(c, x, y, size, &line);
        y -= size + 3.;
    }
    y
}
fn frame(c: &mut String, x: f64, top: f64, w: f64, h: f64) {
    c.push_str(&format!(
        "0.99 0.98 0.95 rg 0.68 0.70 0.66 RG 0.6 w {x} {} {w} {h} re B\n",
        top - h
    ));
}
fn clean_context(p: &Project, context: &Project) -> Project {
    let mut shown = p.clone();
    shown.name = if p.name.starts_with("Independent buying scope") {
        format!("Independent buying scope | {}", context.name)
    } else {
        context.name.clone()
    };
    shown
}

/// Main packet contains every source blank, including clearly held parts. Source
/// instances shared with several cabinets get one cut card under their owner.
pub(super) fn pages(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    aliases: &AliasMap,
    context: &Project,
    scope_id: &str,
) -> Vec<String> {
    let shown = clean_context(p, context);
    let mut pages = vec![];
    let packet = BuildPacket::new(p, d, aliases);
    let index = CutIndex::new(cuts);
    let materials = MaterialLegend::new(p, d);
    let mut reference = vec![];
    let mut cover = shop::Writer::new(&shown, "Cabinet index", &mut reference);
    cover.paragraph(&format!(
        "{} cabinets | {} physical pieces | revision {}",
        packet.cabinet_sheets.len(),
        d.parts.iter().map(|p| u64::from(p.quantity)).sum::<u64>(),
        p.revision
    ));
    cover.paragraph(&format!("Buying scope: {}", p.name));
    cover.paragraph("1. Cut the pictured blanks. Write the full piece label on a sticky note or use the paper labels. Keep each cabinet's pieces together: B01-CL is the left side of cabinet B01.");
    cover.paragraph("2. Machine the pieces using the matching labels in machining-reference. Trim/plane to finished size first where stated. Then match the labels to the assembly drawings and dry-fit before fastening.");
    cover.paragraph("Labels belong to this project revision. After changing a design, compare/relabel existing pieces before using a new packet. A shared piece is cut once; its label follows its owning cabinet.");
    cover.table(
        &["Printout", "Use it for"],
        &[210., 510.],
        vec![
            vec![
                format!("workshop-revision-{}.pdf", p.revision),
                "Pictured cut pieces and where they go".into(),
            ],
            vec![
                format!("cut-maps-revision-{}.pdf", p.revision),
                "Sheet/board layouts and grain direction".into(),
            ],
            vec![
                format!("part-labels-revision-{}.pdf", p.revision),
                "Cut-out paper labels or a guide for your sticky notes".into(),
            ],
            vec![
                format!("machining-reference-revision-{}.pdf", p.revision),
                "Exact grooves, holes, joint details, hardware and assembly method".into(),
            ],
        ],
    );
    cover.section("Cabinet piles");
    cover.table(
        &["Label", "Cabinet / location", "Installed W x H x D"],
        &[60., 420., 240.],
        packet
            .cabinet_sheets
            .iter()
            .map(|s| {
                vec![
                    aliases.cabinet(&s.cabinet.id).unwrap_or("X00").into(),
                    format!("{} | {} / {}", s.cabinet.name, s.room.name, s.run.name),
                    format!(
                        "{} x {} x {}",
                        measure(s.cabinet.width),
                        measure(s.cabinet.height),
                        measure(s.cabinet.depth)
                    ),
                ]
            })
            .collect(),
    );
    let held = d
        .parts
        .iter()
        .flat_map(|p| index.instances(p))
        .filter(|(_, s)| *s == CutDisposition::Held)
        .count();
    cover.paragraph(&format!("{held} pieces on HOLD: do not cut held pieces until their checks are resolved. Bulk hardwood has a size schedule; select boards that fit. This packet is not a full-size template or installation approval."));
    if let Some(h) = &p.workshop_handoff {
        cover.paragraph(&format!(
            "Workshop basis recorded at revision {}: {}",
            h.recorded_revision,
            if h.source_basis == crate::project_work::source_basis(context) {
                "source current"
            } else {
                "SOURCE CHANGED - inspect started work"
            }
        ));
    } else {
        cover.paragraph("Workshop basis NOT RECORDED - current design preview.");
    }
    cover.finish();
    shopping::pages(
        &shown,
        p,
        d,
        cuts,
        e,
        scope_id,
        (&mut pages, &mut reference),
    );
    materials.pages(&shown, p, &mut reference);
    if held > 0 {
        let mut pending = shop::Writer::new(&shown, "Not released", &mut reference);
        pending.paragraph("Do not cut these labels yet. Mapped siblings remain separate.");
        pending.table(
            &["Held labels", "Piece", "Resolve first"],
            &[210., 210., 300.],
            {
                let mut groups: std::collections::BTreeMap<(String, String), Vec<String>> =
                    std::collections::BTreeMap::new();
                for part in &d.parts {
                    let keys: Vec<_> = index
                        .instances(part)
                        .into_iter()
                        .filter(|(_, status)| *status == CutDisposition::Held)
                        .filter_map(|(n, _)| aliases.part(&part.id, n).map(str::to_owned))
                        .collect();
                    if keys.is_empty() {
                        continue;
                    }
                    let reasons = cuts
                        .exclusions
                        .iter()
                        .filter(|e| e.part_id == part.id)
                        .map(|e| e.reason.as_str())
                        .collect::<Vec<_>>()
                        .join("; ");
                    groups
                        .entry((part.name.clone(), reasons))
                        .or_default()
                        .extend(keys);
                }
                groups
                    .into_iter()
                    .map(|((name, reason), keys)| vec![keys.join(", "), name, reason])
                    .collect()
            },
        );
        pending.finish();
    }
    let mut accounted = BTreeSet::new();
    let mut checks: std::collections::BTreeMap<String, BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let mut introduced = BTreeSet::new();
    for sheet in &packet.cabinet_sheets {
        if introduced.insert((&sheet.room.id, &sheet.run.id)) {
            pages.push(wall::page_for(&shown, p, d, sheet.room, sheet.run, aliases));
        }
        let label = aliases.cabinet(&sheet.cabinet.id).unwrap_or("X00");
        let mut writer = pagination::CabinetPages::new(
            &shown,
            format!("{label} {}", sheet.cabinet.name),
            format!("{} / {}", sheet.room.name, sheet.run.name),
        );
        for note in &sheet.local_checks {
            checks
                .entry(note.clone())
                .or_default()
                .insert(label.to_owned());
        }
        for chunk in &sheet.chunks {
            // Keep shared instances visible in assembly, but only one cutting instruction.
            let own = BuildChunk {
                title: chunk.title,
                parts: chunk
                    .parts
                    .iter()
                    .filter(|b| {
                        !accounted.contains(&b.part.id)
                            && (b.part.cabinet_id == sheet.cabinet.id
                                || !packet
                                    .cabinet_sheets
                                    .iter()
                                    .any(|s| s.cabinet.id == b.part.cabinet_id))
                    })
                    .cloned()
                    .collect(),
            };
            for part in &own.parts {
                accounted.insert(part.part.id.clone());
            }
            chunk_pages(chunk, &own, (&index, aliases, &materials), &mut writer);
        }
        pages.extend(writer.finish());
    }
    let orphaned = BuildChunk {
        title: "Wall / shared pieces",
        parts: d
            .parts
            .iter()
            .filter(|part| !accounted.contains(&part.id))
            .map(|part| BuildPart {
                part,
                alias: aliases.part(&part.id, 1).unwrap_or("unlabeled").into(),
                aliases: (1..=part.quantity)
                    .filter_map(|n| aliases.part(&part.id, n).map(str::to_owned))
                    .collect(),
            })
            .collect(),
    };
    if !orphaned.parts.is_empty() {
        let mut writer = pagination::CabinetPages::new(
            &shown,
            "Wall / shared pieces".into(),
            "See labels for owning cabinet".into(),
        );
        chunk_pages(
            &orphaned,
            &orphaned,
            (&index, aliases, &materials),
            &mut writer,
        );
        pages.extend(writer.finish());
    }
    pages.extend(reference);
    if !checks.is_empty() {
        let mut notes = shop::Writer::new(&shown, "Build checks", &mut pages);
        notes.paragraph("Each check is listed once with the cabinets it applies to. Resolve provisional construction before cutting the affected pieces.");
        notes.table(
            &["Cabinets", "Check"],
            &[140., 580.],
            checks
                .into_iter()
                .map(|(note, affected)| {
                    let labels = if affected.len() == packet.cabinet_sheets.len() {
                        "All cabinets".into()
                    } else {
                        affected.into_iter().collect::<Vec<_>>().join(", ")
                    };
                    vec![labels, note]
                })
                .collect(),
        );
        notes.finish();
    }
    pages
}
fn chunk_name(name: &str) -> &str {
    match name {
        "Carcass" => "Cabinet box",
        "Drawers" => "Drawer boxes",
        other => other,
    }
}

/// Share compatible blank drawings, but keep held instances separate and paginate
/// long physical-key lists without hiding any label.
fn cards<'a>(chunk: &BuildChunk<'a>, index: &CutIndex) -> Vec<GroupedBuildPart<'a>> {
    let mut result = vec![];
    let mut merged: Vec<GroupedBuildPart<'_>> = vec![];
    for group in chunk.grouped_parts() {
        let b = group.part;
        let found = merged.iter_mut().find(|g| {
            let a = g.part;
            a.role == b.role
                && a.material_id == b.material_id
                && a.width == b.width
                && a.length == b.length
                && a.finished_width == b.finished_width
                && a.finished_length == b.finished_length
                && a.thickness == b.thickness
                && a.assembled_thickness() == b.assembled_thickness()
                && a.grain == b.grain
                && a.allow_rotation == b.allow_rotation
                && a.axes == b.axes
                && a.ready == b.ready
        });
        if let Some(g) = found {
            g.sources.extend(group.sources);
            g.aliases.extend(group.aliases);
            g.names.extend(group.names);
        } else {
            merged.push(group);
        }
    }
    for group in merged {
        for status in [
            CutDisposition::Mapped,
            CutDisposition::ScheduleOnly,
            CutDisposition::Held,
        ] {
            let mut keys = vec![];
            for source in &group.sources {
                let item = chunk.parts.iter().find(|b| b.part.id == source.id).unwrap();
                for (n, s) in index.instances(source) {
                    if s == status {
                        keys.push(item.aliases[(n - 1) as usize].clone());
                    }
                }
            }
            let max_sources = if status == CutDisposition::Held
                || group.sources.iter().any(|p| {
                    p.width != p.finished_width
                        || p.length != p.finished_length
                        || p.thickness != p.assembled_thickness()
                }) {
                3
            } else {
                6
            };
            let mut batches: Vec<Vec<String>> = vec![];
            for key in keys {
                let sources_in = |batch: &[String]| {
                    group
                        .sources
                        .iter()
                        .filter(|p| {
                            chunk.parts.iter().any(|b| {
                                b.part.id == p.id && b.aliases.iter().any(|k| batch.contains(k))
                            })
                        })
                        .count()
                };
                let should_split = batches.last().is_some_and(|batch| {
                    let mut candidate = batch.clone();
                    candidate.push(key.clone());
                    batch.len() >= 6 || sources_in(&candidate) > max_sources
                });
                if batches.is_empty() || should_split {
                    batches.push(vec![]);
                }
                batches.last_mut().unwrap().push(key);
            }
            for keys in &batches {
                let mut card = group.clone();
                card.aliases = keys.to_vec();
                card.sources.retain(|p| {
                    chunk
                        .parts
                        .iter()
                        .any(|b| b.part.id == p.id && b.aliases.iter().any(|k| keys.contains(k)))
                });
                card.part = card.sources[0];
                card.names = card.sources.iter().map(|p| p.name.clone()).collect();
                result.push(card);
            }
        }
    }
    result
}

/// The legend alone carries exact stock specifications; piece rows use short names.
struct MaterialLegend {
    names: std::collections::BTreeMap<String, String>,
}
impl MaterialLegend {
    fn new(p: &Project, d: &Design) -> Self {
        let used: BTreeSet<_> = d
            .parts
            .iter()
            .map(|part| part.material_id.clone())
            .collect();
        let mut names = std::collections::BTreeMap::new();
        for id in used {
            let label = p
                .material(&id)
                .map(|m| {
                    if m.kind == MaterialKind::Hardwood {
                        let quarters = m.rough_thickness.inches() * 4.;
                        if quarters > 0. && quarters.fract().abs() < 1e-9 {
                            format!("{quarters:.0}/4 hardwood")
                        } else {
                            format!("{} hardwood", measure(m.rough_thickness))
                        }
                    } else {
                        let lower = m.name.to_lowercase();
                        let kind = if m.kind == MaterialKind::Edging {
                            "edging"
                        } else if lower.contains("plywood") || lower.contains("ply ") {
                            "plywood"
                        } else if lower.contains("mdf") {
                            "MDF"
                        } else if lower.contains("glass") {
                            "glass"
                        } else {
                            "sheet stock"
                        };
                        let nominal = m.nominal.trim().trim_end_matches(" in");
                        let thickness = if nominal.is_empty() {
                            measure(m.thickness)
                        } else {
                            nominal.to_owned()
                        };
                        format!("{thickness} {kind}")
                    }
                })
                .unwrap_or_else(|| "Missing material".into());
            names.insert(id, label);
        }
        let original = names.clone();
        for (id, label) in &mut names {
            let matching: Vec<_> = original
                .iter()
                .filter(|(_, name)| *name == label)
                .map(|(id, _)| id)
                .collect();
            if matching.len() > 1 {
                let n = matching.iter().position(|key| *key == id).unwrap() + 1;
                *label = format!("{label} ({n})");
            }
        }
        Self { names }
    }
    fn name(&self, part: &Part) -> &str {
        self.names
            .get(&part.material_id)
            .map(String::as_str)
            .unwrap_or("Missing material")
    }
    fn pages(&self, shown: &Project, p: &Project, pages: &mut Vec<String>) {
        let mut w = shop::Writer::new(shown, "Materials used", pages);
        w.paragraph("Piece pages use the short names below. Cut sizes already account for the actual thickness; do not change the dimensions to match a nominal stock name.");
        w.table(
            &["On the drawings", "Selected material", "Thickness used"],
            &[180., 345., 195.],
            self.names
                .iter()
                .map(|(id, label)| {
                    let m = p.material(id);
                    vec![
                        label.clone(),
                        m.map(|m| m.name.clone()).unwrap_or_else(|| id.clone()),
                        m.map(|m| {
                            if m.kind == MaterialKind::Hardwood {
                                format!(
                                    "{} rough / {} finished",
                                    measure(m.rough_thickness),
                                    measure(m.thickness)
                                )
                            } else {
                                measure(m.thickness)
                            }
                        })
                        .unwrap_or_else(|| "Unresolved".into()),
                    ]
                })
                .collect(),
        );
        w.finish();
    }
}

fn chunk_pages(
    whole: &BuildChunk<'_>,
    owned: &BuildChunk<'_>,
    (index, aliases, materials): (&CutIndex, &AliasMap, &MaterialLegend),
    writer: &mut pagination::CabinetPages<'_>,
) {
    let kits = frame::kits(owned, index);
    let framed: BTreeSet<_> = kits
        .iter()
        .flat_map(|kit| kit.members.iter().flatten().map(|p| p.id.as_str()))
        .collect();
    let remaining = BuildChunk {
        title: owned.title,
        parts: owned
            .parts
            .iter()
            .filter(|b| !framed.contains(b.part.id.as_str()))
            .cloned()
            .collect(),
    };
    let section = chunk_name(whole.title);
    let groups = cards(&remaining, index);
    let mut placed = BTreeSet::new();
    for kit in &kits {
        writer.place(section, frame::height(kit, aliases), |c, top| {
            frame::row(c, kit, whole, aliases, materials, top)
        });
        let roots: BTreeSet<_> = kit
            .members
            .iter()
            .filter_map(|set| set[0].id.rsplit_once('/').map(|(root, _)| root))
            .collect();
        let matching: Vec<_> = groups
            .iter()
            .filter(|g| {
                matches!(g.part.role.as_str(), "front-panel" | "front-spacer")
                    && g.sources.iter().all(|p| {
                        p.id.rsplit_once('/')
                            .is_some_and(|(root, _)| roots.contains(root))
                    })
            })
            .collect();
        for pair in matching.chunks(2) {
            let height = pair
                .iter()
                .map(|g| assembled::tile_height(g))
                .fold(0., f64::max);
            writer.place(section, height, |c, top| {
                for (i, g) in pair.iter().enumerate() {
                    assembled::tile(
                        c,
                        g,
                        whole,
                        index,
                        aliases,
                        materials,
                        (36. + i as f64 * 370., top),
                    );
                    placed.extend(g.aliases.iter().cloned());
                }
            });
        }
    }
    let brace_groups: Vec<_> = groups
        .iter()
        .filter(|g| {
            g.part.role == "brace"
                && g.sources.iter().all(|p| {
                    p.ready
                        && p.width == p.finished_width
                        && p.length == p.finished_length
                        && p.id.rsplit('/').next().is_some_and(|s| {
                            s.starts_with("brace-top-") || s.starts_with("brace-rear-")
                        })
                })
                && g.sources.iter().all(|p| {
                    index
                        .instances(p)
                        .iter()
                        .all(|(_, s)| *s != CutDisposition::Held)
                })
        })
        .cloned()
        .collect();
    let combine_braces = !brace_groups.is_empty()
        && brace_groups.iter().all(|g| {
            g.part.width == brace_groups[0].part.width
                && g.part.length == brace_groups[0].part.length
                && g.part.material_id == brace_groups[0].part.material_id
                && g.part.thickness == brace_groups[0].part.thickness
        });
    let ordinary: Vec<_> = groups
        .iter()
        .filter(|g| !g.aliases.iter().all(|a| placed.contains(a)))
        .filter(|g| !combine_braces || !brace_groups.iter().any(|b| b.aliases == g.aliases))
        .collect();
    for pair in ordinary.chunks(2) {
        let height = pair
            .iter()
            .map(|g| assembled::tile_height(g))
            .fold(0., f64::max);
        writer.place(section, height, |c, top| {
            for (i, g) in pair.iter().enumerate() {
                assembled::tile(
                    c,
                    g,
                    whole,
                    index,
                    aliases,
                    materials,
                    (36. + i as f64 * 370., top),
                );
            }
        });
    }
    if combine_braces {
        writer.place(section, 250., |c, top| {
            assembled::braces(c, &brace_groups, whole, aliases, materials, top)
        });
    }
    if groups.is_empty() && kits.is_empty() {
        // Consumer locations retain owner keys without another cutting instruction.
        for item in &whole.parts {
            for keys in item.aliases.chunks(4) {
                writer.place(section, 94., |c, top| {
                    bold(
                        c,
                        36.,
                        top - 12.,
                        11.,
                        &bounded_heading(&item.part.name, 11., 510.),
                    );
                    text_at(
                        c,
                        36.,
                        top - 30.,
                        10.,
                        &format!("Use existing pieces: {}", keys.join(", ")),
                    );
                    text_at(
                        c,
                        36.,
                        top - 46.,
                        9.,
                        "Shared with the owning cabinet; do not cut another set.",
                    );
                    let (scene, view) = position_scene(whole, &[item.part.id.as_str()]);
                    scene_in(c, &scene, [581., top, 175., 76.]);
                    text_at(c, 596., top - 86., 9., &format!("{} view", view.label()));
                });
            }
        }
    }
}

/// Use the existing calculated projections, without dimension lines or leader labels.
/// Pick the view with the clearest projected area of the focused pieces.
fn position_scene(chunk: &BuildChunk<'_>, focus: &[&str]) -> (Scene, View) {
    let parts: Vec<_> = chunk.parts.iter().map(|b| b.part).collect();
    let mut best = (f64::NEG_INFINITY, Scene::new(96., 80.), View::Front);
    for view in [View::Front, View::Right, View::Top] {
        let mut scene = drawing::parts_scene(&parts, view);
        let projected_axes = match view {
            View::Right => [1, 2],
            View::Top => [0, 1],
            _ => [0, 2],
        };
        let score: f64 = parts
            .iter()
            .filter(|p| focus.contains(&p.id.as_str()))
            .map(|p| {
                let axis_index = |axis| match axis {
                    Axis::X => 0,
                    Axis::Y => 1,
                    Axis::Z => 2,
                };
                let mut size = [p.assembled_thickness().inches(); 3];
                size[axis_index(p.axes[0])] = p.finished_width.inches();
                size[axis_index(p.axes[1])] = p.finished_length.inches();
                size[projected_axes[0]] * size[projected_axes[1]]
            })
            .sum();
        if score <= best.0 {
            continue;
        }
        scene.shapes.retain(|s| matches!(s, Shape::Rect { .. }));
        let mut fills = vec![];
        let mut outlines = vec![];
        for shape in &mut scene.shapes {
            if let Shape::Rect {
                id, fill, stroke, ..
            } = shape
            {
                *fill = "none".into();
                *stroke = "#b9c0bc".into();
                if id.as_deref().is_some_and(|id| focus.contains(&id)) {
                    *stroke = "#345642".into();
                    outlines.push(shape.clone());
                    let mut filled = shape.clone();
                    if let Shape::Rect { fill, .. } = &mut filled {
                        *fill = "#dce6d4".into();
                    }
                    fills.push(filled);
                }
            }
        }
        fills.extend(scene.shapes);
        fills.extend(outlines);
        scene.shapes = fills;
        best = (score, scene, view);
    }
    (best.1, best.2)
}

pub(super) fn label_pages(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    aliases: &AliasMap,
) -> Vec<String> {
    let mut pages = vec![];
    let index = CutIndex::new(cuts);
    let mut ready: Vec<_> = d
        .parts
        .iter()
        .flat_map(|part| {
            index
                .instances(part)
                .into_iter()
                .filter(|(_, s)| *s != CutDisposition::Held)
                .map(move |(n, s)| (part, n, s))
        })
        .collect();
    let owner_order: std::collections::BTreeMap<_, _> = p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .enumerate()
        .map(|(i, cabinet)| (cabinet.id.as_str(), i))
        .collect();
    // Stable sort keeps each cabinet's numbered pieces together, including kick plates
    // that are generated after the main cabinet parts.
    ready.sort_by_key(|(part, _, _)| {
        owner_order
            .get(part.cabinet_id.as_str())
            .copied()
            .unwrap_or(usize::MAX)
    });
    for batch in ready.chunks(12) {
        let mut c = page(p, "Paper labels - one per physical piece");
        text_at(
            &mut c,
            36.,
            529.,
            9.,
            "Cut out and tape on, or copy the bold key to a sticky note. Keep each cabinet's pieces together. No held pieces here.",
        );
        for (i, (part, n, status)) in batch.iter().enumerate() {
            let x = 36. + (i % 3) as f64 * 244.;
            let top = 514. - (i / 3) as f64 * 118.;
            frame(&mut c, x, top, 232., 110.);
            bold(
                &mut c,
                x + 9.,
                top - 31.,
                20.,
                aliases.part(&part.id, *n).unwrap_or("unlabeled"),
            );
            text_at(
                &mut c,
                x + 9.,
                top - 46.,
                9.,
                &bounded_heading(&part.name, 9., 213.),
            );
            lines(
                &mut c,
                x + 9.,
                top - 60.,
                213.,
                8.,
                &format!("Raw: {} x {}", measure(part.width), measure(part.length)),
            );
            text_at(
                &mut c,
                x + 9.,
                top - 81.,
                8.,
                &bounded_heading(
                    &format!(
                        "{} thick | {}",
                        measure(part.thickness),
                        p.material(&part.material_id)
                            .map(|m| m.name.split(['|', '·']).next().unwrap_or(&m.name).trim())
                            .unwrap_or("Material missing")
                    ),
                    8.,
                    213.,
                ),
            );
            let owner = p.cabinet(&part.cabinet_id);
            let location = owner
                .map(|(r, w, _)| format!("{} / {}", r.name, w.name))
                .unwrap_or_else(|| "Wall / shared piece".into());
            text_at(
                &mut c,
                x + 9.,
                top - 93.,
                8.,
                &bounded_heading(&location, 8., 213.),
            );
            text_at(
                &mut c,
                x + 9.,
                top - 103.,
                8.,
                &bounded_heading(&format!("Rev {} | {}", p.revision, p.name), 8., 213.),
            );
            text_at(
                &mut c,
                x + 167.,
                top - 11.,
                8.,
                if *status == CutDisposition::ScheduleOnly {
                    "Bulk stock"
                } else {
                    "Cut map"
                },
            );
        }
        pages.push(c);
    }
    if pages.is_empty() {
        let mut c = page(p, "Paper labels");
        text_at(
            &mut c,
            36.,
            520.,
            12.,
            "No released pieces to label. Resolve missing parts/checks before cutting.",
        );
        pages.push(c);
    }
    pages
}
