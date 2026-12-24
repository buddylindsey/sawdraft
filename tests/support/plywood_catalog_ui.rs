//! Actual-input harness and proposed widget_rects contract for issue #51.
//! Keep these controls in Project settings > Materials > Edit material details.
//! catalog.family.{add,select,name,apply,cancel,error}; select options use
//! catalog.family.select.<id>. Variant rows use catalog.variant.<index>.
//! {nominal,actual,material}, with material options .material.<id> and
//! catalog.variant.add. Register popup viewports as catalog.family.options and
//! catalog.variant.<index>.options. These are observation keys, not new domain APIs.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use sawdraft::{defaults, model::*, persistence, ui::DesignerApp};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

pub struct Harness {
    pub app: DesignerApp,
    pub ctx: egui::Context,
    pub size: Vec2,
    pub path: std::path::PathBuf,
    clock: Arc<AtomicU64>,
}
impl Harness {
    pub fn new(size: Vec2, families: usize) -> Self {
        let mut p = defaults::legacy_project();
        let mut run = Run::new("Profile-based kitchen", RunKind::Wall);
        run.cabinets
            .push(Cabinet::preset(CabinetKind::Base, "Existing cabinet"));
        p.rooms[0].runs = vec![run];
        let mut material = p.material("ply34").unwrap().clone();
        material.id = "shop-ply".into();
        material.name = "Custom stock — no species or nominal size supplied".into();
        material.nominal = "Unspecified shop label".into();
        p.materials.push(material);
        p.plywood_families = (0..families).map(|i| PlywoodFamily {
            id: format!("family-{i:02}"),
            name: format!("Family {i:02} — exceptionally long custom cabinet plywood description for a small workshop"),
            variants: vec![PlywoodVariant {nominal_thickness:l("3/4"), material_id:"shop-ply".into()}],
            appearance:None,
        }).collect();
        let path =
            std::env::temp_dir().join(format!("plywood-editor-{}.json", uuid::Uuid::new_v4()));
        let mut app = DesignerApp::new(p, Some(path.clone()));
        app.session.save_as(&path).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        app.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        Self {
            app,
            ctx: egui::Context::default(),
            size,
            path,
            clock,
        }
    }
    pub fn frame(&mut self, events: Vec<Event>) -> String {
        let modifiers = events
            .iter()
            .find_map(|e| match e {
                Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        let output = self.ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| self.app.show(ctx),
        );
        fn collect(shape: &egui::Shape, text: &mut String) {
            match shape {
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
            collect(&s.shape, &mut text);
        }
        text
    }
    pub fn settle(&mut self) -> String {
        let mut text = String::new();
        for _ in 0..6 {
            text = self.frame(vec![]);
        }
        assert!(
            !text.contains("First use of widget ID"),
            "duplicate widget IDs: {text}"
        );
        text
    }
    pub fn click(&mut self, key: &str) {
        self.settle();
        for _ in 0..40 {
            let target = *self
                .app
                .widget_rects
                .get(key)
                .unwrap_or_else(|| panic!("Missing plywood catalog control: {key}"));
            let popup = if key.starts_with("catalog.family.select.") {
                Some("catalog.family.options".to_owned())
            } else if key.starts_with("catalog.variant.") && key.contains(".material.") {
                Some(format!(
                    "{}.options",
                    key.split(".material.").next().unwrap()
                ))
            } else {
                None
            };
            let view = popup
                .as_ref()
                .and_then(|k| self.app.widget_rects.get(k))
                .or_else(|| {
                    if key.starts_with("catalog.")
                        && !matches!(key, "catalog.family.apply" | "catalog.family.cancel")
                    {
                        self.app.widget_rects.get("setup.viewport")
                    } else {
                        None
                    }
                })
                .copied();
            if let Some(view) = view
                && !view.contains(target.center())
            {
                self.frame(vec![
                    Event::PointerMoved(view.center()),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(
                            0.,
                            if target.center().y < view.top() {
                                160.
                            } else {
                                -160.
                            },
                        ),
                        modifiers: Modifiers::NONE,
                    },
                ]);
                self.settle();
                continue;
            }
            assert!(
                Rect::from_min_size(Pos2::ZERO, self.size).contains_rect(target),
                "{key} must fit on screen: {target:?}"
            );
            for pressed in [true, false] {
                self.frame(vec![
                    Event::PointerMoved(target.center()),
                    Event::PointerButton {
                        pos: target.center(),
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
            self.settle();
            return;
        }
        panic!("Plywood catalog control cannot be reached by scrolling: {key}");
    }
    pub fn edit(&mut self, key: &str, value: &str) {
        self.click(key);
        self.frame(vec![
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
            if value.is_empty() {
                Event::Key {
                    key: Key::Backspace,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }
            } else {
                Event::Text(value.into())
            },
        ]);
        self.frame(vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }
    pub fn open(&mut self) {
        self.click("file.menu");
        self.click("settings.project");
        self.click("setup.tab.0");
        self.click("project.materials");
    }
    pub fn select(&mut self, id: &str) {
        self.click("catalog.family.select");
        self.click(&format!("catalog.family.select.{id}"));
    }
    pub fn variant(&mut self, index: usize, nominal: &str, actual: &str) {
        self.click("catalog.variant.add");
        self.click(&format!("catalog.variant.{index}.material"));
        assert!(
            !self
                .app
                .widget_rects
                .contains_key(&format!("catalog.variant.{index}.material.poplar")),
            "a plywood variant must not offer a hardwood material"
        );
        self.click(&format!("catalog.variant.{index}.material.shop-ply"));
        self.edit(&format!("catalog.variant.{index}.nominal"), nominal);
        self.edit(&format!("catalog.variant.{index}.actual"), actual);
    }
    pub fn saved(&mut self) -> Project {
        self.clock.fetch_add(2000, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let text = self.frame(vec![]);
            if text.lines().any(|line| line == "Saved") {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "accepted edit did not autosave: {text}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        persistence::load_project(&self.path).unwrap()
    }
}
impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
