//! Calls production eframe::App::update, including viewport handling, for both hosts.
#![allow(dead_code)]
#[path = "close_project.rs"]
pub mod close;
pub(crate) use close::{Scratch, fixture, isolated, owned, pending, saved_width, size};
use eframe::{
    App,
    egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect},
};
use sawdraft::{
    model::Project,
    persistence,
    ui::{DesignerApp, DesktopApp},
};
use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

pub enum Host {
    Desktop(Box<DesktopApp>),
    Direct(Box<DesignerApp>),
}
pub struct Ui {
    pub ctx: egui::Context,
    pub host: Host,
    pub exits: usize,
    pub frames: usize,
}
impl Ui {
    pub fn new(path: &Path, direct: bool) -> Self {
        let ctx = egui::Context::default();
        let host = if direct {
            Host::Direct(Box::new(DesignerApp::new(
                persistence::load_project(path).unwrap(),
                Some(path.to_owned()),
            )))
        } else {
            Host::Desktop(Box::new(close::open(&ctx, path)))
        };
        let mut ui = Self {
            ctx,
            host,
            exits: 0,
            frames: 0,
        };
        ui.editor().set_autosave_clock(Box::new(|| Duration::ZERO));
        ui.settle();
        ui
    }
    pub fn editor(&mut self) -> &mut DesignerApp {
        match &mut self.host {
            Host::Desktop(a) => a.editor_mut().expect("Quit must retain editor until exit"),
            Host::Direct(a) => a,
        }
    }
    pub fn frame(&mut self, events: Vec<Event>, native_close: bool) -> String {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size())),
            events,
            ..Default::default()
        };
        if native_close {
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .events
                .push(egui::ViewportEvent::Close);
        }
        let mut frame = eframe::Frame::_new_kittest();
        let output = self.ctx.run(input, |ctx| match &mut self.host {
            Host::Desktop(a) => a.update(ctx, &mut frame),
            Host::Direct(a) => a.update(ctx, &mut frame),
        });
        self.frames += 1;
        let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
        let explicit = commands
            .iter()
            .filter(|c| matches!(c, egui::ViewportCommand::Close))
            .count();
        let cancelled = commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose));
        self.exits += explicit + usize::from(native_close && !cancelled && explicit == 0);
        assert!(
            !self.editor().widget_rects.contains_key("unsaved.cancel"),
            "Quit must use automatic settlement, not routine Save/Discard confirmation"
        );
        fn collect(s: &egui::Shape, text: &mut String) {
            match s {
                egui::Shape::Text(t) => {
                    text.push_str(t.galley.text());
                    text.push('\n');
                }
                egui::Shape::Vec(v) => {
                    for s in v {
                        collect(s, text)
                    }
                }
                _ => {}
            }
        }
        let mut text = String::new();
        for s in output.shapes {
            collect(&s.shape, &mut text)
        }
        text
    }
    pub fn settle(&mut self) {
        for _ in 0..4 {
            self.frame(vec![], false);
        }
    }
    pub fn close(&mut self) {
        self.frame(vec![], true);
    }
    pub fn stays(&mut self) {
        assert_eq!(
            self.exits, 0,
            "Quit must cancel native close until input and every write are settled"
        );
    }
    pub fn click(&mut self, key: &str) {
        self.settle();
        for _ in 0..30 {
            let r = self.editor().widget_rects[key];
            let view = self.editor().widget_rects.get("details.viewport").copied();
            if !key.starts_with("cabinet.") || view.is_none_or(|v| v.contains(r.center())) {
                break;
            }
            let v = view.unwrap();
            self.frame(
                vec![
                    Event::PointerMoved(v.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(
                            0.,
                            if r.center().y > v.bottom() {
                                -160.
                            } else {
                                160.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ],
                false,
            );
            self.settle();
        }
        let r = self.editor().widget_rects[key];
        assert!(
            Rect::from_min_size(Pos2::ZERO, size()).contains(r.center()),
            "{key} clipped"
        );
        for pressed in [true, false] {
            self.frame(
                vec![
                    Event::PointerMoved(r.center()),
                    Event::PointerButton {
                        pos: r.center(),
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
                false,
            );
        }
        self.settle();
    }
    pub fn type_width(&mut self, text: &str) {
        self.click("drawing.base");
        if !self.editor().widget_rects.contains_key("cabinet.width") {
            self.click("cabinet.inspect");
        }
        self.click("cabinet.width");
        self.frame(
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
            false,
        );
        assert!(self.ctx.wants_keyboard_input());
    }
    pub fn enter(&mut self) {
        for pressed in [true, false] {
            self.frame(
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                false,
            );
        }
    }
    pub fn until(&mut self, why: &str, predicate: impl Fn(&mut Self, &str) -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let text = self.frame(vec![], false);
            if predicate(self, &text) {
                return;
            }
            assert!(Instant::now() < end, "{why}: {text}");
            std::thread::yield_now();
        }
    }
    pub fn exited_once(&mut self) {
        self.until("settled Quit must permit exit", |s, _| s.exits > 0);
        assert_eq!(self.exits, 1, "Quit permits exit once");
        self.settle();
        assert_eq!(
            self.exits, 1,
            "completed Quit must not dispatch duplicate exits"
        );
    }
}
pub struct Gate {
    release: mpsc::Sender<Result<(), String>>,
    started: mpsc::Receiver<Project>,
    calls: Arc<AtomicUsize>,
}
impl Gate {
    pub fn install(ui: &mut Ui) -> Self {
        let (release, wait) = mpsc::channel::<Result<(), String>>();
        let wait = Mutex::new(wait);
        let (notify, started) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        ui.editor().set_autosave_writer(Box::new(move |p, path| {
            count.fetch_add(1, Ordering::SeqCst);
            notify.send(p.clone()).unwrap();
            wait.lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(15))
                .map_err(|_| "GUI blocked on held storage".to_string())??;
            persistence::save_project(p, path)
        }));
        Self {
            release,
            started,
            calls,
        }
    }
    pub fn started(&self, ui: &mut Ui) -> Project {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            if let Ok(p) = self.started.try_recv() {
                return p;
            }
            ui.frame(vec![], false);
            ui.stays();
            assert!(
                Instant::now() < end,
                "Quit must dispatch required write before timer tick"
            );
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
impl Drop for Gate {
    fn drop(&mut self) {
        let _ = self.release.send(Err("test ended".into()));
    }
}
