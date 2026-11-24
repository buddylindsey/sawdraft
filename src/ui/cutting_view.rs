use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Blanks,
    Maps,
    Unreleased,
}
impl DesignerApp {
    pub(super) fn cutting(&mut self, ui: &mut egui::Ui) {
        if self.purchase_basis == shopping::PurchaseBasis::Allocation {
            ui.label("Allocation review has no standalone cutting plan. Use the scope shopping plan to calculate cuts.");
            if self.button(ui, "cutting.standalone", "Show standalone scope plan") {
                self.purchase_basis = shopping::PurchaseBasis::Standalone;
            }
            return;
        }
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let summary = crate::workshop::summarize(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
        );
        ui.heading(format!(
            "Cutting plan · {} · {}",
            self.scope_kind(),
            self.scope_name()
        ));
        ui.label(format!(
            "Revision {} · {} mapped blanks · {} schedule-only hardwood blanks · {} unresolved parts",
            self.session.project.revision, summary.allocated_blanks, summary.schedule_only_blanks, summary.unallocated_blanks
        ));
        ui.small("Work one material and thickness at a time. Numbered maps link blanks to their part labels. ~ marks display rounding; exact fabrication values are in the grouped CSV.");
        ui.horizontal_wrapped(|ui| {
            for (tab, label, key) in [
                (Tab::Blanks, "Blanks by size", "cutting.tab.blanks"),
                (Tab::Maps, "Sheet & board maps", "cutting.tab.maps"),
                (Tab::Unreleased, "Not released", "cutting.tab.unreleased"),
            ] {
                let r = ui.selectable_value(&mut self.cutting_tab, tab, label);
                self.remember(key, &r);
            }
        });
        egui::ScrollArea::vertical().id_salt(("cutting", self.cutting_tab as u8)).show(ui, |ui| {
            for issue in &report.cuts.issues { ui.colored_label(Color32::from_rgb(163,69,25), issue); }
            self.widget_rects.insert("cutting.viewport".into(),ui.clip_rect());
            match self.cutting_tab {
                Tab::Blanks => {
                    ui.heading("Raw blank schedule");
                    if summary.blank_groups.is_empty() { ui.label("No ready blanks yet. Review Not released for the affected construction or stock requirement."); }
                    for group in &summary.blank_groups {
                        ui.group(|ui| {
                            ui.heading(format!("{} · {} thick", group.material.name, self.dimension(group.thickness)));
                            let mut width = None;
                            for batch in &group.batches {
                                if width != Some(batch.width) { ui.separator(); ui.strong(format!("Rip width {}", self.dimension(batch.width))); width = Some(batch.width); }
                                ui.horizontal_wrapped(|ui| {
                                    ui.strong(format!("{} blanks · {} × {}", batch.quantity, self.dimension(batch.width), self.dimension(batch.length)));
                                    if batch.finished_width != batch.width || batch.finished_length != batch.length { ui.label(format!("Finish to {} × {}", self.dimension(batch.finished_width), self.dimension(batch.finished_length))); }
                                });
                                ui.small(crate::workshop::grain_label(batch.grain, batch.allow_rotation));
                                for member in &batch.members {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(format!("{} × {} · {}", member.quantity, member.part.name, crate::workshop::cabinet_name(&report.project, member.part)));
                                        if self.button(ui, &format!("blank.part.{}", member.part.id), "Inspect part") { self.open_detail(member.part.id.clone()); }
                                    });
                                let labels = egui::CollapsingHeader::new("Labels & maps").id_salt((&member.part.id, "blank_labels")).show(ui, |ui| {
                                    let aliases=crate::build_packet::AliasMap::new(&self.session.project,&self.session.design);
                                    ui.small(format!("{} · {} mapped, {} schedule-only",(1..=member.part.quantity).filter_map(|n|aliases.part(&member.part.id,n)).collect::<Vec<_>>().join(", "),member.allocated_quantity,member.schedule_only_quantity));
                                    for plan_id in &member.plan_ids {
                                        if self.button(ui, &format!("blank.map.{}.{}", member.part.id, plan_id), &format!("Open map {plan_id}")) {
                                            self.selected=plan_id.clone(); self.cutting_tab=Tab::Maps;
                                        }
                                    }
                                });
                                self.remember(format!("blank.labels.{}", member.part.id), &labels.header_response);

                                }
                            }
                        });
                    }
                }
                Tab::Unreleased => {
                    ui.heading("Not released for cutting");
                    if summary.uncut.is_empty() { ui.label("No unresolved blanks. Ready bulk hardwood is listed in the size schedule; it has no invented board map."); }
                    for uncut in &summary.uncut {
                        ui.group(|ui| {
                            ui.strong(format!("{} × {} · {}", uncut.quantity, uncut.part.name, crate::workshop::cabinet_name(&report.project, uncut.part)));
                            ui.label(&uncut.reason);
                            if self.button(ui, &format!("cutting.excluded.{}", uncut.part.id), "Inspect part") { self.open_detail(uncut.part.id.clone()); }
                        });
                    }
                }
                Tab::Maps => {
                    ui.heading("Stock layouts by stock size");
                    ui.small("Compared packing passes choose a feasible guillotine plan; a global optimum is not guaranteed.");
                    for batch in &summary.stock_batches {
                        ui.heading(format!("{} · {} thick · {} × {}", batch.material.name, self.dimension(batch.thickness), self.dimension(batch.width), self.dimension(batch.length)));
                        for (index, stock) in batch.plans.iter().enumerate() {
                            let map=ui.group(|ui| {
                                let heading=ui.strong(format!("Map {} of {} · {}", index+1,batch.plans.len(),if stock.existing {"Already owned"}else{"New purchase"}));
                                self.remember(format!("cutting.map_header.{}",stock.id),&heading);
                                ui.small(format!("Map label: {}",stock.id));
                                self.stock_map(ui,stock,&report);
                                heading.rect
                            });
                            self.remember(format!("cutting.map.{}",stock.id),&map.response);
                            if self.selected==stock.id {
                                // Defer focus until the new scroll area's content height is known.
                                // Focus the whole map; for oversized maps, make its heading reachable.
                                ui.scroll_to_rect(map.response.rect,Some(egui::Align::TOP));
                                let viewport=ui.clip_rect();
                                let visible=if map.response.rect.height()<=viewport.height() {
                                    map.response.rect.min.y>=viewport.min.y-1. && map.response.rect.max.y<=viewport.max.y+1.
                                }else{
                                    map.inner.min.y>=viewport.min.y-1. && map.inner.min.y<=viewport.min.y+24.
                                };
                                if visible { self.selected.clear(); }
                            }
                        }
                    }
                }
            }
        });
    }
    fn stock_map(
        &mut self,
        ui: &mut egui::Ui,
        stock: &crate::cutting::StockPlan,
        report: &shopping::ReportCache,
    ) {
        let width = ui.available_width().min(700.);
        let scale = (width / stock.length.inches() as f32).min(4.);
        let size = Vec2::new(
            stock.length.inches() as f32 * scale,
            stock.width.inches() as f32 * scale,
        );
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0., Color32::from_rgb(216, 201, 164));
        for (index, placement) in stock.placements.iter().enumerate() {
            let r = Rect::from_min_size(
                rect.min
                    + Vec2::new(placement.y.inches() as f32, placement.x.inches() as f32) * scale,
                Vec2::new(
                    placement.length.inches() as f32,
                    placement.width.inches() as f32,
                ) * scale,
            );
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
            painter.rect_filled(
                r.shrink(1.),
                0.,
                if self.selected == placement.part_id {
                    Color32::from_rgb(108, 179, 166)
                } else {
                    Color32::from_rgb(241, 229, 200)
                },
            );
            painter.rect_stroke(
                r,
                0.,
                Stroke::new(1., Color32::from_rgb(110, 95, 65)),
                egui::StrokeKind::Inside,
            );
            if r.width() > 25. && r.height() > 16. {
                painter.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{}{}", index + 1, if placement.rotated { " ↻" } else { "" }),
                    egui::FontId::proportional(12.),
                    Color32::BLACK,
                );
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
                    "{} · {} · label {} #{}",
                    part.name,
                    crate::workshop::cabinet_name(&report.project, part),
                    part.id,
                    placement.instance
                ));
            }
        }
        let used = stock
            .placements
            .iter()
            .map(|p| p.width.inches() * p.length.inches())
            .sum::<f64>();
        let area = stock.width.inches() * stock.length.inches();
        ui.label(format!("Raw blank yield {:.1}% · unused {:.2} sq ft (includes reusable remnants, trim and kerf)", used/area*100., stock.waste_area/144.));
        egui::CollapsingHeader::new("Blank labels on this map")
            .id_salt((&stock.id, "labels"))
            .show(ui, |ui| {
                for (index, placement) in stock.placements.iter().enumerate() {
                    if let Some(part) = report
                        .design
                        .parts
                        .iter()
                        .find(|p| p.id == placement.part_id)
                    {
                        ui.label(format!(
                            "{}. {} · {} · label {} #{}",
                            index + 1,
                            part.name,
                            crate::workshop::cabinet_name(&report.project, part),
                            part.id,
                            placement.instance
                        ));
                    }
                }
            });
        egui::CollapsingHeader::new("Reusable leftovers")
            .id_salt((&stock.id, "leftovers"))
            .show(ui, |ui| {
                for remnant in &stock.leftovers {
                    ui.label(format!(
                        "{} × {} · reference x {}, y {}",
                        self.dimension(remnant.width),
                        self.dimension(remnant.length),
                        self.dimension(remnant.x),
                        self.dimension(remnant.y)
                    ));
                }
            });
    }
}
