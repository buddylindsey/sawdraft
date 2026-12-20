#![cfg(feature = "gui")]
//! GUI input and painted-label acceptance for issue #15. These checks complement
//! automatic_project_save_ui; a native audit at both sizes is still required.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod ui_harness;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{measure::Length, persistence, ui::DesignerApp};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use support::{Scratch, rename};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
const NAMES: [&str; 2] = [
    "Oak",
    "West wing kitchen and laundry cabinets for the whole family home",
];
struct Label {
    text: String,
    painted: String,
    rect: Rect,
    clip: Rect,
}
struct Screen {
    text: String,
    labels: Vec<Label>,
}
fn frame(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) -> Screen {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(shape: &egui::Shape, clip: Rect, labels: &mut Vec<Label>) {
        match shape {
            egui::Shape::Text(t) => labels.push(Label {
                text: t.galley.text().into(),
                painted: t
                    .galley
                    .rows
                    .iter()
                    .flat_map(|r| r.glyphs.iter().map(|g| g.chr))
                    .collect(),
                rect: t.galley.rect.translate(t.pos.to_vec2()),
                clip,
            }),
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect(s, clip, labels);
                }
            }
            _ => {}
        }
    }
    let mut labels = vec![];
    for shape in output.shapes {
        collect(&shape.shape, shape.clip_rect, &mut labels);
    }
    Screen {
        text: labels.iter().map(|l| format!("{}\n", l.text)).collect(),
        labels,
    }
}
fn saved(s: &Screen) -> bool {
    s.text.lines().any(|l| l.trim() == "Saved")
}
fn until(
    ctx: &egui::Context,
    app: &mut DesignerApp,
    size: Vec2,
    predicate: impl Fn(&Screen) -> bool,
) -> Screen {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let screen = frame(ctx, app, size);
        if predicate(&screen) {
            return screen;
        }
        assert!(
            Instant::now() < deadline,
            "GUI did not reach expected save state: {}",
            screen.text
        );
        std::thread::yield_now();
    }
}
fn header(s: &Screen, app: &DesignerApp, size: Vec2, state: &str) {
    let name = &app.session.project().name;
    let title = s
        .labels
        .iter()
        .find(|l| &l.text == name && l.rect.top() < 160.)
        .expect("active project name must be visible without a menu");
    let status = s
        .labels
        .iter()
        .find(|l| l.text == state && l.rect.top() < 160.)
        .unwrap_or_else(|| panic!("header must show {state}: {}", s.text));
    for label in [title, status] {
        assert!(
            label.clip.expand(1.).contains_rect(label.rect),
            "header label clipped: {} {:?}",
            label.text,
            label.rect
        );
        assert!(
            Rect::from_min_size(Pos2::ZERO, size).contains_rect(label.rect),
            "header outside window"
        );
        assert!(!label.painted.is_empty());
        for key in [
            "file.menu",
            "save",
            "save.menu",
            "undo",
            "redo",
            "destination.Design",
            "destination.Plans",
            "destination.Shopping",
        ] {
            if let Some(rect) = app.widget_rects.get(key) {
                assert!(
                    !rect.intersects(label.rect.shrink(1.)),
                    "header overlaps {key}: {}",
                    label.text
                );
            }
        }
    }
    assert!(
        !title.rect.intersects(status.rect),
        "name and save status overlap"
    );
    assert!(
        title
            .painted
            .starts_with(&name.chars().take(3).collect::<String>()),
        "project name must have readable painted glyphs"
    );
    assert_eq!(status.painted, state, "save status must not be truncated");
}
fn exclusion_failure(s: &Screen) -> Option<String> {
    // Equivalent wording is welcome; a generic validation error is insufficient.
    let visible = s.labels.iter().any(|l| {
        let t = l.painted.to_lowercase();
        (t.contains("input") || t.contains("draft") || t.contains("text") || t.contains("edit"))
            && (t.contains("not saved")
                || t.contains("not been saved")
                || t.contains("excluded from")
                || t.contains("isn't saved")
                || t.contains("won't be saved")
                || t.contains("unsaved")
                || (t.contains("not included") && t.contains("sav")))
            && l.clip.expand(1.).contains_rect(l.rect)
    });
    (!visible).then(|| format!("save status must explicitly identify unapplied input as excluded from the saved project: {}", s.text))
}
fn clock(app: &mut DesignerApp) -> Arc<AtomicU64> {
    let clock = Arc::new(AtomicU64::new(0));
    let now = clock.clone();
    app.set_autosave_clock(Box::new(move || {
        Duration::from_millis(now.load(Ordering::SeqCst))
    }));
    clock
}
fn settle(ctx: &egui::Context, app: &mut DesignerApp, size: Vec2) -> Screen {
    for _ in 0..3 {
        frame(ctx, app, size);
    }
    frame(ctx, app, size)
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

fn draft_case(commit_invalid: bool) {
    let mut failures = Vec::new();
    for size in SIZES {
        for name in NAMES {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            let mut app = ui_harness::fixture();
            rename(&mut app.session, name);
            app.session.save_as(&path).unwrap();
            let accepted = app.session.project().clone();
            let bytes = std::fs::read(&path).unwrap();
            let clock = clock(&mut app);
            let writes = Arc::new(AtomicUsize::new(0));
            let calls = writes.clone();
            app.set_autosave_writer(Box::new(move |p, path| {
                calls.fetch_add(1, Ordering::SeqCst);
                persistence::save_project(p, path)
            }));
            let ctx = egui::Context::default();
            let clean = settle(&ctx, &mut app, size);
            header(&clean, &app, size, "Saved");
            assert!(
                exclusion_failure(&clean).is_some(),
                "clean accepted state must not warn of excluded input"
            );
            click(&ctx, &mut app, size, "drawing.base");
            assert_eq!(app.cabinet_id.as_deref(), Some("base"));
            click(&ctx, &mut app, size, "cabinet.inspect");
            if commit_invalid {
                edit(&ctx, &mut app, size, "cabinet.width", "1/0");
                assert!(app.widget_rects.contains_key("error.cabinet.width"));
            } else {
                click(&ctx, &mut app, size, "cabinet.width");
                ui_harness::frame(
                    &ctx,
                    &mut app,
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
                        Event::Text("37 1/2".into()),
                    ],
                    size,
                );
            }
            let screen = settle(&ctx, &mut app, size);
            if !commit_invalid {
                assert!(
                    screen.text.contains("37 1/2"),
                    "unsubmitted text must remain in the field"
                );
            }
            for tick in [1000, 2000, 3000] {
                clock.store(tick, Ordering::SeqCst);
                frame(&ctx, &mut app, size);
            }
            assert_eq!(
                app.session.project(),
                &accepted,
                "draft must remain unaccepted"
            );
            assert_eq!(
                app.session.project().cabinet("base").unwrap().2.width,
                Length::whole(36)
            );
            assert_eq!(writes.load(Ordering::SeqCst), 0);
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            assert_eq!(persistence::load_project(&path).unwrap(), accepted);
            if let Some(failure) = exclusion_failure(&frame(&ctx, &mut app, size)) {
                failures.push(failure);
            }
            // Correcting and submitting the field must restore an unqualified
            // saved state, rather than leaving a permanent exclusion notice.
            edit(&ctx, &mut app, size, "cabinet.width", "38");
            assert_eq!(
                app.session.project().cabinet("base").unwrap().2.width,
                Length::whole(38)
            );
            header(&frame(&ctx, &mut app, size), &app, size, "Saving…");
            clock.store(4000, Ordering::SeqCst);
            let clean = until(&ctx, &mut app, size, saved);
            header(&clean, &app, size, "Saved");
            assert!(
                exclusion_failure(&clean).is_some(),
                "accepted corrected input must clear the exclusion notice"
            );
            assert_eq!(writes.load(Ordering::SeqCst), 1);
            assert_eq!(
                persistence::load_project(&path)
                    .unwrap()
                    .cabinet("base")
                    .unwrap()
                    .2
                    .width,
                Length::whole(38)
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn rejected_measurement_is_explicitly_excluded_from_saved_project() {
    draft_case(true);
}
#[test]
fn focused_unsubmitted_measurement_is_explicitly_excluded_from_saved_project() {
    draft_case(false);
}

#[test]
fn unwritten_primary_and_untitled_samples_never_claim_saved() {
    let mut failures = Vec::new();
    for size in SIZES {
        for demo in [false, true] {
            for bound in [false, true] {
                let dir = Scratch::new();
                let path = dir.file("never-written.json");
                assert!(!path.exists());
                let project = if demo {
                    sawdraft::defaults::demo_project()
                } else {
                    sawdraft::defaults::empty_project()
                };
                let mut app = DesignerApp::new(project, bound.then(|| path.clone()));
                let clock = clock(&mut app);
                let ctx = egui::Context::default();
                settle(&ctx, &mut app, size);
                for tick in [0, 999, 1000, 2000] {
                    clock.store(tick, Ordering::SeqCst);
                    let screen = frame(&ctx, &mut app, size);
                    if saved(&screen) {
                        if !bound || !path.is_file() {
                            failures.push(format!("unwritten primary must never claim Saved (demo={demo}, bound={bound}, size={size:?}, tick={tick}): {}", screen.text));
                        } else {
                            assert_eq!(
                                persistence::load_project(&path).unwrap(),
                                *app.session.project()
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn latest_state_and_failure_actions_remain_truthful_with_rejected_input() {
    let mut failures = Vec::new();
    for size in SIZES {
        for name in NAMES {
            let dir = Scratch::new();
            let path = dir.file("primary.json");
            let mut app = ui_harness::fixture();
            app.session.save_as(&path).unwrap();
            let initial = std::fs::read(&path).unwrap();
            let clock = clock(&mut app);
            let (started, start) = mpsc::channel();
            let (release, gate) = mpsc::channel();
            let gate = Mutex::new(gate);
            app.set_autosave_writer(Box::new(move |p, path| {
                started.send(p.clone()).unwrap();
                if gate
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10))
                    .map_err(|e| e.to_string())?
                {
                    persistence::save_project(p, path)
                } else {
                    Err("controlled write failure".into())
                }
            }));
            let ctx = egui::Context::default();
            settle(&ctx, &mut app, size);
            rename(&mut app.session, name);
            clock.store(999, Ordering::SeqCst);
            header(&frame(&ctx, &mut app, size), &app, size, "Saving…");
            assert!(
                start.try_recv().is_err(),
                "pending must wait for the one-second check"
            );
            clock.store(1000, Ordering::SeqCst);
            frame(&ctx, &mut app, size);
            let first = start.recv_timeout(Duration::from_secs(10)).unwrap();
            header(&frame(&ctx, &mut app, size), &app, size, "Saving…");
            click(&ctx, &mut app, size, "drawing.base");
            click(&ctx, &mut app, size, "cabinet.inspect");
            edit(&ctx, &mut app, size, "cabinet.width", "37 1/2");
            assert_eq!(
                app.session.project().cabinet("base").unwrap().2.width,
                "37 1/2".parse::<Length>().unwrap()
            );
            let latest = app.session.project().clone();
            assert_ne!(first, latest);
            assert_eq!(std::fs::read(&path).unwrap(), initial);
            release.send(true).unwrap();
            until(&ctx, &mut app, size, |_| {
                persistence::load_project(&path).is_ok_and(|p| p == first)
            });
            let screen = settle(&ctx, &mut app, size);
            header(&screen, &app, size, "Saving…");
            assert!(
                !saved(&screen),
                "older completion cannot acknowledge the latest accepted edit"
            );
            // Seeing bytes on disk precedes the worker's completion message.
            // Pump native frames and clock ticks until that completion is polled
            // and the scheduler dispatches the later snapshot.
            let deadline = Instant::now() + Duration::from_secs(10);
            let next = loop {
                clock.fetch_add(1000, Ordering::SeqCst);
                let screen = frame(&ctx, &mut app, size);
                assert!(!saved(&screen), "latest accepted state is still unwritten");
                if let Ok(project) = start.try_recv() {
                    break project;
                }
                assert!(
                    Instant::now() < deadline,
                    "latest pending snapshot must be dispatched"
                );
                std::thread::yield_now();
            };
            assert_eq!(next, latest);
            release.send(false).unwrap();
            let screen = until(&ctx, &mut app, size, |s| s.text.contains("Couldn't save"));
            header(&screen, &app, size, "Couldn't save");
            // A real rejected input produces an unrelated application status.
            edit(&ctx, &mut app, size, "cabinet.width", "1/0");
            assert!(app.widget_rects.contains_key("error.cabinet.width"));
            let screen = settle(&ctx, &mut app, size);
            header(&screen, &app, size, "Couldn't save");
            for key in ["autosave.retry", "autosave.save_copy"] {
                let rect = app
                    .widget_rects
                    .get(key)
                    .expect("failure actions must survive unrelated status");
                assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(*rect));
            }
            assert!(screen.text.contains("Try again") && screen.text.contains("Save a copy"));
            assert_eq!(persistence::load_project(&path).unwrap(), first);
            click(&ctx, &mut app, size, "autosave.retry");
            assert_eq!(start.recv_timeout(Duration::from_secs(10)).unwrap(), latest);
            header(&frame(&ctx, &mut app, size), &app, size, "Saving…");
            release.send(true).unwrap();
            let screen = until(&ctx, &mut app, size, saved);
            header(&screen, &app, size, "Saved");
            assert_eq!(persistence::load_project(&path).unwrap(), latest);
            assert_eq!(app.session.project(), &latest);
            assert!(
                app.widget_rects.contains_key("error.cabinet.width"),
                "autosaving cannot clear rejected input"
            );
            if let Some(failure) = exclusion_failure(&screen) {
                failures.push(failure);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
