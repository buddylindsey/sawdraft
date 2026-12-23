#![cfg(feature = "gui")]
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod files;
#[path = "support/pending_transitions.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{self, Event, Key, Modifiers};
use sawdraft::{
    application::transitions::TransitionOutcome, full_height, layout, measure::Length, model::*,
    persistence, ui::DesignerApp,
};
use support::*;

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn reveal(ui: &Ui, app: &mut DesignerApp, key: &str) {
    for _ in 0..80 {
        ui.settle(app);
        let target = app.widget_rects[key];
        let view = app.widget_rects["details.viewport"];
        if view.shrink(8.).contains(target.center()) {
            return;
        }
        ui.frame(
            app,
            vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(
                        0.,
                        if target.center().y > view.center().y {
                            -90.
                        } else {
                            90.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    panic!("cannot reveal {key}");
}
fn click(ui: &Ui, app: &mut DesignerApp, control: &str) {
    reveal(ui, app, control);
    ui.click(app, control);
}
struct Case {
    app: DesignerApp,
    id: String,
    field: String,
    value: &'static str,
    control: String,
    option: Option<String>,
}
fn prepare(ui: &Ui, action: &str) -> Case {
    let mut p = fixture().session.project().clone();
    let mut id = "base".to_owned();
    let (field, value, control, option);
    if action.starts_with("sink") {
        let sink_cabinet = p.cabinet_mut(&id).unwrap();
        sink_cabinet.kind = CabinetKind::Sink;
        sink_cabinet.sections = Cabinet::preset(CabinetKind::Sink, "Sink").sections;
        let stock = p
            .materials
            .iter()
            .find(|m| m.kind == MaterialKind::Sheet)
            .unwrap()
            .clone();
        let mut other = stock.clone();
        other.id = "other-stock".into();
        other.name = "Other support stock".into();
        other.thickness = l("1/2");
        p.materials.insert(0, other);
        p.cabinet_mut(&id).unwrap().sinks.push(Sink {
            id: "sink".into(),
            name: "Measured apron sink".into(),
            mount: SinkMount::Apron,
            shape: SinkShape::Rectangular,
            faucet_count: 1,
            faucet_style: FaucetStyle::Compact,
            width: l("30"),
            depth: l("20"),
            bowl_width: Some(l("26")),
            bowl_front_back: Some(l("10")),
            bowl_depth: Some(l("8")),
            minimum_cabinet: Some(l("36")),
            center_x: l("18"),
            center_y: l("12"),
            clearance: l("1/2"),
            source: String::new(),
            installation_verified: false,
            plumbing: vec![],
            apron: Some(ApronSpec {
                opening_width: l("30"),
                opening_height: l("9"),
                remove_front_stretcher: false,
                verified: false,
            }),
            support: Some(SinkSupport {
                material_id: stock.id,
                width: l("3"),
                thickness: stock.thickness,
                elevation: l("24"),
                verified: false,
                notes: String::new(),
            }),
        });
        (field, value, control, option) = match action {
            "sink_shape" => (
                "cabinet.sink.0.depth".into(),
                "21",
                "cabinet.sink.0.shape.round".into(),
                None,
            ),
            "sink_mount" => (
                "sink.0.apron.height".into(),
                "10",
                "sink.0.mount".into(),
                Some("sink.0.mount.DropIn".into()),
            ),
            "sink_apron" => (
                "sink.0.apron.height".into(),
                "10",
                "sink.0.apron.enabled".into(),
                None,
            ),
            "sink_support" => (
                "sink.0.support.width".into(),
                "4",
                "sink.0.support.enabled".into(),
                None,
            ),
            "sink_material" => (
                "sink.0.support.thickness".into(),
                "1",
                "sink.0.support.material".into(),
                Some("sink.0.support.material.other-stock".into()),
            ),
            _ => unreachable!(),
        };
    } else if action.starts_with("full") {
        p.rooms[0].runs[0].cabinets.clear();
        let gap = layout::gaps(&p, "run", 0, Length::ZERO, l("35"))[0].clone();
        (p, id) = full_height::add(
            &p,
            &gap,
            &full_height::Options {
                height: Some(l("96")),
                ..Default::default()
            },
        )
        .unwrap();
        let front = &full_height::group(&p, &id).unwrap().3.sections[0].fronts[0].id;
        (field, value, control, option) = if action == "full_fill" {
            ("full.height".into(), "95", "full.fill".into(), None)
        } else {
            (
                format!("full.drawer.{front}"),
                "7",
                format!(
                    "{}.{}",
                    if action.contains("drawers") {
                        "full.drawers"
                    } else {
                        "full.doors"
                    },
                    if action.ends_with("decrease") {
                        "decrease"
                    } else {
                        "increase"
                    }
                ),
                None,
            )
        };
    } else if action == "profile" {
        let profile = p.profile(p.cabinet(&id).unwrap().2).unwrap().clone();
        p.cabinet_mut(&id).unwrap().profile_override = Some(profile.clone());
        let mut other = profile;
        other.id = "other-profile".into();
        other.name = "Other construction method".into();
        p.profiles.push(other);
        (field, value, control, option) = (
            "override.frame".into(),
            "2",
            "cabinet.profile".into(),
            Some("cabinet.profile.other-profile".into()),
        );
    } else {
        let c = p.cabinet_mut(&id).unwrap();
        c.kind = CabinetKind::Upper;
        c.height = l("30");
        c.height_locked = true;
        c.mount_height = l("54");
        p.rooms[0].runs[0].auto_upper_height = true;
        (field, value, control, option) = (
            "cabinet.height".into(),
            "32",
            "cabinet.height_locked".into(),
            None,
        );
    }
    let mut app = DesignerApp::new(p, None);
    app.set_autosave_clock(Box::new(|| std::time::Duration::ZERO));
    ui.click(&mut app, &format!("drawing.{id}"));
    if action.starts_with("sink") && action != "sink_shape" {
        click(ui, &mut app, "cabinet.sink_installation");
    }
    if action.starts_with("full") && action != "full_fill" {
        click(ui, &mut app, "full.individual");
    }
    if action == "profile" {
        click(ui, &mut app, "cabinet.construction");
    }
    if action == "fitting" {
        click(ui, &mut app, "cabinet.more");
        click(ui, &mut app, "cabinet.fitting");
    }
    Case {
        app,
        id,
        field,
        value,
        control,
        option,
    }
}
fn attempt(ui: &Ui, case: &mut Case) {
    click(ui, &mut case.app, &case.control);
    if let Some(option) = &case.option {
        // A guarded combo cannot open; an already-open popup is guarded too.
        if case.app.widget_rects.contains_key(option) {
            ui.click(&mut case.app, option);
        }
    }
    ui.frame(&mut case.app, vec![key(Key::Escape)]);
    ui.settle(&mut case.app);
}
fn check_saved(case: &Case, p: &Project, action: &str) {
    let c = p.cabinet(&case.id).map(|(_, _, c)| c);
    let actual = match action {
        "sink_shape" => c.unwrap().sinks[0].depth,
        "sink_mount" | "sink_apron" => c.unwrap().sinks[0].apron.as_ref().unwrap().opening_height,
        "sink_support" => c.unwrap().sinks[0].support.as_ref().unwrap().width,
        "sink_material" => c.unwrap().sinks[0].support.as_ref().unwrap().thickness,
        "profile" => c.unwrap().profile_override.as_ref().unwrap().frame_width,
        "fitting" => c.unwrap().height,
        "full_fill" => full_height::group(p, &case.id).unwrap().2.height,
        _ => full_height::group(p, &case.id).unwrap().3.sections[0].fronts[0]
            .height
            .unwrap(),
    };
    assert_eq!(actual, l(case.value), "{action}");
}
fn regression(actions: &[&str]) {
    for size in sizes() {
        for action in actions {
            let dir = files::Scratch::new();
            let copy = dir.file("copy.json");
            let ui = Ui::new(size);
            let mut case = prepare(&ui, action);
            reveal(&ui, &mut case.app, &case.field);
            ui.type_active(&mut case.app, &case.field, "1/");
            let focus = ui.ctx.memory(|m| m.focused());
            ui.save_as(&mut case.app, Some(&copy));
            assert_eq!(
                case.app.transition_outcome(),
                TransitionOutcome::BlockedInput,
                "{action}"
            );
            let intent = case.app.pending_transition();
            let accepted = case.app.session.project().clone();
            attempt(&ui, &mut case);
            assert_eq!(
                case.app.session.project(),
                &accepted,
                "structural action {action} must preserve records at {size:?}"
            );
            assert_eq!(case.app.pending_transition(), intent);
            assert!(case.app.widget_rects.contains_key(&case.field), "{action}");
            reveal(&ui, &mut case.app, &case.field);
            ui.click(&mut case.app, "transition.fix_input");
            assert_eq!(ui.ctx.memory(|m| m.focused()), focus, "{action}");
            ui.type_active(&mut case.app, &case.field, case.value);
            ui.frame(&mut case.app, vec![key(Key::Enter)]);
            until(&ui, &mut case.app, action, |a, _| {
                a.session.path.as_ref() == Some(&copy)
            });
            assert!(case.app.pending_transition().is_none());
            check_saved(&case, &persistence::load_project(&copy).unwrap(), action);
            let resolved = case.app.session.project().clone();
            attempt(&ui, &mut case);
            assert_ne!(
                case.app.session.project(),
                &resolved,
                "{action} must work again after correction"
            );
        }
    }
}
#[test]
fn sink_shape_preserves_pending_depth_editor() {
    regression(&["sink_shape"]);
}
#[test]
fn sink_installation_preserves_pending_measurement_records() {
    regression(&["sink_mount", "sink_apron", "sink_support", "sink_material"]);
}
#[test]
fn full_height_structure_preserves_pending_editors() {
    regression(&[
        "full_drawers_increase",
        "full_drawers_decrease",
        "full_doors_increase",
        "full_doors_decrease",
        "full_fill",
    ]);
}
#[test]
fn profile_and_fitting_preserve_pending_editors() {
    regression(&["profile", "fitting"]);
}
#[test]
fn explicit_resolution_releases_structural_controls() {
    for size in sizes() {
        for resolution in ["transition.keep_previous", "transition.cancel"] {
            for action in [
                "sink_shape",
                "sink_mount",
                "sink_apron",
                "sink_support",
                "sink_material",
                "full_drawers_increase",
                "full_doors_increase",
                "full_fill",
                "profile",
                "fitting",
            ] {
                let dir = files::Scratch::new();
                let copy = dir.file("copy.json");
                let ui = Ui::new(size);
                let mut case = prepare(&ui, action);
                reveal(&ui, &mut case.app, &case.field);
                ui.type_active(&mut case.app, &case.field, "1/");
                ui.save_as(&mut case.app, Some(&copy));
                assert_eq!(
                    case.app.transition_outcome(),
                    TransitionOutcome::BlockedInput
                );
                let accepted = case.app.session.project().clone();
                ui.click(&mut case.app, resolution);
                ui.settle(&mut case.app);
                assert!(case.app.pending_transition().is_none());
                assert_eq!(copy.exists(), resolution == "transition.keep_previous");
                assert_eq!(case.app.session.project(), &accepted);
                attempt(&ui, &mut case);
                let text = ui.settle(&mut case.app);
                assert_ne!(
                    case.app.session.project(),
                    &accepted,
                    "{action} must work after {resolution}: {}",
                    text
                );
            }
        }
    }
}

#[test]
fn pending_measurements_keep_disclosures_open_and_repairable() {
    for size in sizes() {
        for (action, header) in [
            ("full_drawers_increase", "full.individual"),
            ("sink_apron", "cabinet.sink_installation"),
            ("sink_apron", "sink.0.installation.open"),
            ("sink_shape", "cabinet.sink.0.details"),
            ("profile", "cabinet.construction"),
        ] {
            for resolution in ["fix", "previous", "cancel"] {
                let dir = files::Scratch::new();
                let copy = dir.file("disclosure-copy.json");
                let ui = Ui::new(size);
                let mut case = prepare(&ui, action);
                reveal(&ui, &mut case.app, &case.field);
                ui.type_active(&mut case.app, &case.field, "1/");
                let focus = ui.ctx.memory(|m| m.focused());
                ui.save_as(&mut case.app, Some(&copy));
                assert_eq!(
                    case.app.transition_outcome(),
                    TransitionOutcome::BlockedInput
                );
                let intent = case.app.pending_transition();
                let accepted = case.app.session.project().clone();
                click(&ui, &mut case.app, header);
                for _ in 0..20 {
                    ui.frame(&mut case.app, vec![]);
                }
                assert!(
                    case.app.widget_rects.contains_key(&case.field),
                    "{header} hid repair at {size:?}"
                );
                assert_eq!(case.app.session.project(), &accepted);
                assert_eq!(case.app.pending_transition(), intent);
                if resolution == "fix" {
                    reveal(&ui, &mut case.app, &case.field);
                    ui.click(&mut case.app, "transition.fix_input");
                    assert_eq!(ui.ctx.memory(|m| m.focused()), focus);
                    ui.type_active(&mut case.app, &case.field, case.value);
                    ui.frame(&mut case.app, vec![key(Key::Enter)]);
                    until(&ui, &mut case.app, "same disclosure intent", |a, _| {
                        a.session.path.as_ref() == Some(&copy)
                    });
                    check_saved(&case, &persistence::load_project(&copy).unwrap(), action);
                } else {
                    ui.click(
                        &mut case.app,
                        if resolution == "previous" {
                            "transition.keep_previous"
                        } else {
                            "transition.cancel"
                        },
                    );
                    ui.settle(&mut case.app);
                    assert_eq!(case.app.session.project(), &accepted);
                }
                assert!(case.app.pending_transition().is_none());
                assert_eq!(copy.exists(), resolution != "cancel");
                click(&ui, &mut case.app, header);
                until(
                    &ui,
                    &mut case.app,
                    "disclosure must collapse after repair",
                    |a, _| !a.widget_rects.contains_key(&case.field),
                );
            }
        }
    }
}

#[test]
fn rejected_input_hidden_before_save_as_reopens_only_its_disclosure_path() {
    for size in sizes() {
        for (action, headers) in [
            ("full_drawers_increase", vec!["full.individual"]),
            (
                "sink_apron",
                vec!["sink.0.installation.open", "cabinet.sink_installation"],
            ),
            ("profile", vec!["cabinet.construction"]),
        ] {
            let dir = files::Scratch::new();
            let copy = dir.file("hidden-repair-copy.json");
            let ui = Ui::new(size);
            let mut case = prepare(&ui, action);
            reveal(&ui, &mut case.app, &case.field);
            ui.type_active(&mut case.app, &case.field, "1/");
            let focus = ui.ctx.memory(|m| m.focused());
            ui.frame(&mut case.app, vec![key(Key::Enter)]);
            let accepted = case.app.session.project().clone();
            for header in &headers {
                click(&ui, &mut case.app, header);
                for _ in 0..20 {
                    ui.frame(&mut case.app, vec![]);
                }
            }
            assert!(!case.app.widget_rects.contains_key(&case.field));
            ui.save_as(&mut case.app, Some(&copy));
            let intent = case.app.pending_transition();
            assert!(intent.is_some());
            assert_eq!(
                case.app.transition_outcome(),
                TransitionOutcome::BlockedInput
            );
            ui.click(&mut case.app, "transition.fix_input");
            for _ in 0..20 {
                ui.frame(&mut case.app, vec![]);
            }
            assert!(
                case.app.widget_rects.contains_key(&case.field),
                "hidden {action} at {size:?}"
            );
            assert_eq!(ui.ctx.memory(|m| m.focused()), focus);
            assert_eq!(case.app.pending_transition(), intent);
            assert_eq!(case.app.session.project(), &accepted);
            assert!(!copy.exists());
            if action.starts_with("full") {
                assert!(!case.app.widget_rects.contains_key("full.offset"));
                assert!(
                    !case
                        .app
                        .widget_rects
                        .keys()
                        .any(|k| k.starts_with("full.inspect."))
                );
            }
            reveal(&ui, &mut case.app, &case.field);
            ui.type_active(&mut case.app, &case.field, case.value);
            ui.frame(&mut case.app, vec![key(Key::Enter)]);
            until(
                &ui,
                &mut case.app,
                "hidden input repairs original destination",
                |a, _| a.session.path.as_ref() == Some(&copy),
            );
            check_saved(&case, &persistence::load_project(&copy).unwrap(), action);
            assert!(case.app.pending_transition().is_none());
            click(&ui, &mut case.app, headers[0]);
            until(
                &ui,
                &mut case.app,
                "disclosure unlocked after repair",
                |a, _| !a.widget_rects.contains_key(&case.field),
            );
        }
    }
}
