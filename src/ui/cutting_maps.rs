//! Native cutting-map artwork; placement, grain and remnants stay calculation-owned.
use super::appearance::{BORDER, GREEN, INK, ROW, SAGE};
use super::*;
use crate::build_packet::AliasMap;

fn wood_color(material: Option<&Material>) -> Color32 {
    let name = material.map(|m| m.name.to_lowercase()).unwrap_or_default();
    if name.contains("walnut") {
        Color32::from_rgb(216, 189, 155)
    } else if name.contains("mdf") {
        Color32::from_rgb(225, 220, 208)
    } else {
        Color32::from_rgb(239, 225, 197)
    }
}
impl DesignerApp {
    pub(super) fn stock_map(
        &mut self,
        ui: &mut egui::Ui,
        stock: &crate::cutting::StockPlan,
        report: &shopping::ReportCache,
        aliases: &AliasMap,
    ) {
        let wide = ui.available_width() > 1100.;
        let draw = |this: &mut Self, ui: &mut egui::Ui| {
            this.cut_map_art(ui, stock, report, aliases, if wide { 340. } else { 180. })
        };
        if wide {
            let left = ui.available_width() * 0.60;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(left, 0.),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(left);
                        draw(self, ui);
                    },
                );
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong("Pieces on this sheet / board");
                    egui::ScrollArea::vertical()
                        .id_salt((&stock.id, "legend"))
                        .max_height(260.)
                        .show(ui, |ui| self.cut_map_legend(ui, stock, report, aliases));
                });
            });
        } else {
            draw(self, ui);
            let legend = egui::CollapsingHeader::new(format!(
                "Pieces on this sheet / board ({})",
                stock.placements.len()
            ))
            .id_salt((&stock.id, "labels"))
            .show(ui, |ui| self.cut_map_legend(ui, stock, report, aliases));
            self.remember(
                format!("cutting.legend.{}", stock.id),
                &legend.header_response,
            );
        }
        let used: f64 = stock
            .placements
            .iter()
            .map(|p| p.width.inches() * p.length.inches())
            .sum();
        let area = stock.width.inches() * stock.length.inches();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "Sheet area used {:.1}%",
                if area > 0. { used / area * 100. } else { 0. }
            ));
            ui.label(format!(
                "Unused {:.2} sq ft · includes reusable remnants, trim and kerf",
                stock.waste_area / 144.
            ));
        });
        if !stock.leftovers.is_empty() {
            let leftovers = egui::CollapsingHeader::new(format!(
                "Reusable leftovers ({})",
                stock.leftovers.len()
            ))
            .id_salt((&stock.id, "leftovers"))
            .show(ui, |ui| {
                ui.small("Sage areas are planned reusable remnants, not saved shop inventory.");
                for remnant in &stock.leftovers {
                    ui.label(format!(
                        "{} × {} · reference x {}, y {}",
                        self.measure(remnant.width),
                        self.measure(remnant.length),
                        self.measure(remnant.x),
                        self.measure(remnant.y)
                    ));
                }
            });
            self.remember(
                format!("cutting.leftovers.{}", stock.id),
                &leftovers.header_response,
            );
        }
        ui.small("Layout only · use the stated dimensions; kerf/trim gaps are not additional parts. Click a piece or its label below to inspect.");
    }
    fn cut_map_art(
        &mut self,
        ui: &mut egui::Ui,
        stock: &crate::cutting::StockPlan,
        report: &shopping::ReportCache,
        aliases: &AliasMap,
        max_height: f32,
    ) {
        let available = ui.available_width();
        if stock.width <= Length::ZERO || stock.length <= Length::ZERO {
            ui.label("Invalid stock dimensions; review cutting checks.");
            return;
        }
        let scale = ((available - 52.).max(20.) / stock.length.inches() as f32)
            .min(max_height / stock.width.inches() as f32);
        let size = Vec2::new(stock.length.inches() as f32, stock.width.inches() as f32) * scale;
        let (area, response) =
            ui.allocate_exact_size(Vec2::new(available, size.y + 60.), Sense::hover());
        self.remember(format!("cutting.map_canvas.{}", stock.id), &response);
        let rect = Rect::from_min_size(area.min + Vec2::new(35., 30.), size);
        let painter = ui.painter_at(area);
        painter.rect_filled(rect, 0., Color32::from_rgb(219, 211, 191));
        let stock_rect = |x: Length, y: Length, w: Length, l: Length| {
            Rect::from_min_size(
                rect.min + Vec2::new(y.inches() as f32, x.inches() as f32) * scale,
                Vec2::new(l.inches() as f32, w.inches() as f32) * scale,
            )
        };
        let material = report.project.material(&stock.material_id);
        let grain = material
            .is_some_and(|m| m.grain == Grain::AlongLength || m.kind == MaterialKind::Hardwood);
        let arrow_y = rect.top() - 12.;
        painter.arrow(
            Pos2::new(rect.left(), arrow_y),
            Vec2::new(rect.width(), 0.),
            Stroke::new(1.5, GREEN),
        );
        painter.text(
            Pos2::new(rect.left(), arrow_y - 16.),
            egui::Align2::LEFT_TOP,
            if grain {
                "Grain → along stock length"
            } else {
                "Stock length → · grain unrestricted"
            },
            appearance::bold(ui.ctx(), 12.),
            INK,
        );
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() + 7.),
            egui::Align2::CENTER_TOP,
            format!("{} length", self.measure(stock.length)),
            appearance::bold(ui.ctx(), 12.),
            INK,
        );
        // Place the stock width in the margin; the orientation stays the same as the saved cutting coordinates.
        let label = painter.layout_no_wrap(
            format!("{} width", self.measure(stock.width)),
            appearance::bold(ui.ctx(), 12.),
            INK,
        );
        let label_pos = Pos2::new(rect.left() - 13., rect.center().y + label.size().x / 2.);
        painter.add(
            egui::epaint::TextShape::new(label_pos, label, INK)
                .with_angle(-std::f32::consts::FRAC_PI_2),
        );
        for remnant in &stock.leftovers {
            let r = stock_rect(remnant.x, remnant.y, remnant.width, remnant.length);
            painter.rect_filled(r, 0., SAGE);
            painter.rect_stroke(r, 0., Stroke::new(0.8, BORDER), egui::StrokeKind::Inside);
            ui.interact(
                r,
                ui.id().with((&stock.id, "remnant", remnant.x, remnant.y)),
                Sense::hover(),
            )
            .on_hover_text(format!(
                "Planned reusable leftover · {} × {}",
                self.measure(remnant.width),
                self.measure(remnant.length)
            ));
        }
        for (index, placement) in stock.placements.iter().enumerate() {
            let r = stock_rect(placement.x, placement.y, placement.width, placement.length);
            let response = ui.interact(
                r,
                ui.id()
                    .with((&stock.id, &placement.part_id, placement.instance)),
                Sense::click(),
            );
            self.remember(
                format!("cutting.{}.{}", stock.id, placement.part_id),
                &response,
            );
            self.remember(
                format!(
                    "cutting.placement.{}.{}.{}",
                    stock.id, placement.part_id, placement.instance
                ),
                &response,
            );
            painter.rect_filled(
                r.shrink(0.5),
                0.,
                if response.hovered() {
                    Color32::from_rgb(218, 232, 202)
                } else {
                    wood_color(material)
                },
            );
            painter.rect_stroke(r, 0., Stroke::new(1.5, INK), egui::StrokeKind::Inside);
            let alias = aliases
                .part(&placement.part_id, placement.instance)
                .unwrap_or("Part");
            let text = if r.width() > 80. && r.height() > 25. {
                format!("{alias}{}", if placement.rotated { " ↻" } else { "" })
            } else {
                (index + 1).to_string()
            };
            if r.width() > 18. && r.height() > 15. {
                let mut job = egui::text::LayoutJob::simple(
                    text,
                    appearance::bold(ui.ctx(), 12.),
                    INK,
                    (r.width() - 6.).max(1.),
                );
                job.wrap.max_rows = 1;
                job.wrap.overflow_character = Some('…');
                let galley = painter.layout_job(job);
                let pos = r.center() - galley.size() / 2.;
                painter
                    .with_clip_rect(r.shrink(1.).intersect(area))
                    .galley(pos, galley, INK);
            }
            if response.clicked() {
                self.open_detail(placement.part_id.clone());
            }
            if let Some(part) = report
                .design
                .parts
                .iter()
                .find(|p| p.id == placement.part_id)
            {
                response.on_hover_text(format!(
                    "{} · {} · {}\nRaw {} × {} · {}{}",
                    alias,
                    part.name,
                    crate::workshop::cabinet_name(&report.project, part),
                    self.measure(part.width),
                    self.measure(part.length),
                    crate::workshop::grain_label(part.grain, part.allow_rotation),
                    if placement.rotated {
                        " · rotated on stock"
                    } else {
                        ""
                    }
                ));
            }
        }
        painter.rect_stroke(rect, 0., Stroke::new(2., INK), egui::StrokeKind::Inside);
    }
    fn cut_map_legend(
        &mut self,
        ui: &mut egui::Ui,
        stock: &crate::cutting::StockPlan,
        report: &shopping::ReportCache,
        aliases: &AliasMap,
    ) {
        for (index, placement) in stock.placements.iter().enumerate() {
            if let Some(part) = report
                .design
                .parts
                .iter()
                .find(|p| p.id == placement.part_id)
            {
                egui::Frame::new()
                    .fill(if index % 2 == 0 {
                        ROW
                    } else {
                        appearance::PAPER
                    })
                    .inner_margin(5.)
                    .show(ui, |ui| {
                        let r = ui.link(format!(
                            "{} · {}{}",
                            index + 1,
                            aliases.part(&part.id, placement.instance).unwrap_or("Part"),
                            if placement.rotated { " ↻" } else { "" }
                        ));
                        self.remember(
                            format!(
                                "cutting.legend.part.{}.{}.{}",
                                stock.id, part.id, placement.instance
                            ),
                            &r,
                        );
                        if r.clicked() {
                            self.open_detail(part.id.clone());
                        }
                        ui.label(format!(
                            "{} · {}",
                            part.name,
                            crate::workshop::cabinet_name(&report.project, part)
                        ));
                        ui.small(format!(
                            "Raw {} × {} · {}",
                            self.measure(part.width),
                            self.measure(part.length),
                            crate::workshop::grain_label(part.grain, part.allow_rotation)
                        ));
                    });
            }
        }
    }
}
