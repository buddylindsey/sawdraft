//! Shared actual-input and bounded-worker fixtures for issue #31.
#[path = "bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod input;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use sawdraft::{application::Session, measure::Length, persistence, ui::DesignerApp};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub struct Ui {
    pub ctx: egui::Context,
    pub size: Vec2,
}
impl Ui {
    pub fn new(size: Vec2) -> Self {
        Self {
            ctx: egui::Context::default(),
            size,
        }
    }
    pub fn frame(&self, app: &mut DesignerApp, events: Vec<Event>) -> String {
        // RawInput's default clock advances from the context's previous frame;
        // all helpers use this same clock, never resetting time to zero.
        input::frame(&self.ctx, app, events, self.size)
    }
    pub fn settle(&self, app: &mut DesignerApp) -> String {
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut text = String::new();
        for _ in 0..4 {
            text = self.frame(app, vec![]);
        }
        while app.report_work_pending() {
            assert!(Instant::now() < deadline, "report did not settle");
            std::thread::yield_now();
            text = self.frame(app, vec![]);
        }
        text
    }
    pub fn click(&self, app: &mut DesignerApp, key: &str) {
        self.settle(app);
        for _ in 0..30 {
            let target = *app
                .widget_rects
                .get(key)
                .unwrap_or_else(|| panic!("Missing {key}: {:?}", app.widget_rects.keys()));
            let viewport = if key.starts_with("shopping.price.") {
                app.widget_rects
                    .get("shopping.prices.viewport")
                    .or_else(|| app.widget_rects.get("shopping.viewport"))
            } else if key.starts_with("cabinet.") || key.starts_with("bookcase.") {
                app.widget_rects.get("details.viewport")
            } else {
                None
            }
            .copied();
            let Some(view) = viewport else { break };
            if view.contains(target.center()) {
                break;
            }
            self.frame(
                app,
                vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y > view.bottom() {
                                -160.
                            } else {
                                160.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
            self.settle(app);
        }
        let rect = app.widget_rects[key];
        assert!(
            Rect::from_min_size(Pos2::ZERO, self.size).contains(rect.center()),
            "{key} outside screen"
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
        self.settle(app);
    }
    pub fn type_active(&self, app: &mut DesignerApp, key: &str, text: &str) {
        self.click(app, key);
        assert!(
            self.ctx.wants_keyboard_input(),
            "{key} must actually have focus"
        );
        self.frame(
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
                Event::Text(text.into()),
            ],
        );
        assert!(
            self.ctx.wants_keyboard_input(),
            "typing must leave the editor focused"
        );
    }
    pub fn save_as(&self, app: &mut DesignerApp, choice: Option<&Path>) -> String {
        app.queue_save_as_choice(choice.map(Path::to_path_buf));
        self.settle(app)
    }
}
pub fn sizes() -> [Vec2; 2] {
    [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)]
}
pub fn fixture() -> DesignerApp {
    let fixture = input::fixture();
    let mut project = fixture.session.project().clone();
    project.revision = u64::MAX;
    let mut app = DesignerApp::new(project, None);
    // This slice concerns immediate input submission, not timer scheduling.
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    app
}
pub fn select_width(ui: &Ui, app: &mut DesignerApp) {
    ui.click(app, "drawing.base");
    ui.click(app, "cabinet.inspect");
}
pub fn width(app: &DesignerApp) -> Length {
    app.session.project().cabinet("base").unwrap().2.width
}
pub fn assert_owned(path: &Path) {
    let mut other = Session::new(sawdraft::defaults::empty_project());
    assert!(
        other.open(path).is_err(),
        "active file must remain exclusively owned"
    );
}

pub fn set_width(app: &mut DesignerApp, inches: i64) {
    let mut candidate = app.session.project().clone();
    candidate.rooms[0].runs[0].cabinets[0].width = Length::whole(inches);
    app.session
        .apply(app.session.preview_project(candidate))
        .unwrap();
    assert_eq!(width(app), Length::whole(inches));
}

pub fn until(
    ui: &Ui,
    app: &mut DesignerApp,
    message: &str,
    predicate: impl Fn(&DesignerApp, &str) -> bool,
) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let text = ui.frame(app, vec![]);
        if predicate(app, &text) {
            return text;
        }
        assert!(Instant::now() < deadline, "{message}: {text}");
        std::thread::yield_now();
    }
}

use sawdraft::model::Project;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};

/// Every publication waits for an explicit release. No sleeps or timer advancement.
/// A dropped harness unblocks a worker even when a foreground assertion fails.
pub struct StorageGate {
    release: mpsc::Sender<Result<(), String>>,
    started: mpsc::Receiver<Project>,
    pub calls: Arc<AtomicUsize>,
}
impl StorageGate {
    pub fn install(app: &mut DesignerApp) -> Self {
        let (release, wait) = mpsc::channel::<Result<(), String>>();
        let wait = Mutex::new(wait);
        let (notify, started) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        app.set_autosave_writer(Box::new(move |project, path| {
            count.fetch_add(1, Ordering::SeqCst);
            notify.send(project.clone()).map_err(|e| e.to_string())?;
            wait.lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(15))
                .map_err(|_| "foreground blocked on storage".to_owned())??;
            persistence::save_project(project, path)
        }));
        Self {
            release,
            started,
            calls,
        }
    }
    pub fn started(&self, ui: &Ui, app: &mut DesignerApp) -> Project {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Ok(project) = self.started.try_recv() {
                return project;
            }
            assert!(
                Instant::now() < deadline,
                "preflight must dispatch immediate save below one second"
            );
            ui.frame(app, vec![]);
            std::thread::yield_now();
        }
    }
    pub fn finish(&self, result: Result<(), String>) {
        self.release.send(result).unwrap();
    }
    pub fn count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}
impl Drop for StorageGate {
    fn drop(&mut self) {
        let _ = self.release.send(Err("test ended".into()));
    }
}
