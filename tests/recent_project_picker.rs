#![cfg(feature = "gui")]
//! #18: actual-input acceptance, using the shared store and owned GUI operations.
//! New instrumentation contract: welcome rows use `welcome.recent.{index}`;
//! menu rows retain `file.recent.{index}`. Each rect covers its selectable row,
//! including visible name, folder and last-opened text. No new application API.
//! Native visual inspection (empty/full welcome and menu, both window sizes)
//! remains required at implementation time; these are headless input checks.
#[path = "support/welcome_creation.rs"]
mod welcome;

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{
    application::Session,
    defaults, persistence,
    ui::{DesignerApp, DesktopApp, RecentProjects},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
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
        .unwrap_or_else(|| panic!("missing selectable recent-picker control: {key}"))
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
fn key(ctx: &egui::Context, app: &mut impl Surface, key: Key) {
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    settle(ctx, app);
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
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
fn assert_row(
    paint: &Painted,
    app: &impl Surface,
    key: &str,
    path: &Path,
    name: &str,
    opened: u64,
) -> String {
    let r = rect(app, key);
    assert!(screen().contains_rect(r), "recent row clipped: {key}");
    let text = paint.within(r);
    assert!(
        text.contains(name),
        "project name must be visible in {key}: {text}"
    );
    let folder = path
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        text.contains(folder),
        "recent row must show distinguishing folder without hover: {text}"
    );
    let remaining = text
        .replace(path.to_str().unwrap(), "")
        .replace(path.parent().unwrap().to_str().unwrap(), "")
        .replace(folder, "")
        .replace(name, "")
        .replace("Kitchen.cabinet.json", "");
    let lower = remaining.to_lowercase();
    assert!(
        !remaining.contains(&opened.to_string()),
        "raw epoch is not a human-readable last-opened time"
    );
    let recognizable = [
        "ago",
        "today",
        "yesterday",
        "just now",
        "jan",
        "feb",
        "mar",
        "apr",
        "may",
        "jun",
        "jul",
        "aug",
        "sep",
        "oct",
        "nov",
        "dec",
    ]
    .iter()
    .any(|w| lower.contains(w))
        || (remaining.chars().any(|c| c.is_ascii_digit())
            && [":", "-", "/"].iter().any(|s| remaining.contains(s)));
    assert!(
        recognizable,
        "recent row needs a visible human-readable last-opened time: {text}"
    );
    remaining.trim().to_owned()
}
fn assert_open(app: &DesktopApp, path: &Path, original: &[u8]) {
    let session = &app
        .editor()
        .expect("recent selection must enter an owned editor")
        .session;
    assert_eq!(
        session.path.as_ref().unwrap().canonicalize().unwrap(),
        path.canonicalize().unwrap()
    );
    assert_eq!(session.project(), &persistence::load_project(path).unwrap());
    assert!(!session.dirty);
    assert!(
        Session::open_owned(path).is_err(),
        "recent Open bypassed exclusive ownership"
    );
    assert_eq!(
        std::fs::read(path).unwrap(),
        original,
        "recent Open rewrote input bytes"
    );
    assert!(!persistence::recovery_path(path).exists());
}

#[test]
fn welcome_duplicate_names_show_folders_times_and_open_the_selected_owned_file() {
    if isolated("welcome_duplicate_names_show_folders_times_and_open_the_selected_owned_file") {
        return;
    }
    let dir = Scratch::new();
    let a = fixture(&dir, "North-house", "Kitchen");
    let b = fixture(&dir, "South-house", "Kitchen");
    let old = vec![
        (a.clone(), "Kitchen".into(), 946728000),
        (b.clone(), "Kitchen".into(), 1735732800),
    ];
    for selected in 0..2 {
        seed_history(&old);
        let before = std::fs::read(history()).unwrap();
        let mut app = DesktopApp::new();
        let ctx = egui::Context::default();
        let paint = settle(&ctx, &mut app);
        let t0 = assert_row(&paint, &app, "welcome.recent.0", &a, "Kitchen", old[0].2);
        let t1 = assert_row(&paint, &app, "welcome.recent.1", &b, "Kitchen", old[1].2);
        assert_ne!(
            t0, t1,
            "different last-opened dates must not have a constant label"
        );
        assert_eq!(
            std::fs::read(history()).unwrap(),
            before,
            "rendering must not activate history"
        );
        app.set_open_picker(Box::new(|| {
            panic!("recent rows must not launch a file picker")
        }));
        let path = &old[selected].0;
        let bytes = std::fs::read(path).unwrap();
        let start = now();
        click(&ctx, &mut app, &format!("welcome.recent.{selected}"));
        assert_open(&app, path, &bytes);
        let rows = snapshot();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, *path);
        assert!((start..=now()).contains(&rows[0].2));
        assert_eq!(rows[1], old[1 - selected]);
        let activated = std::fs::read(history()).unwrap();
        // Cross a timestamp boundary: repeated paints must not re-record opening.
        std::thread::sleep(Duration::from_millis(1100));
        settle(&ctx, &mut app);
        assert_eq!(std::fs::read(history()).unwrap(), activated);
    }
}

#[test]
fn menu_recents_preserve_guards_and_activation_history_across_autosave() {
    if isolated("menu_recents_preserve_guards_and_activation_history_across_autosave") {
        return;
    }
    let dir = Scratch::new();
    let a = fixture(&dir, "North-house", "Kitchen");
    let b = fixture(&dir, "South-house", "Kitchen");
    let b_bytes = std::fs::read(&b).unwrap();
    seed_history(&[(b.clone(), "Kitchen".into(), 946728000)]);
    let mut app = DesignerApp::new(defaults::empty_project(), None);
    app.enable_recent_projects(history());
    let clock = Arc::new(AtomicU64::new(0));
    let clock_copy = clock.clone();
    app.set_autosave_clock(Box::new(move || {
        Duration::from_millis(clock_copy.load(Ordering::SeqCst))
    }));
    let ctx = egui::Context::default();
    app.queue_open_project(a.clone());
    settle(&ctx, &mut app);
    welcome::ownership::rename(&mut app.session, "Accepted edit");
    click(&ctx, &mut app, "file.menu");
    click(&ctx, &mut app, "file.recent.1");
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.session.path.as_ref() != Some(&b) {
        settle(&ctx, &mut app);
        assert!(Instant::now() < deadline, "Recent Open did not finish");
        std::thread::yield_now();
    }
    assert!(!app.widget_rects.contains_key("unsaved.cancel"));
    assert_eq!(persistence::load_project(&a).unwrap().name, "Accepted edit");
    assert!(!app.session.can_undo());
    // Return to the source so subsequent timer saves still exercise its history.
    app.queue_open_project(a.clone());
    settle(&ctx, &mut app);
    assert_eq!(app.session.path.as_ref(), Some(&a));
    let baseline = snapshot();
    // Drive the actual #3 worker after three accepted edits, not manual saves.
    std::thread::sleep(Duration::from_millis(1100));
    let history_bytes = std::fs::read(history()).unwrap();
    for i in 0..3 {
        let name = format!("Autosaved edit {i}");
        welcome::ownership::rename(&mut app.session, &name);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            clock.fetch_add(1000, Ordering::SeqCst);
            settle(&ctx, &mut app);
            if !app.session.dirty {
                break;
            }
            assert!(Instant::now() < deadline, "real autosave did not finish");
            std::thread::yield_now();
        }
        assert_eq!(persistence::load_project(&a).unwrap().name, name);
        assert_eq!(
            std::fs::read(history()).unwrap(),
            history_bytes,
            "autosave changed last-opened metadata"
        );
    }
    app.queue_save_as_choice(None);
    settle(&ctx, &mut app);
    assert_eq!(snapshot(), baseline);
    app.queue_open_project(dir.file("missing.json"));
    settle(&ctx, &mut app);
    assert_eq!(snapshot(), baseline);
    // Equivalent spelling must move exactly one entry to the front.
    let alias = b.parent().unwrap().join(".").join(b.file_name().unwrap());
    let start = now();
    app.queue_open_project(alias);
    settle(&ctx, &mut app);
    let rows = snapshot();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, b);
    assert!((start..=now()).contains(&rows[0].2));
    assert_eq!(rows[1], baseline[0]);
    assert_eq!(std::fs::read(&b).unwrap(), b_bytes);
    let copy = dir.file("Copy/Kitchen.cabinet.json");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    app.queue_save_as_choice(Some(copy.clone()));
    settle(&ctx, &mut app);
    let rows = snapshot();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].0, copy);
    assert_eq!(rows[1].0, b);
    assert_eq!(rows[2].0, a);
    let saved = std::fs::read(history()).unwrap();
    settle(&ctx, &mut app);
    assert_eq!(std::fs::read(history()).unwrap(), saved);
    let paint = click(&ctx, &mut app, "file.menu");
    assert_row(&paint, &app, "file.recent.1", &b, "Kitchen", rows[1].2);
    // Real menu selection, with no dirty document, must activate the chosen file.
    click(&ctx, &mut app, "file.recent.1");
    assert_eq!(app.session.path.as_ref(), Some(&b));
    assert_eq!(snapshot()[0].0, b);
    assert!(Session::open_owned(&b).is_err());
    assert_eq!(std::fs::read(&b).unwrap(), b_bytes);
}

#[test]
fn failed_recent_opens_leave_welcome_and_history_intact_and_allow_retry() {
    if isolated("failed_recent_opens_leave_welcome_and_history_intact_and_allow_retry") {
        return;
    }
    let dir = Scratch::new();
    let good = fixture(&dir, "Good-house", "Kitchen");
    let good_bytes = std::fs::read(&good).unwrap();
    for failure in ["missing", "corrupt", "owned"] {
        let bad = dir.file(&format!("{failure}.cabinet.json"));
        let owner = if failure == "owned" {
            Some(Session::create_owned("Busy", &bad).unwrap())
        } else {
            None
        };
        if failure == "corrupt" {
            std::fs::write(&bad, b"{broken JSON").unwrap();
        }
        let original = std::fs::read(&bad).ok();
        seed_history(&[
            (bad.clone(), failure.into(), 946728000),
            (good.clone(), "Kitchen".into(), 1735732800),
        ]);
        let history_bytes = std::fs::read(history()).unwrap();
        let ctx = egui::Context::default();
        let mut app = DesktopApp::new();
        app.set_open_picker(Box::new(|| None));
        click(&ctx, &mut app, "welcome.open");
        assert!(app.editor().is_none());
        assert_eq!(std::fs::read(history()).unwrap(), history_bytes);
        let text = click(&ctx, &mut app, "welcome.recent.0")
            .all()
            .to_lowercase();
        assert!(
            app.editor().is_none(),
            "failed recent Open created a substitute document"
        );
        assert!(
            ["could not", "couldn't", "error", "already open", "failed"]
                .iter()
                .any(|s| text.contains(s)),
            "failure needs visible explanation: {text}"
        );
        assert_eq!(
            std::fs::read(history()).unwrap(),
            history_bytes,
            "failed opening changed or removed history"
        );
        assert_eq!(std::fs::read(&bad).ok(), original);
        assert!(!persistence::recovery_path(&bad).exists());
        if owner.is_some() {
            assert!(app.widget_rects.contains_key("ownership.copy"));
            click(&ctx, &mut app, "ownership.cancel");
            assert!(
                Session::open_owned(&bad).is_err(),
                "cancel released the original owner"
            );
        }
        assert_eq!(std::fs::read(history()).unwrap(), history_bytes);
        click(&ctx, &mut app, "welcome.recent.1");
        assert_open(&app, &good, &good_bytes);
        assert_eq!(
            snapshot()[1].0,
            bad,
            "failed shortcut must remain until explicit removal"
        );
        drop(app);
        drop(owner);
    }
}

fn focus_row(ctx: &egui::Context, app: &mut impl Surface, key_name: &str) {
    for _ in 0..40 {
        key(ctx, app, Key::Tab);
        if let Some(focused) = ctx
            .memory(|m| m.focused())
            .and_then(|id| ctx.read_response(id))
            && let Some(target) = app.rects().get(key_name)
            && focused.rect.intersects(*target)
        {
            return;
        }
    }
    panic!("recent row is not keyboard reachable: {key_name}");
}
fn scroll_to(ctx: &egui::Context, app: &mut impl Surface, prefix: &str, index: usize) {
    let first = rect(app, &format!("{prefix}.0"));
    let pointer = first.center();
    let target = format!("{prefix}.{index}");
    for _ in 0..50 {
        let paint = settle(ctx, app);
        if let Some(r) = app.rects().get(&target)
            && screen().contains_rect(*r)
            && paint.within(*r).contains(&format!("Project-{index:02}"))
        {
            return;
        }
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pointer),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., -100.),
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    panic!("last recent entry is not reachable by scrolling: {target}");
}
#[test]
fn empty_and_twelve_long_recents_keep_controls_scrolling_and_keyboard_usable() {
    if isolated("empty_and_twelve_long_recents_keep_controls_scrolling_and_keyboard_usable") {
        return;
    }
    seed_history(&[]);
    let ctx = egui::Context::default();
    let mut app = DesktopApp::new();
    let text = settle(&ctx, &mut app).all();
    assert!(
        text.contains("Recent projects"),
        "welcome must explain the empty recent-project list"
    );
    assert!(
        !app.widget_rects
            .keys()
            .any(|k| k.starts_with("welcome.recent."))
    );
    app.set_open_picker(Box::new(|| None));
    click(&ctx, &mut app, "welcome.open");
    click(&ctx, &mut app, "welcome.new");
    click(&ctx, &mut app, "new.cancel");
    let dir = Scratch::new();
    let start = now();
    let created = welcome::create(
        &ctx,
        &mut app,
        "New kitchen",
        &dir.0,
        "New kitchen.cabinet.json",
    );
    let creation_rows = snapshot();
    assert_eq!(creation_rows.len(), 1);
    assert_eq!(creation_rows[0].0, created);
    assert_eq!(creation_rows[0].1, "New kitchen");
    assert!((start..=now()).contains(&creation_rows[0].2));
    let created_history = std::fs::read(history()).unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    settle(&ctx, &mut app);
    assert_eq!(std::fs::read(history()).unwrap(), created_history);
    let rows: Vec<_> = (0..12).map(|i| {
        let folder = format!("house-{i:02}-with-a-long-distinguishing-folder-name/nested-renovation-documents-and-cabinet-designs-{i:02}");
        let name = format!("Project-{i:02} Kitchen renovation with a long descriptive project name");
        (fixture(&dir, &folder, &name), name, 1735732800 - i * 86400)
    }).collect();
    seed_history(&rows);
    let history_bytes = std::fs::read(history()).unwrap();
    // Restart demonstrates that both surfaces consume persisted shared history.
    drop(app);
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    settle(&ctx, &mut app);
    scroll_to(&ctx, &mut app, "welcome.recent", 11);
    for k in ["welcome.new", "welcome.open"] {
        assert!(screen().contains_rect(rect(&app, k)));
    }
    app.set_open_picker(Box::new(|| None));
    click(&ctx, &mut app, "welcome.open");
    click(&ctx, &mut app, "welcome.new");
    click(&ctx, &mut app, "new.cancel");
    assert_eq!(std::fs::read(history()).unwrap(), history_bytes);
    // Keyboard must reach even the final item, scrolling it into view as needed.
    let original = std::fs::read(&rows[11].0).unwrap();
    focus_row(&ctx, &mut app, "welcome.recent.11");
    key(&ctx, &mut app, Key::Enter);
    assert_open(&app, &rows[11].0, &original);
    drop(app);
    seed_history(&rows);
    let mut editor = DesignerApp::new(defaults::empty_project(), None);
    editor.enable_recent_projects(history());
    let ctx = egui::Context::default();
    click(&ctx, &mut editor, "file.menu");
    scroll_to(&ctx, &mut editor, "file.recent", 11);
    for k in ["new", "open"] {
        assert!(screen().contains_rect(rect(&editor, k)));
    }
    let original = std::fs::read(&rows[11].0).unwrap();
    click(&ctx, &mut editor, "file.recent.11");
    assert_eq!(editor.session.path.as_ref(), Some(&rows[11].0));
    assert_eq!(std::fs::read(&rows[11].0).unwrap(), original);
    assert_eq!(snapshot().len(), 12);
    drop(editor);
    seed_history(&rows);
    let mut editor = DesignerApp::new(defaults::empty_project(), None);
    editor.enable_recent_projects(history());
    let ctx = egui::Context::default();
    click(&ctx, &mut editor, "file.menu");
    focus_row(&ctx, &mut editor, "file.recent.11");
    key(&ctx, &mut editor, Key::Enter);
    assert_eq!(editor.session.path.as_ref(), Some(&rows[11].0));
    assert_eq!(std::fs::read(&rows[11].0).unwrap(), original);
    assert!(Session::open_owned(&rows[11].0).is_err());
}
