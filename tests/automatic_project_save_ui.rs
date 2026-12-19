#![cfg(feature = "gui")]
//! Expected testable native boundary:
//! DesignerApp::set_autosave_clock(Box<dyn Fn() -> Duration + Send + Sync>)
//! DesignerApp::set_autosave_writer(Box<dyn Fn(&Project, &Path) -> Result<(), String> + Send + Sync>)
//! Both replace dependencies of the actual GUI-used scheduler/worker, not a second
//! save path. The clock returns monotonic elapsed time from scheduler creation.
//! Writer execution must be off the foreground thread. Keep the existing atomic
//! persistence writer as the default. Expose retry/save-copy button receipts as
//! `autosave.retry` and `autosave.save_copy`, like existing widget_rects controls.
#[path = "support/performance_house.rs"]
mod performance_house;
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod ui_harness;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{persistence, ui::DesignerApp};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use support::{Scratch, rename};

fn frame(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) -> (String, Duration) {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(shape: &egui::Shape, text: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                text.push_str(t.galley.text());
                text.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect(s, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    (
        text,
        output.viewport_output[&egui::ViewportId::ROOT].repaint_delay,
    )
}
fn until(
    ctx: &egui::Context,
    app: &mut DesignerApp,
    size: Vec2,
    clock: &AtomicU64,
    predicate: impl Fn(&str) -> bool,
) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        clock.fetch_add(1000, Ordering::SeqCst);
        let (text, _) = frame(ctx, app, size);
        if predicate(&text) {
            return text;
        }
        assert!(
            Instant::now() < deadline,
            "GUI did not reach expected save state: {text}"
        );
        std::thread::yield_now();
    }
}
fn saved(text: &str) -> bool {
    text.lines().any(|line| line.trim() == "Saved")
}

// Keep every interaction at the size under test; the shared bookcase click/edit
// helpers deliberately use a fixed 1600x1000 viewport.
fn click(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, key: &str) {
    for _ in 0..3 {
        frame(ctx, app, size);
    }
    if key.starts_with("cabinet.") {
        for _ in 0..20 {
            let target = app.widget_rects[key];
            let Some(viewport) = app.widget_rects.get("details.viewport").copied() else {
                break;
            };
            if viewport.contains(target.center()) {
                break;
            }
            ui_harness::frame(
                ctx,
                app,
                vec![
                    Event::PointerMoved(viewport.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y > viewport.bottom() {
                                -160.
                            } else {
                                160.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
                size,
            );
            for _ in 0..6 {
                frame(ctx, app, size);
            }
        }
    }
    let rect = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("Missing {key}; {:?}", app.widget_rects.keys()));
    assert!(Rect::from_min_size(Pos2::ZERO, size).contains(rect.center()));
    if key.starts_with("cabinet.")
        && let Some(viewport) = app.widget_rects.get("details.viewport")
    {
        assert!(
            viewport.contains(rect.center()),
            "{key} clipped at {size:?}: {rect:?}, {viewport:?}"
        );
    }
    for pressed in [true, false] {
        ui_harness::frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(rect.center()),
                Event::PointerButton {
                    pos: rect.center(),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            size,
        );
    }
    frame(ctx, app, size);
}

fn edit(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2, key: &str, value: &str) {
    click(ctx, app, size, key);
    ui_harness::frame(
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
            Event::Text(value.into()),
            Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
        size,
    );
    frame(ctx, app, size);
}

#[test]
fn idle_native_frames_save_primary_and_delayed_storage_keeps_large_house_interactive() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let dir = Scratch::new();
        let path = dir.file("house.json");
        let mut app = DesignerApp::new(performance_house::house(), None);
        app.session.save_as(&path).unwrap();
        let original = persistence::load_project(&path).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let (started, start) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let gate = Mutex::new(gate);
        app.set_autosave_writer(Box::new(move |project, path| {
            if count.fetch_add(1, Ordering::SeqCst) == 0 {
                started.send(()).unwrap();
                gate.lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10))
                    .map_err(|_| {
                        "storage was incorrectly awaited on foreground thread".to_owned()
                    })?;
            }
            persistence::save_project(project, path)
        }));
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut app, size);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        rename(&mut app.session, "Captured GUI A");
        clock.store(999, Ordering::SeqCst);
        let (text, repaint) = frame(&ctx, &mut app, size);
        assert!(!saved(&text), "pending work must not display Saved");
        assert!(
            repaint <= Duration::from_secs(1),
            "idle native UI must request another save check"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        clock.store(1000, Ordering::SeqCst);
        frame(&ctx, &mut app, size);
        start.recv_timeout(Duration::from_secs(10)).unwrap();
        let (text, _) = frame(&ctx, &mut app, size);
        assert!(
            text.contains("Saving"),
            "in-flight status must be visible: {text}"
        );
        assert_eq!(persistence::load_project(&path).unwrap(), original);
        // Selection and editing remain usable while the storage worker is blocked.
        click(&ctx, &mut app, size, "undo");
        assert_eq!(app.session.project().name, original.name);
        click(&ctx, &mut app, size, "redo");
        rename(&mut app.session, "Accepted GUI B during write");
        let latest = app.session.project().clone();
        clock.store(2000, Ordering::SeqCst);
        frame(&ctx, &mut app, size);
        assert_eq!(calls.load(Ordering::SeqCst), 1, "no overlapping writer");
        release.send(()).unwrap();
        // Completion may be picked up on this or the next one-second check.
        clock.store(3000, Ordering::SeqCst);
        until(&ctx, &mut app, size, &clock, saved);
        assert_eq!(persistence::load_project(&path).unwrap(), latest);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert!(app.session.can_undo());
        for _ in 0..3 {
            clock.fetch_add(1000, Ordering::SeqCst);
            frame(&ctx, &mut app, size);
        }
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "idle frames/selection must not write"
        );
    }
}

#[test]
fn native_failure_actions_survive_unrelated_status_and_retry_or_save_copy() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let dir = Scratch::new();
        let path = dir.file("project.json");
        let mut app = DesignerApp::new(sawdraft::defaults::demo_project(), None);
        app.session.save_as(&path).unwrap();
        let original = std::fs::read(&path).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut app, size);
        }
        std::fs::create_dir(dir.file("project.json.bak1")).unwrap();
        rename(&mut app.session, "Keep after failed save");
        clock.store(1000, Ordering::SeqCst);
        let text = until(&ctx, &mut app, size, &clock, |t| {
            t.contains("Couldn't save")
        });
        assert!(text.contains("Try again"), "{text}");
        assert!(text.contains("Save a copy"), "{text}");
        assert!(!saved(&text));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(app.session.dirty);
        // Use a real unrelated action that changes the ordinary application status.
        click(&ctx, &mut app, size, "undo");
        click(&ctx, &mut app, size, "redo");
        clock.fetch_add(1000, Ordering::SeqCst);
        let (text, _) = frame(&ctx, &mut app, size);
        assert!(
            text.contains("Couldn't save") && text.contains("Try again"),
            "{text}"
        );
        std::fs::remove_dir(dir.file("project.json.bak1")).unwrap();
        click(&ctx, &mut app, size, "autosave.retry");
        until(&ctx, &mut app, size, &clock, saved);
        assert_eq!(
            persistence::load_project(&path).unwrap(),
            *app.session.project()
        );
        // A second failure is rescued using the existing completed native chooser seam.
        std::fs::remove_file(dir.file("project.json.bak1")).unwrap();
        std::fs::create_dir(dir.file("project.json.bak1")).unwrap();
        rename(&mut app.session, "Rescued GUI latest");
        clock.fetch_add(1000, Ordering::SeqCst);
        until(&ctx, &mut app, size, &clock, |t| {
            t.contains("Couldn't save")
        });
        let before_rescue = std::fs::read(&path).unwrap();
        // The copy action must be present and actionable; chooser completion uses
        // queue_save_as_choice to avoid opening an OS chooser in a headless test.
        assert!(app.widget_rects.contains_key("autosave.save_copy"));
        let copy = dir.file("rescued.json");
        app.queue_save_as_choice(Some(copy.clone()));
        until(&ctx, &mut app, size, &clock, saved);
        assert_eq!(app.session.path.as_ref(), Some(&copy));
        assert_eq!(
            persistence::load_project(&copy).unwrap(),
            *app.session.project()
        );
        assert_eq!(std::fs::read(&path).unwrap(), before_rescue);
    }
}

#[test]
fn editor_drafts_and_selection_do_not_write_but_other_accepted_changes_still_save() {
    for size in [Vec2::new(1600., 1000.), Vec2::new(1000., 700.)] {
        let dir = Scratch::new();
        let mut app = ui_harness::fixture();
        let path = dir.file("drafts.json");
        app.session.save_as(&path).unwrap();
        let accepted = app.session.project().clone();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let writes = Arc::new(AtomicUsize::new(0));
        let calls = writes.clone();
        app.set_autosave_writer(Box::new(move |project, path| {
            calls.fetch_add(1, Ordering::SeqCst);
            persistence::save_project(project, path)
        }));
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut app, size);
        }
        click(&ctx, &mut app, size, "drawing.base");
        assert_eq!(app.cabinet_id.as_deref(), Some("base"));
        assert_eq!(app.session.project(), &accepted, "selection is not an edit");
        click(&ctx, &mut app, size, "cabinet.inspect");
        assert_eq!(
            app.session.project(),
            &accepted,
            "opening details is not an edit"
        );
        edit(&ctx, &mut app, size, "cabinet.width", "1/0");
        assert!(app.widget_rects.contains_key("error.cabinet.width"));
        assert_eq!(
            app.session.project(),
            &accepted,
            "invalid measurement is only a draft"
        );
        for tick in [1000, 2000, 3000] {
            clock.store(tick, Ordering::SeqCst);
            frame(&ctx, &mut app, size);
        }
        assert_eq!(
            writes.load(Ordering::SeqCst),
            0,
            "editor/selection/invalid input must not save"
        );
        assert_eq!(persistence::load_project(&path).unwrap(), accepted);
        rename(
            &mut app.session,
            "Accepted independently of invalid width draft",
        );
        let expected = app.session.project().clone();
        until(&ctx, &mut app, size, &clock, |_| {
            persistence::load_project(&path).is_ok_and(|p| p == expected)
        });
        assert_eq!(writes.load(Ordering::SeqCst), 1);
        assert_eq!(
            persistence::load_project(&path)
                .unwrap()
                .cabinet("base")
                .unwrap()
                .2
                .width,
            sawdraft::measure::Length::whole(36)
        );
    }
}
