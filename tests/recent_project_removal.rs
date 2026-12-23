#![cfg(feature = "gui")]
//! #19 actual-input acceptance. Proposed instrumentation (no new domain API):
//! `welcome.recent.remove.{i}` / `file.recent.remove.{i}` are the visible row
//! removal buttons; `recent.missing.remove` / `recent.missing.dismiss` are the
//! missing-file choices on both surfaces. Keep existing row/open widget keys.
//! These headless checks run at both supported sizes; native visual evidence for
//! removal, missing, malformed and permission errors remains an implementation QA task.
#[path = "support/welcome_creation.rs"]
mod welcome;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use sawdraft::{
    application::Session,
    defaults, persistence,
    ui::{DesignerApp, DesktopApp, RecentProjects},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};
use welcome::{Scratch, isolated, size};

trait Surface {
    fn show(&mut self, ctx: &egui::Context);
    fn rects(&self) -> &BTreeMap<String, Rect>;
}
impl Surface for DesktopApp {
    fn show(&mut self, ctx: &egui::Context) {
        self.show(ctx);
    }
    fn rects(&self) -> &BTreeMap<String, Rect> {
        &self.widget_rects
    }
}
impl Surface for DesignerApp {
    fn show(&mut self, ctx: &egui::Context) {
        self.show(ctx);
    }
    fn rects(&self) -> &BTreeMap<String, Rect> {
        &self.widget_rects
    }
}
#[derive(Default)]
struct Painted(Vec<(Rect, String)>);
impl Painted {
    fn within(&self, rect: Rect) -> String {
        self.0
            .iter()
            .filter(|(r, _)| rect.intersects(*r))
            .map(|(_, t)| t.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn all(&self) -> String {
        self.within(screen())
    }
}
fn screen() -> Rect {
    Rect::from_min_size(Pos2::ZERO, size())
}
fn frame(ctx: &egui::Context, app: &mut impl Surface, events: Vec<Event>) -> Painted {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(shape: &egui::Shape, clip: Rect, out: &mut Painted) {
        match shape {
            egui::Shape::Text(t) => {
                let bounds = Rect::from_min_size(t.pos, t.galley.size());
                // Do not count offscreen/scroll-clipped text as visible evidence.
                if clip.contains_rect(bounds) {
                    out.0.push((bounds, t.galley.text().into()));
                }
            }
            egui::Shape::Vec(v) => {
                for s in v {
                    collect(s, clip, out);
                }
            }
            _ => {}
        }
    }
    let mut painted = Painted::default();
    for s in output.shapes {
        collect(&s.shape, s.clip_rect.intersect(screen()), &mut painted);
    }
    painted
}
fn settle(ctx: &egui::Context, app: &mut impl Surface) -> Painted {
    let mut out = Painted::default();
    for _ in 0..4 {
        out = frame(ctx, app, vec![]);
    }
    out
}
fn rect(app: &impl Surface, key: &str) -> Rect {
    *app.rects()
        .get(key)
        .unwrap_or_else(|| panic!("missing recent-removal control: {key}"))
}
fn click(ctx: &egui::Context, app: &mut impl Surface, key: &str) -> Painted {
    settle(ctx, app);
    let r = rect(app, key);
    assert!(
        screen().contains_rect(r),
        "control {key} outside window: {r:?}"
    );
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(r.center()),
                Event::PointerButton {
                    pos: r.center(),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    settle(ctx, app)
}
fn history() -> PathBuf {
    persistence::unsaved_project_path().with_file_name("recent-projects.json")
}
fn seed_history(rows: &[(PathBuf, String, u64)]) {
    std::fs::create_dir_all(history().parent().unwrap()).unwrap();
    let rows: Vec<_> = rows
        .iter()
        .map(|(p, n, t)| serde_json::json!({"path":p,"name":n,"opened":t}))
        .collect();
    std::fs::write(history(), serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}
fn snapshot() -> Vec<(PathBuf, String, u64)> {
    RecentProjects::load(history())
        .unwrap()
        .entries()
        .iter()
        .map(|e| (e.path.clone(), e.name.clone(), e.opened))
        .collect()
}
fn fixture(dir: &Scratch, folder: &str, name: &str) -> PathBuf {
    let path = dir.file(folder).join("Kitchen.cabinet.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut p = defaults::empty_project();
    p.name = name.into();
    p.rooms[0].name = folder.into();
    Session::new(p).save_as(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut padded = b" \n".to_vec();
    padded.extend(bytes);
    padded.extend(b"\n\n");
    std::fs::write(&path, padded).unwrap();
    path
}

fn removal(ctx: &egui::Context, app: &mut impl Surface, prefix: &str, index: usize) {
    let key = format!("{prefix}.remove.{index}");
    let paint = settle(ctx, app);
    let text = paint.within(rect(app, &key)).to_lowercase();
    assert!(
        text.contains("remove"),
        "removal needs a visible label: {text}"
    );
    click(ctx, app, &key);
}
fn menu(ctx: &egui::Context, app: &mut impl Surface) {
    settle(ctx, app);
    if !app.rects().contains_key("file.recent.0") {
        click(ctx, app, "file.menu");
    }
}
fn restart(expected: &[(PathBuf, String, u64)]) {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "removal_restart_worker",
            "--ignored",
            "--nocapture",
        ])
        .env(
            "SAWDRAFT_REMOVAL_EXPECTED",
            serde_json::to_string(expected).unwrap(),
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "restart failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
#[test]
#[ignore = "subprocess assertion helper"]
fn removal_restart_worker() {
    let Some(expected) = std::env::var_os("SAWDRAFT_REMOVAL_EXPECTED") else {
        return;
    };
    let expected: Vec<(PathBuf, String, u64)> =
        serde_json::from_str(expected.to_str().unwrap()).unwrap();
    assert_eq!(snapshot(), expected);
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    let paint = settle(&ctx, &mut app);
    assert!(app.editor().is_none());
    for (i, (_, name, _)) in expected.iter().enumerate() {
        assert!(
            paint
                .within(rect(&app, &format!("welcome.recent.{i}")))
                .contains(name)
        );
    }
    assert!(
        !app.rects()
            .contains_key(&format!("welcome.recent.{}", expected.len()))
    );
    assert_eq!(snapshot(), expected);
}
fn editor(ctx: &egui::Context, path: &Path) -> DesignerApp {
    let mut app = DesignerApp::new(defaults::empty_project(), None);
    app.enable_recent_projects(history());
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    app.queue_open_project(path.to_path_buf());
    settle(ctx, &mut app);
    assert_eq!(app.session.path.as_deref(), Some(path));
    app
}
fn error_visible(paint: &Painted) {
    let text = paint.all().to_lowercase();
    assert!(
        [
            "could not",
            "couldn't",
            "error",
            "failed",
            "missing",
            "not found",
            "parse",
            "permission denied",
            "invalid"
        ]
        .iter()
        .any(|s| text.contains(s)),
        "failed Open needs visible explanation: {text}"
    );
}
fn missing_choices(ctx: &egui::Context, app: &mut impl Surface) {
    let paint = settle(ctx, app);
    let text = paint.all().to_lowercase();
    assert!(
        [
            "missing",
            "not found",
            "no longer",
            "does not exist",
            "could not find",
            "couldn't find",
            "no such file"
        ]
        .iter()
        .any(|s| text.contains(s)),
        "missing file needs an explanation: {text}"
    );
    for key in ["recent.missing.remove", "recent.missing.dismiss"] {
        let r = rect(app, key);
        assert!(
            screen().contains_rect(r),
            "missing-file choice is clipped: {key}"
        );
        assert!(
            !paint.within(r).is_empty(),
            "missing-file choice must be painted: {key}"
        );
    }
    assert!(
        paint
            .within(rect(app, "recent.missing.remove"))
            .to_lowercase()
            .contains("remove")
    );
    assert!(
        !text.contains("locate"),
        "#19 must not introduce Locate workflow"
    );
}

#[test]
fn welcome_removal_persists_without_touching_files_or_other_instances_history() {
    if isolated("welcome_removal_persists_without_touching_files_or_other_instances_history") {
        return;
    }
    let dir = Scratch::new();
    let kitchen = fixture(&dir, "North", "Kitchen");
    let other = fixture(&dir, "South", "Kitchen");
    let added = fixture(&dir, "Workshop", "Workshop");
    let bytes = [kitchen.clone(), other.clone(), added.clone()]
        .map(|p| (p.clone(), std::fs::read(p).unwrap()));
    seed_history(&[
        (kitchen.clone(), "Kitchen".into(), 100),
        (other.clone(), "Kitchen".into(), 200),
    ]);
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    settle(&ctx, &mut app);
    // Another instance adds a project after this UI has loaded its cached list.
    let mut peer = RecentProjects::load(history()).unwrap();
    peer.record_activation(&added, "Workshop").unwrap();
    let expected: Vec<_> = snapshot().into_iter().filter(|r| r.0 != kitchen).collect();
    let paint = settle(&ctx, &mut app);
    let index = app
        .widget_rects
        .iter()
        .find_map(|(key, r)| {
            let suffix = key.strip_prefix("welcome.recent.")?;
            let index = suffix.parse::<usize>().ok()?;
            paint.within(*r).contains("North").then_some(index)
        })
        .expect("Kitchen in North must remain selectable after peer update");
    removal(&ctx, &mut app, "welcome.recent", index);
    assert!(
        app.editor().is_none(),
        "Remove accidentally opened a project"
    );
    assert_eq!(
        snapshot(),
        expected,
        "UI removal must merge through shared store"
    );
    for (path, original) in &bytes {
        assert_eq!(std::fs::read(path).unwrap(), *original);
    }
    drop(app);
    restart(&expected);
    for (path, original) in &bytes {
        assert_eq!(std::fs::read(path).unwrap(), *original);
    }
}

#[test]
fn menu_removal_of_current_project_preserves_editor_undo_and_ownership() {
    if isolated("menu_removal_of_current_project_preserves_editor_undo_and_ownership") {
        return;
    }
    let dir = Scratch::new();
    let kitchen = fixture(&dir, "North", "Kitchen");
    let other = fixture(&dir, "South", "Other");
    seed_history(&[(other.clone(), "Other".into(), 200)]);
    let ctx = egui::Context::default();
    let mut app = editor(&ctx, &kitchen);
    let original = std::fs::read(&kitchen).unwrap();
    welcome::ownership::rename(&mut app.session, "Unsaved Kitchen edit");
    let project = app.session.project().clone();
    let identity = app.session.instance_id();
    let expected: Vec<_> = snapshot().into_iter().filter(|r| r.0 != kitchen).collect();
    menu(&ctx, &mut app);
    removal(&ctx, &mut app, "file.recent", 0);
    assert_eq!(snapshot(), expected);
    assert_eq!(app.session.path.as_ref(), Some(&kitchen));
    assert_eq!(app.session.instance_id(), identity);
    assert_eq!(app.session.project(), &project);
    assert!(app.session.dirty);
    assert!(
        !app.widget_rects.contains_key("unsaved.cancel"),
        "metadata removal must not initiate a document transition"
    );
    assert!(
        Session::open_owned(&kitchen).is_err(),
        "Remove released active file ownership"
    );
    assert_eq!(std::fs::read(&kitchen).unwrap(), original);
    assert!(app.session.undo(), "Remove lost session Undo");
    assert_eq!(app.session.project().name, "Kitchen");
    assert!(app.session.redo());
    assert_eq!(app.session.project().name, "Unsaved Kitchen edit");
    assert_eq!(std::fs::read(&kitchen).unwrap(), original);
    restart(&expected);
    assert!(Session::open_owned(&kitchen).is_err());
}

// One flow against both actual GUI surfaces, without bypassing their Open wiring.
enum Host {
    Welcome(Box<DesktopApp>),
    Editor(Box<DesignerApp>),
}
impl Surface for Host {
    fn show(&mut self, ctx: &egui::Context) {
        match self {
            Self::Welcome(a) => a.show(ctx),
            Self::Editor(a) => a.show(ctx),
        }
    }
    fn rects(&self) -> &BTreeMap<String, Rect> {
        match self {
            Self::Welcome(a) => &a.widget_rects,
            Self::Editor(a) => &a.widget_rects,
        }
    }
}
impl Host {
    fn new(active: bool, ctx: &egui::Context, path: &Path) -> Self {
        if active {
            let mut app = editor(ctx, path);
            welcome::ownership::rename(&mut app.session, "Saved edit with Undo");
            app.session.save().unwrap(); // clean Open, retaining undo; #5 guards unchanged
            Self::Editor(Box::new(app))
        } else {
            Self::Welcome(Box::default())
        }
    }
    fn prefix(&self) -> &'static str {
        match self {
            Self::Welcome(_) => "welcome.recent",
            Self::Editor(_) => "file.recent",
        }
    }
    fn select(&mut self, ctx: &egui::Context, index: usize) -> Painted {
        if matches!(self, Self::Editor(_)) {
            menu(ctx, self);
        }
        click(ctx, self, &format!("{}.{index}", self.prefix()))
    }
    fn preserved(&self, path: &Path, original: &[u8], identity: Option<uuid::Uuid>) {
        match self {
            Self::Welcome(a) => {
                assert!(a.editor().is_none());
                assert!(!a.report_work_pending());
            }
            Self::Editor(a) => {
                assert_eq!(Some(a.session.instance_id()), identity);
                assert_eq!(a.session.path.as_deref(), Some(path));
                assert_eq!(
                    a.session.project(),
                    &persistence::load_project(path).unwrap()
                );
                assert!(!a.session.dirty);
                assert!(
                    Session::open_owned(path).is_err(),
                    "failure released active ownership"
                );
            }
        }
        assert_eq!(std::fs::read(path).unwrap(), original);
    }
    fn identity(&self) -> Option<uuid::Uuid> {
        match self {
            Self::Editor(a) => Some(a.session.instance_id()),
            _ => None,
        }
    }
    fn undo_survives(&mut self) {
        if let Self::Editor(a) = self {
            assert!(a.session.undo(), "failed Open/removal discarded undo");
            assert_eq!(a.session.project().name, "Kitchen");
            assert!(a.session.redo());
            assert_eq!(a.session.project().name, "Saved edit with Undo");
        }
    }
}

#[test]
fn missing_recent_choices_dismiss_then_remove_repeatedly_on_both_surfaces() {
    if isolated("missing_recent_choices_dismiss_then_remove_repeatedly_on_both_surfaces") {
        return;
    }
    for active in [false, true] {
        let dir = Scratch::new();
        let kitchen = fixture(&dir, "North", "Kitchen");
        let first = dir.file("Missing-one.cabinet.json");
        let second = dir.file("Missing-two.cabinet.json");
        seed_history(&[
            (first.clone(), "Missing one".into(), 100),
            (second.clone(), "Missing two".into(), 200),
        ]);
        let ctx = egui::Context::default();
        let mut app = Host::new(active, &ctx, &kitchen);
        let original = std::fs::read(&kitchen).unwrap();
        let identity = app.identity();
        for target in [&first, &second] {
            let before = snapshot();
            let index = before.iter().position(|r| &r.0 == target).unwrap();
            app.select(&ctx, index);
            missing_choices(&ctx, &mut app);
            assert_eq!(snapshot(), before);
            app.preserved(&kitchen, &original, identity);
            click(&ctx, &mut app, "recent.missing.dismiss");
            assert!(!app.rects().contains_key("recent.missing.remove"));
            assert_eq!(snapshot(), before, "dismissal removed the shortcut");
            app.preserved(&kitchen, &original, identity);
            restart(&before);
            app.select(&ctx, index);
            missing_choices(&ctx, &mut app);
            click(&ctx, &mut app, "recent.missing.remove");
            assert!(!app.rects().contains_key("recent.missing.dismiss"));
            let expected: Vec<_> = before.into_iter().filter(|r| &r.0 != target).collect();
            assert_eq!(snapshot(), expected);
            assert!(!target.exists(), "missing Open/Remove created a file");
            app.preserved(&kitchen, &original, identity);
            restart(&expected);
        }
        app.undo_survives();
    }
}

#[cfg(unix)]
struct Unreadable {
    path: PathBuf,
    permissions: std::fs::Permissions,
}
#[cfg(unix)]
impl Unreadable {
    fn new(path: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::metadata(path).unwrap().permissions();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o0)).unwrap();
        assert_eq!(
            std::fs::read(path).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied,
            "permission fixture must really be unreadable (run as an unprivileged user)"
        );
        Self {
            path: path.into(),
            permissions,
        }
    }
}
#[cfg(unix)]
impl Drop for Unreadable {
    fn drop(&mut self) {
        std::fs::set_permissions(&self.path, self.permissions.clone()).unwrap();
    }
}

#[test]
fn malformed_and_unreadable_recents_are_retained_until_explicit_removal() {
    if isolated("malformed_and_unreadable_recents_are_retained_until_explicit_removal") {
        return;
    }
    for active in [false, true] {
        for failure in ["malformed", "unreadable"] {
            // POSIX mode bits provide a real permission failure, not a parse surrogate.
            if failure == "unreadable" && !cfg!(unix) {
                continue;
            }
            let dir = Scratch::new();
            let kitchen = fixture(&dir, "North", "Kitchen");
            let bad = fixture(&dir, "Bad", "Bad project");
            if failure == "malformed" {
                std::fs::write(&bad, b"{broken JSON\n").unwrap();
            }
            let bad_bytes = std::fs::read(&bad).unwrap();
            seed_history(&[(bad.clone(), "Bad project".into(), 100)]);
            let ctx = egui::Context::default();
            let mut app = Host::new(active, &ctx, &kitchen);
            let identity = app.identity();
            let original = std::fs::read(&kitchen).unwrap();
            let before = snapshot();
            let history_bytes = std::fs::read(history()).unwrap();
            #[cfg(unix)]
            let guard = (failure == "unreadable").then(|| Unreadable::new(&bad));
            let index = before.iter().position(|r| r.0 == bad).unwrap();
            for _ in 0..2 {
                let paint = app.select(&ctx, index);
                error_visible(&paint);
                assert!(
                    !app.rects().contains_key("recent.missing.remove"),
                    "parse/permission error misclassified as missing"
                );
                assert_eq!(
                    std::fs::read(history()).unwrap(),
                    history_bytes,
                    "failed Open changed recent metadata"
                );
                app.preserved(&kitchen, &original, identity);
            }
            // Removal remains available for every entry, including one that cannot open.
            if active {
                menu(&ctx, &mut app);
            }
            let prefix = app.prefix();
            removal(&ctx, &mut app, prefix, index);
            let expected: Vec<_> = before.into_iter().filter(|r| r.0 != bad).collect();
            assert_eq!(snapshot(), expected);
            app.preserved(&kitchen, &original, identity);
            #[cfg(unix)]
            drop(guard);
            assert_eq!(
                std::fs::read(&bad).unwrap(),
                bad_bytes,
                "Remove modified the bad project"
            );
            restart(&expected);
            app.undo_survives();
        }
    }
}
