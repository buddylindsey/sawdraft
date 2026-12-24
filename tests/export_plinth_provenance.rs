#[path = "support/type_plywood.rs"]
mod support;
use sawdraft::{application::Session, export, layout};
use support::*;

#[test]
fn explicit_plinth_export_uses_captured_half_inch_requirement() {
    let mut p = fixture().project;
    layout::materialize_platforms(&mut p);
    let mut profile = p.profiles[0].clone();
    profile.case_material = "mdf12".into();
    let span = p.rooms[0].runs[0]
        .platform_spans
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|span| span.members == ["doors"])
        .unwrap();
    span.profile_override = Some(profile);
    p.plywood_families
        .iter_mut()
        .find(|f| f.id == "birch")
        .unwrap()
        .variants
        .retain(|v| v.nominal_thickness != "1/2".parse().unwrap());
    let s = Session::new(p);
    let source = s.report_source();
    let plinths: Vec<_> = source
        .design()
        .parts
        .iter()
        .filter(|part| part.cabinet_id == "doors" && part.role == "platform")
        .collect();
    assert!(!plinths.is_empty());
    let dir = std::env::temp_dir().join(format!("issue58-plinth-{}", uuid::Uuid::new_v4()));
    let files = export::export_all(&source, &dir).unwrap();
    let csv = files
        .iter()
        .find(|path| path.file_name().unwrap() == "cut-list-grouped.csv")
        .unwrap();
    let csv = std::fs::read_to_string(csv).unwrap();
    for part in plinths {
        let row = csv.lines().find(|row| row.contains(&part.id)).unwrap();
        assert!(
            row.contains("birch / Case / 1/2 in nominal required"),
            "{row}"
        );
        assert!(row.contains("Unresolved"), "{row}");
        assert!(!row.contains("Case / 3/4 in nominal required"), "{row}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
