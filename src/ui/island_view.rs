//! Transient island projection controls; edits still use existing project operations.
use super::*;
impl DesignerApp {
    pub(super) fn island_projection_active(&self) -> bool {
        self.workspace == Workspace::Elevation
            && self.island_view.is_some()
            && crate::layout::run(self.session.project(), &self.run_id)
                .is_some_and(|(_, r)| r.kind == RunKind::Island)
    }
    pub(super) fn island_view_controls(&mut self, ui: &mut egui::Ui, run: &Run) {
        let previous = (self.island_view, self.face);
        ui.horizontal_wrapped(|ui| {
            for (view, face, label, key) in [
                (None, 0, "Front", "layout.row.0"),
                (None, 1, "Back", "layout.row.1"),
                (
                    Some(drawing::IslandView::Top),
                    self.face,
                    "Top down",
                    "island.view.top",
                ),
                (
                    Some(drawing::IslandView::Left),
                    self.face,
                    "Left end",
                    "island.view.left",
                ),
                (
                    Some(drawing::IslandView::Right),
                    self.face,
                    "Right end",
                    "island.view.right",
                ),
            ] {
                let active = self.island_view == view && (view.is_some() || self.face == face);
                let r = ui.selectable_label(active, label);
                self.remember(key, &r);
                if r.clicked() {
                    self.island_view = view;
                    self.face = face;
                }
            }
        });
        if !self.elevation_preview {
            let front = run
                .cabinets
                .iter()
                .any(|c| c.row == 0 && c.kind != CabinetKind::Upper);
            let back = run
                .cabinets
                .iter()
                .any(|c| c.row == 1 && c.kind != CabinetKind::Upper);
            let appliance = run.appliance_openings.iter().any(|o| o.row == 1);
            let matches = crate::layout::island_back_matches(run);
            let label = if !front {
                "Add front cabinets first"
            } else if appliance {
                "Back has appliances / reserved space"
            } else if matches {
                "Back matches front"
            } else if back {
                "Align back to front"
            } else {
                "Copy front to back"
            };
            let r = ui.add_enabled(
                front && !appliance && !matches,
                egui::Button::new(egui::RichText::new(label).color(appearance::GREEN)),
            );
            self.remember("run.opposing", &r);
            if r.clicked() {
                self.queue_ui_action(UiActionKind::CopyIslandBack {
                    run_id: run.id.clone(),
                });
            }
            if front && !matches && run.fitting_allowance > Length::ZERO {
                ui.small(format!("Matching ends clears the {} wall-fitting allowance. Cabinet sizes stay unchanged.",self.dimension(run.fitting_allowance)));
            }
            if front && !matches && run.filler_left != run.filler_right {
                ui.small("Matching ends requires equal left/right fillers in Island settings.");
            }
        }
        if previous != (self.island_view, self.face) {
            self.zoom = 1.;
            self.pan = Vec2::ZERO;
            self.drag_start = None;
            if self.island_view.is_none() {
                let wrong_face = self
                    .session
                    .project()
                    .cabinet(&self.selected)
                    .is_some_and(|(_, _, c)| c.row != self.face)
                    || crate::layout::appliance(self.session.project(), &self.selected)
                        .is_some_and(|(_, _, o)| o.row != self.face);
                if wrong_face {
                    self.select(run.id.clone());
                    self.show_details = Some(false);
                }
            }
        }
        if self.island_view == Some(drawing::IslandView::Top) && !self.elevation_preview {
            ui.horizontal_wrapped(|ui| {
                for (upper, label) in [(false, "Bases"), (true, "Overhead")] {
                    let r = ui.selectable_value(&mut self.layout_band_upper, upper, label);
                    self.remember(format!("fit.band.{upper}"), &r);
                }
                ui.small(format!(
                    "Add to {} · W/D include fronts and panels",
                    if self.face == 0 { "Front" } else { "Back" }
                ));
            });
        }
    }
    pub(super) fn paint_island_text(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        pos: Pos2,
        label: (String, bool),
        object: Option<Rect>,
        canvas: Rect,
    ) {
        let (text, measurement) = label;
        let available = (object.map_or(canvas.right(), |r| r.right()) - pos.x - 3.).max(12.);
        let size = if object.is_some_and(|r| r.width() < 90.) {
            12.
        } else {
            14.
        };
        let font = if measurement {
            appearance::bold(ui.ctx(), size)
        } else {
            egui::FontId::proportional(size)
        };
        let mut job = egui::text::LayoutJob::simple(text.clone(), font, appearance::INK, available);
        job.wrap.max_rows = 1;
        job.wrap.overflow_character = Some('…');
        let galley = painter.layout_job(job);
        let bounds = Rect::from_min_size(pos, galley.size());
        if measurement {
            painter.rect_filled(bounds.expand(2.), 2., appearance::PAPER);
        }
        painter.galley(pos, galley, appearance::INK);
        let r = ui.interact(
            bounds,
            ui.id()
                .with(("island.text", pos.x.to_bits(), pos.y.to_bits())),
            Sense::hover(),
        );
        if measurement {
            self.remember(format!("island.dimension.{}.{}", pos.x, pos.y), &r);
        }
        r.on_hover_text(text);
    }
}
