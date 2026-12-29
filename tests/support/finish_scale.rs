//! Deterministic 96-physical-cabinet fixture shared with the #93 native audit.
use sawdraft::{application::Session, bookcase, defaults, layout, measure::Length, model::*};
fn l(s: &str) -> Length {
    s.parse().unwrap()
}

pub fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.id = "finish-scale-96".into();
    p.name = "96 cabinet finish scale acceptance".into();
    p.rooms[0].width = l("600");
    p.rooms[0].depth = l("600");
    p.rooms[0].ceiling = l("108");
    p.rooms[0].obstacles.clear();
    p.rooms[0].runs.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    for i in 0..12 {
        let mut r = Run::new(
            &format!("Independent wall {i}"),
            if i == 11 {
                RunKind::Island
            } else {
                RunKind::Wall
            },
        );
        r.id = format!("scale-wall-{i}");
        r.length = l("480");
        r.fitting_allowance = Length::ZERO;
        r.auto_upper_height = false;
        r.row_gap = l("3");
        for j in 0..8 {
            let kind = if i == 0 || i == 11 || j % 3 == 0 {
                CabinetKind::Base
            } else if j % 3 == 1 {
                CabinetKind::Upper
            } else {
                CabinetKind::Tall
            };
            let mut c = Cabinet::preset(
                kind,
                &format!(
                    "Wall {i} cabinet {j} with a long physical owner and supplier description"
                ),
            );
            c.id = format!("scale-{i}-{j}");
            c.width = l("30");
            c.height = l(if kind == CabinetKind::Upper {
                "30"
            } else if kind == CabinetKind::Tall {
                "84"
            } else {
                "34"
            });
            c.depth = l(if j % 4 == 3 { "18" } else { "24 3/4" });
            c.mount_height = l("54");
            c.mounting_fasteners = Some(4);
            c.offset = Length::whole(12 + j * 48);
            if i == 0 && j < 2 {
                c.offset = Length::whole(12 + j * 30);
            }
            if i == 11 {
                c.row = (j / 4) as u8;
                c.offset = Length::whole(12 + (j % 4) * 48);
            }
            c.surfaces.left = Surface::Unfinished;
            c.surfaces.right = Surface::Unfinished;
            c.surfaces.back = Surface::Unfinished;
            c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
            r.cabinets.push(c);
        }
        p.rooms[0].runs.push(r);
    }
    // A supported logical bookcase adds physical modules. Remove the same number
    // of remote cabinets so this fixture contains exactly 96 physical cabinets.
    let before = p.rooms[0]
        .runs
        .iter()
        .map(|r| r.cabinets.len())
        .sum::<usize>();
    let (mut p, _) =
        bookcase::add(&p, "scale-wall-1", 0, l("12"), l("30"), Some("scale-1-0")).unwrap();
    let added = p.rooms[0]
        .runs
        .iter()
        .map(|r| r.cabinets.len())
        .sum::<usize>()
        - before;
    let remote = &mut p.rooms[0].runs[10].cabinets;
    remote.truncate(remote.len() - added);
    let m = p.materials.iter_mut().find(|m| m.id == "ply14").unwrap();
    m.thickness = l("1/4");
    m.rough_thickness = l("1/4");
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::MaterialId("ply14".into()),
        trim_allowance: l("1/8"),
    });
    p.cabinet_mut("scale-2-0").unwrap().finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::Cover,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    });
    layout::materialize_platforms(&mut p);
    // Stabilize generated section/front/group/module IDs and their references.
    fn stable(v: &mut serde_json::Value, ids: &mut std::collections::BTreeMap<String, String>) {
        match v {
            serde_json::Value::String(s)
                if s.rsplit_once('-').is_some_and(|(prefix, suffix)| {
                    matches!(
                        prefix,
                        "room"
                            | "run"
                            | "cab"
                            | "section"
                            | "front"
                            | "shelf"
                            | "bookcase"
                            | "platform"
                    ) && suffix.len() == 8
                        && suffix.chars().all(|c| c.is_ascii_hexdigit())
                }) =>
            {
                let next = format!("scale-generated-{}", ids.len());
                *s = ids.entry(s.clone()).or_insert(next).clone();
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(|v| stable(v, ids)),
            serde_json::Value::Object(o) => o.values_mut().for_each(|v| stable(v, ids)),
            _ => (),
        }
    }
    let mut value = serde_json::to_value(p).unwrap();
    stable(&mut value, &mut Default::default());
    let mut s = Session::new(serde_json::from_value(value).unwrap());
    assert_eq!(
        s.project().rooms[0]
            .runs
            .iter()
            .map(|r| r.cabinets.len())
            .sum::<usize>(),
        96
    );
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error),
        "invalid 96-cabinet fixture: {:?}",
        s.design().issues
    );
    let started = s
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "scale-3-0" && p.role == "case-side" && p.ready)
        .unwrap()
        .id
        .clone();
    s.record_part_quantities(&started, 1, 0).unwrap();
    s.project().clone()
}
