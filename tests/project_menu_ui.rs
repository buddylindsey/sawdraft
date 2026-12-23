#![cfg(feature = "gui")]
//! Headless actual-input checks; native visual inspection at both sizes remains
//! required during implementation, including open menus and failure actions.
#[path = "support/project_menu.rs"]
#[allow(dead_code)]
mod input;
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
use eframe::egui;
use input::*;
use sawdraft::{defaults, persistence, ui::DesignerApp};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use support::{Scratch, rename};

#[test]
fn single_project_menu_retains_settings_new_recent_and_draft_guards() {
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("original.cabinet.json");
        let other = dir.file("recent.cabinet.json");
        let mut app = input_fixture();
        app.session.save_as(&other).unwrap();
        let recent = app.session.project().clone();
        let recent_bytes = std::fs::read(&other).unwrap();
        app.enable_recent_projects(dir.file("preferences/recent.json"));
        app.session.save_as(&path).unwrap();
        let original_bytes = std::fs::read(&path).unwrap();
        let ctx = egui::Context::default();
        settle(&ctx, &mut app, size);
        let original = app.session.project().clone();
        // Settings is a single, repeatable route and opening it is not an edit.
        for _ in 0..2 {
            click(&ctx, &mut app, size, "file.menu");
            click(&ctx, &mut app, size, "settings.project");
            assert!(app.widget_rects.contains_key("setup.close"));
            click(&ctx, &mut app, size, "setup.close");
            assert_eq!(app.session.project(), &original);
        }
        // A rejected field is protected even when the accepted project is clean.
        edit(&ctx, &mut app, size, "design.run_length", "1/0");
        assert_eq!(app.session.project(), &original);
        for action in ["new", "file.recent.0", "new", "file.recent.0"] {
            click(&ctx, &mut app, size, "file.menu");
            click(&ctx, &mut app, size, action);
            if action == "new" {
                assert!(app.widget_rects.contains_key("unsaved.cancel"));
                click(&ctx, &mut app, size, "unsaved.save");
                assert_eq!(app.session.project(), &original, "invalid draft blocks New");
                assert!(app.widget_rects.contains_key("unsaved.cancel"));
                click(&ctx, &mut app, size, "unsaved.cancel");
            } else {
                assert!(app.widget_rects.contains_key("transition.fix_input"));
                assert!(!app.widget_rects.contains_key("unsaved.cancel"));
                assert_eq!(
                    app.session.project(),
                    &original,
                    "invalid draft blocks Open"
                );
                click(&ctx, &mut app, size, "transition.cancel");
            }
            assert_eq!(app.session.path.as_ref(), Some(&path));
            assert_eq!(std::fs::read(&path).unwrap(), original_bytes);
            assert_eq!(std::fs::read(&other).unwrap(), recent_bytes);
        }
        edit(&ctx, &mut app, size, "design.run_length", "180");
        // Dirty accepted work uses the same guard; discard then performs real New.
        rename(&mut app.session, "Discard only by explicit choice");
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "new");
        click(&ctx, &mut app, size, "unsaved.discard");
        assert!(app.session.path.is_none());
        assert!(app.session.project().rooms[0].runs.is_empty());
        click(&ctx, &mut app, size, "file.menu");
        click(&ctx, &mut app, size, "file.recent.0");
        assert_eq!(app.session.project(), &recent);
        assert_eq!(app.session.path.as_ref(), Some(&other));
        assert_eq!(std::fs::read(&path).unwrap(), original_bytes);
        single_menu(&ctx, &mut app, size);
    }
}

fn input_fixture() -> DesignerApp {
    // Existing fixture has independently specified wall/cabinet measurements and
    // a unique recovery location. Never read the real user's recovery/history.
    let mut app = input::fixture();
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    app
}
fn until(
    ctx: &egui::Context,
    app: &mut DesignerApp,
    size: egui::Vec2,
    clock: &AtomicU64,
    expected: &str,
) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        clock.fetch_add(1000, Ordering::SeqCst);
        let text = settle(ctx, app, size);
        if text.lines().any(|line| line.trim() == expected) {
            return text;
        }
        assert!(Instant::now() < deadline, "missing {expected}: {text}");
        std::thread::yield_now();
    }
}
#[test]
fn menu_cleanup_keeps_autosave_failure_retry_and_copy_accessible() {
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("primary.json");
        let copy = dir.file("rescued.json");
        let mut app = DesignerApp::new(defaults::demo_project(), Some(path.clone()));
        app.session.save_as(&path).unwrap();
        let original = std::fs::read(&path).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let fail = Arc::new(AtomicBool::new(true));
        let failing = fail.clone();
        app.set_autosave_writer(Box::new(move |project, path| {
            if failing.load(Ordering::SeqCst) {
                Err("injected storage failure".into())
            } else {
                persistence::save_project(project, path)
            }
        }));
        let ctx = egui::Context::default();
        settle(&ctx, &mut app, size);
        rename(&mut app.session, "Accepted but not yet written");
        let text = until(&ctx, &mut app, size, &clock, "Couldn't save");
        assert!(text.contains("Try again") && text.contains("Save a copy"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(app.session.dirty);
        fail.store(false, Ordering::SeqCst);
        click(&ctx, &mut app, size, "autosave.retry");
        until(&ctx, &mut app, size, &clock, "Saved");
        assert_eq!(
            persistence::load_project(&path).unwrap(),
            *app.session.project()
        );
        fail.store(true, Ordering::SeqCst);
        rename(&mut app.session, "Latest rescued design");
        until(&ctx, &mut app, size, &clock, "Couldn't save");
        let saved_bytes = std::fs::read(&path).unwrap();
        // Existing completed chooser seam verifies copy activation/preservation;
        // project_menu_choices separately exercises the actual chooser buttons.
        app.queue_save_as_choice(None);
        settle(&ctx, &mut app, size);
        assert!(app.widget_rects.contains_key("autosave.save_copy"));
        app.queue_save_as_choice(Some(copy.clone()));
        until(&ctx, &mut app, size, &clock, "Saved");
        assert_eq!(app.session.path.as_ref(), Some(&copy));
        assert_eq!(
            persistence::load_project(&copy).unwrap(),
            *app.session.project()
        );
        assert_eq!(std::fs::read(&path).unwrap(), saved_bytes);
        single_menu(&ctx, &mut app, size);
    }
}
