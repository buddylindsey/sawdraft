#![cfg(feature = "gui")]
//! Required injectable native dependencies (matching DesktopApp::set_open_picker):
//! DesignerApp::set_open_picker(Box<dyn FnMut() -> Option<PathBuf>>)
//! DesignerApp::set_save_picker(Box<dyn FnMut() -> Option<PathBuf>>)
//! Callbacks replace only native pick_file/save_file, and must be called by the
//! actual menu/shortcut/rescue actions before existing typed file dispatch. They
//! must not replace Session operations, guards, ownership or default OS dialogs.
#[path = "support/project_menu.rs"]
#[allow(dead_code)]
mod input;
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui::{self, Key};
use input::*;
use sawdraft::{defaults, persistence, ui::DesignerApp};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use support::{Peer, Scratch, blocked, ok, rename};

fn save_choice(app: &mut DesignerApp, choice: Option<PathBuf>) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut choice = Some(choice);
    app.set_save_picker(Box::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        choice.take().expect("one chooser invocation per action")
    }));
    calls
}
fn open_choice(app: &mut DesignerApp, choice: Option<PathBuf>) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut choice = Some(choice);
    app.set_open_picker(Box::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        choice.take().expect("one chooser invocation per action")
    }));
    calls
}
#[test]
fn project_commands_use_real_input_repeat_after_cancel_and_keep_untitled_save_route() {
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("named.cabinet.json");
        let opened = dir.file("opened.cabinet.json");
        let occupied = dir.file("occupied.cabinet.json");
        support::seed(&opened);
        support::seed(&occupied);
        let opened_bytes = std::fs::read(&opened).unwrap();
        let occupied_bytes = std::fs::read(&occupied).unwrap();
        // Intentionally launch demo/untitled tooling, with isolated recovery.
        let mut app = DesignerApp::new(
            defaults::demo_project(),
            Some(dir.file("recovery-base.json")),
        );
        app.session.path = None;
        app.set_autosave_clock(Box::new(|| Duration::ZERO));
        rename(&mut app.session, "Keep the entire intentional demo");
        let expected = app.session.project().clone();
        let identity = app.session.instance_id();
        let ctx = egui::Context::default();
        settle(&ctx, &mut app, size);
        for keyboard in [false, true, false] {
            let calls = save_choice(&mut app, None);
            if keyboard {
                key(&ctx, &mut app, size, Key::S, command(true));
            } else {
                click(&ctx, &mut app, size, "file.menu");
                click(&ctx, &mut app, size, "save_as");
            }
            assert_eq!(
                calls.load(Ordering::SeqCst),
                1,
                "Save As must invoke the chooser"
            );
            assert_eq!(app.session.project(), &expected);
            assert_eq!(app.session.instance_id(), identity);
            assert!(app.session.path.is_none());
            assert!(app.session.dirty);
            assert!(!path.exists());
        }
        let calls = save_choice(&mut app, Some(path.clone()));
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "save_as");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(persistence::load_project(&path).unwrap(), expected);
        assert_eq!(app.session.path.as_ref(), Some(&path));
        assert!(!app.session.dirty);
        let mut peer = Peer::new(&dir.0);
        blocked(peer.open(&path), "menu Save As must own the activated file");
        let before = std::fs::read(&path).unwrap();
        // Cancel Open twice, then actually open another file through that button.
        for _ in 0..2 {
            let calls = open_choice(&mut app, None);
            click(&ctx, &mut app, size, "file.menu");
            click(&ctx, &mut app, size, "open");
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            assert_eq!(app.session.project(), &expected);
            assert_eq!(app.session.path.as_ref(), Some(&path));
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }
        // A live lock failure cannot replace the active document or its lock.
        ok(peer.open(&occupied));
        let calls = open_choice(&mut app, Some(occupied.clone()));
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "open");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(app.session.project(), &expected);
        click(&ctx, &mut app, size, "ownership.cancel");
        assert_eq!(app.session.path.as_ref(), Some(&path));
        assert_eq!(std::fs::read(&occupied).unwrap(), occupied_bytes);
        // A locked Save As destination also preserves the active file.
        let calls = save_choice(&mut app, Some(occupied.clone()));
        key(&ctx, &mut app, size, Key::S, command(true));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(app.session.path.as_ref(), Some(&path));
        assert_eq!(app.session.project(), &expected);
        assert_eq!(std::fs::read(&occupied).unwrap(), occupied_bytes);
        let calls = open_choice(&mut app, Some(opened.clone()));
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "open");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(app.session.path.as_ref(), Some(&opened));
        assert_eq!(
            app.session.project(),
            &persistence::load_project(&opened).unwrap()
        );
        assert_eq!(std::fs::read(&opened).unwrap(), opened_bytes);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        // Keyboard Save must submit the valid focused measurement, and a rejected
        // draft must never overwrite it. The independent fixture has a 180-inch wall.
        // Use a separate active editor because the Open fixture has no walls.
        drop(app);
        let mut app = input_fixture();
        app.session.save_as(&path).unwrap();
        app.set_autosave_clock(Box::new(|| Duration::ZERO));
        let ctx = egui::Context::default();
        settle(&ctx, &mut app, size);
        click(&ctx, &mut app, size, "design.run_length");
        key(&ctx, &mut app, size, Key::A, command(false));
        frame(&ctx, &mut app, vec![egui::Event::Text("144".into())], size);
        key(&ctx, &mut app, size, Key::S, command(false));
        assert_eq!(
            persistence::load_project(&path).unwrap().rooms[0].runs[0].length,
            sawdraft::measure::Length::whole(144)
        );
        let accepted = std::fs::read(&path).unwrap();
        edit(&ctx, &mut app, size, "design.run_length", "1/0");
        key(&ctx, &mut app, size, Key::S, command(false));
        assert_eq!(std::fs::read(&path).unwrap(), accepted);
        assert_eq!(
            app.session.project().rooms[0].runs[0].length,
            sawdraft::measure::Length::whole(144)
        );
        // Actual rescue button uses the same chooser, including Cancel and retry.
        app.set_autosave_writer(Box::new(|_, _| {
            Err("injected chooser rescue failure".into())
        }));
        let tick = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let now = tick.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        rename(&mut app.session, "Rescue latest accepted project");
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !app.widget_rects.contains_key("autosave.save_copy") {
            tick.fetch_add(1000, Ordering::SeqCst);
            settle(&ctx, &mut app, size);
            assert!(
                std::time::Instant::now() < deadline,
                "rescue actions missing after write failure"
            );
            std::thread::yield_now();
        }
        // Clear rejected input before intentional copy; accepted work stays intact.
        edit(&ctx, &mut app, size, "design.run_length", "144");
        let calls = save_choice(&mut app, None);
        click(&ctx, &mut app, size, "autosave.save_copy");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), accepted);
        let rescue = dir.file("rescue.cabinet.json");
        let calls = save_choice(&mut app, Some(rescue.clone()));
        click(&ctx, &mut app, size, "autosave.save_copy");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(app.session.path.as_ref(), Some(&rescue));
        assert_eq!(
            persistence::load_project(&rescue).unwrap(),
            *app.session.project()
        );
        assert_eq!(std::fs::read(&path).unwrap(), accepted);
        peer.quit();
    }
}
fn input_fixture() -> DesignerApp {
    input::fixture()
}
#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}
