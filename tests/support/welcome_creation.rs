//! Actual-input harness for #17. Widget keys are instrumentation, as in welcome_open.
//! Native chooser visuals still require inspection at both documented sizes.
#![allow(dead_code)]
#[path = "file_ownership.rs"]
pub mod ownership;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
pub use ownership::Scratch;
use sawdraft::{application::Session, persistence, ui::DesktopApp};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

// Each size and case has its own process, home, platform directories and prefs.
// No process-global environment mutation in the parallel test runner.
pub fn isolated(name: &str) -> bool {
    if std::env::var("SAWDRAFT_NEW_CASE").as_deref() == Ok(name) {
        return false;
    }
    for width in [1000, 1600] {
        let root = Scratch::new();
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", name, "--nocapture"])
            .env("SAWDRAFT_NEW_CASE", name)
            .env("SAWDRAFT_NEW_WIDTH", width.to_string())
            .current_dir(&root.0);
        for key in [
            "HOME",
            "USERPROFILE",
            "XDG_CONFIG_HOME",
            "XDG_STATE_HOME",
            "XDG_DATA_HOME",
            "APPDATA",
            "LOCALAPPDATA",
        ] {
            let path = root.file(key);
            std::fs::create_dir_all(&path).unwrap();
            cmd.env(key, path);
        }
        // Linux's configured Documents directory deliberately differs from HOME/Documents.
        // This catches a hardcoded home-directory convention.
        let documents = if cfg!(target_os = "linux") {
            root.file("Configured Documents")
        } else {
            root.file("HOME/Documents")
        };
        std::fs::create_dir_all(&documents).unwrap();
        let xdg = format!("XDG_DOCUMENTS_DIR=\"{}\"\n", documents.display());
        std::fs::write(root.file("XDG_CONFIG_HOME/user-dirs.dirs"), xdg).unwrap();
        cmd.env("SAWDRAFT_TEST_DOCUMENTS", &documents);
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "isolated {width}px case failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    true
}
pub fn size() -> Vec2 {
    if std::env::var("SAWDRAFT_NEW_WIDTH").as_deref() == Ok("1000") {
        Vec2::new(1000., 700.)
    } else {
        Vec2::new(1600., 1000.)
    }
}
pub fn default_folder() -> PathBuf {
    PathBuf::from(std::env::var_os("SAWDRAFT_TEST_DOCUMENTS").unwrap()).join("SawDraft Projects")
}
pub fn frame(ctx: &egui::Context, app: &mut DesktopApp, events: Vec<Event>) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size())),
            events,
            time: Some(0.),
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(s: &egui::Shape, text: &mut String) {
        match s {
            egui::Shape::Text(t) => {
                text.push_str(t.galley.text());
                text.push('\n');
            }
            egui::Shape::Vec(v) => {
                for s in v {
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
    text
}
pub fn settle(ctx: &egui::Context, app: &mut DesktopApp) -> String {
    let mut text = String::new();
    for _ in 0..4 {
        text = frame(ctx, app, vec![]);
    }
    text
}
pub fn click(ctx: &egui::Context, app: &mut DesktopApp, key: &str) -> String {
    settle(ctx, app);
    let rect = *app
        .widget_rects
        .get(key)
        .unwrap_or_else(|| panic!("missing usable {key}: {:?}", app.widget_rects.keys()));
    assert!(
        Rect::from_min_size(Pos2::ZERO, size()).contains_rect(rect),
        "{key} clipped at {:?}",
        size()
    );
    for pressed in [true, false] {
        frame(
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
        );
    }
    settle(ctx, app)
}
pub fn edit(ctx: &egui::Context, app: &mut DesktopApp, key: &str, value: &str) {
    click(ctx, app, key);
    let command = Modifiers {
        command: true,
        ctrl: !cfg!(target_os = "macos"),
        mac_cmd: cfg!(target_os = "macos"),
        ..Default::default()
    };
    frame(
        ctx,
        app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: command,
            },
            Event::Key {
                key: Key::Backspace,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text(value.into()),
        ],
    );
    // Commit focus without submitting the form implicitly.
    frame(
        ctx,
        app,
        vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    settle(ctx, app);
}
pub fn begin(ctx: &egui::Context, app: &mut DesktopApp) -> String {
    let text = click(ctx, app, "welcome.new");
    assert!(
        app.editor().is_none(),
        "New must ask for a name and folder before editor activation"
    );
    for key in ["new.name", "new.folder", "new.create", "new.cancel"] {
        let rect = app
            .widget_rects
            .get(key)
            .unwrap_or_else(|| panic!("missing form control {key}"));
        assert!(
            Rect::from_min_size(Pos2::ZERO, size()).contains_rect(*rect),
            "{key} clipped"
        );
    }
    text
}
pub fn fill(ctx: &egui::Context, app: &mut DesktopApp, name: &str, folder: &Path) {
    edit(ctx, app, "new.name", name);
    edit(ctx, app, "new.folder", folder.to_str().unwrap());
}
pub fn created(app: &DesktopApp, name: &str, path: &Path) {
    let session = &app
        .editor()
        .expect("successful creation must enter designer")
        .session;
    assert_eq!(session.project().name, name);
    assert_eq!(
        session.path.as_ref().unwrap().canonicalize().unwrap(),
        path.canonicalize().unwrap()
    );
    assert!(!session.dirty);
    let project = persistence::load_project(path).unwrap();
    assert_eq!(project.name, name);
    assert_eq!(project.rooms.len(), 1);
    assert!(project.rooms[0].runs.is_empty());
    assert!(project.progress.is_empty());
    assert!(project.build_history.is_empty());
    assert!(!persistence::recovery_path(path).exists());
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(json["format"], "cabinet-designer");
    for private in [
        "preferences",
        "recent_projects",
        "last_project_folder",
        "ownership",
    ] {
        assert!(
            json.get(private).is_none(),
            "app preferences leaked into project JSON"
        );
    }
    assert!(
        Session::open_owned(path).is_err(),
        "created editor must already own its destination"
    );
}
pub fn create(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    name: &str,
    folder: &Path,
    filename: &str,
) -> PathBuf {
    begin(ctx, app);
    fill(ctx, app, name, folder);
    click(ctx, app, "new.create");
    let path = folder.join(filename);
    created(app, name, &path);
    path
}
pub fn reload(path: &Path, name: &str) {
    let bytes = std::fs::read(path).unwrap();
    let session = Session::open_owned(path).unwrap();
    assert_eq!(session.project().name, name);
    assert_eq!(session.project().rooms.len(), 1);
    assert!(session.project().rooms[0].runs.is_empty());
    drop(session);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
pub fn welcome(ctx: &egui::Context, app: &mut DesktopApp) {
    settle(ctx, app);
    assert!(app.editor().is_none());
    assert!(!app.report_work_pending());
    assert!(app.widget_rects.contains_key("welcome.new"));
    assert!(app.widget_rects.contains_key("welcome.open"));
    assert!(
        !app.widget_rects.contains_key("new.create"),
        "cancel must dismiss creation form"
    );
}
pub fn suggestion_after_restart(folder: &Path) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "folder_suggestion_worker",
            "--ignored",
            "--nocapture",
        ])
        .env("SAWDRAFT_EXPECT_FOLDER", folder)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "restart suggestion failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
pub fn suggestion_worker() {
    let Some(folder) = std::env::var_os("SAWDRAFT_EXPECT_FOLDER") else {
        return;
    };
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    let text = begin(&ctx, &mut app);
    assert!(
        text.contains(Path::new(&folder).to_str().unwrap()),
        "successful folder must survive process restart: {text}"
    );
    click(&ctx, &mut app, "new.cancel");
    welcome(&ctx, &mut app);
}
