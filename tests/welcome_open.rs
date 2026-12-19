#![cfg(feature = "gui")]
//! Expected GUI seam: ui::DesktopApp::new() is the normal-launch shell used by
//! main, with editor() -> Option<&DesignerApp>, show(&egui::Context), public
//! widget_rects/activated_controls like DesignerApp, and report_work_pending().
//! set_open_picker(Box<dyn FnMut() -> Option<PathBuf>>) replaces ONLY the native
//! chooser dependency. The real `welcome.open` button must invoke it and consume
//! its result through the same ownership/loading boundary as production Open.
//! The shell must not construct a Session while editor() is None. Keep explicit
//! DesignerApp::new(project, path) tooling and guarded editor transitions intact.
//! These headless actual-input checks do not replace native visual inspection of
//! welcome/Open at 1000x700 and 1600x1000 during implementation verification.

#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    application::Session,
    defaults,
    measure::Length,
    model::{Cabinet, CabinetKind, Project, Run, RunKind},
    persistence,
    ui::DesktopApp,
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use support::{Peer, Scratch, blocked, ok};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

// Environment isolation belongs in child processes: never mutate HOME/XDG in a
// parallel Rust test process. Each command still runs exactly one acceptance test.
fn isolated(name: &str) -> bool {
    if std::env::var("SAWDRAFT_WELCOME_CASE").as_deref() == Ok(name) {
        return false;
    }
    let dir = Scratch::new();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", name, "--nocapture"])
        .env("SAWDRAFT_WELCOME_CASE", name)
        .current_dir(&dir.0);
    for key in [
        "HOME",
        "USERPROFILE",
        "XDG_STATE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        let path = dir.file(key);
        std::fs::create_dir_all(&path).unwrap();
        command.env(key, path);
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "isolated case failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    true
}

fn frame(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    size: Vec2,
    events: Vec<Event>,
    time: f64,
) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            time: Some(time),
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
                for shape in shapes {
                    collect(shape, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}

fn settle(ctx: &egui::Context, app: &mut DesktopApp, size: Vec2) -> String {
    let mut text = String::new();
    for _ in 0..4 {
        text = frame(ctx, app, size, vec![], 0.);
    }
    text
}

fn click(ctx: &egui::Context, app: &mut DesktopApp, size: Vec2, key: &str) -> String {
    settle(ctx, app, size);
    let rect = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("missing usable {key}: {:?}", app.widget_rects.keys()));
    assert!(
        Rect::from_min_size(Pos2::ZERO, size).contains_rect(rect),
        "{key} clipped at {size:?}"
    );
    let mut receipt = false;
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            size,
            vec![
                Event::PointerMoved(rect.center()),
                Event::PointerButton {
                    pos: rect.center(),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            0.,
        );
        receipt |= app.activated_controls.contains(key);
    }
    assert!(receipt, "actual pointer input did not activate {key}");
    settle(ctx, app, size)
}

fn choose(ctx: &egui::Context, app: &mut DesktopApp, size: Vec2, path: Option<PathBuf>) -> String {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut choice = Some(path);
    app.set_open_picker(Box::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        choice.take().expect("one picker invocation per Open click")
    }));
    settle(ctx, app, size);
    assert_eq!(calls.load(Ordering::SeqCst), 0, "picker must wait for Open");
    let text = click(ctx, app, size, "welcome.open");
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "Open must invoke its native picker dependency"
    );
    text
}

fn welcome(app: &DesktopApp) {
    assert!(
        app.editor().is_none(),
        "welcome must have no active Session"
    );
    assert!(
        !app.report_work_pending(),
        "welcome must not schedule reports"
    );
    assert!(app.widget_rects.contains_key("welcome.open"));
    for key in app.widget_rects.keys() {
        assert!(
            ![
                "destination.",
                "drawing.",
                "cabinet.",
                "design.",
                "room.",
                "wall.",
                "insert."
            ]
            .iter()
            .any(|prefix| key.starts_with(prefix)),
            "editor action on welcome: {key}"
        );
        assert!(
            !matches!(key.as_str(), "save" | "file.new" | "welcome.new")
                && !key.starts_with("file.recent."),
            "deferred or document-only control on welcome: {key}"
        );
    }
}

fn kitchen(path: &Path) -> Project {
    let mut project = defaults::legacy_project();
    project.name = "Kitchen renovation".into();
    project.rooms[0].name = "Kitchen".into();
    let mut run = Run::new("North wall", RunKind::Wall);
    run.id = "kitchen-north".into();
    run.length = Length::whole(120);
    run.fitting_allowance = Length::ZERO;
    let mut base = Cabinet::preset(CabinetKind::Base, "Kitchen base");
    base.id = "kitchen-base".into();
    base.width = Length::whole(36);
    base.height = Length::whole(35);
    base.depth = Length::whole(24);
    base.offset = Length::whole(12);
    run.cabinets = vec![base];
    project.rooms[0].runs = vec![run];
    // Persist the canonical accepted fixture, then deliberately change whitespace
    // so an otherwise equivalent rewrite on Open is detectable byte-for-byte.
    let mut seed = Session::new(project);
    seed.save_as(path).unwrap();
    let expected = seed.project().clone();
    drop(seed);
    let compact = serde_json::to_string(&expected).unwrap();
    std::fs::write(path, format!(" \n{compact}\n\n")).unwrap();
    expected
}

fn assert_kitchen(app: &DesktopApp, expected: &Project, path: &Path) {
    let editor = app.editor().expect("successful Open must enter an editor");
    assert_eq!(editor.session.project(), expected);
    assert_eq!(
        editor
            .session
            .path
            .as_ref()
            .unwrap()
            .canonicalize()
            .unwrap(),
        path.canonicalize().unwrap()
    );
    assert!(!editor.session.dirty, "Open alone is not an edit");
    assert_eq!(editor.session.project().rooms[0].name, "Kitchen");
    let (_, run, base) = editor.session.project().cabinet("kitchen-base").unwrap();
    assert_eq!(run.length, Length::whole(120));
    assert_eq!(
        (base.width, base.height, base.depth, base.offset),
        (
            Length::whole(36),
            Length::whole(35),
            Length::whole(24),
            Length::whole(12)
        )
    );
    assert!(!editor.session.design().parts.is_empty());
}

fn project_artifacts(root: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            project_artifacts(&path, found);
        } else {
            let name = path.file_name().unwrap().to_string_lossy();
            // Preferences are allowed; project, backup and recovery files are not.
            if name.contains(".cabinet.") || name.contains("recovery") || name.ends_with(".bak") {
                found.push(path);
            } else if let Ok(bytes) = std::fs::read(&path)
                && let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes)
                && json.get("format").and_then(|v| v.as_str()) == Some("cabinet-designer")
            {
                found.push(path);
            }
        }
    }
}

#[test]
fn normal_launch_and_idle_have_no_document_or_project_files() {
    if isolated("normal_launch_and_idle_have_no_document_or_project_files") {
        return;
    }
    for size in SIZES {
        let mut app = DesktopApp::new();
        assert!(
            app.editor().is_none(),
            "normal launch must not accept a placeholder Session"
        );
        let ctx = egui::Context::default();
        let text = settle(&ctx, &mut app, size);
        welcome(&app);
        assert!(text.to_lowercase().contains("open"));
        for time in [1., 2., 10., 60.] {
            frame(
                &ctx,
                &mut app,
                size,
                vec![Event::Key {
                    key: Key::Delete,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                time,
            );
            welcome(&app);
        }
        drop(app);
    }
    let mut artifacts = vec![];
    project_artifacts(&std::env::current_dir().unwrap(), &mut artifacts);
    assert!(
        artifacts.is_empty(),
        "idle launch created project/recovery artifacts: {artifacts:?}"
    );
}

#[test]
fn actual_welcome_open_loads_kitchen_without_rewrite_and_owns_it() {
    if isolated("actual_welcome_open_loads_kitchen_without_rewrite_and_owns_it") {
        return;
    }
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("Kitchen.cabinet.json");
        let expected = kitchen(&path);
        let bytes = std::fs::read(&path).unwrap();
        let mut app = DesktopApp::new();
        let ctx = egui::Context::default();
        choose(&ctx, &mut app, size, Some(path.clone()));
        assert_kitchen(&app, &expected, &path);
        let mut peer = Peer::new(&dir.0);
        blocked(
            peer.open(&path),
            "welcome Open must acquire ownership before exposing editor",
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "Open must not rewrite project bytes"
        );
        assert!(!persistence::recovery_path(&path).exists());
        assert!(!app.widget_rects.contains_key("welcome.open"));
        assert!(
            app.editor()
                .unwrap()
                .widget_rects
                .contains_key("design.add")
        );
        drop(app);
        ok(peer.open(&path));
        peer.quit();
    }
}

#[test]
fn cancelled_open_leaves_welcome_usable_for_repeated_open() {
    if isolated("cancelled_open_leaves_welcome_usable_for_repeated_open") {
        return;
    }
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("Kitchen.cabinet.json");
        let expected = kitchen(&path);
        let bytes = std::fs::read(&path).unwrap();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::new();
        for _ in 0..2 {
            let text = choose(&ctx, &mut app, size, None);
            welcome(&app);
            assert!(
                !text.to_lowercase().contains("could not open"),
                "Cancel is not a load error: {text}"
            );
            assert!(!app.widget_rects.contains_key("ownership.copy"));
        }
        choose(&ctx, &mut app, size, Some(path.clone()));
        assert_kitchen(&app, &expected, &path);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn missing_and_malformed_open_preserve_files_and_allow_retry() {
    if isolated("missing_and_malformed_open_preserve_files_and_allow_retry") {
        return;
    }
    for size in SIZES {
        for invalid in [None, Some("{broken JSON"), Some("{}")] {
            let dir = Scratch::new();
            let path = dir.file("Kitchen.cabinet.json");
            let expected = kitchen(&path);
            let good_bytes = std::fs::read(&path).unwrap();
            let bad = dir.file("bad.cabinet.json");
            if let Some(bytes) = invalid {
                std::fs::write(&bad, bytes).unwrap();
            }
            let ctx = egui::Context::default();
            let mut app = DesktopApp::new();
            let text = choose(&ctx, &mut app, size, Some(bad.clone()));
            welcome(&app);
            let lower = text.to_lowercase();
            assert!(
                [
                    "could not",
                    "couldn't",
                    "cannot",
                    "failed",
                    "error",
                    "invalid",
                    "not found",
                    "no such file"
                ]
                .iter()
                .any(|word| lower.contains(word)),
                "visible Open failure explanation required: {text}"
            );
            assert!(
                !app.widget_rects.contains_key("ownership.copy"),
                "invalid input is not an owned-file conflict"
            );
            if let Some(bytes) = invalid {
                assert_eq!(std::fs::read(&bad).unwrap(), bytes.as_bytes());
            } else {
                assert!(!bad.exists(), "failed Open must not create its input");
            }
            assert!(!persistence::recovery_path(&bad).exists());
            choose(&ctx, &mut app, size, Some(path.clone()));
            assert_kitchen(&app, &expected, &path);
            assert_eq!(std::fs::read(&path).unwrap(), good_bytes);
        }
    }
}

#[test]
fn owned_file_open_stays_on_welcome_and_cancel_retains_original_owner() {
    if isolated("owned_file_open_stays_on_welcome_and_cancel_retains_original_owner") {
        return;
    }
    for size in SIZES {
        let dir = Scratch::new();
        let path = dir.file("owned.cabinet.json");
        kitchen(&path);
        let bytes = std::fs::read(&path).unwrap();
        let other = dir.file("Kitchen.cabinet.json");
        let expected = kitchen(&other);
        let mut owner = Peer::new(&dir.0);
        ok(owner.open(&path));
        let ctx = egui::Context::default();
        let mut app = DesktopApp::new();
        let text = choose(&ctx, &mut app, size, Some(path.clone()));
        assert!(
            app.editor().is_none(),
            "failed ownership must not admit an editor"
        );
        assert!(
            text.to_lowercase().contains("already open"),
            "explain live ownership: {text}"
        );
        assert!(
            text.to_lowercase().contains("saved"),
            "copy must identify its saved snapshot: {text}"
        );
        assert!(
            app.widget_rects.contains_key("ownership.copy"),
            "preserve the separate-copy route"
        );
        click(&ctx, &mut app, size, "ownership.cancel");
        welcome(&app);
        let mut challenger = Peer::new(&dir.0);
        blocked(
            challenger.open(&path),
            "cancelling conflict must not release another instance's ownership",
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        choose(&ctx, &mut app, size, Some(other.clone()));
        assert_kitchen(&app, &expected, &other);
        blocked(
            challenger.open(&other),
            "retry must acquire its own editor ownership",
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        challenger.quit();
        owner.quit();
    }
}

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}
