use sawdraft::{application::Session, measure::Length, model::*};
use std::time::Instant;
#[path = "support/performance_house.rs"]
mod performance_house;
use performance_house::house;

#[test]
#[ignore = "developer timing audit; no wall-clock assertion"]
fn measure_large_house_candidate_preview() {
    let p = house();
    let session = Session::new(p.clone());
    let mut next = p;
    let mut c = Cabinet::preset(CabinetKind::Base, "Added cabinet");
    c.width = Length::whole(30);
    c.offset = Length::whole(150);
    next.rooms[0].runs[0].cabinets.push(c);
    let start = Instant::now();
    let preview = session.preview_project(next);
    session.validate_change(&preview).unwrap();
    println!(
        "PERF preview: cabinets={} parts={} elapsed_ms={:.2}",
        preview
            .project()
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .map(|r| r.cabinets.len())
            .sum::<usize>(),
        preview.design().parts.len(),
        start.elapsed().as_secs_f64() * 1000.
    );
}
