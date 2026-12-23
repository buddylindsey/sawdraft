//! Native resolution/failure evidence: WIDTH HEIGHT OUTPUT [sink|review|prices|hidden|closed-prices|hidden-workshop] (isolated audit files).
#[cfg(feature = "gui")]
fn main() -> eframe::Result {
    use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
    use sawdraft::{
        application::transitions::{TransitionCommand, TransitionOutcome},
        defaults,
        measure::Length,
        model::*,
        ui::DesignerApp,
    };
    use std::{path::PathBuf, time::Duration};
    struct Audit {
        app: DesignerApp,
        sink: bool,
        review: bool,
        prices: bool,
        closed_prices: bool,
        workshop: Option<String>,
        hidden: Option<(String, String)>,
        output: PathBuf,
        phase: usize,
        frames: usize,
        pending: Vec<Event>,
        deferred: Vec<Event>,
        pointer_down: Option<egui::Pos2>,
        shot: Option<String>,
        focus: Option<egui::Id>,
        last_action: std::time::Instant,
    }
    impl Audit {
        fn reveal(&mut self, key: &str) -> bool {
            let target = self.app.widget_rects[key];
            let view = self.app.widget_rects[if key.starts_with("workshop.")
                || key.starts_with("plans.")
            {
                "workshop.viewport"
            } else {
                "details.viewport"
            }];
            if view.shrink(12.).contains(target.center()) {
                return true;
            }
            self.pending = vec![
                Event::PointerMoved(view.center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(
                        0.,
                        if target.center().y < view.center().y {
                            60.
                        } else {
                            -60.
                        },
                    ),
                    modifiers: Modifiers::NONE,
                },
            ];
            self.last_action = std::time::Instant::now();
            false
        }
        fn click(&mut self, key: &str, pressed: bool) {
            let pos = if pressed {
                let pos = self.app.widget_rects[key].center();
                self.pointer_down = Some(pos);
                pos
            } else {
                self.pointer_down.take().expect("release follows press")
            };
            // Move before pressing, as a real pointer does. Combining a large
            // move and press can be interpreted as dragging the scroll area.
            self.pending = vec![Event::PointerMoved(pos)];
            self.deferred = vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }];
        }
        fn type_text(&mut self, text: &str) {
            self.pending = vec![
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
            ];
        }
        fn capture(&mut self, ctx: &egui::Context, name: &str) {
            self.shot = Some(name.into());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
    }
    impl eframe::App for Audit {
        fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
            raw.events.append(&mut self.pending);
            std::mem::swap(&mut self.pending, &mut self.deferred);
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            self.app.show(ctx);
            for key in &self.app.activated_controls {
                println!("ACTIVATED {} {key}", self.phase);
            }
            ctx.request_repaint_after(Duration::from_millis(20));
            self.frames += 1;
            assert!(self.frames < 3000, "native audit timed out");
            if let Some(name) = self.shot.clone() {
                if let Some(image) = ctx.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        Event::Screenshot { image, .. } => Some(image.clone()),
                        _ => None,
                    })
                }) {
                    let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    image::save_buffer(
                        self.output.join(format!("{name}.png")),
                        &bytes,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    self.shot = None;
                    println!("CAPTURE {name}");
                }
                return;
            }
            if self.last_action.elapsed() < Duration::from_millis(250) {
                return;
            }
            println!("PHASE {} selected {:?}", self.phase, self.app.cabinet_id);
            if self.review && self.phase == 4 {
                self.phase = 100;
            }
            if self.prices && self.phase == 0 {
                self.phase = 200;
            }
            if self.hidden.is_some() && self.phase == 0 {
                self.phase = 300;
            }
            if self.workshop.is_some() && self.phase == 0 {
                self.phase = 400;
            }
            match self.phase {
                400..=431 => {
                    let prefix = self.workshop.clone().unwrap();
                    let cut = format!("{prefix}.correction.cut");
                    let header = format!("{prefix}.correction.open");
                    let submit = format!("{prefix}.correction.correct");
                    let target = match self.phase {
                        400 | 401 => Some("destination.Plans"),
                        402 | 403 | 416 | 417 => Some("plans.recorded_work"),
                        404 | 405 | 414 | 415 => Some(header.as_str()),
                        406 | 407 => Some(cut.as_str()),
                        410 | 411 | 426 | 427 => Some(submit.as_str()),
                        422 | 423 => Some("transition.fix_input"),
                        _ => None,
                    };
                    if let Some(target) = target {
                        if self.phase.is_multiple_of(2)
                            && (target.starts_with("workshop.") || target.starts_with("plans."))
                            && !self.reveal(target)
                        {
                            return;
                        }
                        self.click(target, self.phase.is_multiple_of(2));
                    } else {
                        match self.phase {
                            408 => {
                                self.focus = ctx.memory(|m| m.focused());
                                self.type_text("999");
                            }
                            412 => assert!(self.app.pending_transition().is_none()),
                            418 => {
                                assert!(!self.app.widget_rects.contains_key(&cut));
                                self.capture(ctx, "workshop-input-hidden");
                            }
                            419 => self
                                .app
                                .queue_save_as_choice(Some(self.output.join("copy.json"))),
                            420 => {
                                assert_eq!(
                                    self.app.transition_outcome(),
                                    TransitionOutcome::BlockedInput
                                );
                                assert!(!self.output.join("copy.json").exists());
                                assert!(self.app.widget_rects.contains_key(&cut));
                                if !self.reveal(&cut) {
                                    return;
                                }
                                self.capture(ctx, "workshop-input-revealed");
                            }
                            424 => {
                                assert_eq!(ctx.memory(|m| m.focused()), self.focus);
                                self.type_text("0");
                            }
                            428 => {
                                assert_eq!(
                                    self.app.session.path.as_ref(),
                                    Some(&self.output.join("copy.json"))
                                );
                                assert!(self.app.pending_transition().is_none());
                                let saved = sawdraft::persistence::load_project(
                                    &self.output.join("copy.json"),
                                )
                                .unwrap();
                                let id = prefix.strip_prefix("workshop.progress.").unwrap();
                                assert_eq!(saved.progress[id].quantities(1), (0, 0));
                                self.capture(ctx, "workshop-copy-completed");
                            }
                            429 => {
                                println!(
                                    "PASS hidden workshop correction revealed, focused and repaired in original Save As"
                                );
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            _ => {}
                        }
                    }
                }
                300..=317 => {
                    let (cabinet, field) = self.hidden.clone().unwrap();
                    match self.phase {
                        300 => self.click(&format!("drawing.{cabinet}"), true),
                        301 => self.click(&format!("drawing.{cabinet}"), false),
                        302 | 303 => {
                            if self.phase == 302 && !self.reveal("full.individual") {
                                return;
                            }
                            self.click("full.individual", self.phase == 302);
                        }
                        304 | 305 => {
                            assert!(
                                self.app.widget_rects.contains_key(&field),
                                "opening Individual drawer heights must render {field}"
                            );
                            if self.phase == 304 && !self.reveal(&field) {
                                return;
                            }
                            self.click(&field, self.phase == 304);
                        }
                        306 => {
                            assert!(ctx.wants_keyboard_input(), "drawer field must have focus");
                            self.type_text("1/");
                        }
                        307 => {
                            self.focus = ctx.memory(|m| m.focused());
                            self.pending = vec![Event::Key {
                                key: Key::Enter,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers::NONE,
                            }];
                        }
                        308 | 309 => {
                            if self.phase == 308 && !self.reveal("full.individual") {
                                return;
                            }
                            self.click("full.individual", self.phase == 308);
                        }
                        310 => {
                            assert!(!self.app.widget_rects.contains_key(&field));
                            self.app
                                .queue_save_as_choice(Some(self.output.join("copy.json")));
                        }
                        311 => {
                            assert_eq!(
                                self.app.transition_outcome(),
                                TransitionOutcome::BlockedInput
                            );
                            assert!(self.app.widget_rects.contains_key(&field));
                            assert!(!self.app.widget_rects.contains_key("full.offset"));
                            if !self.reveal(&field) {
                                return;
                            }
                            self.capture(ctx, "hidden-input-revealed");
                        }
                        312 => self.click("transition.fix_input", true),
                        313 => self.click("transition.fix_input", false),
                        314 => {
                            assert_eq!(ctx.memory(|m| m.focused()), self.focus);
                            self.type_text("7");
                        }
                        315 => {
                            self.pending = vec![Event::Key {
                                key: Key::Enter,
                                physical_key: None,
                                pressed: true,
                                repeat: false,
                                modifiers: Modifiers::NONE,
                            }]
                        }
                        316 => {
                            assert_eq!(
                                self.app.session.path.as_ref(),
                                Some(&self.output.join("copy.json"))
                            );
                            assert!(self.app.pending_transition().is_none());
                            assert_eq!(
                                self.app
                                    .session
                                    .project()
                                    .cabinet(&cabinet)
                                    .unwrap()
                                    .2
                                    .sections[0]
                                    .fronts[0]
                                    .height,
                                Some(Length::whole(7))
                            );
                            self.capture(ctx, "hidden-input-repaired");
                        }
                        _ => {
                            println!(
                                "PASS hidden input revealed, focused and repaired in original Save As"
                            );
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }

                200 => self.click("destination.Shopping", true),
                201 => self.click("destination.Shopping", false),
                202 => self.click("project.catalog", true),
                203 => self.click("project.catalog", false),
                204 | 205 => {
                    let key = self
                        .app
                        .widget_rects
                        .keys()
                        .find(|k| k.starts_with("shopping.price.stock."))
                        .unwrap()
                        .clone();
                    self.click(&key, self.phase == 204);
                }
                206 => self.type_text("1/"),
                207 if self.closed_prices => {
                    self.focus = ctx.memory(|m| m.focused());
                    self.pending = vec![Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }];
                    self.phase = 349;
                }
                350 => self.click("shopping.prices.close", true),
                351 => self.click("shopping.prices.close", false),
                352 => {
                    assert!(!self.app.widget_rects.contains_key("shopping.prices.close"));
                    self.capture(ctx, "price-window-closed-before-save");
                }
                353 => {
                    self.app
                        .queue_save_as_choice(Some(self.output.join("copy.json")));
                    self.phase = 207;
                }
                207 => {
                    self.focus = ctx.memory(|m| m.focused());
                    self.app
                        .queue_save_as_choice(Some(self.output.join("copy.json")));
                }
                208 => {
                    assert_eq!(
                        self.app.transition_outcome(),
                        TransitionOutcome::BlockedInput
                    );
                    self.capture(ctx, "price-input-pending");
                }
                209..=212 => {
                    let rect =
                        egui::containers::AreaState::load(ctx, egui::Id::new("Enter prices"))
                            .unwrap()
                            .rect();
                    let pos = egui::pos2(
                        if self.phase <= 210 {
                            rect.right() - 17.
                        } else {
                            rect.left() + 17.
                        },
                        rect.top() + 17.,
                    );
                    self.pending = vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed: self.phase % 2 == 1,
                            modifiers: Modifiers::NONE,
                        },
                    ];
                }
                213 => {
                    assert!(
                        self.app
                            .widget_rects
                            .keys()
                            .any(|k| k.starts_with("shopping.price.stock."))
                    );
                    self.capture(ctx, "price-window-retained");
                }
                214 => self.click("transition.fix_input", true),
                215 => self.click("transition.fix_input", false),
                216 => {
                    assert_eq!(ctx.memory(|m| m.focused()), self.focus);
                    self.type_text("12.34");
                }
                217 => {
                    self.pending = vec![Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }]
                }
                218 => {
                    assert_eq!(
                        self.app.session.path.as_ref(),
                        Some(&self.output.join("copy.json"))
                    );
                    assert!(self.app.pending_transition().is_none());
                    self.capture(ctx, "price-copy-completed");
                }
                100 => self.click("cabinet.depth", true),
                101 => self.click("cabinet.depth", false),
                102 => self.type_text("1/"),
                103 => {
                    self.focus = ctx.memory(|m| m.focused());
                    self.click("cabinet.width", true);
                }
                104 => self.click("cabinet.width", false),
                105 => self.type_text("42"),
                106 => {
                    self.app
                        .queue_save_as_choice(Some(self.output.join("copy.json")));
                }
                107 => {
                    self.phase = 111;
                }
                112 => {
                    assert_eq!(
                        self.app.transition_outcome(),
                        TransitionOutcome::ReviewRequired
                    );
                    self.capture(ctx, "review-with-depth-error");
                }
                113 => self.click("preview.apply", true),
                114 => self.click("preview.apply", false),
                115 => {
                    assert_eq!(
                        self.app.transition_outcome(),
                        TransitionOutcome::BlockedInput
                    );
                    assert_eq!(
                        self.app.session.project().cabinet("base").unwrap().2.width,
                        Length::whole(42)
                    );
                    assert!(self.app.widget_rects.contains_key("error.cabinet.depth"));
                    self.capture(ctx, "remaining-depth-error");
                }
                116 => self.click("transition.fix_input", true),
                117 => self.click("transition.fix_input", false),
                118 => {}
                119 => {
                    assert_eq!(ctx.memory(|m| m.focused()), self.focus);
                    self.type_text("25");
                }
                120 => {
                    self.pending = vec![Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }];
                }
                121 => {
                    if self.app.transition_outcome() == TransitionOutcome::ReviewRequired {
                        self.click("preview.apply", true);
                    }
                }
                122 => {
                    if self.app.transition_outcome() == TransitionOutcome::ReviewRequired {
                        self.click("preview.apply", false);
                    }
                }
                123 => {
                    assert_eq!(
                        self.app.session.path.as_ref(),
                        Some(&self.output.join("copy.json"))
                    );
                    assert_eq!(
                        self.app.session.project().cabinet("base").unwrap().2.depth,
                        Length::whole(25)
                    );
                    assert!(self.app.pending_transition().is_none());
                    self.capture(ctx, "completed-copy");
                }
                0 => self.click("drawing.base", true),
                1 => self.click("drawing.base", false),
                2 | 3 => {}
                4 => {
                    let field = if self.sink {
                        "cabinet.sink.0.depth"
                    } else {
                        "cabinet.width"
                    };
                    if !self.reveal(field) {
                        return;
                    }
                    self.click(field, true);
                }
                5 => self.click(
                    if self.sink {
                        "cabinet.sink.0.depth"
                    } else {
                        "cabinet.width"
                    },
                    false,
                ),
                6 => self.type_text("1/"),
                7 => {
                    self.focus = ctx.memory(|m| m.focused());
                    self.app
                        .queue_save_as_choice(Some(self.output.join("copy.json")));
                }
                8 => {
                    if self.sink && !self.reveal("cabinet.sink.0.details") {
                        return;
                    }
                    assert_eq!(
                        self.app.transition_outcome(),
                        TransitionOutcome::BlockedInput
                    );
                    for key in [
                        "transition.fix_input",
                        "transition.keep_previous",
                        "transition.cancel",
                    ] {
                        assert!(ctx.content_rect().contains_rect(self.app.widget_rects[key]));
                    }
                    self.capture(ctx, "resolution");
                }
                9 => self.click(
                    if self.sink {
                        "cabinet.sink.0.details"
                    } else {
                        "details.close"
                    },
                    true,
                ),
                10 => self.click(
                    if self.sink {
                        "cabinet.sink.0.details"
                    } else {
                        "details.close"
                    },
                    false,
                ),
                11 => self.click("destination.Plans", true),
                12 => self.click("destination.Plans", false),
                13 => self.click("undo", true),
                14 => self.click("undo", false),
                15 => {
                    assert_eq!(self.app.destination, sawdraft::ui::Destination::Design);
                    assert!(self.app.widget_rects.contains_key(if self.sink {
                        "cabinet.sink.0.depth"
                    } else {
                        "cabinet.width"
                    }));
                    if self.sink {
                        assert_eq!(
                            self.app.session.project().cabinet("base").unwrap().2.sinks[0].shape,
                            SinkShape::Rectangular
                        );
                    }
                    assert_eq!(
                        self.app.transition_outcome(),
                        TransitionOutcome::BlockedInput
                    );
                    self.click("transition.fix_input", true);
                }
                16 => self.click("transition.fix_input", false),
                17 => {
                    assert_eq!(ctx.memory(|m| m.focused()), self.focus);
                    self.app.cancel_transition();
                    self.type_text(if self.sink { "21" } else { "42" });
                }
                18 => self.app.request_transition(TransitionCommand::Leave),
                19 => {
                    if !matches!(self.app.transition_outcome(), TransitionOutcome::Failed(_)) {
                        return;
                    }
                    assert!(self.app.widget_rects.contains_key("autosave.retry"));
                    assert_eq!(
                        if self.sink {
                            self.app.session.project().cabinet("base").unwrap().2.sinks[0].depth
                        } else {
                            self.app.session.project().cabinet("base").unwrap().2.width
                        },
                        Length::whole(if self.sink { 21 } else { 42 })
                    );
                    if self.sink && !self.reveal("cabinet.sink.0.depth") {
                        return;
                    }
                    self.capture(ctx, "failure");
                }
                _ => {
                    println!(
                        "PASS {}",
                        if self.prices {
                            "price window retained through close/collapse attempts, Fix it focus, original copy completed"
                        } else if self.review {
                            "first Save As proposal, retained depth error, Fix it focus, original Save As completed"
                        } else {
                            "native invalid input, preserved editor, Fix it focus, corrected measurement, failed leave"
                        }
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            self.phase += 1;
            self.last_action = std::time::Instant::now();
        }
    }
    let args: Vec<_> = std::env::args().collect();
    let width: f32 = args[1].parse().unwrap();
    let height: f32 = args[2].parse().unwrap();
    let output = PathBuf::from(&args[3]).canonicalize().unwrap();
    let mut project = defaults::legacy_project();
    project.rooms[0].ceiling = Length::whole(108);
    let mut run = Run::new("Library with a long descriptive wall name", RunKind::Wall);
    run.id = "run".into();
    run.length = Length::whole(180);
    run.fitting_allowance = Length::ZERO;
    let sink = args.get(4).is_some_and(|mode| mode == "sink");
    let mut cabinet = Cabinet::preset(
        if sink {
            CabinetKind::Sink
        } else {
            CabinetKind::Base
        },
        "Base",
    );
    cabinet.id = "base".into();
    cabinet.width = Length::whole(36);
    if sink {
        cabinet.sinks.push(Sink {
            id: "audit-sink".into(),
            name: "Measured sink".into(),
            mount: SinkMount::Undermount,
            shape: SinkShape::Rectangular,
            faucet_count: 1,
            faucet_style: FaucetStyle::Compact,
            width: Length::whole(30),
            depth: Length::whole(20),
            bowl_width: None,
            bowl_front_back: None,
            bowl_depth: None,
            minimum_cabinet: None,
            center_x: Length::whole(18),
            center_y: Length::whole(12),
            clearance: "1/2".parse().unwrap(),
            source: String::new(),
            installation_verified: false,
            support: None,
            plumbing: vec![],
            apron: None,
        });
    }
    run.cabinets.push(cabinet);
    project.rooms[0].runs = vec![run];
    let hidden = if args.get(4).is_some_and(|mode| mode == "hidden") {
        project.rooms[0].runs[0].cabinets.clear();
        let gap =
            sawdraft::layout::gaps(&project, "run", 0, Length::ZERO, Length::whole(35))[0].clone();
        let (next, id) = sawdraft::full_height::add(
            &project,
            &gap,
            &sawdraft::full_height::Options {
                height: Some(Length::whole(96)),
                ..Default::default()
            },
        )
        .unwrap();
        project = next;
        let front = &sawdraft::full_height::group(&project, &id)
            .unwrap()
            .3
            .sections[0]
            .fronts[0]
            .id;
        Some((id.clone(), format!("full.drawer.{front}")))
    } else {
        None
    };
    let mut app = DesignerApp::new(project, None);
    let workshop = if args.get(4).is_some_and(|mode| mode == "hidden-workshop") {
        let part = app
            .session
            .design()
            .parts
            .iter()
            .find(|p| p.ready)
            .unwrap()
            .id
            .clone();
        app.session.record_part_quantities(&part, 1, 0).unwrap();
        Some(format!("workshop.progress.{part}"))
    } else {
        None
    };
    let review = args.get(4).is_some_and(|mode| mode == "review");
    if review {
        let mut candidate = app.session.project().clone();
        candidate.cabinet_mut("base").unwrap().width = Length::whole(42);
        let preview = app.session.preview_project(candidate);
        let id = app
            .session
            .design()
            .parts
            .iter()
            .find(|part| {
                part.ready
                    && preview
                        .design()
                        .parts
                        .iter()
                        .find(|next| next.id == part.id)
                        .is_some_and(|next| next.width != part.width || next.length != part.length)
            })
            .unwrap()
            .id
            .clone();
        app.session.mark_progress(&id, BuildState::Cut).unwrap();
    }
    app.session.save_as(&output.join("original.json")).unwrap();
    app.set_autosave_clock(Box::new(|| Duration::ZERO));
    app.set_autosave_writer(Box::new(|_, _| {
        Err("Deliberately unavailable audit storage".into())
    }));
    eframe::run_native(
        "SawDraft transition audit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([width, height]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(Audit {
                app,
                sink,
                hidden,
                review,
                prices: args
                    .get(4)
                    .is_some_and(|mode| mode == "prices" || mode == "closed-prices"),
                closed_prices: args.get(4).is_some_and(|mode| mode == "closed-prices"),
                workshop,
                output,
                phase: 0,
                frames: 0,
                pending: vec![],
                deferred: vec![],
                pointer_down: None,
                shot: None,
                focus: None,
                last_action: std::time::Instant::now(),
            }))
        }),
    )
}
#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("The native transition audit requires --features gui.");
    std::process::exit(1);
}
