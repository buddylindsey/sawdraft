//! Shop-facing names only; native physical identities and saved work stay unchanged.
use super::*;

pub(super) fn part_codes(project: &Project, design: &Design) -> BTreeMap<String, String> {
    // Assemble front families from stable engine keys, then number by physical
    // position (top to bottom, left to right), never by UUID spelling.
    let mut families: BTreeMap<(String, String, &'static str), [Length; 3]> = BTreeMap::new();
    for p in &design.parts {
        if let Some((root, kind, _)) = front(p) {
            families
                .entry((p.cabinet_id.clone(), root.into(), kind))
                .and_modify(|o| {
                    o[2] = o[2].max(p.origin[2]);
                    o[0] = o[0].min(p.origin[0]);
                })
                .or_insert(p.origin);
        }
    }
    let mut sorted: Vec<_> = families.into_iter().collect();
    sorted.sort_by(|(a, ap), (b, bp)| {
        a.0.cmp(&b.0)
            .then(a.2.cmp(b.2))
            .then(bp[2].cmp(&ap[2]))
            .then(ap[0].cmp(&bp[0]))
            .then(a.1.cmp(&b.1))
    });
    let mut count: BTreeMap<(String, &str), usize> = BTreeMap::new();
    let mut numbers = BTreeMap::new();
    for ((cab, root, kind), _) in sorted {
        let n = count.entry((cab.clone(), kind)).or_default();
        *n += 1;
        numbers.insert((cab, root, kind), *n);
    }
    let mut codes = BTreeMap::new();
    for p in &design.parts {
        let tail = p.id.rsplit('/').next().unwrap_or("");
        let simple = match (p.role.as_str(), tail) {
            ("kick-finish-panel", "finish-front") => "TK-FIN-F",
            ("kick-finish-panel", "finish-left") => "TK-FIN-L",
            ("kick-finish-panel", "finish-right") => "TK-FIN-R",
            ("kick-finish-panel", "finish-back") => "TK-FIN-B",
            ("finish-panel", "finish-left") => "FIN-L",
            ("finish-panel", "finish-right") => "FIN-R",
            ("finish-panel", "finish-back") => "FIN-B",
            ("case-side", "case-left") => "CL",
            ("case-side", "case-right") => "CR",
            ("case-bottom", "case-bottom") => "CB",
            ("case-top", "case-top") => "CT",
            ("case-back", "case-back") => "CBACK",
            ("frame-stile", "frame-left") => "FF-SL",
            ("frame-stile", "frame-right") => "FF-SR",
            ("frame-rail", "frame-bottom") => "FF-RB",
            ("frame-rail", "frame-top") => "FF-RT",
            ("brace", "brace-top-front") => "BTF",
            ("brace", "brace-top-back") => "BTB",
            ("brace", "brace-rear-upper") => "BRU",
            ("brace", "brace-rear-lower") => "BRL",
            ("mounting-rail", "mount-rail-upper") => "MR-U",
            ("mounting-rail", "mount-rail-lower") => "MR-L",
            _ => "",
        };
        let code = if !simple.is_empty() {
            Some(simple.to_owned())
        } else if let Some((root, kind, member)) = front(p) {
            numbers
                .get(&(p.cabinet_id.clone(), root.into(), kind))
                .map(|n| {
                    let prefix = if member.starts_with("BOX-") {
                        "DB"
                    } else {
                        kind
                    };
                    format!(
                        "{prefix}{n}-{}",
                        member.strip_prefix("BOX-").unwrap_or(member)
                    )
                })
        } else if p.role == "platform" && p.id.contains("/platform/") {
            if tail.ends_with("-front") {
                Some("TK-FRONT".into())
            } else if tail.ends_with("-rear") {
                Some("TK-BACK".into())
            } else {
                tail.strip_prefix("cross-")
                    .and_then(|n| n.parse::<usize>().ok())
                    .map(|n| format!("TK-X{}", n + 1))
            }
        } else {
            None
        };
        if let Some(code) = code {
            codes.insert(p.id.clone(), code);
        }
    }
    // Project front order is the engine contract: sections left-to-right,
    // fronts top-to-bottom. Door pairs consume two individual door numbers.
    for room in &project.rooms {
        for run in &room.runs {
            for cabinet in &run.cabinets {
                let (mut drawer, mut door, mut false_front) = (0, 0, 0);
                let (mut shelf_number, mut divider_number) = (0, 0);
                for (section_number, section) in cabinet.sections.iter().enumerate() {
                    let section_stile = format!("{}/{}/stile", cabinet.id, section.id);
                    if design
                        .parts
                        .iter()
                        .any(|p| p.id == section_stile && p.role == "frame-stile")
                    {
                        codes.insert(section_stile, format!("FF-SD{}", section_number));
                    }
                    for shelf in &section.shelves {
                        shelf_number += 1;
                        let id = format!("{}/{}/{}", cabinet.id, section.id, shelf.id);
                        if design.parts.iter().any(|p| p.id == id && p.role == "shelf") {
                            codes.insert(id, format!("SH{shelf_number}"));
                        }
                    }
                    for f in &section.fronts {
                        let divider = format!("{}/{}/rail", cabinet.id, f.id);
                        if design
                            .parts
                            .iter()
                            .any(|p| p.id == divider && p.role == "frame-rail")
                        {
                            divider_number += 1;
                            codes.insert(divider, format!("FF-RD{divider_number}"));
                        }
                        let mut roots = Vec::new();
                        match f.kind {
                            FrontKind::Drawer => {
                                drawer += 1;
                                roots.push((format!("{}/{}", cabinet.id, f.id), "DF", drawer));
                            }
                            FrontKind::FalseFront => {
                                false_front += 1;
                                roots.push((format!("{}/{}", cabinet.id, f.id), "FR", false_front));
                            }
                            FrontKind::Door | FrontKind::DoorPair => {
                                for side in 1..=if f.kind == FrontKind::DoorPair { 2 } else { 1 } {
                                    door += 1;
                                    roots.push((
                                        format!("{}/{}/door-{side}", cabinet.id, f.id),
                                        "DO",
                                        door,
                                    ));
                                }
                            }
                            _ => {}
                        }
                        for (root, kind, n) in roots {
                            for part in &design.parts {
                                if part.cabinet_id != cabinet.id {
                                    continue;
                                }
                                if let Some((part_root, _, member)) = front(part)
                                    && part_root == root
                                {
                                    let prefix = if member.starts_with("BOX-") {
                                        "DB"
                                    } else {
                                        kind
                                    };
                                    codes.insert(
                                        part.id.clone(),
                                        format!(
                                            "{prefix}{n}-{}",
                                            member.strip_prefix("BOX-").unwrap_or(member)
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Exact source ids break ties for unusual/custom duplicated recipes. No
    // physical instance is dropped when two parts have the same friendly role.
    let mut groups: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for p in &design.parts {
        if let Some(code) = codes.get(&p.id) {
            groups
                .entry((p.cabinet_id.clone(), code.clone()))
                .or_default()
                .push(p.id.clone());
        }
    }
    for ((_, code), mut ids) in groups {
        if ids.len() > 1 {
            ids.sort();
            for (i, id) in ids.into_iter().enumerate() {
                codes.insert(id, format!("{code}-{}", i + 1));
            }
        }
    }
    codes
}
fn front(p: &Part) -> Option<(&str, &'static str, &'static str)> {
    let (root, tail) = p.id.rsplit_once('/')?;
    let member = match (p.role.as_str(), tail) {
        ("drawer-side", "box-side-left") => "BOX-L",
        ("drawer-side", "box-side-right") => "BOX-R",
        ("drawer-box-end", "box-front") => "BOX-FRONT",
        ("drawer-box-end", "box-back") => "BOX-BACK",
        ("drawer-bottom", "box-bottom") => "BOX-BTM",
        ("front-stile", "stile-left") => "SL",
        ("front-stile", "stile-right") => "SR",
        ("front-rail", "rail-top") => "RT",
        ("front-rail", "rail-bottom") => "RB",
        ("front-panel", "panel") => "PANEL",
        ("front-spacer", "pull-spacer") => "SPACER",
        _ => return None,
    };
    if member.starts_with("BOX-") {
        return Some((root, "DF", member));
    }
    if let Some(root) = root.strip_suffix("/front") {
        return Some((root, "DF", member));
    }
    if root
        .rsplit('/')
        .next()
        .is_some_and(|s| s.starts_with("door-"))
    {
        return Some((root, "DO", member));
    }
    None
}
