use super::*;
impl DesignerApp {
    pub(super) fn drawing(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.setup_guidance(ui, project);
        if self.workspace == Workspace::Elevation {
            self.layout_tools(ui, project);
        }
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
                    .design
                    .parts
                    .iter()
                    .any(|p| p.id == self.selected)
                {
                    ui.selectable_value(&mut self.part_view, true, "Selected part");
                }
            }
            if self.workspace == Workspace::Elevation
                && crate::layout::run(project, &self.run_id)
                    .is_some_and(|(_, r)| r.kind == RunKind::Island)
            {
                ui.selectable_value(&mut self.face, 0, "Face 1");
                ui.selectable_value(&mut self.face, 1, "Opposing face 2");
            }
            ui.checkbox(&mut self.dimensions, "Dimensions");
            if self.button(ui, "drawing.fit", "Fit view") {
                self.zoom = 1.;
                self.pan = Vec2::ZERO;
            }
        });
        if self.workspace == Workspace::Cabinet && self.cabinet_id.is_none() {
            ui.label("Select a cabinet in the project tree, or add a preset.");
            return;
        }
        let scene = if self.workspace == Workspace::Elevation {
            drawing::elevation_scene_band(
                &self.session.project,
                &self.session.design,
                &self.run_id,
                self.face,
                Some(&self.selected),
                self.dimensions,
                self.layout_band_upper,
            )
        } else if self.part_view {
            drawing::part_scene(
                &self.session.project,
                &self.session.design,
                &self.selected,
                self.dimensions,
            )
        } else {
            drawing::cabinet_scene(
                &self.session.project,
                &self.session.design,
                self.cabinet_id.as_deref().unwrap_or(""),
                self.view,
                Some(&self.selected),
                self.dimensions,
            )
        };
        ui.small("Drag to move · Shift: no snap · wheel: zoom · middle-drag: pan");
        self.paint_scene(ui, scene, project);
    }
    fn paint_scene(&mut self, ui: &mut egui::Ui, scene: Scene, project: &mut Project) {
        let scene = scene.present(self.units);
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::new(100., 100.)),
            Sense::click_and_drag(),
        );
        self.remember("drawing.canvas", &response);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6., Color32::from_rgb(235, 239, 235));
        let scale = ((rect.width() - 60.) / scene.width.max(1.) as f32)
            .min((rect.height() - 60.) / scene.height.max(1.) as f32)
            * self.zoom;
        let origin = rect.center()
            - Vec2::new(scene.width as f32, scene.height as f32) * scale / 2.
            + self.pan;
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                self.zoom = (self.zoom * (scroll * 0.002).exp()).clamp(0.15, 12.);
            }
        }
        if response.dragged_by(egui::PointerButton::Middle) {
            self.pan += response.drag_delta();
        }
        let point = |x: f64, y: f64| origin + Vec2::new(x as f32 * scale, y as f32 * scale);
        let mut hits = Vec::new();
        let mut text_bounds: Vec<Rect> = vec![];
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
                    let r = Rect::from_min_size(
                        point(x, y),
                        Vec2::new(w as f32 * scale, h as f32 * scale),
                    );
                    painter.rect_filled(r, 1., color(&fill));
                    painter.rect_stroke(
                        r,
                        1.,
                        Stroke::new(
                            if id.as_deref() == Some(&self.selected) {
                                2.5
                            } else {
                                1.
                            },
                            color(&stroke),
                        ),
                        egui::StrokeKind::Inside,
                    );
                    let _ = label; // Shape labels are metadata; explicit Text shapes supply visible annotations.
                    if let Some(id) = id {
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
                    painter.add(egui::Shape::convex_polygon(
                        points.clone(),
                        color(&fill),
                        Stroke::new(1., color(&stroke)),
                    ));
                    let _ = label; // Number/name text is emitted once by the shared drawing scene.
                    if let Some(id) = id {
                        self.widget_rects
                            .entry(format!("drawing.{id}"))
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
                        Stroke::new(1., color(&stroke)),
                    );
                }
                Shape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    stroke,
                } => {
                    painter.line_segment(
                        [point(x1, y1), point(x2, y2)],
                        Stroke::new(1., color(&stroke)),
                    );
                }
                Shape::Text {
                    x,
                    y,
                    text,
                    size: _,
                    ..
                } => {
                    let pos = point(x, y);
                    let available = hits
                        .iter()
                        .rev()
                        .find(|(r, _, _)| r.contains(pos))
                        .map(|(r, _, _)| (r.right() - pos.x - 2.).max(24.))
                        .unwrap_or(rect.right() - pos.x - 4.)
                        .max(24.);
                    let mut job = egui::text::LayoutJob::simple(
                        text,
                        egui::FontId::proportional(11.),
                        Color32::from_rgb(42, 58, 51),
                        available,
                    );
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
                        painter.galley(pos, galley, Color32::from_rgb(42, 58, 51));
                        text_bounds.push(bounds);
                    }
                }
            }
        }
        if hidden_labels {
            painter.text(
                rect.left_bottom() + Vec2::new(8., -16.),
                egui::Align2::LEFT_TOP,
                "Zoom in for more dimensions",
                egui::FontId::proportional(11.),
                Color32::from_rgb(42, 58, 51),
            );
        }
        if let Some(pos) = response.interact_pointer_pos() {
            let hit = hits
                .iter()
                .rev()
                .find(|(r, points, _)| r.contains(pos) && point_in_polygon(pos, points))
                .map(|(_, _, id)| id.clone());
            let hit_owner = hit
                .as_deref()
                .and_then(|id| hit_cabinet_owner(id, project, &self.session.design));
            if response.clicked()
                && let Some(hit_id) = hit.clone()
            {
                let prior_workspace = self.workspace;
                let prior_zoom = self.zoom;
                let prior_pan = self.pan;
                let selection = if prior_workspace == Workspace::Elevation {
                    hit_owner
                        .as_ref()
                        .map(|(owner, _)| {
                            if self.cabinet_id.as_deref() == Some(owner.as_str()) {
                                hit_id.clone()
                            } else {
                                owner.clone()
                            }
                        })
                        .unwrap_or(hit_id)
                } else {
                    hit_id
                };
                self.select(selection);
                if prior_workspace == Workspace::Elevation {
                    self.show_details = Some(true);
                    self.workspace = prior_workspace;
                    self.zoom = prior_zoom;
                    self.pan = prior_pan;
                }
            }
            let drag_cabinet = hit_owner
                .filter(|(_, draggable)| *draggable)
                .map(|(owner, _)| owner);
            if response.drag_started()
                && self.workspace == Workspace::Elevation
                && let Some(id) = drag_cabinet
                && let Some((_, _, c)) = project.cabinet(&id)
            {
                self.drag_start = Some((
                    id.clone(),
                    c.offset,
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pos),
                ));
                self.selected = id.clone();
                self.cabinet_id = Some(id);
                self.buffers.clear();
            }
            if (response.dragged() || response.drag_stopped())
                && let Some((id, start, pointer_start)) = self.drag_start.clone()
                && let Some((_, _, _cabinet)) = project.cabinet(&id)
            {
                let delta = (pos - pointer_start) / scale;
                let inches = delta.x;
                let candidate = (start + Length::from_inches(inches as f64)).snap(l("1/8"));
                let (offset, target) = if self.snap_enabled && !ui.input(|i| i.modifiers.shift) {
                    crate::layout::snap_offset(
                        project,
                        &id,
                        candidate,
                        Length::from_inches((8. / scale) as f64),
                    )
                } else {
                    (candidate, None)
                };
                let proposed = crate::layout::move_cabinet(project, &id, offset);
                let valid = proposed.is_ok();
                if let Some(bounds) = self.widget_rects.get(&format!("drawing.{id}")) {
                    let distance = (offset - start).inches() as f32 * scale;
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
                            offset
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
    if let Some((_, _, cabinet)) = project.cabinet(id) {
        return Some((cabinet.id.clone(), true));
    }
    for room in &project.rooms {
        for run in &room.runs {
            for cabinet in &run.cabinets {
                if cabinet.sections.iter().any(|section| section.id == id)
                    || cabinet.sinks.iter().any(|sink| sink.id == id)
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
