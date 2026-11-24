use cabinet_designer::{
    build_packet::{AliasMap, BuildPacket},
    defaults, engine,
    model::*,
};
#[test]
fn shared_build_patterns_preserve_sources_and_separate_changed_machining() {
    let mut p = defaults::empty_project();
    let mut r = Run::new("Test", RunKind::Wall);
    let c = Cabinet::preset(CabinetKind::Base, "Drawers");
    let id = c.id.clone();
    r.cabinets.push(c);
    p.rooms[0].runs.push(r);
    let mut d = engine::calculate(&p);
    let mut a = d
        .parts
        .iter()
        .find(|p| p.cabinet_id == id && p.role == "case-side")
        .unwrap()
        .clone();
    a.id = "source-a".into();
    a.quantity = 2;
    let mut b = a.clone();
    b.id = "source-b".into();
    b.quantity = 1;
    b.name = "Matching second source".into();
    let mut different = b.clone();
    different.id = "different-joint".into();
    different.machining[0].depth = different.machining[0].depth / 2;
    d.parts = vec![a, b, different];
    let aliases = AliasMap::new(&p, &d);
    let packet = BuildPacket::new(&p, &d, &aliases);
    let chunk = packet.cabinet_sheets[0]
        .chunks
        .iter()
        .find(|c| c.parts.iter().any(|p| p.part.id == "source-a"))
        .unwrap();
    let grouped = chunk.grouped_parts();
    assert_eq!(grouped.len(), 2);
    let matching = grouped.iter().find(|g| g.sources.len() == 2).unwrap();
    assert_eq!(matching.aliases.len(), 3);
    assert_eq!(
        matching
            .sources
            .iter()
            .map(|p| p.id.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from(["source-a", "source-b"])
    );
    assert!(matching.aliases.iter().all(|a| a.starts_with("B01-P")));
}
#[test]
fn zero_quantity_does_not_invent_a_physical_label() {
    let p = defaults::demo_project();
    let mut d = engine::calculate(&p);
    d.parts.truncate(1);
    d.parts[0].quantity = 0;
    let aliases = AliasMap::new(&p, &d);
    assert_eq!(aliases.part_rows().count(), 0);
}
