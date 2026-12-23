#![cfg(feature = "gui")]
#[path = "support/quit.rs"]
mod support;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::*;

#[test]
fn close_project_after_save_as_retains_worker_until_welcome_can_quit() {
    if isolated("close_project_after_save_as_retains_worker_until_welcome_can_quit") {
        return;
    }
    let dir = Scratch::new();
    let original = dir.file("original.json");
    let copy = dir.file("copy.json");
    fixture(&original);
    let mut ui = Ui::new(&original, false);
    let gate = Gate::install(&mut ui);
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    ui.editor().set_autosave_clock(Box::new(move || {
        Duration::from_millis(now.load(Ordering::SeqCst))
    }));
    ui.type_width("42");
    ui.enter();
    clock.store(1000, Ordering::SeqCst);
    let held = gate.started(&mut ui);
    let original_bytes = std::fs::read(&original).unwrap();
    ui.type_width("44");
    let destination = copy.clone();
    ui.editor()
        .set_save_picker(Box::new(move || Some(destination.clone())));
    ui.click("file.menu");
    ui.click("save_as");
    saved_width(&copy, 44);
    let accepted = ui.editor().session.project().clone();
    let identity = ui.editor().session.instance_id();
    assert!(!ui.editor().session.dirty);
    ui.click("file.menu");
    ui.click("close");
    let intent = ui.editor().pending_transition().unwrap();
    for _ in 0..4 {
        ui.click("file.menu");
        ui.click("close");
        ui.close();
        ui.settle();
        ui.stays();
        assert_eq!(ui.editor().pending_transition(), Some(intent.clone()));
        assert_eq!(ui.editor().session.instance_id(), identity);
        assert_eq!(std::fs::read(&original).unwrap(), original_bytes);
        owned(&original);
        owned(&copy);
        assert_eq!(gate.count(), 1);
    }

    // The locked Quit helper assumes an editor remains after every frame.
    // Continue calling production update directly to observe the Welcome handoff.
    let Host::Desktop(mut app) = ui.host else {
        unreachable!()
    };
    let frame = |app: &mut sawdraft::ui::DesktopApp, native_close: bool| {
        use eframe::{App, egui};
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size())),
            ..Default::default()
        };
        if native_close {
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .events
                .push(egui::ViewportEvent::Close);
        }
        let output = ui.ctx.run(input, |ctx| {
            app.update(ctx, &mut eframe::Frame::_new_kittest());
        });
        output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .clone()
    };
    gate.finish(Ok(()));
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let commands = frame(&mut app, false);
        assert!(!commands.contains(&eframe::egui::ViewportCommand::Close));
        if app.editor().is_none() && app.widget_rects.contains_key("welcome.open") {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker must settle before Welcome"
        );
        std::thread::yield_now();
    }
    saved_width(&original, 42);
    saved_width(&copy, 44);
    assert_eq!(
        sawdraft::persistence::load_project(&original).unwrap(),
        held
    );
    assert_eq!(
        sawdraft::persistence::load_project(&copy).unwrap(),
        accepted
    );
    assert_eq!(gate.count(), 1);
    assert!(sawdraft::application::Session::open_owned(&original).is_ok());
    assert!(sawdraft::application::Session::open_owned(&copy).is_ok());
    let commands = frame(&mut app, true);
    assert!(!commands.contains(&eframe::egui::ViewportCommand::CancelClose));
    assert!(!commands.contains(&eframe::egui::ViewportCommand::Close));
}

#[test]
fn quit_after_save_as_waits_for_original_binding_worker() {
    if isolated("quit_after_save_as_waits_for_original_binding_worker") {
        return;
    }
    for direct in [false, true] {
        let dir = Scratch::new();
        let original = dir.file("original.json");
        let copy = dir.file("copy.json");
        fixture(&original);
        let mut ui = Ui::new(&original, direct);
        let gate = Gate::install(&mut ui);
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        ui.editor().set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        ui.type_width("42");
        ui.enter();
        assert_eq!(
            pending::width(ui.editor()),
            sawdraft::measure::Length::whole(42)
        );
        clock.store(1000, Ordering::SeqCst);
        gate.started(&mut ui);
        ui.type_width("44");
        ui.editor().queue_save_as_choice(Some(copy.clone()));
        ui.settle();
        saved_width(&copy, 44);
        assert!(!ui.editor().session.dirty);
        ui.close();
        let intent = ui.editor().pending_transition().unwrap();
        for _ in 0..4 {
            ui.close();
            ui.settle();
            ui.stays();
            assert_eq!(ui.editor().pending_transition(), Some(intent.clone()));
            owned(&original);
            owned(&copy);
            assert_eq!(gate.count(), 1);
        }
        gate.finish(Ok(()));
        ui.exited_once();
        saved_width(&original, 42);
        saved_width(&copy, 44);
        assert!(sawdraft::application::Session::open_owned(&original).is_ok());
    }
}
