use super::*;
struct DimensionLabel {
    text: String,
    anchor: Pos2,
    above: bool,
    key: String,
}
impl DesignerApp {
    pub(super) fn clean_elevation_preview(&self) -> bool {
        self.elevation_preview
            && self.destination == Destination::Design
            && self.workspace == Workspace::Elevation
            && crate::layout::run(self.session.project(), &self.run_id).is_some()
    }

    fn elevation_dimension_label(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        label: DimensionLabel,
        occupied: &mut Vec<(Rect, String, f32, bool)>,
    ) {
        if self.widget_rects.contains_key(&label.key) {
            return;
        }
        if label.key.starts_with("dimension.width.")
            && occupied.iter().any(|(_, text, x, width)| {
                *width && text == &label.text && (*x - label.anchor.x).abs() < 0.1
            })
        {
            return;
        }
        let clip = painter.clip_rect().shrink(3.);
        let font = appearance::bold(
            ui.ctx(),
            if ui.ctx().content_rect().width() < 1200. {
                14.
            } else {
                16.
            },
        );
        let mut job =
            egui::text::LayoutJob::simple(label.text.clone(), font, appearance::INK, clip.width());
        job.wrap.max_rows = 1;
        job.wrap.overflow_character = Some('…');
        let galley = painter.layout_job(job);
        let size = galley.size();
        let x = label
            .anchor
            .x
            .clamp(clip.left() + size.x / 2., clip.right() - size.x / 2.);
        let direction = if label.above { -1. } else { 1. };
        let mut bounds = Rect::NOTHING;
        for lane in 0..4 {
            let y = (label.anchor.y + direction * (size.y / 2. + 4. + lane as f32 * (size.y + 6.)))
                .clamp(clip.top() + size.y / 2., clip.bottom() - size.y / 2.);
            let candidate = Rect::from_center_size(Pos2::new(x, y), size);
            if !occupied
                .iter()
                .any(|(prior, _, _, _)| prior.expand(5.).intersects(candidate))
            {
                bounds = candidate;
                break;
            }
        }
        if !bounds.is_positive() {
            return;
        }
        if (bounds.center().x - label.anchor.x).abs() > 1.
            || (bounds.center().y - label.anchor.y).abs() > size.y + 7.
        {
            painter.line_segment(
                [label.anchor, bounds.center()],
                Stroke::new(1., appearance::BORDER),
            );
        }
        painter.rect_filled(bounds.expand2(Vec2::new(3., 2.)), 2., appearance::PAPER);
        painter.galley(bounds.min, galley, appearance::INK);
        let response = ui.interact(bounds, egui::Id::new(&label.key), Sense::hover());
        self.remember(&label.key, &response);
        response.on_hover_text(&label.text);
        occupied.push((
            bounds,
            label.text,
            label.anchor.x,
            label.key.starts_with("dimension.width."),
        ));
    }
    fn elevation_tools(&mut self, ui: &mut egui::Ui, run: &Run) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if self.elevation_preview {
                "Back to design"
            } else {
                "Preview"
            };
            let r = ui.add(
                egui::Button::new(egui::RichText::new(label).color(Color32::WHITE))
                    .fill(appearance::GREEN),
            );
            self.remember("drawing.preview", &r);
            if r.clicked() {
                self.elevation_preview = !self.elevation_preview;
                self.drag_start = None;
            }
            if self.button(ui, "drawing.fit", "Fit") {
                self.zoom = 1.;
                self.pan = Vec2::ZERO;
            }
            if self.button(ui, "drawing.zoom_in", "+") {
                self.zoom = (self.zoom * 1.2).min(12.);
            }
            if self.button(ui, "drawing.zoom_out", "−") {
                self.zoom = (self.zoom / 1.2).max(0.15);
            }
            if !self.elevation_preview {
                let checks = ui.selectable_label(
                    self.show_checks,
                    format!("Project checks ({})", self.review_task_count()),
                );
                self.remember("checks.toggle", &checks);
                if checks.clicked() {
                    self.show_checks = !self.show_checks;
                }
                let details = ui.selectable_label(
                    self.show_fit_details,
                    if run.kind == RunKind::Island {
                        "Island fit"
                    } else {
                        "Wall fit"
                    },
                );
                self.remember("layout.fit_details", &details);
                if details.clicked() {
                    self.show_fit_details = !self.show_fit_details;
                }
            }
        });
    }
    pub(super) fn drawing(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.workspace == Workspace::Elevation {
            if let Some((_, run)) = crate::layout::run(project, &self.run_id) {
                let label = if run.kind == RunKind::Island {
                    match self.island_view {
                        Some(drawing::IslandView::Top) => "Top down",
                        Some(drawing::IslandView::Left) => "Left end",
                        Some(drawing::IslandView::Right) => "Right end",
                        None => {
                            if self.face == 0 {
                                "Front elevation"
                            } else {
                                "Back elevation"
                            }
                        }
                    }
                } else {
                    "Elevation"
                };
                let title = format!("{} · {}", run.name, label);
                if ui.available_width() < 850. {
                    let heading =
                        ui.add(egui::Label::new(egui::RichText::new(&title).heading()).truncate());
                    self.remember("drawing.title", &heading);
                    heading.on_hover_text(&title);
                    ui.horizontal(|ui| self.elevation_tools(ui, run));
                } else {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width()
                            - if self.elevation_preview { 330. } else { 560. })
                        .max(160.);
                        let heading = ui.allocate_ui_with_layout(
                            Vec2::new(width, 34.),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(egui::RichText::new(&title).heading())
                                        .truncate(),
                                )
                                .on_hover_text(&title);
                            },
                        );
                        self.widget_rects
                            .insert("drawing.title".into(), heading.response.rect);
                        self.elevation_tools(ui, run);
                    });
                }
                if run.kind == RunKind::Island {
                    self.island_view_controls(ui, run);
                }
                if self.show_fit_details && !self.elevation_preview {
                    self.simple_wall_fit(ui, project);
                }
            } else {
                self.elevation_preview = false;
                self.setup_guidance(ui, project);
            }
        }
        if self.workspace == Workspace::Cabinet {
            ui.horizontal_wrapped(|ui| {
                if self.workspace == Workspace::Cabinet {
                    for (v, label) in [
                        (View::Front, "Front"),
                        (View::Back, "Back"),
                        (View::Left, "Left"),
                        (View::Right, "Right"),
                        (View::Top, "Top"),
                        (View::Bottom, "Bottom"),
                        (View::Section, "Section"),
                    ] {
                        let r = ui.selectable_label(self.view == v && !self.part_view, label);
                        self.remember(format!("view.{label}"), &r);
                        if r.clicked() {
                            self.view = v;
                            self.part_view = false;
                            self.zoom = 1.;
                            self.pan = Vec2::ZERO;
                        }
                    }
                    if self
                        .session
                        .design()
                        .parts
                        .iter()
                        .any(|p| p.id == self.selected)
                    {
                        ui.selectable_value(&mut self.part_view, true, "Selected part");
                    }
                }
                ui.checkbox(&mut self.dimensions, "Dimensions");
                if self.button(ui, "drawing.fit", "Fit view") {
                    self.zoom = 1.;
                    self.pan = Vec2::ZERO;
                }
            });
        }
        if self.workspace == Workspace::Cabinet && self.cabinet_id.is_none() {
            ui.label("Select a cabinet in the project tree, or add a preset.");
            return;
        }
        let preview = self.clean_elevation_preview();
        let mut scene = if self.island_projection_active() {
            drawing::island_scene(
                self.session.project(),
                self.session.design(),
                &self.run_id,
                self.island_view.unwrap(),
                if preview { None } else { Some(&self.selected) },
                self.dimensions && !preview,
                self.layout_band_upper,
            )
        } else if self.workspace == Workspace::Elevation {
            drawing::elevation_scene_band(
                self.session.project(),
                self.session.design(),
                &self.run_id,
                self.face,
                if preview { None } else { Some(&self.selected) },
                self.dimensions && !preview,
                self.layout_band_upper,
            )
        } else if self.part_view {
            drawing::part_scene(
                self.session.project(),
                self.session.design(),
                &self.selected,
                self.dimensions,
            )
        } else {
            drawing::cabinet_scene(
                self.session.project(),
                self.session.design(),
                self.cabinet_id.as_deref().unwrap_or(""),
                self.view,
                Some(&self.selected),
                self.dimensions,
            )
        };
        if self.workspace == Workspace::Elevation && !preview && !self.island_projection_active() {
            refrigerator_upper_targets(&mut scene, self.session.project(), &self.run_id, self.face);
        }
        if preview {
            let guide = |id: &str| {
                id.starts_with("gap:")
                    || project.rooms.iter().flat_map(|r| &r.runs).any(|r| {
                        r.built_ins.iter().any(|g| g.id == id)
                            || r.appliance_openings
                                .iter()
                                .any(|o| o.id == id && o.reserved_space)
                    })
            };
            scene.shapes.retain(|shape| match shape {
                Shape::Text { .. } => false,
                Shape::Polygon { id, .. } => !id.as_deref().is_some_and(guide),
                Shape::Rect { id, label, .. } => {
                    label != drawing::APPLIANCE_CAPTION
                        && !label.starts_with("Reserved ")
                        && !id.as_deref().is_some_and(guide)
                }
                _ => true,
            });
        }
        if self.workspace == Workspace::Elevation {
            let available = ui.available_size();
            ui.allocate_ui_with_layout(
                Vec2::new(available.x, (available.y - 30.).max(100.)),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.paint_scene(ui, scene, project),
            );
            let hint = if self.status.starts_with("Now editing ") {
                // The toolbar shows the complete destination on every workspace.
                "File and folder details are also available in Project."
            } else if preview {
                "Preview · scroll to zoom, middle-drag to pan. Back to design restores the editing tools."
            } else if self.island_projection_active() && !self.status.is_empty() {
                self.status.as_str()
            } else if self.island_projection_active() {
                "Cabinet envelopes · countertop hidden. Click to edit or add. Use Front/Back to drag and arrange."
            } else if self.status.is_empty() {
                "Click to edit · Ctrl/⌘+click cabinets to select several · Drag one to arrange · Click empty space to add."
            } else {
                self.status.as_str()
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(hint)
                        .size(14.)
                        .color(Color32::from_rgb(83, 91, 82)),
                )
                .truncate(),
            )
            .on_hover_text(hint);
        } else {
            self.paint_scene(ui, scene, project);
        }
    }
    pub(super) fn paint_scene(&mut self, ui: &mut egui::Ui, scene: Scene, project: &mut Project) {
        self.render_scene(ui, scene, project, true);
    }
    fn render_scene(
        &mut self,
        ui: &mut egui::Ui,
        scene: Scene,
        project: &mut Project,
        interactive: bool,
    ) {
        let preview = interactive && self.clean_elevation_preview();
        let projection = interactive && self.island_projection_active();
        let scene = scene.present(self.units);
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::new(100., 100.)),
            if interactive {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            },
        );
        if interactive {
            self.remember("drawing.canvas", &response);
        }
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6., appearance::PAPER);
        let scale = ((rect.width() - 32.) / scene.width.max(1.) as f32)
            .min((rect.height() - 32.) / scene.height.max(1.) as f32)
            * self.zoom;
        let origin = rect.center()
            - Vec2::new(scene.width as f32, scene.height as f32) * scale / 2.
            + self.pan;
        if interactive && response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                self.zoom = (self.zoom * (scroll * 0.002).exp()).clamp(0.15, 12.);
            }
        }
        if interactive && response.dragged_by(egui::PointerButton::Middle) {
            self.pan += response.drag_delta();
        }
        let point = |x: f64, y: f64| origin + Vec2::new(x as f32 * scale, y as f32 * scale);
        let mut hits: Vec<(Rect, Vec<Pos2>, String)> = Vec::new();
        let mut shelf_hits: Vec<(Rect, Vec<Pos2>, String)> = Vec::new();
        let mut text_bounds: Vec<Rect> = vec![];
        let mut dimension_bounds = vec![];
        let mut selected_caption = None;
        let mut styled_windows: Vec<(Rect, String, String)> = vec![];
        let mut styled_appliances: Vec<(Rect, &ApplianceOpening)> = vec![];
        let mut hidden_labels = false;
        for shape in scene.shapes {
            match shape {
                Shape::Rect {
                    x,
                    y,
                    w,
                    h,
                    label,
                    id,
                    fill,
                    stroke,
                } => {
                    if self.workspace == Workspace::Elevation && label == drawing::APPLIANCE_CAPTION
                    {
                        continue;
                    }
                    let r = Rect::from_min_size(
                        point(x, y),
                        Vec2::new(w as f32 * scale, h as f32 * scale),
                    );
                    let cabinet = id
                        .as_deref()
                        .and_then(|id| project.cabinet(id).map(|(_, _, c)| c));
                    let window = id.as_deref().and_then(|id| {
                        project
                            .rooms
                            .iter()
                            .flat_map(|room| &room.obstacles)
                            .find(|o| o.id == id && o.kind == ObstacleKind::Window)
                    });
                    let front = id.as_deref().is_some_and(|id| {
                        project
                            .rooms
                            .iter()
                            .flat_map(|r| &r.runs)
                            .flat_map(|r| &r.cabinets)
                            .flat_map(|c| &c.sections)
                            .flat_map(|s| &s.fronts)
                            .any(|f| f.id == id)
                    });
                    // Shelves are already painted with walnut inside the native cabinet face.
                    if self.workspace == Workspace::Elevation
                        && id.as_deref().is_some_and(|id| {
                            project
                                .rooms
                                .iter()
                                .flat_map(|r| &r.runs)
                                .flat_map(|r| &r.cabinets)
                                .flat_map(|c| &c.sections)
                                .flat_map(|s| &s.shelves)
                                .any(|s| s.id == id)
                        })
                    {
                        continue;
                    }
                    let fridge_upper = id
                        .as_deref()
                        .is_some_and(|id| id.starts_with("fridge-upper:"));
                    let gap =
                        id.as_deref().is_some_and(|id| id.starts_with("gap:")) || fridge_upper;
                    let platform = id.as_deref().is_some_and(|id| {
                        self.session.design().parts.iter().any(|p| {
                            p.id == id && (p.role == "platform" || p.role == "kick-finish-panel")
                        })
                    });
                    if self.workspace == Workspace::Elevation && gap {
                        let hover = response.hover_pos().is_some_and(|p| r.contains(p));
                        if hover || fridge_upper {
                            painter.rect_filled(r, 3., Color32::from_rgb(241, 244, 234));
                            painter.rect_stroke(
                                r,
                                3.,
                                Stroke::new(1., Color32::from_rgb(139, 160, 132)),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if fridge_upper {
                            let mut job = egui::text::LayoutJob::simple(
                                format!("+\n{label}"),
                                appearance::bold(
                                    ui.ctx(),
                                    if r.width() < 120. { 12. } else { 14. },
                                ),
                                appearance::GREEN,
                                (r.width() - 12.).max(1.),
                            );
                            job.wrap.max_rows = 3;
                            job.wrap.overflow_character = Some('…');
                            let caption = painter.layout_job(job);
                            painter.galley(
                                r.center() - caption.size() / 2.,
                                caption,
                                appearance::GREEN,
                            );
                        } else if r.width() > 32. {
                            let width = label.strip_prefix("Empty space ").unwrap_or("");
                            painter.text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("+\n{width}"),
                                egui::FontId::proportional(12.),
                                Color32::from_rgb(110, 120, 106),
                            );
                        }
                    } else if self.workspace == Workspace::Elevation
                        && let Some(window) = window
                    {
                        paint_window_face(
                            &painter,
                            r,
                            if preview { "" } else { &window.name },
                            !preview && id.as_deref() == Some(&self.selected),
                        );
                        styled_windows.push((r, window.name.clone(), window.id.clone()));
                    } else if self.workspace == Workspace::Elevation
                        && id.as_deref().is_some_and(|id| {
                            project
                                .rooms
                                .iter()
                                .flat_map(|r| &r.obstacles)
                                .any(|o| o.id == id && o.kind == ObstacleKind::PassThrough)
                        })
                    {
                        painter.rect_filled(r, 0., appearance::PAPER);
                        let selected = !preview && id.as_deref() == Some(self.selected.as_str());
                        painter.rect_stroke(
                            r,
                            0.,
                            Stroke::new(
                                if selected {
                                    appearance::SELECTED_STROKE
                                } else {
                                    appearance::DRAWING_STROKE
                                },
                                if selected {
                                    appearance::GREEN
                                } else {
                                    appearance::INK
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                    } else if self.workspace == Workspace::Elevation && platform {
                        let finish = self.session.design().parts.iter().find(|p| {
                            Some(p.id.as_str()) == id.as_deref() && p.role == "kick-finish-panel"
                        });
                        if let Some(part) = finish {
                            paint_wood(
                                &painter,
                                r,
                                self.walnut_texture.as_ref(),
                                true,
                                appearance::material_wood(project, &part.material_id),
                            );
                        } else {
                            painter.rect_filled(r, 0., Color32::from_rgb(67, 48, 35));
                        }
                    } else if self.workspace == Workspace::Elevation
                        && let Some(cabinet) = cabinet
                    {
                        paint_cabinet_face(
                            &painter,
                            r,
                            cabinet,
                            project,
                            self.session.design(),
                            !preview
                                && (id.as_deref() == Some(&self.selected)
                                    || crate::full_height::group(project, &cabinet.id)
                                        .is_some_and(|(_, _, g, _)| {
                                            self.cabinet_id
                                                .as_deref()
                                                .and_then(|id| {
                                                    crate::full_height::group(project, id)
                                                })
                                                .is_some_and(|(_, _, other, _)| g.id == other.id)
                                        })
                                    || crate::bookcase::group(project, &cabinet.id).is_some_and(
                                        |(_, _, g, _)| {
                                            self.cabinet_id
                                                .as_deref()
                                                .and_then(|id| crate::bookcase::group(project, id))
                                                .is_some_and(|(_, _, other, _)| other.id == g.id)
                                        },
                                    )),
                            self.walnut_texture.as_ref(),
                        );
                        if !preview && crate::bookcase::group(project, &cabinet.id).is_some() {
                            let active = self
                                .cabinet_id
                                .as_deref()
                                .and_then(|id| crate::bookcase::group(project, id))
                                .is_some_and(|(_, _, g, _)| {
                                    crate::bookcase::group(project, &cabinet.id)
                                        .is_some_and(|(_, _, other, _)| g.id == other.id)
                                });
                            for (sid, shape) in
                                shelf_rects(r, cabinet, project, self.session.design())
                            {
                                let hit = shape.expand2(Vec2::new(0., 4.)).intersect(r);
                                self.widget_rects
                                    .insert(format!("drawing.shelf.{sid}"), hit);
                                if self.selected == sid {
                                    painter.rect_stroke(
                                        shape.expand(1.),
                                        0.,
                                        Stroke::new(2., appearance::GREEN),
                                        egui::StrokeKind::Outside,
                                    );
                                }
                                if active {
                                    shelf_hits.push((
                                        hit,
                                        vec![
                                            hit.left_top(),
                                            hit.right_top(),
                                            hit.right_bottom(),
                                            hit.left_bottom(),
                                        ],
                                        sid,
                                    ));
                                }
                            }
                        }
                    } else if self.workspace == Workspace::Elevation
                        && id.as_deref().is_some_and(|id| {
                            project
                                .rooms
                                .iter()
                                .flat_map(|room| &room.runs)
                                .flat_map(|run| &run.appliance_openings)
                                .any(|opening| opening.id == id && opening.name == label)
                        })
                    {
                        let name = project
                            .rooms
                            .iter()
                            .flat_map(|room| &room.runs)
                            .flat_map(|run| &run.appliance_openings)
                            .find(|o| Some(o.id.as_str()) == id.as_deref())
                            .unwrap();
                        styled_appliances.push((r, name));
                        appliance_face::paint(
                            &painter,
                            r,
                            name,
                            !preview && id.as_deref() == Some(self.selected.as_str()),
                        );
                        if !preview && name.mount_height == Length::ZERO {
                            let y = r.bottom() + 4. * scale;
                            painter.line_segment(
                                [Pos2::new(r.left(), y), Pos2::new(r.right(), y)],
                                Stroke::new(1.5, appearance::INK),
                            );
                            for x in [r.left(), r.right()] {
                                painter.line_segment(
                                    [Pos2::new(x, y - 3.), Pos2::new(x, y + 3.)],
                                    Stroke::new(1.5, appearance::INK),
                                );
                            }
                            self.elevation_dimension_label(
                                ui,
                                &painter,
                                DimensionLabel {
                                    text: self.dimension(name.width),
                                    anchor: Pos2::new(r.center().x, y),
                                    above: false,
                                    key: format!("dimension.width.{}", name.id),
                                },
                                &mut dimension_bounds,
                            );
                        }
                    } else if !(self.workspace == Workspace::Elevation && front) {
                        let cabinet_detail = self.workspace == Workspace::Elevation
                            && id.is_none()
                            && fill == "none"
                            && hits.iter().any(|(bounds, _, owner)| {
                                project.cabinet(owner).is_some() && bounds.contains_rect(r)
                            });
                        let window_detail = id.is_none()
                            && fill == "none"
                            && styled_windows
                                .iter()
                                .any(|(bounds, _, _)| bounds.contains_rect(r));
                        if cabinet_detail || window_detail {
                            continue;
                        }

                        if fill != "none" {
                            painter.rect_filled(r, 1., color(&fill));
                        }
                        painter.rect_stroke(
                            r,
                            1.,
                            Stroke::new(
                                if !preview && id.as_deref() == Some(&self.selected) {
                                    2.5
                                } else {
                                    1.
                                },
                                color(&stroke),
                            ),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let _ = label; // Shape labels are metadata; explicit Text shapes supply visible annotations.
                    if let Some(id) = id {
                        let r = cabinet.map_or(r, |c| fitted_face_bounds(r, c, project));
                        // Thin surface previews retain their exact drawing size but have a usable pointer target.
                        let r = if project
                            .rooms
                            .iter()
                            .flat_map(|r| &r.runs)
                            .flat_map(|r| &r.appliance_openings)
                            .any(|o| o.id == id && o.kind == ApplianceKind::Cooktop)
                        {
                            r.expand2(Vec2::new(0., 5.))
                        } else {
                            r
                        };
                        self.widget_rects
                            .entry(format!("drawing.{id}"))
                            .or_insert(r);
                        hits.push((
                            r,
                            vec![
                                r.left_top(),
                                r.right_top(),
                                r.right_bottom(),
                                r.left_bottom(),
                            ],
                            id,
                        ));
                    }
                }
                Shape::Polygon {
                    points,
                    label,
                    id,
                    fill,
                    stroke,
                } => {
                    let points: Vec<_> = points.into_iter().map(|p| point(p[0], p[1])).collect();
                    let r = Rect::from_points(&points);
                    let crown = self.workspace == Workspace::Elevation
                        && id.as_deref().is_some_and(|id| id.starts_with("crown:"));
                    if crown && points.len() >= 4 {
                        let mut mesh = if let Some(texture) = &self.walnut_texture {
                            egui::Mesh::with_texture(texture.id())
                        } else {
                            egui::Mesh::default()
                        };
                        for pos in points.iter().copied() {
                            mesh.vertices.push(egui::epaint::Vertex {
                                pos,
                                uv: if self.walnut_texture.is_some() {
                                    Pos2::new(pos.y / 128., pos.x / 512.)
                                } else {
                                    egui::epaint::WHITE_UV
                                },
                                color: color(&fill),
                            });
                        }
                        if points.len() == 4 {
                            mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                        } else {
                            // The cove face contains ascending left levels, then descending right levels.
                            let last = points.len() - 1;
                            for i in 0..points.len() / 2 - 1 {
                                mesh.indices.extend([
                                    i as u32,
                                    (last - i) as u32,
                                    (i + 1) as u32,
                                    (last - i) as u32,
                                    (last - i - 1) as u32,
                                    (i + 1) as u32,
                                ]);
                            }
                        }
                        painter.add(egui::Shape::mesh(mesh));
                        if stroke != "none" {
                            painter.add(egui::Shape::closed_line(
                                points.clone(),
                                Stroke::new(0.8, Color32::from_rgb(65, 43, 27)),
                            ));
                        }
                    } else {
                        let wood = if self.workspace == Workspace::Elevation {
                            id.as_deref()
                                .and_then(|id| project.cabinet(id))
                                .filter(|(_, _, c)| label == c.name)
                                .map(|(_, _, c)| island_wood(project, c, self.island_view))
                        } else {
                            None
                        };
                        if let Some(tint) = wood {
                            paint_wood(&painter, r, self.walnut_texture.as_ref(), false, tint);
                        }
                        painter.add(egui::Shape::convex_polygon(
                            points.clone(),
                            if wood.is_some() {
                                Color32::TRANSPARENT
                            } else {
                                color(&fill)
                            },
                            Stroke::new(
                                if self.workspace == Workspace::Elevation {
                                    1.7
                                } else {
                                    1.
                                },
                                color(&stroke),
                            ),
                        ));
                    }
                    let _ = label; // Number/name text is emitted once by the shared drawing scene.
                    if let Some(id) = id {
                        self.widget_rects
                            .entry(format!("drawing.{id}"))
                            .and_modify(|old| *old = old.union(r))
                            .or_insert(r);
                        hits.push((r, points, id));
                    }
                }
                Shape::Circle {
                    x,
                    y,
                    r,
                    fill,
                    stroke,
                } => {
                    painter.circle(
                        point(x, y),
                        (r as f32 * scale).max(1.5),
                        color(&fill),
                        Stroke::new(
                            if self.workspace == Workspace::Elevation {
                                1.7
                            } else {
                                1.
                            },
                            color(&stroke),
                        ),
                    );
                }
                Shape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    stroke,
                } => {
                    let a = point(x1, y1);
                    let b = point(x2, y2);
                    // The native frame supplies the same schematic crossbars as the shared scene.
                    let window_crossbar = styled_windows.iter().any(|(bounds, _, _)| {
                        let center = bounds.center();
                        bounds.expand(0.1).contains(a)
                            && bounds.expand(0.1).contains(b)
                            && ((a.x - b.x).abs() < 0.1
                                && (a.x - center.x).abs() < 0.1
                                && (a.y.min(b.y) - bounds.top()).abs() < 0.1
                                && (a.y.max(b.y) - bounds.bottom()).abs() < 0.1
                                || (a.y - b.y).abs() < 0.1
                                    && (a.y - center.y).abs() < 0.1
                                    && (a.x.min(b.x) - bounds.left()).abs() < 0.1
                                    && (a.x.max(b.x) - bounds.right()).abs() < 0.1)
                    });
                    if window_crossbar {
                        continue;
                    }
                    painter.line_segment(
                        [a, b],
                        Stroke::new(
                            if self.workspace == Workspace::Elevation {
                                1.7
                            } else {
                                1.
                            },
                            if self.workspace == Workspace::Elevation {
                                appearance::INK
                            } else {
                                color(&stroke)
                            },
                        ),
                    );
                }
                Shape::Text {
                    x,
                    y,
                    text,
                    size: _,
                    measurement,
                } => {
                    if projection {
                        let pos = point(x, y);
                        let object = hits
                            .iter()
                            .rev()
                            .find(|(r, _, _)| r.contains(pos))
                            .map(|(r, _, _)| *r);
                        self.paint_island_text(
                            ui,
                            &painter,
                            pos,
                            (text, measurement.is_some()),
                            object,
                            rect,
                        );
                        continue;
                    }
                    if self.workspace == Workspace::Elevation
                        && styled_appliances
                            .iter()
                            .any(|(bounds, o)| o.name == text || bounds.contains(point(x, y)))
                    {
                        continue;
                    }
                    if self.workspace == Workspace::Elevation
                        && (text.contains("| elevation face") || text.starts_with("Empty space "))
                    {
                        continue;
                    }
                    if self.workspace == Workspace::Elevation
                        && measurement.is_none()
                        && project
                            .cabinet(&self.selected)
                            .is_some_and(|(_, _, c)| c.name == text)
                    {
                        selected_caption = Some((point(x, y), text));
                        continue;
                    }
                    let emphasis = self.workspace == Workspace::Elevation
                        && (measurement.is_some()
                            || project
                                .cabinet(&self.selected)
                                .is_some_and(|(_, _, c)| c.name == text));
                    let font = if emphasis {
                        appearance::bold(
                            ui.ctx(),
                            if ui.ctx().content_rect().width() < 1200. {
                                14.
                            } else {
                                16.
                            },
                        )
                    } else {
                        egui::FontId::proportional(if self.workspace == Workspace::Elevation {
                            14.
                        } else {
                            12.
                        })
                    };
                    let mut pos = point(x, y);
                    if self.workspace == Workspace::Elevation
                        && let Some(dimension) = &measurement
                        && dimension.values.len() == 1
                        && dimension.labels == ["", ""]
                        && let Some((room, run)) = crate::layout::run(project, &self.run_id)
                    {
                        let floor = 8. + run.effective_ceiling(room.ceiling).inches();
                        if x < 8. && dimension.values[0] == run.effective_ceiling(room.ceiling) {
                            let label =
                                painter.layout_no_wrap(text.clone(), font.clone(), appearance::INK);
                            let origin = Pos2::new(
                                (point(2., y).x - label.size().x - 8.).max(rect.left() + 3.),
                                pos.y - label.size().y / 2.,
                            );
                            let bounds = Rect::from_min_size(origin, label.size());
                            painter.rect_filled(bounds.expand(2.), 2., appearance::PAPER);
                            painter.galley(origin, label, appearance::INK);
                            let response = ui.interact(
                                bounds,
                                egui::Id::new("dimension.height"),
                                Sense::hover(),
                            );
                            self.remember("dimension.height", &response);
                            response.on_hover_text(&text);
                            dimension_bounds.push((bounds, text, origin.x, false));
                            continue;
                        }
                        let above = y < 8.;
                        if above || y > floor {
                            let value = dimension.values[0];
                            let owner = run.cabinets.iter().find(|c| {
                                c.row == self.face
                                    && c.width == value
                                    && (8. + c.offset.inches() + value.inches() * 0.2 - x).abs()
                                        < 0.001
                            });
                            let key = if above {
                                "dimension.run".into()
                            } else {
                                format!("dimension.width.{}", owner.map_or("cabinet", |c| &c.id))
                            };
                            self.elevation_dimension_label(
                                ui,
                                &painter,
                                DimensionLabel {
                                    text,
                                    anchor: point(x + value.inches() * 0.3, y + 0.7),
                                    above,
                                    key,
                                },
                                &mut dimension_bounds,
                            );
                            continue;
                        }
                    }
                    if self.workspace == Workspace::Elevation && text.starts_with("Ceiling ") {
                        let label =
                            painter.layout_no_wrap(text.clone(), font.clone(), appearance::INK);
                        pos.x = (pos.x - label.size().x - 8.).max(rect.left() + 4.);
                        pos.y = (point(0., 5.).y - label.size().y - 4.).max(rect.top() + 3.);
                        let clip = painter.clip_rect().shrink(3.);
                        for (prior, _, _, _) in &dimension_bounds {
                            if prior
                                .expand(5.)
                                .intersects(Rect::from_min_size(pos, label.size()))
                                && prior.right() + 8. + label.size().x <= clip.right()
                            {
                                pos.x = prior.right() + 8.;
                            }
                        }
                        let mut bounds = Rect::from_min_size(pos, label.size());
                        for lane in 0..4 {
                            let y = (pos.y + lane as f32 * (label.size().y + 6.))
                                .clamp(clip.top(), clip.bottom() - label.size().y);
                            bounds = Rect::from_min_size(Pos2::new(pos.x, y), label.size());
                            if !dimension_bounds
                                .iter()
                                .any(|(r, _, _, _)| r.expand(5.).intersects(bounds))
                            {
                                break;
                            }
                        }
                        painter.rect_filled(bounds.expand(2.), 2., appearance::PAPER);
                        painter.galley(bounds.min, label, appearance::INK);
                        dimension_bounds.push((bounds, text.clone(), bounds.center().x, false));
                        let response =
                            ui.interact(bounds, egui::Id::new("dimension.ceiling"), Sense::hover());
                        self.remember("dimension.ceiling", &response);
                        response.on_hover_text(text);
                        continue;
                    }
                    if measurement.is_some()
                        && let Some((bounds, _, window_id)) = styled_windows
                            .iter()
                            .find(|(bounds, _, _)| bounds.contains(pos))
                    {
                        let mut job = egui::text::LayoutJob::simple(
                            text,
                            appearance::bold(ui.ctx(), 12.),
                            appearance::INK,
                            (bounds.width() - 16.).max(1.),
                        );
                        job.wrap.max_rows = 1;
                        job.wrap.overflow_character = Some('…');
                        let label = painter.layout_job(job);
                        let pos = Pos2::new(
                            bounds.center().x - label.size().x / 2.,
                            bounds.bottom() - 12. - label.size().y,
                        );
                        let bounds = Rect::from_min_size(pos, label.size());
                        let key = format!("dimension.window.{window_id}");
                        let response = ui.interact(bounds, egui::Id::new(&key), Sense::hover());
                        self.remember(key, &response);
                        painter.galley(pos, label, appearance::INK);
                        continue;
                    }
                    if styled_windows
                        .iter()
                        .any(|(bounds, name, _)| *name == text && bounds.contains(pos))
                    {
                        continue;
                    }
                    if self.workspace == Workspace::Elevation
                        && hits.iter().any(|(r, _, id)| {
                            r.contains(pos)
                                && project
                                    .rooms
                                    .iter()
                                    .flat_map(|room| &room.runs)
                                    .flat_map(|run| &run.appliance_openings)
                                    .any(|opening| opening.id == *id)
                        })
                    {
                        continue;
                    }
                    let available = hits
                        .iter()
                        .rev()
                        .find(|(r, _, _)| r.contains(pos))
                        .map(|(r, _, _)| (r.right() - pos.x - 2.).max(24.))
                        .unwrap_or(rect.right() - pos.x - 4.)
                        .max(24.);
                    let mut job =
                        egui::text::LayoutJob::simple(text, font, appearance::INK, available);
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    job.wrap.overflow_character = Some('…');
                    let galley = painter.layout_job(job);
                    let bounds = Rect::from_min_size(pos, galley.size());
                    if text_bounds
                        .iter()
                        .any(|prior| prior.intersects(bounds.expand(1.)))
                    {
                        hidden_labels = true;
                    } else if rect.intersects(bounds) {
                        if emphasis && measurement.is_none() {
                            painter.rect_filled(
                                bounds.expand2(Vec2::new(8., 4.)),
                                4.,
                                Color32::from_rgb(220, 235, 209),
                            );
                        }
                        painter.galley(pos, galley, appearance::INK);
                        text_bounds.push(bounds);
                    }
                }
            }
        }
        if !preview {
            for (bounds, opening) in styled_appliances {
                appliance_face::label(&painter, bounds, opening, opening.id == self.selected);
            }
        }
        if !preview && self.workspace == Workspace::Elevation && self.multi.ids.len() > 1 {
            selected_caption = None;
            for id in &self.multi.ids {
                let members = crate::bookcase::group(project, id).map_or_else(
                    || vec![id.clone()],
                    |(_, _, group, _)| {
                        group
                            .columns
                            .iter()
                            .flat_map(|c| c.modules.iter().cloned())
                            .collect()
                    },
                );
                for member in members {
                    if let Some(bounds) = self.widget_rects.get(&format!("drawing.{member}")) {
                        painter.rect_stroke(
                            *bounds,
                            1.,
                            Stroke::new(appearance::SELECTED_STROKE, appearance::GREEN),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            }
        }
        if let Some((mut pos, text)) = selected_caption {
            if let Some(bottom) = dimension_bounds
                .iter()
                .map(|(r, _, _, _)| r.bottom())
                .max_by(f32::total_cmp)
            {
                pos.y = pos.y.max(bottom + 12.);
            }
            let mut job = egui::text::LayoutJob::simple(
                text,
                appearance::bold(ui.ctx(), 14.),
                appearance::INK,
                (rect.right() - pos.x - 12.).max(1.),
            );
            job.wrap.max_rows = 1;
            job.wrap.overflow_character = Some('…');
            let label = painter.layout_job(job);
            pos.y = pos.y.min(rect.bottom() - label.size().y - 8.);
            let bounds = Rect::from_min_size(pos, label.size());
            painter.rect_filled(
                bounds.expand2(Vec2::new(8., 4.)),
                4.,
                Color32::from_rgb(220, 235, 209),
            );
            painter.galley(pos, label, appearance::INK);
        }
        if hidden_labels && interactive && self.workspace != Workspace::Elevation {
            painter.text(
                rect.left_bottom() + Vec2::new(8., -16.),
                egui::Align2::LEFT_TOP,
                "Zoom in for more dimensions",
                egui::FontId::proportional(12.),
                Color32::from_rgb(42, 58, 51),
            );
        }
        if !interactive || preview || self.transition_input_pending() {
            return;
        }
        hits.extend(shelf_hits);
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            let dragging = self.drag_start.take().is_some();
            if !dragging && !self.multi.ids.is_empty() && !ui.ctx().wants_keyboard_input() {
                self.select(self.run_id.clone());
                self.show_details = Some(false);
            }
        }
        if let Some(pos) = response.interact_pointer_pos() {
            let hit = hits
                .iter()
                .rev()
                .find(|(r, points, _)| r.contains(pos) && point_in_polygon(pos, points))
                .map(|(_, _, id)| id.clone());
            let hit_owner = hit
                .as_deref()
                .and_then(|id| hit_cabinet_owner(id, project, self.session.design()));
            if response.clicked()
                && let Some(hit_id) = hit.clone()
            {
                if projection && !ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
                    if let Some((_, _, c)) = project.cabinet(&hit_id) {
                        self.face = c.row;
                    } else if let Some((_, _, o)) = crate::layout::appliance(project, &hit_id) {
                        self.face = o.row;
                    }
                }
                if self.workspace == Workspace::Elevation
                    && ui.input(|i| i.modifiers.ctrl || i.modifiers.command)
                {
                    if let Some((owner, _)) = &hit_owner {
                        if projection
                            && project
                                .cabinet(owner)
                                .is_some_and(|(_, _, c)| c.row != self.face)
                        {
                            self.status="Multiple selection stays on one island side. Click a cabinet normally to switch sides.".into();
                            return;
                        }
                        self.toggle_cabinet_selection(project, owner);
                    } else {
                        self.status="Ctrl/⌘+click selects cabinets. Click this item normally to edit or add it.".into();
                    }
                    return;
                }
                if let Some(opening_id) = hit_id.strip_prefix("fridge-upper:") {
                    self.add_refrigerator_upper(project, opening_id);
                    return;
                }
                let prior_workspace = self.workspace;
                let selection = if prior_workspace == Workspace::Elevation {
                    if project
                        .rooms
                        .iter()
                        .flat_map(|r| &r.runs)
                        .flat_map(|r| &r.cabinets)
                        .flat_map(|c| &c.sections)
                        .any(|s| s.shelves.iter().any(|sh| sh.id == hit_id))
                    {
                        hit_id
                    } else {
                        hit_owner
                            .as_ref()
                            .map(|(owner, _)| owner.clone())
                            .unwrap_or(hit_id)
                    }
                } else {
                    hit_id
                };
                self.select(selection);
                if prior_workspace == Workspace::Elevation {
                    self.show_details = Some(!self.selected.starts_with("gap:"));
                }
            }
            if response.clicked() && hit.is_none() && !self.multi.ids.is_empty() {
                self.select(self.run_id.clone());
                self.show_details = Some(false);
            }
            if projection && response.drag_started_by(egui::PointerButton::Primary) {
                self.drag_start = None;
                self.status =
                    "Use Front or Back to drag cabinets; Details can also change position.".into();
                return;
            }
            if response.drag_started()
                && (self.multi.ids.len() > 1
                    || ui.input(|i| i.modifiers.ctrl || i.modifiers.command))
            {
                self.drag_start = None;
                self.status="Click one cabinet normally before dragging it. Ctrl/⌘+click toggles selection.".into();
                return;
            }
            // The first movement may already be outside the pressed item. Capture the
            // source at pointer-down, then use the current point only for its destination.
            let press = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
            let drag_hit = hits
                .iter()
                .rev()
                .find(|(r, points, _)| r.contains(press) && point_in_polygon(press, points))
                .map(|(_, _, id)| id.clone());
            let drag_cabinet = drag_hit
                .as_deref()
                .and_then(|id| hit_cabinet_owner(id, project, self.session.design()))
                .filter(|(_, draggable)| *draggable)
                .map(|(owner, _)| owner);
            if response.drag_started()
                && self.workspace == Workspace::Elevation
                && let Some(id) = drag_cabinet
                && let Some((_, _, c)) = project.cabinet(&id)
            {
                self.show_details = Some(self.widget_rects.contains_key("details.viewport"));
                self.drag_start = Some((
                    id.clone(),
                    c.offset,
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pos),
                ));
                self.selected = id.clone();
                self.cabinet_id = Some(id);
                self.buffers.clear();
            }
            if response.drag_started()
                && self.workspace == Workspace::Elevation
                && self.drag_start.is_none()
                && let Some(id) = drag_hit.clone()
                && let Some((room, run, opening)) = crate::layout::appliance(project, &id)
                && !opening.reserved_space
            {
                self.show_details = Some(self.widget_rects.contains_key("details.viewport"));
                self.drag_start = Some((
                    id.clone(),
                    opening.offset,
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pos),
                ));
                self.room_id = room.id.clone();
                self.run_id = run.id.clone();
                self.face = opening.row;
                self.selected = id;
                self.cabinet_id = None;
                self.clear_input_drafts();
            }
            if response.drag_started()
                && self.workspace == Workspace::Elevation
                && self.drag_start.is_none()
                && let Some(id) = drag_hit.clone()
                && let Some((_, run)) = crate::layout::run(project, &self.run_id)
                && let Some(obstacle) = project
                    .rooms
                    .iter()
                    .flat_map(|r| &r.obstacles)
                    .find(|o| o.id == id && o.kind.is_wall_opening())
                && let Some(zone) =
                    crate::placement::raw_obstacle_in_run(project, run, self.face, obstacle)
            {
                self.drag_start = Some((
                    id.clone(),
                    zone.x,
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pos),
                ));
                self.selected = id;
                self.cabinet_id = None;
                self.show_details = Some(self.widget_rects.contains_key("details.viewport"));
                self.clear_input_drafts();
            }
            if (response.dragged() || response.drag_stopped())
                && let Some((id, start, pointer_start)) = self.drag_start.clone()
            {
                let delta = (pos - pointer_start) / scale;
                let inches = delta.x;
                let candidate = (start + Length::from_inches(inches as f64)).snap(l("1/8"));
                let movable_item = project.cabinet(&id).is_some()
                    || crate::layout::appliance(project, &id).is_some();
                let (offset, target) =
                    if movable_item && self.snap_enabled && !ui.input(|i| i.modifiers.shift) {
                        crate::layout::snap_offset(
                            project,
                            &id,
                            candidate,
                            Length::from_inches((16. / scale) as f64),
                        )
                    } else {
                        (candidate, None)
                    };
                let proposed = if movable_item {
                    crate::layout::move_or_reorder_item(project, &id, offset)
                } else {
                    crate::layout::move_wall_opening(project, &self.run_id, self.face, &id, offset)
                };
                let valid = proposed.is_ok();
                if let Ok(next) = &proposed {
                    for old in project
                        .rooms
                        .iter()
                        .flat_map(|r| &r.runs)
                        .flat_map(|r| &r.cabinets)
                        .filter(|c| c.id != id)
                    {
                        if let Some((_, _, new)) = next.cabinet(&old.id)
                            && old.offset != new.offset
                            && let Some(bounds) =
                                self.widget_rects.get(&format!("drawing.{}", old.id))
                        {
                            let moved = bounds.translate(Vec2::new(
                                (new.offset - old.offset).inches() as f32 * scale,
                                0.,
                            ));
                            painter.rect_stroke(
                                moved,
                                0.,
                                Stroke::new(2., Color32::from_rgb(46, 117, 63)),
                                egui::StrokeKind::Outside,
                            );
                        }
                    }
                }

                if let Ok(next) = &proposed {
                    for old in project
                        .rooms
                        .iter()
                        .flat_map(|r| &r.runs)
                        .flat_map(|r| &r.appliance_openings)
                        .filter(|o| o.id != id)
                    {
                        if let Some((_, _, new)) = crate::layout::appliance(next, &old.id)
                            && old.offset != new.offset
                            && let Some(bounds) =
                                self.widget_rects.get(&format!("drawing.{}", old.id))
                        {
                            painter.rect_stroke(
                                bounds.translate(Vec2::new(
                                    (new.offset - old.offset).inches() as f32 * scale,
                                    0.,
                                )),
                                0.,
                                Stroke::new(2., Color32::from_rgb(46, 117, 63)),
                                egui::StrokeKind::Outside,
                            );
                        }
                    }
                }
                if let Some(bounds) = self.widget_rects.get(&format!("drawing.{id}")) {
                    let shown_offset = proposed
                        .as_ref()
                        .ok()
                        .and_then(|p| {
                            p.cabinet(&id).map(|(_, _, c)| c.offset).or_else(|| {
                                crate::layout::appliance(p, &id).map(|(_, _, o)| o.offset)
                            })
                        })
                        .unwrap_or(offset);
                    let distance = (shown_offset - start).inches() as f32 * scale;
                    let shift = Vec2::new(distance, 0.);
                    let preview = bounds.translate(shift);
                    let color = if valid {
                        Color32::from_rgb(20, 125, 110)
                    } else {
                        Color32::from_rgb(180, 55, 30)
                    };
                    painter.rect_stroke(
                        preview,
                        0.,
                        Stroke::new(2., color),
                        egui::StrokeKind::Outside,
                    );
                    painter.line_segment(
                        [preview.left_top(), preview.left_bottom()],
                        Stroke::new(2., color),
                    );
                    let label = match &proposed {
                        Err(error) => error.clone(),
                        Ok(_) => format!(
                            "{} · position {} · hold Shift to bypass snapping",
                            target.unwrap_or_else(|| "Move".into()),
                            shown_offset
                        ),
                    };
                    painter.text(
                        rect.left_top() + Vec2::new(10., 10.),
                        egui::Align2::LEFT_TOP,
                        label,
                        egui::FontId::proportional(12.),
                        color,
                    );
                }
                if response.drag_stopped() {
                    self.drag_start = None;
                    self.show_details = Some(true);
                    match proposed {
                        Ok(next) => *project = next,
                        Err(error) => self.status = error,
                    }
                }
            }
        }
    }
}

fn hit_cabinet_owner(id: &str, project: &Project, design: &Design) -> Option<(String, bool)> {
    if let Some(id) = id.strip_prefix("crown:") {
        return crate::crown::owner(project, id).map(|o| (o.cabinet_id, true));
    }

    if let Some((_, _, cabinet)) = project.cabinet(id) {
        return Some((cabinet.id.clone(), true));
    }
    for room in &project.rooms {
        for run in &room.runs {
            for cabinet in &run.cabinets {
                if cabinet.sections.iter().any(|section| section.id == id)
                    || cabinet.sinks.iter().any(|sink| sink.id == id)
                    || cabinet
                        .sections
                        .iter()
                        .any(|s| s.shelves.iter().any(|sh| sh.id == id))
                {
                    return Some((cabinet.id.clone(), false));
                }
                if cabinet
                    .sections
                    .iter()
                    .any(|section| section.fronts.iter().any(|front| front.id == id))
                {
                    return Some((cabinet.id.clone(), true));
                }
            }
        }
    }
    design
        .parts
        .iter()
        .find(|part| part.id == id)
        .map(|part| (part.cabinet_id.clone(), false))
}

/// A schematic window finish contained entirely within the measured opening.
fn paint_window_face(painter: &egui::Painter, rect: Rect, name: &str, selected: bool) {
    let frame = (rect.width().min(rect.height()) * 0.055).clamp(2., 9.);
    let glass = rect.shrink(frame);
    painter.rect_filled(rect, 0., appearance::WINDOW_FRAME);
    painter.rect_filled(glass, 0., appearance::GLASS);
    // Quiet reflected light, rather than a separate scene or a material specification.
    let light = Color32::from_rgb(239, 247, 243);
    painter.line_segment(
        [glass.left_top(), glass.right_bottom()],
        Stroke::new(2., light),
    );
    painter.rect_stroke(
        glass,
        0.,
        Stroke::new(1., appearance::BORDER),
        egui::StrokeKind::Inside,
    );
    for (a, b) in [
        (
            Pos2::new(rect.center().x, glass.top()),
            Pos2::new(rect.center().x, glass.bottom()),
        ),
        (
            Pos2::new(glass.left(), rect.center().y),
            Pos2::new(glass.right(), rect.center().y),
        ),
    ] {
        painter.line_segment([a, b], Stroke::new(frame * 0.8 + 2., appearance::BORDER));
        painter.line_segment([a, b], Stroke::new(frame * 0.8, appearance::WINDOW_FRAME));
    }
    let sill = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - frame),
        rect.right_bottom(),
    );
    painter.rect_filled(sill, 0., appearance::WINDOW_FRAME);
    painter.line_segment(
        [sill.left_top(), sill.right_top()],
        Stroke::new(1., appearance::BORDER),
    );
    painter.rect_stroke(
        rect,
        0.,
        Stroke::new(
            if selected {
                appearance::SELECTED_STROKE
            } else {
                appearance::DRAWING_STROKE
            },
            if selected {
                appearance::GREEN
            } else {
                appearance::INK
            },
        ),
        egui::StrokeKind::Inside,
    );
    let mut job = egui::text::LayoutJob::simple(
        name.into(),
        appearance::bold(painter.ctx(), if rect.width() < 180. { 12. } else { 14. }),
        appearance::INK,
        (glass.width() - 16.).max(1.),
    );
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let label = painter.layout_job(job);
    if !name.is_empty() && glass.width() > 50. && glass.height() > 35. {
        let pos = Pos2::new(glass.center().x - label.size().x / 2., glass.top() + frame);
        let bounds = Rect::from_min_size(pos, label.size()).expand2(Vec2::new(5., 3.));
        painter.rect_filled(bounds, 3., appearance::CONTROL);
        painter.galley(pos, label, appearance::INK);
    }
}

/// End projections expose the local side (opposing island rows are mirrored).
fn island_wood(project: &Project, c: &Cabinet, view: Option<drawing::IslandView>) -> Color32 {
    let surface = match (view, c.row == 0) {
        (Some(drawing::IslandView::Left), true) | (Some(drawing::IslandView::Right), false) => {
            c.surfaces.left
        }
        (Some(drawing::IslandView::Right), true) | (Some(drawing::IslandView::Left), false) => {
            c.surfaces.right
        }
        _ => Surface::Unfinished,
    };
    if matches!(surface, Surface::PlainPanel | Surface::DecorativePanel)
        && let Some(id) = &c.surfaces.panel_material
    {
        return appearance::material_wood(project, id);
    }
    appearance::role_wood(project, c, crate::construction::MaterialRole::Case)
}

/// Appearance is layered over exact opening/front geometry; it never edits the project.
pub(super) fn paint_cabinet_face(
    painter: &egui::Painter,
    rect: Rect,
    cabinet: &Cabinet,
    project: &Project,
    design: &Design,
    selected: bool,
    texture: Option<&egui::TextureHandle>,
) {
    use crate::construction::MaterialRole;
    let wood = |role| appearance::role_wood(project, cabinet, role);
    let scale = rect.width() / cabinet.width.inches() as f32;
    paint_wood(painter, rect, texture, false, wood(MaterialRole::Case));
    let profile = project.profile(cabinet);
    let rail = profile.map_or(2.0, |p| p.front_frame_width.inches()) as f32 * scale;
    let overlay = profile.map_or(0.5, |p| p.overlay.inches()) as f32 * scale;
    let base = project.cabinet(&cabinet.id).map_or(0., |(_, run, c)| {
        crate::placement::base_height(run, c).inches()
    }) as f32
        * scale;
    if base > 0. {
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - base),
                rect.right_bottom(),
            ),
            0.,
            Color32::from_rgb(67, 48, 35),
        );
    }
    // Project the accepted hardwood frame parts before the fronts cover them.
    // This includes section stiles and dividing rails around open shelving.
    for part in design.parts.iter().filter(|part| {
        part.cabinet_id == cabinet.id && matches!(part.role.as_str(), "frame-stile" | "frame-rail")
    }) {
        let zone = crate::engine::part_zone(part);
        let frame = Rect::from_min_size(
            Pos2::new(
                rect.left() + zone.x.inches() as f32 * scale,
                rect.bottom() - base - (zone.z + zone.height).inches() as f32 * scale,
            ),
            Vec2::new(
                zone.width.inches() as f32 * scale,
                zone.height.inches() as f32 * scale,
            ),
        );
        paint_wood(
            painter,
            frame,
            texture,
            part.role == "frame-rail",
            wood(MaterialRole::Frame),
        );
    }
    for opening in design
        .openings
        .iter()
        .filter(|o| o.cabinet_id == cabinet.id)
    {
        let Some(front) = cabinet
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .find(|f| f.id == opening.front_id)
        else {
            continue;
        };
        let x = rect.left() + opening.x.inches() as f32 * scale - overlay;
        let y =
            rect.bottom() - base - (opening.z + opening.height).inches() as f32 * scale - overlay;
        let bounds = Rect::from_min_size(
            Pos2::new(x, y),
            Vec2::new(
                opening.front_width.inches() as f32 * scale,
                opening.front_height.inches() as f32 * scale,
            ),
        );
        if front.kind == FrontKind::Open {
            let bounds = Rect::from_min_size(
                Pos2::new(
                    rect.left() + opening.x.inches() as f32 * scale,
                    rect.bottom() - base - (opening.z + opening.height).inches() as f32 * scale,
                ),
                Vec2::new(
                    opening.width.inches() as f32 * scale,
                    opening.height.inches() as f32 * scale,
                ),
            );
            paint_wood(
                painter,
                bounds,
                texture,
                false,
                shade_wood(wood(MaterialRole::Back), 0.75),
            );
            painter.rect_stroke(
                bounds,
                0.,
                Stroke::new(2., Color32::from_rgb(62, 43, 30)),
                egui::StrokeKind::Inside,
            );
            for (_, shelf) in shelf_rects(rect, cabinet, project, design) {
                let shelf = shelf.intersect(bounds);
                paint_wood(painter, shelf, texture, true, wood(MaterialRole::Case));
                painter.line_segment(
                    [shelf.left_bottom(), shelf.right_bottom()],
                    Stroke::new(1.5, Color32::from_rgb(53, 35, 24)),
                );
            }
            continue;
        }
        if front.kind == FrontKind::Apron {
            painter.rect_filled(bounds, 1., Color32::from_rgb(211, 213, 207));
            painter.rect_stroke(
                bounds,
                1.,
                Stroke::new(1., Color32::from_rgb(80, 85, 80)),
                egui::StrokeKind::Inside,
            );
            continue;
        }
        let horizontal_rail = profile.map_or(rail, |p| {
            front
                .horizontal_rail_width(p, opening.front_height)
                .inches() as f32
                * scale
        });
        if front.kind == FrontKind::DoorPair {
            let gap = profile.map_or(0.125, |p| p.door_gap.inches()) as f32 * scale;
            let half = (bounds.width() - gap) / 2.;
            for (side, x) in [bounds.left(), bounds.left() + half + gap]
                .into_iter()
                .enumerate()
            {
                let door = Rect::from_min_size(
                    Pos2::new(x, bounds.top()),
                    Vec2::new(half, bounds.height()),
                );
                paint_shaker(
                    painter,
                    door,
                    rail,
                    horizontal_rail,
                    texture,
                    ShakerFace {
                        frame_color: wood(MaterialRole::Frame),
                        panel_color: wood(if front.kind == FrontKind::Drawer {
                            MaterialRole::DrawerPanel
                        } else {
                            MaterialRole::DoorPanel
                        }),
                        door: true,
                        handle_right: side == 0,
                        upper: cabinet.kind == CabinetKind::Upper,
                        glass: front.infill == DoorInfill::Glass,
                    },
                );
            }
        } else {
            paint_shaker(
                painter,
                bounds,
                rail,
                horizontal_rail,
                texture,
                ShakerFace {
                    frame_color: wood(MaterialRole::Frame),
                    panel_color: wood(if front.kind == FrontKind::Drawer {
                        MaterialRole::DrawerPanel
                    } else {
                        MaterialRole::DoorPanel
                    }),
                    door: front.kind == FrontKind::Door,
                    handle_right: false,
                    upper: cabinet.kind == CabinetKind::Upper,
                    glass: front.infill == DoorInfill::Glass,
                },
            );
        }
    }
    painter.rect_stroke(
        fitted_face_bounds(rect, cabinet, project),
        0.,
        Stroke::new(
            if selected {
                appearance::SELECTED_STROKE
            } else {
                appearance::DRAWING_STROKE
            },
            if selected {
                Color32::from_rgb(36, 112, 56)
            } else {
                Color32::from_rgb(65, 49, 35)
            },
        ),
        egui::StrokeKind::Outside,
    );
}
// Expand selection/hit bounds, while artwork retains its nominal origin/scale.
fn fitted_face_bounds(rect: Rect, c: &Cabinet, project: &Project) -> Rect {
    let scale = rect.width() / c.width.inches() as f32;
    let [left, right] = crate::placement::side_overhangs(project, c);
    Rect::from_min_max(
        rect.min - Vec2::new(left.inches() as f32 * scale, 0.),
        rect.max + Vec2::new(right.inches() as f32 * scale, 0.),
    )
}
fn shelf_rects(rect: Rect, c: &Cabinet, p: &Project, design: &Design) -> Vec<(String, Rect)> {
    let scale = rect.width() / c.width.inches() as f32;
    let base = p
        .cabinet(&c.id)
        .map_or(0., |(_, r, c)| crate::placement::base_height(r, c).inches()) as f32
        * scale;
    c.sections
        .iter()
        .flat_map(|section| {
            section.shelves.iter().filter_map(move |sh| {
                let (_, run, _) = p.cabinet(&c.id)?;
                let id = crate::bookcase::part_id(run, c, &format!("{}/{}", section.id, sh.id));
                let part = design.parts.iter().find(|p| p.id == id)?;
                Some((
                    sh.id.clone(),
                    Rect::from_min_size(
                        Pos2::new(
                            rect.left() + part.origin[0].inches() as f32 * scale,
                            rect.bottom()
                                - base
                                - (part.origin[2] + part.thickness).inches() as f32 * scale,
                        ),
                        Vec2::new(
                            part.finished_width.inches() as f32 * scale,
                            part.thickness.inches() as f32 * scale,
                        ),
                    ),
                ))
            })
        })
        .collect()
}
// Wood shading changes brightness, never coverage: each surface must fully
// obscure the independently selected wood beneath it, with or without grain.
fn shade_wood(color: Color32, brightness: f32) -> Color32 {
    let shade = |channel: u8| (channel as f32 * brightness).round() as u8;
    Color32::from_rgb(shade(color.r()), shade(color.g()), shade(color.b()))
}

fn paint_wood(
    painter: &egui::Painter,
    rect: Rect,
    texture: Option<&egui::TextureHandle>,
    horizontal: bool,
    tint: Color32,
) {
    painter.rect_filled(rect, 0., tint);
    if let Some(texture) = texture {
        let mut mesh = egui::Mesh::with_texture(texture.id());
        let corners = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
        let uv = if horizontal {
            [
                Pos2::new(0., 0.),
                Pos2::new(0., 1.),
                Pos2::new(1., 1.),
                Pos2::new(1., 0.),
            ]
        } else {
            [
                Pos2::new(0., 0.),
                Pos2::new(1., 0.),
                Pos2::new(1., 1.),
                Pos2::new(0., 1.),
            ]
        };
        for (pos, uv) in corners.into_iter().zip(uv) {
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv,
                color: tint,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        painter.add(egui::Shape::mesh(mesh));
    }
}
struct ShakerFace {
    frame_color: Color32,
    panel_color: Color32,
    door: bool,
    handle_right: bool,
    upper: bool,
    glass: bool,
}
fn paint_shaker(
    painter: &egui::Painter,
    rect: Rect,
    rail: f32,
    horizontal_rail: f32,
    texture: Option<&egui::TextureHandle>,
    face: ShakerFace,
) {
    let ShakerFace {
        frame_color,
        panel_color,
        door,
        handle_right,
        upper,
        glass,
    } = face;
    let rail = rail.max(1.).min(rect.width() / 2.);
    let horizontal_rail = horizontal_rail.max(1.).min(rect.height() / 2.);
    let center = rect.shrink2(Vec2::new(rail, horizontal_rail));
    paint_wood(painter, rect, texture, false, frame_color);
    if glass {
        painter.rect_filled(center, 0., appearance::GLASS);
        painter.line_segment(
            [center.left_top(), center.right_bottom()],
            Stroke::new(1., Color32::from_rgb(240, 248, 244)),
        );
    } else {
        paint_wood(
            painter,
            center,
            texture,
            false,
            shade_wood(panel_color, 0.92),
        );
    }
    for r in [
        Rect::from_min_max(
            Pos2::new(rect.left() + rail, rect.top()),
            Pos2::new(rect.right() - rail, rect.top() + horizontal_rail),
        ),
        Rect::from_min_max(
            Pos2::new(rect.left() + rail, rect.bottom() - horizontal_rail),
            Pos2::new(rect.right() - rail, rect.bottom()),
        ),
    ] {
        paint_wood(painter, r, texture, true, frame_color);
    }
    painter.rect_stroke(
        center,
        0.,
        Stroke::new(1.5, Color32::from_rgb(65, 43, 28)),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [center.left_bottom(), center.right_bottom()],
        Stroke::new(1., Color32::from_rgb(185, 146, 103)),
    );
    painter.rect_stroke(
        rect,
        0.,
        Stroke::new(1.8, Color32::from_rgb(60, 43, 29)),
        egui::StrokeKind::Inside,
    );
    let handle = if door {
        let x = if handle_right {
            rect.right() - rail / 2.
        } else {
            rect.left() + rail / 2.
        };
        let length = (rect.height() * 0.16)
            .clamp(10., 24.)
            .min(rect.height() * 0.6);
        let y = if upper {
            rect.bottom() - rail / 2. - length / 2.
        } else {
            rect.center().y
        };
        Rect::from_center_size(Pos2::new(x, y), Vec2::new(2., length))
    } else {
        Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + rail / 2.),
            Vec2::new((rect.width() * 0.18).clamp(12., 30.), 2.),
        )
    };
    painter.rect_filled(
        handle.translate(Vec2::new(0., 1.)),
        1.,
        Color32::from_black_alpha(70),
    );
    painter.rect_filled(handle, 1., Color32::from_rgb(38, 37, 32));
}

fn refrigerator_upper_targets(scene: &mut Scene, project: &Project, run_id: &str, row: u8) {
    let Some((_, run)) = crate::layout::run(project, run_id) else {
        return;
    };
    for opening in run
        .appliance_openings
        .iter()
        .filter(|o| o.row == row && o.supports_linked_upper())
    {
        let Ok(candidate) = crate::layout::add_fridge_upper(project, &opening.id) else {
            continue;
        };
        let Some(upper) = crate::layout::run(&candidate, run_id).and_then(|(_, run)| {
            run.cabinets.iter().find(|c| {
                c.above_appliance
                    .as_ref()
                    .is_some_and(|link| link.opening_id == opening.id)
            })
        }) else {
            continue;
        };
        let rect = scene.shapes.iter().find_map(|shape| match shape {
            Shape::Rect {
                x,
                y,
                id: Some(id),
                label,
                ..
            } if id == &opening.id && label == &opening.name => Some((*x, *y)),
            _ => None,
        });
        if let Some((x, y)) = rect {
            scene.rect(
                x + (upper.offset - opening.offset).inches(),
                y - (upper.mount_height + upper.height - opening.mount_height - opening.height)
                    .inches(),
                upper.width.inches(),
                upper.height.inches(),
                if opening.kind == ApplianceKind::Freezer {
                    "Cabinet above freezer"
                } else {
                    "Cabinet above fridge"
                }
                .into(),
                Some(format!("fridge-upper:{}", opening.id)),
                "none",
            );
        }
    }
}

#[cfg(test)]
mod refrigerator_target_tests {
    use super::*;
    #[test]
    fn targets_follow_actual_cold_appliance_height_allowance_face_and_rotation_without_source_mutation()
     {
        for kind in [ApplianceKind::Refrigerator, ApplianceKind::Freezer] {
            for rotation in [0, 90, 180, 270] {
                for row in [0, 1] {
                    let mut p = defaults::empty_project();
                    p.rooms[0].width = l("300");
                    p.rooms[0].depth = l("300");
                    let mut run = Run::new("Fridge wall", RunKind::Island);
                    run.id = "wall".into();
                    run.length = l("120");
                    run.ceiling_override = Some(l("96"));
                    run.ceiling_allowance = l("2");
                    run.fitting_allowance = Length::ZERO;
                    run.rotation = rotation;
                    run.x = l("120");
                    run.y = l("120");
                    let mut o = crate::appliances::preset(kind, &run, row, l("30"));
                    o.id = "fridge".into();
                    let width = o.width.inches();
                    run.appliance_openings.push(o);
                    p.rooms[0].runs = vec![run];
                    let before = p.clone();
                    let d = crate::engine::calculate(&p);
                    let mut scene = drawing::elevation_scene(&p, &d, "wall", row, None, true);
                    refrigerator_upper_targets(&mut scene, &p, "wall", row);
                    let target = scene
                        .shapes
                        .iter()
                        .find_map(|s| match s {
                            Shape::Rect {
                                x,
                                y,
                                w,
                                h,
                                id: Some(id),
                                ..
                            } if id == "fridge-upper:fridge" => Some((*x, *y, *w, *h)),
                            _ => None,
                        })
                        .unwrap();
                    assert_eq!(target, (38., 10., width, 22.));
                    assert_eq!(p, before);
                    let mut other = drawing::elevation_scene(&p, &d, "wall", 1 - row, None, true);
                    refrigerator_upper_targets(&mut other, &p, "wall", 1 - row);
                    assert!(!other.shapes.iter().any(
                    |s| matches!(s,Shape::Rect{id:Some(id),..}if id.starts_with("fridge-upper:"))
                ));
                }
            }
        }
    }
    #[test]
    fn occupied_linked_or_ceiling_height_space_does_not_offer_an_add_target() {
        let mut p = defaults::empty_project();
        let mut run = Run::new("Wall", RunKind::Wall);
        run.id = "wall".into();
        run.length = l("120");
        run.fitting_allowance = Length::ZERO;
        let mut o = crate::appliances::preset(ApplianceKind::Refrigerator, &run, 0, l("30"));
        o.id = "fridge".into();
        run.appliance_openings.push(o);
        p.rooms[0].runs = vec![run];
        let linked = crate::layout::add_fridge_upper(&p, "fridge").unwrap();
        let mut occupied = p.clone();
        let mut c = Cabinet::preset(CabinetKind::Upper, "Existing upper");
        c.offset = l("30");
        c.width = l("36");
        c.mount_height = l("72");
        c.height = l("36");
        occupied.rooms[0].runs[0].cabinets.push(c);
        let mut no_height = p;
        no_height.rooms[0].runs[0].ceiling_override = Some(l("72"));
        for p in [linked, occupied, no_height] {
            let mut scene =
                drawing::elevation_scene(&p, &crate::engine::calculate(&p), "wall", 0, None, true);
            refrigerator_upper_targets(&mut scene, &p, "wall", 0);
            assert!(!scene.shapes.iter().any(
                |s| matches!(s,Shape::Rect{id:Some(id),..}if id.starts_with("fridge-upper:"))
            ));
        }
    }
}

#[cfg(test)]
mod wood_tests {
    use super::*;

    #[test]
    fn shaded_back_and_shaker_center_do_not_blend_underlying_wood() {
        // Composite the actual painter layers at an unobstructed interior point,
        // including texture modulation. Looking only at the last fill misses
        // translucent wood bleeding through from the case or hardwood frame.
        let render = |kind, underlying: &str, textured: bool| {
            let mut p = defaults::legacy_project();
            for (id, color) in [
                ("ply34", underlying),
                ("poplar", underlying),
                ("ply14", "#6080A0"),
                ("mdf14", "#6080A0"),
                ("mdf12", "#6080A0"),
            ] {
                p.materials
                    .iter_mut()
                    .find(|m| m.id == id)
                    .unwrap()
                    .appearance = Some(PlywoodAppearance {
                    color: color.into(),
                });
            }
            let mut c = Cabinet::preset(CabinetKind::Upper, "Opaque wood audit");
            c.height = l("30");
            c.sections[0].fronts = vec![Front::new(kind)];
            c.sections[0].shelves.clear();
            let mut run = Run::new("Audit", RunKind::Wall);
            run.cabinets = vec![c.clone()];
            p.rooms[0].runs = vec![run];
            let design = crate::engine::calculate(&p);
            let ctx = egui::Context::default();
            // A constant opaque texel makes the texture path's source-over
            // composition independently calculable without a GPU or UV sampling.
            let texture = textured.then(|| {
                ctx.load_texture(
                    "wood opacity test",
                    egui::ColorImage::new([1, 1], vec![Color32::from_gray(204)]),
                    egui::TextureOptions::LINEAR,
                )
            });
            let rect = Rect::from_min_size(Pos2::new(20., 20.), Vec2::new(360., 300.));
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                paint_cabinet_face(
                    &ctx.layer_painter(egui::LayerId::background()),
                    rect,
                    &c,
                    &p,
                    &design,
                    false,
                    texture.as_ref(),
                );
            });
            let point = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.35);
            let mut pixel = [255.0_f32; 3];
            for shape in output.shapes {
                let (color, modulation) = match shape.shape {
                    egui::Shape::Rect(r) if r.rect.contains(point) => (r.fill, 1.0),
                    egui::Shape::Mesh(m) if m.calc_bounds().contains(point) => {
                        assert!(m.vertices.iter().all(|v| v.color == m.vertices[0].color));
                        (m.vertices[0].color, 0.8)
                    }
                    _ => continue,
                };
                for (channel, source) in pixel.iter_mut().zip(color.to_array()) {
                    *channel =
                        source as f32 * modulation + *channel * (1.0 - color.a() as f32 / 255.0);
                }
            }
            pixel
        };
        for kind in [FrontKind::Open, FrontKind::Door, FrontKind::Drawer] {
            for textured in [false, true] {
                let red = render(kind, "#E02020", textured);
                let green = render(kind, "#20E020", textured);
                assert_eq!(
                    red, green,
                    "{kind:?}, textured={textured}: underlying wood leaked through"
                );
                assert!(
                    red[2] > red[0],
                    "{kind:?} textured={textured} pixel={red:?}: independently selected blue panel"
                );
            }
        }
    }

    #[test]
    fn exposed_face_frames_are_independent_of_case_and_shelf_appearance() {
        let mut p = defaults::legacy_project();
        let mut run = Run::new("Frame audit", RunKind::Wall);
        let mut c = Cabinet::preset(CabinetKind::Upper, "Custom framing");
        c.id = "frame-audit".into();
        c.height = l("30");
        c.sections[0].shelves = vec![Shelf {
            id: "shelf".into(),
            kind: ShelfKind::Fixed,
            elevation: l("18"),
            depth: l("10"),
        }];
        run.cabinets = vec![c];
        p.rooms[0].runs = vec![run];
        let render = |p: &Project| {
            let c = &p.rooms[0].runs[0].cabinets[0];
            let design = crate::engine::calculate(p);
            let rect = Rect::from_min_size(Pos2::new(20., 20.), Vec2::new(360., 300.));
            let ctx = egui::Context::default();
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                paint_cabinet_face(
                    &ctx.layer_painter(egui::LayerId::background()),
                    rect,
                    c,
                    p,
                    &design,
                    false,
                    None,
                );
            });
            // Quarter-inch inset is exposed even beside overlay doors, and avoids outlines.
            let points = [
                Pos2::new(22.5, 100.),
                Pos2::new(377.5, 100.),
                Pos2::new(200., 22.5),
                Pos2::new(200., 317.5),
                Pos2::new(200., 136.25), // center of the 3/4-inch shelf at 18 inches
            ];
            points.map(|point| {
                output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        egui::Shape::Rect(r) if r.rect.contains(point) && r.fill.a() > 0 => {
                            Some(r.fill)
                        }
                        _ => None,
                    })
                    .next_back()
                    .unwrap()
            })
        };
        let red = Color32::from_rgb(192, 64, 48);
        let blue = Color32::from_rgb(48, 80, 192);
        let green = Color32::from_rgb(48, 160, 64);
        for kind in [FrontKind::Open, FrontKind::Door] {
            p.rooms[0].runs[0].cabinets[0].sections[0].fronts = vec![Front::new(kind)];
            for (case, frame, expected_case, expected_frame) in [
                ("#C04030", "#3050C0", red, blue),
                ("#30A040", "#3050C0", green, blue),
                ("#30A040", "#C04030", green, red),
            ] {
                for (id, color) in [("ply34", case), ("poplar", frame)] {
                    p.materials
                        .iter_mut()
                        .find(|m| m.id == id)
                        .unwrap()
                        .appearance = Some(PlywoodAppearance {
                        color: color.into(),
                    });
                }
                let colors = render(&p);
                assert_eq!(
                    &colors[..4],
                    &[expected_frame; 4],
                    "exposed {kind:?} framing"
                );
                if kind == FrontKind::Open {
                    assert_eq!(colors[4], expected_case, "shelf remains plywood");
                }
            }
        }
    }

    #[test]
    fn applied_end_materials_follow_mirrored_sides_and_solid_fallback() {
        let mut p = defaults::legacy_project();
        p.materials
            .iter_mut()
            .find(|m| m.id == "ply14")
            .unwrap()
            .appearance = Some(PlywoodAppearance {
            color: "#3050C0".into(),
        });
        let mut c = Cabinet::preset(CabinetKind::Base, "Custom name");
        c.surfaces.left = Surface::PlainPanel;
        c.surfaces.panel_material = Some("ply14".into());
        let blue = Color32::from_rgb(48, 80, 192);
        for row in [0, 1] {
            c.row = row;
            let (visible, opposite) = if row == 0 {
                (drawing::IslandView::Left, drawing::IslandView::Right)
            } else {
                (drawing::IslandView::Right, drawing::IslandView::Left)
            };
            assert_eq!(island_wood(&p, &c, Some(visible)), blue);
            assert_eq!(island_wood(&p, &c, Some(opposite)), appearance::WOOD);
        }
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.));
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            paint_wood(&painter, rect, None, false, blue);
        });
        assert!(output.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Rect(r) if r.rect == rect && r.fill == blue)));
    }
}
