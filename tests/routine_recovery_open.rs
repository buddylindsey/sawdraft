#![cfg(feature = "gui")]
//! Issue #32: normal desktop Open uses only the selected primary. These real
//! pointer-input checks complement (not replace) native inspection at both sizes.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    application::Session,
    defaults,
    measure::Length,
    model::{Cabinet, CabinetKind, Project, Run, RunKind},
    persistence,
    ui::{DesignerApp, DesktopApp},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use support::{Peer, Scratch, blocked, ok, rename};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];

fn isolated(name: &str) -> bool {
    if std::env::var("SAWDRAFT_RECOVERY_OPEN_CASE").as_deref() == Ok(name) {
        return false;
    }
    let dir = Scratch::new();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", name, "--nocapture"])
        .env("SAWDRAFT_RECOVERY_OPEN_CASE", name)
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

fn seed(path: &Path, width: i64) -> Project {
    let mut p = defaults::legacy_project();
    p.name = "Primary kitchen".into();
    let mut run = Run::new("North wall", RunKind::Wall);
    run.length = Length::whole(120);
    run.fitting_allowance = Length::ZERO;
    let mut cabinet = Cabinet::preset(CabinetKind::Base, "Base");
    cabinet.id = "base".into();
    cabinet.width = Length::whole(width);
    cabinet.height = Length::whole(35);
    cabinet.depth = Length::whole(24);
    run.cabinets = vec![cabinet];
    p.rooms[0].runs = vec![run];
    let mut s = Session::new(p);
    s.save_as(path).unwrap();
    let p = s.project().clone();
    drop(s);
    // Opening must preserve even noncanonical whitespace, not just parsed values.
    std::fs::write(
        path,
        format!(" \n{}\n\n", serde_json::to_string(&p).unwrap()),
    )
    .unwrap();
    p
}

fn sidecar(path: &Path, primary: &Project, kind: &str) -> PathBuf {
    let file = persistence::recovery_path(path);
    let mut copy = primary.clone();
    match kind {
        "matching" => (),
        "differing" => copy.rooms[0].runs[0].cabinets[0].width = Length::whole(42),
        "unrelated" => {
            copy.id = uuid::Uuid::new_v4().to_string();
            copy.name = "Unrelated project".into();
        }
        "corrupt" => {
            std::fs::write(&file, b"{broken recovery JSON").unwrap();
            return file;
        }
        _ => panic!("unknown fixture"),
    }
    persistence::save_recovery(&copy, path).unwrap();
    file
}

fn snapshot(paths: &[PathBuf]) -> Vec<(PathBuf, Vec<u8>)> {
    paths
        .iter()
        .map(|p| (p.clone(), std::fs::read(p).unwrap()))
        .collect()
}
fn unchanged(files: &[(PathBuf, Vec<u8>)]) {
    for (p, bytes) in files {
        assert_eq!(
            &std::fs::read(p).unwrap(),
            bytes,
            "Open changed {}",
            p.display()
        );
    }
}

// The shell exposes only an immutable editor; exercise active-editor Open through
// its existing public DesignerApp input seam, without a new production hook.
enum Surface {
    Welcome(Box<DesktopApp>),
    Editor(Box<DesignerApp>),
}
impl Surface {
    fn new(editor: bool, source: &Path) -> Self {
        if editor {
            let mut app = DesignerApp::new(
                persistence::load_project(source).unwrap(),
                Some(source.into()),
            );
            // Freeze timer saves; only the Open transition may flush this fixture.
            app.set_autosave_clock(Box::new(|| Duration::ZERO));
            Self::Editor(Box::new(app))
        } else {
            Self::Welcome(Box::new(DesktopApp::new()))
        }
    }
    fn editor(&self) -> Option<&DesignerApp> {
        match self {
            Self::Welcome(a) => a.editor(),
            Self::Editor(a) => Some(a),
        }
    }
    fn rects(&self) -> &BTreeMap<String, Rect> {
        match self {
            Self::Welcome(a) => a
                .editor()
                .map(|e| &e.widget_rects)
                .unwrap_or(&a.widget_rects),
            Self::Editor(a) => &a.widget_rects,
        }
    }
}
struct Input {
    ctx: egui::Context,
    size: Vec2,
    time: f64,
}
impl Input {
    fn new(size: Vec2) -> Self {
        Self {
            ctx: egui::Context::default(),
            size,
            time: 0.,
        }
    }
    fn frame(&mut self, app: &mut Surface, events: Vec<Event>) -> String {
        self.time += 0.001;
        let output = self.ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events,
                time: Some(self.time),
                ..Default::default()
            },
            |ctx| match app {
                Surface::Welcome(a) => a.show(ctx),
                Surface::Editor(a) => a.show(ctx),
            },
        );
        fn collect(s: &egui::Shape, out: &mut String) {
            match s {
                egui::Shape::Text(t) => {
                    out.push_str(t.galley.text());
                    out.push('\n');
                }
                egui::Shape::Vec(v) => {
                    for s in v {
                        collect(s, out);
                    }
                }
                _ => (),
            }
        }
        let mut text = String::new();
        for s in output.shapes {
            collect(&s.shape, &mut text);
        }
        text
    }
    fn settle(&mut self, app: &mut Surface) -> String {
        let mut text = String::new();
        for _ in 0..4 {
            text = self.frame(app, vec![]);
        }
        text
    }
    fn click(&mut self, app: &mut Surface, key: &str) -> String {
        self.settle(app);
        let rect = *app
            .rects()
            .get(key)
            .unwrap_or_else(|| panic!("missing {key}: {:?}", app.rects().keys()));
        assert!(
            Rect::from_min_size(Pos2::ZERO, self.size).contains_rect(rect),
            "{key} clipped at {:?}",
            self.size
        );
        for pressed in [true, false] {
            self.frame(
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
        self.settle(app)
    }
    fn open(&mut self, app: &mut Surface, path: &Path) -> String {
        let mut choice = Some(path.to_path_buf());
        let picker = Box::new(move || Some(choice.take().expect("Open chooser invoked twice")));
        match app {
            Surface::Welcome(a) => {
                assert!(a.editor().is_none());
                a.set_open_picker(picker);
                self.click(app, "welcome.open")
            }
            Surface::Editor(a) => {
                a.set_open_picker(picker);
                self.click(app, "file.menu");
                self.click(app, "open");
                let deadline = std::time::Instant::now() + Duration::from_secs(10);
                while app.editor().unwrap().pending_transition().is_some() {
                    self.frame(app, vec![]);
                    assert!(std::time::Instant::now() < deadline, "Open did not settle");
                    std::thread::yield_now();
                }
                self.settle(app)
            }
        }
    }
}
// Accumulate recovery regressions so every origin, size and failure fixture is
// exercised even on the baseline. Other safety failures remain immediate.
fn no_recovery(app: &Surface, text: &str, failures: &mut Vec<String>) {
    let controls: Vec<_> = app
        .rects()
        .keys()
        .filter(|k| k.starts_with("recovery."))
        .collect();
    if !controls.is_empty() {
        failures.push(format!(
            "normal Open must not offer recovery controls: {controls:?}"
        ));
    }
    let text = text.to_lowercase();
    for obsolete in [
        "open automatic copy",
        "use saved file",
        "decide later",
        "recovery could not be opened",
        "untitled work gets an automatic copy",
    ] {
        if text.contains(obsolete) {
            failures.push(format!("obsolete recovery instruction shown: {obsolete}"));
        }
    }
}
fn primary(app: &Surface, expected: &Project, path: &Path) {
    let s = &app
        .editor()
        .expect("successful primary Open enters editor")
        .session;
    assert_eq!(
        s.project(),
        expected,
        "Open must use the primary, not any recovery snapshot"
    );
    assert_eq!(
        s.project().cabinet("base").unwrap().2.width,
        Length::whole(36)
    );
    assert_eq!(
        s.path.as_ref().unwrap().canonicalize().unwrap(),
        path.canonicalize().unwrap()
    );
    assert!(!s.dirty, "opening is not an edit");
}

#[test]
fn differing_recovery_never_intercepts_welcome_or_editor_open() {
    if isolated("differing_recovery_never_intercepts_welcome_or_editor_open") {
        return;
    }
    let mut failures = vec![];
    for size in SIZES {
        for editor in [false, true] {
            let dir = Scratch::new();
            let source = dir.file("current.json");
            seed(&source, 30);
            let path = dir.file("kitchen.json");
            let expected = seed(&path, 36);
            let recovery = sidecar(&path, &expected, "differing");
            assert_eq!(
                persistence::load_project(&recovery)
                    .unwrap()
                    .cabinet("base")
                    .unwrap()
                    .2
                    .width,
                Length::whole(42)
            );
            let files = snapshot(&[source.clone(), path.clone(), recovery]);
            let mut app = Surface::new(editor, &source);
            let mut input = Input::new(size);
            let text = input.open(&mut app, &path);
            primary(&app, &expected, &path);
            unchanged(&files);
            no_recovery(&app, &text, &mut failures);
            let mut peer = Peer::new(&dir.0);
            blocked(peer.open(&path), "normal primary Open must own its file");
            ok(peer.open(&source));
            drop(app);
            ok(peer.open(&path));
            peer.quit();
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn repeated_open_ignores_all_sidecars_and_unsaved_slot() {
    if isolated("repeated_open_ignores_all_sidecars_and_unsaved_slot") {
        return;
    }
    let mut failures = vec![];
    for size in SIZES {
        for editor in [false, true] {
            for kind in ["corrupt", "matching", "unrelated"] {
                let dir = Scratch::new();
                let source = dir.file("current.json");
                seed(&source, 30);
                let path = dir.file("kitchen.json");
                let expected = seed(&path, 36);
                let recovery = sidecar(&path, &expected, kind);
                let slot = persistence::unsaved_project_path();
                std::fs::create_dir_all(slot.parent().unwrap()).unwrap();
                let slot_project = seed(&slot, 48);
                let slot_recovery = sidecar(&slot, &slot_project, "differing");
                let unrelated = dir.file("other.json");
                let other = seed(&unrelated, 54);
                let unrelated_recovery = sidecar(&unrelated, &other, "differing");
                let backup = PathBuf::from(format!("{}.bak1", path.display()));
                std::fs::write(&backup, b"existing passive backup, retain exact bytes").unwrap();
                let files = snapshot(&[
                    source.clone(),
                    path.clone(),
                    recovery,
                    slot,
                    slot_recovery,
                    unrelated,
                    unrelated_recovery,
                    backup,
                ]);
                let mut peer = Peer::new(&dir.0);
                for _ in 0..2 {
                    let mut app = Surface::new(editor, &source);
                    let mut input = Input::new(size);
                    let startup = input.settle(&mut app);
                    no_recovery(&app, &startup, &mut failures);
                    let text = input.open(&mut app, &path);
                    primary(&app, &expected, &path);
                    unchanged(&files);
                    no_recovery(&app, &text, &mut failures);
                    // An already-owned primary still offers the ordinary ownership choice.
                    let mut contender = Surface::new(false, &source);
                    let mut other_input = Input::new(size);
                    let text = other_input.open(&mut contender, &path);
                    assert!(contender.editor().is_none());
                    assert!(text.to_lowercase().contains("already open"));
                    assert!(contender.rects().contains_key("ownership.copy"));
                    no_recovery(&contender, &text, &mut failures);
                    other_input.click(&mut contender, "ownership.cancel");
                    blocked(
                        peer.open(&path),
                        "cancel conflict must retain the original owner",
                    );
                    unchanged(&files);
                    drop(app);
                }
                peer.quit();
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn failed_primary_open_preserves_work_and_retry_uses_only_primary() {
    if isolated("failed_primary_open_preserves_work_and_retry_uses_only_primary") {
        return;
    }
    let mut failures = vec![];
    for size in SIZES {
        for editor in [false, true] {
            for failure in ["missing", "corrupt", "unreadable"] {
                let dir = Scratch::new();
                let source = dir.file("current.json");
                let original = seed(&source, 30);
                let target = dir.file("target.json");
                let expected = seed(&target, 36);
                let recovery = sidecar(&target, &expected, "differing");
                let good_bytes = std::fs::read(&target).unwrap();
                std::fs::remove_file(&target).unwrap();
                match failure {
                    "corrupt" => std::fs::write(&target, b"{invalid primary JSON").unwrap(),
                    // A directory cannot be read as a project, even when tests run as root.
                    "unreadable" => std::fs::create_dir(&target).unwrap(),
                    _ => (),
                }
                let files = if editor {
                    snapshot(&[recovery])
                } else {
                    snapshot(&[source.clone(), recovery])
                };
                let mut app = Surface::new(editor, &source);
                let mut input = Input::new(size);
                let identity = if let Surface::Editor(a) = &mut app {
                    rename(&mut a.session, "Current unsaved work");
                    Some(a.session.instance_id())
                } else {
                    None
                };
                let work = app.editor().map(|a| a.session.project().clone());
                let text = input.open(&mut app, &target);
                assert!(!app.rects().contains_key("unsaved.cancel"));
                assert!(
                    text.to_lowercase().contains("could not open"),
                    "explain primary failure: {text}"
                );
                no_recovery(&app, &text, &mut failures);
                unchanged(&files);
                let mut peer = Peer::new(&dir.0);
                if let Surface::Editor(a) = &mut app {
                    assert_eq!(Some(a.session.instance_id()), identity);
                    assert_eq!(
                        Some(a.session.project()),
                        work.as_ref(),
                        "failed Open must retain all current work"
                    );
                    assert_eq!(a.session.path.as_ref(), Some(&source));
                    assert_eq!(a.session.project().name, "Current unsaved work");
                    assert!(!a.session.dirty && a.session.can_undo());
                    assert_eq!(
                        persistence::load_project(&source).unwrap(),
                        *a.session.project()
                    );
                    blocked(peer.open(&source), "failed Open must retain ownership");
                    assert!(a.session.undo());
                    // Undo is a new accepted revision, while restoring the entire design.
                    let mut restored = original.clone();
                    assert!(a.session.project().revision > original.revision);
                    restored.revision = a.session.project().revision;
                    assert_eq!(a.session.project(), &restored);
                } else {
                    assert!(app.editor().is_none());
                    assert!(app.rects().contains_key("welcome.open"));
                }
                match failure {
                    "missing" => assert!(
                        !target.exists(),
                        "failed Open created a replacement primary"
                    ),
                    "corrupt" => {
                        assert_eq!(std::fs::read(&target).unwrap(), b"{invalid primary JSON")
                    }
                    "unreadable" => {
                        assert!(target.is_dir());
                        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0);
                        std::fs::remove_dir(&target).unwrap();
                    }
                    _ => unreachable!(),
                }
                std::fs::write(&target, &good_bytes).unwrap();
                let text = input.open(&mut app, &target);
                assert!(!app.rects().contains_key("unsaved.discard"));
                if editor {
                    let saved = persistence::load_project(&source).unwrap();
                    let mut restored = original.clone();
                    restored.revision = saved.revision;
                    assert_eq!(saved, restored, "retry flushes the accepted Undo");
                }
                primary(&app, &expected, &target);
                unchanged(&files);
                assert_eq!(std::fs::read(&target).unwrap(), good_bytes);
                no_recovery(&app, &text, &mut failures);
                blocked(peer.open(&target), "retry must own the repaired primary");
                peer.quit();
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "subprocess protocol, invoked only by Peer"]
fn ownership_worker() {
    support::worker();
}
