//! Direct-open 96-cabinet settlement through the existing clock/writer and real widget input.
#![cfg(feature = "gui")]
#[path = "support/finish_scale.rs"]
mod scale;
#[path = "support/close_project.rs"]
mod support;
use eframe::{
    App,
    egui::{self, Event, Key, Modifiers},
};
use sawdraft::{application::Session, measure::Length, persistence, ui::DesktopApp};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use support::*;

fn l(s: &str) -> Length {
    s.parse().unwrap()
}
fn width(app: &DesktopApp) -> Length {
    app.editor()
        .unwrap()
        .session
        .project()
        .cabinet("scale-0-0")
        .unwrap()
        .2
        .width
}
fn edit(ctx: &egui::Context, app: &mut DesktopApp, text: &str) {
    click(ctx, app, "drawing.scale-0-0");
    if !app.widget_rects.contains_key("cabinet.width") {
        click(ctx, app, "cabinet.inspect");
    }
    click(ctx, app, "cabinet.width");
    frame(
        ctx,
        app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
            },
            Event::Text(text.into()),
        ],
    );
    enter(ctx, app);
    assert_eq!(width(app), l(text));
}
fn run(mode: &str) {
    let dir = Scratch::new();
    let source = dir.file("96 cabinet source.cabinet");
    let target = dir.file("96 cabinet target.cabinet");
    let original = scale::fixture();
    persistence::save_project(&original, &source).unwrap();
    let mut replacement = original.clone();
    replacement.name = "Different file with matching portable identity".into();
    replacement.cabinet_mut("scale-0-0").unwrap().width = l("27");
    persistence::save_project(&replacement, &target).unwrap();
    let ctx = egui::Context::default();
    let mut app = DesktopApp::with_startup_path(Some(source.clone()));
    assert_eq!(app.editor().unwrap().session.project(), &original);
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.editor_mut()
        .unwrap()
        .set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
    let gate = pending::StorageGate::install(app.editor_mut().unwrap());
    let ui = pending::Ui {
        ctx: ctx.clone(),
        size: size(),
    };
    settle(&ctx, &mut app);
    assert_eq!(gate.count(), 0);
    edit(&ctx, &mut app, "29");
    clock.store(999, Ordering::SeqCst);
    settle(&ctx, &mut app);
    assert_eq!(gate.count(), 0);
    clock.store(1000, Ordering::SeqCst);
    let old = gate.started(&ui, app.editor_mut().unwrap());
    assert_eq!(old.cabinet("scale-0-0").unwrap().2.width, l("29"));
    edit(&ctx, &mut app, "28 1/2");
    click(&ctx, &mut app, "destination.Plans");
    click(&ctx, &mut app, "destination.Design");
    clock.store(3000, Ordering::SeqCst);
    settle(&ctx, &mut app);
    assert!(app.editor().unwrap().session.dirty);
    assert_eq!(gate.count(), 1);
    assert_eq!(persistence::load_project(&source).unwrap(), original);
    let latest = app.editor().unwrap().session.project().clone();
    let source_id = app.editor().unwrap().session.instance_id();
    match mode {
        "close" => close(&ctx, &mut app),
        "open" => {
            let path = target.clone();
            app.editor_mut()
                .unwrap()
                .set_open_picker(Box::new(move || Some(path.clone())));
            click(&ctx, &mut app, "file.menu");
            click(&ctx, &mut app, "open");
        }
        "quit" => {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size())),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .events
                .push(egui::ViewportEvent::Close);
            let mut f = eframe::Frame::_new_kittest();
            let out = ctx.run(input, |ctx| app.update(ctx, &mut f));
            assert!(
                out.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .iter()
                    .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
            );
        }
        _ => unreachable!(),
    }
    settle(&ctx, &mut app);
    assert_eq!(app.editor().unwrap().session.instance_id(), source_id);
    assert_eq!(gate.count(), 1);
    gate.finish(Ok(()));
    assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), latest);
    assert_eq!(persistence::load_project(&source).unwrap(), old);
    assert!(app.editor().unwrap().session.dirty);
    gate.finish(Ok(()));
    if mode == "quit" {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let mut frame = eframe::Frame::_new_kittest();
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size())),
                    ..Default::default()
                },
                |ctx| app.update(ctx, &mut frame),
            );
            if out.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
            {
                break;
            }
            assert!(Instant::now() < deadline, "Quit did not settle");
        }
    } else {
        until(&ctx, &mut app, "transition did not settle", |a, _| {
            if mode == "close" {
                a.editor().is_none()
            } else {
                a.editor()
                    .is_some_and(|e| e.session.path.as_ref() == Some(&target))
            }
        });
        if mode == "open" {
            assert_eq!(app.editor().unwrap().session.project(), &replacement);
            assert_ne!(app.editor().unwrap().session.instance_id(), source_id);
            assert!(!app.editor().unwrap().session.dirty);
        }
    }
    assert_eq!(gate.count(), 2);
    drop(app);
    let mut reopened = Session::new(sawdraft::defaults::empty_project());
    reopened.open(&source).unwrap();
    assert_eq!(reopened.project(), &latest);
    assert_eq!(
        reopened.project().cabinet("scale-0-0").unwrap().2.width,
        l("28 1/2")
    );
    assert_eq!(
        reopened
            .project()
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .count(),
        96
    );
    // Two separate side panels, each (34 - 4 platform) = 30 high and (24 3/4 - 3/4 frame) = 24 deep.
    let sides: Vec<_> = reopened
        .design()
        .parts
        .iter()
        .filter(|p| p.cabinet_id == "scale-0-0" && p.role == "case-side")
        .cloned()
        .collect();
    assert_eq!(sides.len(), 2);
    for p in sides {
        assert_eq!(p.quantity, 1);
        assert_eq!(p.width, l("24"));
        assert_eq!(p.length, l("30"));
    }
    assert_eq!(reopened.project().progress, original.progress);
}
#[test]
fn direct_scale_close() {
    if !isolated("direct_scale_close") {
        run("close");
    }
}
#[test]
fn direct_scale_open() {
    if !isolated("direct_scale_open") {
        run("open");
    }
}
#[test]
fn direct_scale_quit() {
    if !isolated("direct_scale_quit") {
        run("quit");
    }
}
