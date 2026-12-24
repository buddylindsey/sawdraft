//! Native actual-input walkthrough for issue #59. Run under Xvfb or a desktop.
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Vec2};
use sawdraft::{
    application::Session, bookcase, construction::MaterialRole, defaults, measure::Length,
    model::*, persistence, ui::DesignerApp,
};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

#[derive(Debug)]
enum Action {
    Click(String),
    Type(String),
    Tab,
    Capture(&'static str),
    Unchanged,
    Accept,
    DefaultsAccepted,
    Escape,
    Saved,
}
struct Audit {
    app: DesignerApp,
    accepted: Project,
    output: PathBuf,
    path: PathBuf,
    actions: VecDeque<Action>,
    events: Vec<Event>,
    frames: usize,
    screenshot: bool,
}
impl Audit {
    fn click(&mut self, ctx: &egui::Context, key: &str) -> bool {
        let target = self.app.widget_rects[key];
        let popup = if key.starts_with("settings.profile.") {
            Some("settings.profile.options".to_owned())
        } else if key.starts_with("catalog.family.select.") {
            Some("catalog.family.options".to_owned())
        } else if key.starts_with("catalog.variant.") && key.contains(".material.") {
            Some(format!(
                "{}.options",
                key.split(".material.").next().unwrap()
            ))
        } else if key.starts_with("material.select.") {
            Some("settings.material.details.options".into())
        } else if key.starts_with("plywood.") && key.contains(".option.") {
            Some(format!("{}.options", key.split(".option.").next().unwrap()))
        } else {
            None
        };
        let view = popup
            .as_ref()
            .and_then(|k| self.app.widget_rects.get(k))
            .or_else(|| {
                if (key.starts_with("catalog.")
                    || key.starts_with("material.")
                    || key.starts_with("plywood.")
                    || key == "settings.profile"
                    || key.starts_with("setup.profile."))
                    && !matches!(
                        key,
                        "catalog.family.apply"
                            | "catalog.family.cancel"
                            | "plywood.apply"
                            | "plywood.cancel"
                    )
                {
                    self.app.widget_rects.get("setup.viewport")
                } else {
                    None
                }
            });
        if let Some(view) = view
            && !view.contains_rect(target)
        {
            self.events.extend([
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(
                        0.,
                        if target.top() < view.top() {
                            160.
                        } else {
                            -160.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ]);
            return false;
        }
        assert!(
            ctx.content_rect().contains_rect(target),
            "clipped {key}: {target:?}"
        );
        self.events.push(Event::PointerMoved(target.center()));
        for pressed in [true, false] {
            self.events.push(Event::PointerButton {
                pos: target.center(),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }
    fn capture(&mut self, ctx: &egui::Context, name: &str) -> bool {
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            image::RgbaImage::from_raw(
                image.size[0] as u32,
                image.size[1] as u32,
                image.pixels.iter().flat_map(|p| p.to_array()).collect(),
            )
            .unwrap()
            .save(self.output.join(format!("{name}.png")))
            .unwrap();
            self.screenshot = false;
            true
        } else {
            if !self.screenshot {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.screenshot = true;
            }
            false
        }
    }
}
impl eframe::App for Audit {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.append(&mut self.events);
        input.modifiers = input
            .events
            .iter()
            .find_map(|e| match e {
                Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.update(ctx, frame);
        ctx.request_repaint_after(Duration::from_millis(16));
        self.frames += 1;
        if self.frames < 24 {
            return;
        }
        let Some(action) = self.actions.pop_front() else {
            println!(
                "PASS native project materials {:?}: actual inputs, buffered drafts, exact thickness, save/reload equality and cancellation",
                ctx.content_rect().size()
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        if self.frames == 24 {
            eprintln!("Native action: {action:?}");
        }
        let done = match &action {
            Action::Click(key) => self.click(ctx, key),
            Action::Type(value) => {
                self.events.push(Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers {
                        ctrl: true,
                        command: true,
                        ..Modifiers::NONE
                    },
                });
                self.events.push(Event::Text(value.clone()));
                true
            }
            Action::Tab => {
                self.events.push(Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
                true
            }
            Action::Capture(name) => self.capture(ctx, name),
            Action::Unchanged => {
                assert_eq!(self.app.session.project(), &self.accepted);
                true
            }
            Action::DefaultsAccepted => {
                let p = self.app.session.project();
                assert_eq!(
                    p.plywood_defaults.as_ref().unwrap().general.as_deref(),
                    Some("walnut")
                );
                assert_eq!(p.revision, self.accepted.revision + 1);
                assert_eq!(p.stocks, self.accepted.stocks);
                self.accepted = p.clone();
                true
            }
            Action::Accept => {
                let p = self.app.session.project();
                assert_eq!(p.plywood_families.len(), 1);
                let family = &p.plywood_families[0];
                assert_eq!(family.name, "Walnut plywood");
                assert_eq!(family.variants.len(), 1);
                assert_eq!(family.variants[0].nominal_thickness, l("3/4"));
                let material = p.material(&family.variants[0].material_id).unwrap();
                assert_eq!(material.thickness, l("18.25625 mm"));
                assert_eq!(material.name, "Measured walnut sheet");
                assert_eq!(
                    p.materials[..self.accepted.materials.len()],
                    self.accepted.materials
                );
                assert_eq!(p.stocks, self.accepted.stocks);
                self.accepted = p.clone();
                true
            }
            Action::Escape => {
                self.events.push(Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
                true
            }
            Action::Saved => {
                persistence::load_project(&self.path).is_ok_and(|p| p == self.accepted)
            }
        };
        if done {
            self.frames = 0;
        } else {
            assert!(self.frames < 1800, "native action stalled");
            self.actions.push_front(action);
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&output).unwrap();
    let path = output.join(format!("catalog-{}.json", uuid::Uuid::new_v4()));
    let owners = args
        .get(4)
        .is_some_and(|arg| arg == "owners" || arg == "partial");
    let partial = args.get(4).is_some_and(|arg| arg == "partial");
    let construction = args.get(4).is_some_and(|arg| arg == "construction");
    let mut p = if owners {
        many(partial).0
    } else {
        defaults::empty_project()
    };
    if construction {
        let mut second = p.profiles[0].clone();
        second.id = "garage-method".into();
        second.name = "Garage build method".into();
        p.profiles.push(second);
    }
    let mut app = DesignerApp::new(p, Some(path.clone()));
    app.session.save_as(&path).unwrap();
    let accepted = app.session.project().clone();
    let mut actions = VecDeque::new();
    let click = |a: &mut VecDeque<Action>, key: &str| a.push_back(Action::Click(key.into()));
    let edit = |a: &mut VecDeque<Action>, key: &str, value: &str| {
        click(a, key);
        a.push_back(Action::Type(value.into()));
        a.push_back(Action::Tab);
    };
    for key in ["file.menu", "settings.project", "setup.tab.0"] {
        click(&mut actions, key);
    }
    actions.push_back(Action::Capture("defaults"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "plywood.bookcase.parts");
    actions.push_back(Action::Capture("bookcase-parts"));
    click(&mut actions, "plywood.parts.close");
    click(&mut actions, "plywood.bookcase.general");
    actions.push_back(Action::Capture("bookcase-options"));
    actions.push_back(Action::Escape);
    click(&mut actions, "project.materials");
    click(&mut actions, "catalog.family.add");
    edit(&mut actions, "catalog.family.name", "Walnut plywood");
    click(&mut actions, "catalog.family.appearance.picker");
    actions.push_back(Action::Capture("open-color-picker"));
    actions.push_back(Action::Escape);
    click(&mut actions, "catalog.variant.add");
    click(&mut actions, "catalog.variant.0.create");
    edit(
        &mut actions,
        "catalog.variant.0.name",
        "Measured walnut sheet",
    );
    edit(&mut actions, "catalog.variant.0.nominal", "3/4 in");
    edit(&mut actions, "catalog.variant.0.actual", "23/32 in");
    edit(&mut actions, "catalog.variant.0.allowance", "12");
    click(&mut actions, "catalog.variant.0.actual");
    actions.push_back(Action::Capture("new-sheet-draft"));
    actions.push_back(Action::Unchanged);
    click(&mut actions, "catalog.family.apply");
    actions.push_back(Action::Accept);
    actions.push_back(Action::Saved);
    actions.push_back(Action::Capture("accepted-sheet"));
    click(&mut actions, "catalog.variant.add");
    click(&mut actions, "catalog.variant.1.create");
    edit(
        &mut actions,
        "catalog.variant.1.name",
        "Cancelled thin walnut",
    );
    edit(&mut actions, "catalog.variant.1.nominal", "1/4 in");
    edit(&mut actions, "catalog.variant.1.actual", "7/32 in");
    actions.push_back(Action::Capture("thin-sheet-draft"));
    click(&mut actions, "catalog.family.cancel");
    actions.push_back(Action::Unchanged);
    click(&mut actions, "material.select");
    click(&mut actions, "material.select.walnut34");
    click(&mut actions, "material.walnut34.appearance.picker");
    actions.push_back(Action::Capture("hardwood-picker"));
    actions.push_back(Action::Escape);
    actions.push_back(Action::Unchanged);
    actions.push_back(Action::Saved);
    if owners {
        actions.clear();
        for key in [
            "file.menu",
            "settings.project",
            "setup.tab.0",
            "plywood.project.general",
            "plywood.project.general.option.walnut",
        ] {
            click(&mut actions, key);
        }
        actions.push_back(Action::Capture("owner-summary"));
        actions.push_back(Action::Unchanged);
        click(&mut actions, "plywood.cancel");
        actions.push_back(Action::Unchanged);
        for key in [
            "plywood.project.general",
            "plywood.project.general.option.walnut",
            "plywood.apply",
        ] {
            click(&mut actions, key);
        }
        actions.push_back(Action::DefaultsAccepted);
        actions.push_back(Action::Capture("owner-accepted"));
        actions.push_back(Action::Saved);
    }
    if construction {
        actions.clear();
        for key in ["file.menu", "settings.project", "setup.tab.2"] {
            click(&mut actions, key);
        }
        actions.push_back(Action::Capture("construction"));
        click(&mut actions, "settings.profile");
        actions.push_back(Action::Capture("construction-methods"));
        click(&mut actions, "settings.profile.garage-method");
        click(&mut actions, "setup.profile.garage-method.case");
        actions.push_back(Action::Capture("construction-fallback"));
        actions.push_back(Action::Escape);
        actions.push_back(Action::Unchanged);
    }
    eframe::run_native(
        "SawDraft project materials audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                accepted,
                output,
                path,
                actions,
                events: vec![],
                frames: 0,
                screenshot: false,
            }))
        }),
    )
}

fn catalog(p: &mut Project) {
    for family in ["birch", "walnut", "maple"] {
        let mut variants = vec![];
        for (nominal, suffix) in [("3/4", "34"), ("1/4", "14"), ("5/8", "58"), ("1/2", "12")] {
            let mut m = p.material("ply34").unwrap().clone();
            m.id = format!("{family}-{suffix}");
            m.name = format!("{family} measured {nominal}");
            m.nominal = nominal.into();
            m.thickness = l(nominal);
            m.rough_thickness = m.thickness;
            variants.push(PlywoodVariant {
                nominal_thickness: l(nominal),
                material_id: m.id.clone(),
            });
            let mut stock = p
                .stocks
                .iter()
                .find(|s| s.material_id == "ply34")
                .unwrap()
                .clone();
            stock.id = format!("offer-{}", m.id);
            stock.material_id = m.id.clone();
            stock.price_cents = Some(6500);
            p.stocks.push(stock);
            p.materials.push(m);
        }
        p.plywood_families.push(PlywoodFamily {
            id: family.into(),
            name: family.into(),
            variants,
            appearance: None,
        });
    }
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("birch".into()),
        ..Default::default()
    });
}

fn many(partial: bool) -> (Project, Vec<String>) {
    let mut p = defaults::legacy_project();
    catalog(&mut p);
    p.rooms[0].width = l("700");
    p.rooms[0].ceiling = l("108");
    let mut run = Run::new("Fourteen logical bookcases", RunKind::Wall);
    run.id = "wall".into();
    run.length = l("600");
    run.fitting_allowance = Length::ZERO;
    p.rooms[0].runs = vec![run];
    let mut roots = vec![];
    for i in 0..14 {
        let (next, root) =
            bookcase::add(&p, "wall", 0, l(&(i * 40).to_string()), l("30"), None).unwrap();
        p = next;
        roots.push(root);
    }
    for (i, root) in roots.iter().enumerate().skip(12) {
        if partial && i == 12 {
            // Portable/imported direct pin must also be recognized as an exception.
            p.cabinet_mut(root).unwrap().plywood_context.insert(
                MaterialRole::Back,
                PlywoodChoice::MaterialId("birch-14".into()),
            );
        } else {
            p.cabinet_mut(root).unwrap().plywood_general_id = Some("birch".into());
        }
    }
    let s = Session::new(p);
    assert!(
        !s.design()
            .issues
            .iter()
            .any(|i| i.severity == Severity::Error),
        "invalid fixture: {:?}",
        s.design().issues
    );
    for root in &roots {
        assert_eq!(
            bookcase::group(s.project(), root)
                .unwrap()
                .2
                .columns
                .iter()
                .flat_map(|c| &c.modules)
                .count(),
            2
        );
    }
    (s.project().clone(), roots)
}
