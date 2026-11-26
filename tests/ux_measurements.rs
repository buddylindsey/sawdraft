use cabinet_designer::{
    defaults, drawing, engine,
    measure::{DisplayUnits, Length},
    model::*,
};
#[test]
fn display_precision_is_explicit_and_does_not_change_native_values() {
    let value = Length::mm(533, 1);
    let native = serde_json::to_string(&value).unwrap();
    assert!(DisplayUnits::Inches.format(value).starts_with('≈'));
    assert_eq!(DisplayUnits::Millimeters.format(value), "533.00 mm");
    assert_eq!(Length::inch(3, 4).display(), "3/4 in");
    assert_eq!(native, serde_json::to_string(&value).unwrap());
    assert_eq!(serde_json::from_str::<Length>(&native).unwrap(), value);
}
#[test]
fn dimensioned_scene_uses_typed_measurements_in_either_unit() {
    let mut p = defaults::empty_project();
    let mut run = Run::new("Measured wall", RunKind::Wall);
    run.fitting_allowance = Length::ZERO;
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Drawers"));
    p.rooms[0].runs.push(run);
    let c = &p.rooms[0].runs[0].cabinets[0];
    let d = engine::calculate(&p);
    let scene = drawing::cabinet_scene(&p, &d, &c.id, drawing::View::Front, None, true);
    let exact = serde_json::to_string(&p).unwrap();
    let metric = scene.clone().present(DisplayUnits::Millimeters);
    assert!(
        metric
            .shapes
            .iter()
            .any(|s| matches!(s,drawing::Shape::Text{text,..} if text.contains("914.40 mm")))
    );
    assert_eq!(exact, serde_json::to_string(&p).unwrap());
    assert_eq!(scene.width, metric.width);
    assert_eq!(scene.height, metric.height);
}
#[test]
fn new_invalid_dimension_is_rejected_but_provisional_new_cabinet_can_be_planned() {
    use cabinet_designer::application::Session;
    let mut p = defaults::empty_project();
    let mut run = Run::new("Measured wall", RunKind::Wall);
    run.cabinets
        .push(Cabinet::preset(CabinetKind::Base, "Drawers"));
    let id = run.cabinets[0].id.clone();
    p.rooms[0].runs.push(run);
    let mut s = Session::new(p);
    let before = s.project().clone();
    let mut next = before.clone();
    next.cabinet_mut(&id).unwrap().height = Length::whole(1);
    assert!(s.apply(s.preview_project(next)).is_err());
    assert_eq!(*s.project(), before);
    let mut bad = before.clone();
    bad.rooms[0].width = Length::whole(-1);
    assert!(s.apply(s.preview_project(bad)).is_err());
    assert_eq!(*s.project(), before);
}

#[test]
fn provisional_drawer_warnings_keep_each_front_identity_in_scoped_reports() {
    let mut p = defaults::empty_project();
    p.hardware_defaults.slide_id = None;
    let mut run = Run::new("Measured run", RunKind::Wall);
    let mut c = Cabinet::preset(CabinetKind::Base, "Three drawers");
    c.slide_id.clear();
    let id = c.id.clone();
    let fronts: Vec<_> = c.sections[0].fronts.iter().map(|f| f.id.clone()).collect();
    run.cabinets.push(c);
    p.rooms[0].runs.push(run);
    let d = engine::calculate(&p);
    for front in &fronts {
        assert!(d.issues.iter().any(|i| i.entity_id == *front
            && i.field == "slide_id"
            && i.severity == Severity::Provisional));
    }
    let (_, scoped) = cabinet_designer::application::scoped_export(&p, &d, "cabinet", &id).unwrap();
    for front in fronts {
        assert!(
            scoped
                .issues
                .iter()
                .any(|i| i.entity_id == front && i.field == "slide_id")
        );
    }
    assert!(
        !d.parts
            .iter()
            .any(|part| part.role.starts_with("drawer-box") && part.ready)
    );
}
