//! Bounded DIY cutting views over the unchanged optimizer and scoped demand.
use super::appearance::{AMBER, AMBER_INK, BORDER, ROW, SAGE};
use super::workshop_view::{card, heading};
use super::*;
use std::collections::BTreeSet;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Blanks,
    Maps,
    Unreleased,
}
pub(super) fn measure(v: Length, units: crate::measure::DisplayUnits) -> String {
    crate::build_packet::format_fabrication_measurement(
        v,
        units,
        crate::build_packet::MeasurementKind::Ordinary,
    )
}

pub(super) fn map_name(cuts: &crate::cutting::CutPlan, id: &str) -> String {
    cuts.sheets
        .iter()
        .position(|s| s.id == id)
        .map(|i| format!("Sheet {}", i + 1))
        .or_else(|| {
            cuts.boards
                .iter()
                .position(|s| s.id == id)
                .map(|i| format!("Board {}", i + 1))
        })
        .unwrap_or_else(|| "Cutting layout".into())
}

impl DesignerApp {
    pub(super) fn measure(&self, value: Length) -> String {
        measure(value, self.units)
    }
    pub(super) fn cutting(&mut self, ui: &mut egui::Ui) {
        if self.purchase_basis == shopping::PurchaseBasis::Allocation {
            ui.label("Choose a shopping plan to see its cutting list.");
            if self.button(ui, "cutting.standalone", "Show cutting list") {
                self.purchase_basis = shopping::PurchaseBasis::Standalone;
            }
            return;
        }
        let data = match self.cached_cutting_data() {
            Ok(d) => d,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let report = &data.report;
        let plans: Vec<_> = report
            .cuts
            .sheets
            .iter()
            .chain(&report.cuts.boards)
            .collect();
        if let Some(stock) = plans.iter().find(|s| s.id == self.selected) {
            self.cutting_material = stock.material_id.clone();
            self.cutting_map = stock.id.clone();
            self.selected.clear();
        }
        let materials: BTreeSet<_> = data
            .rows
            .iter()
            .map(|r| r.material.as_str())
            .chain(
                data.excluded
                    .iter()
                    .map(|u| report.design.parts[u.part].material_id.as_str()),
            )
            .chain(plans.iter().map(|p| p.material_id.as_str()))
            .collect();
        if !self.cutting_material.is_empty() && !materials.contains(self.cutting_material.as_str())
        {
            self.cutting_material.clear();
        }
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            for (tab, label, key) in [
                (Tab::Blanks, "Batch cut list", "cutting.tab.blanks"),
                (Tab::Maps, "Sheet layouts", "cutting.tab.maps"),
                (Tab::Unreleased, "Needs attention", "cutting.tab.unreleased"),
            ] {
                let r = ui.add(
                    egui::Button::new(label)
                        .selected(self.cutting_tab == tab)
                        .min_size(Vec2::new(120., 34.)),
                );
                self.remember(key, &r);
                if r.clicked() {
                    self.cutting_tab = tab;
                }
            }
            let name = report
                .project
                .material(&self.cutting_material)
                .map_or("All materials", |m| m.name.as_str());
            let combo = egui::ComboBox::from_id_salt("cutting.material")
                .width(230.)
                .truncate()
                .selected_text(name)
                .show_ui(ui, |ui| {
                    self.widget_rects.insert(
                        "cutting.material.viewport".into(),
                        input_fields::scroll_viewport(ui),
                    );
                    let r = ui.selectable_value(
                        &mut self.cutting_material,
                        String::new(),
                        "All materials",
                    );
                    self.remember("cutting.material.all", &r);
                    for m in &report.project.materials {
                        if materials.contains(m.id.as_str()) {
                            let r = ui.selectable_value(
                                &mut self.cutting_material,
                                m.id.clone(),
                                &m.name,
                            );
                            self.remember(format!("cutting.material.{}", m.id), &r);
                        }
                    }
                });
            self.remember("cutting.material", &combo.response);
        });
        let view_key = format!(
            "{}:{}:{}:{}",
            self.scope_kind(),
            self.output_target,
            self.cutting_tab as u8,
            self.cutting_material
        );
        if self.cutting_page_key != view_key {
            self.cutting_page = 0;
            self.cutting_page_key = view_key;
        }
        ui.add_space(8.);
        egui::Frame::new().fill(SAGE).corner_radius(8).inner_margin(12.).show(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                for (key,text) in [("mapped",format!("{} pieces on sheet / board layouts",data.mapped)),("bulk",format!("{} hardwood pieces to cut from your boards",data.bulk)),("stock",format!("{} sheets · {} boards",report.cuts.sheets.len(),report.cuts.boards.len()))] {let r=ui.strong(text);self.remember(format!("cutting.summary.{key}"),&r);ui.separator();}
            });
            ui.small("Totals cover the selected project, room or wall. Buying quantities are in Shopping.");
        });
        if data.held > 0 || !report.cuts.issues.is_empty() {
            egui::Frame::new().fill(AMBER).inner_margin(8.).show(ui,|ui|{ui.horizontal_wrapped(|ui|{
                ui.colored_label(AMBER_INK,format!("{} pieces aren't included yet. Review their settings before cutting.",data.held));
                if self.button(ui,"cutting.review","Review →"){self.cutting_tab=Tab::Unreleased;self.cutting_material.clear();}
            });});
        }
        match self.cutting_tab {
            Tab::Blanks => {
                let rows: Vec<_> = data
                    .rows
                    .iter()
                    .filter(|r| {
                        self.cutting_material.is_empty() || r.material == self.cutting_material
                    })
                    .collect();
                ui.label("Cut matching sizes in batches. Open a row for cabinet labels, grain and finishing details.");
                self.cutting_pager(ui, rows.len(), 10);
                egui::ScrollArea::vertical().id_salt(("cutting.rows",self.cutting_page,&self.cutting_page_key)).show(ui,|ui|{
                    self.widget_rects.insert("cutting.viewport".into(),input_fields::scroll_viewport(ui));
                    if rows.is_empty(){ui.label("No ready pieces in this view. Check Needs attention if parts are missing.");}
                    for (i,row) in rows.into_iter().enumerate().skip(self.cutting_page*10).take(10) {
                        let material=report.project.material(&row.material).map_or("Unknown material",|m|m.name.as_str());
                        let first=&report.design.parts[row.members[0].part];
                        egui::Frame::new().fill(if i%2==0{ROW}else{appearance::PAPER}).stroke(Stroke::new(1.,BORDER)).inner_margin(10.).show(ui,|ui|{
                            let names=row.members.iter().map(|m|report.design.parts[m.part].name.as_str()).collect::<BTreeSet<_>>().into_iter().take(3).collect::<Vec<_>>().join(" / ");
                            ui.horizontal_wrapped(|ui| {heading(ui,&format!("{} pieces",row.quantity),19.);ui.strong(format!("{} × {}",self.measure(row.width),self.measure(row.length)));ui.label(format!("{} thick · {material}",self.measure(row.thickness)));});
                            ui.label(names);
                            let detail=egui::CollapsingHeader::new("Labels & cutting details").id_salt(("cutting.batch",&first.id)).show(ui,|ui|{
                                ui.label(&row.grain);
                                if [row.width,row.length,row.thickness]!=row.finished {ui.strong(format!("Finish to {} × {} × {}",self.measure(row.finished[0]),self.measure(row.finished[1]),self.measure(row.finished[2])));}
                                for m in &row.members {
                                    let part=&report.design.parts[m.part];
                                    let r=ui.link(format!("{} × {} · {}",m.quantity,part.name,data.aliases.cabinet(&part.cabinet_id).unwrap_or("Shared")));self.remember(format!("blank.part.{}",part.id),&r);
                                    if r.clicked(){self.open_detail(part.id.clone());}
                                    ui.label(format!("Label pieces: {}",m.keys.join(", ")));
                                    if !m.mapped_keys.is_empty(){let r=ui.small(format!("On layouts: {}",m.mapped_keys.join(", ")));self.remember(format!("blank.mapped_keys.{}",part.id),&r);}
                                    ui.horizontal_wrapped(|ui|for id in &m.plans {let r=ui.link(map_name(&report.cuts,id));self.remember(format!("blank.map.{}.{}",part.id,id),&r);self.remember(format!("cutting.batch.map.{}.{}",part.id,id),&r);if r.clicked(){self.selected=id.clone();self.cutting_tab=Tab::Maps;}});
                                    if m.plans.is_empty(){ui.small("Hardwood: choose boards wide and long enough for these pieces.");}
                                }
                            });
                            for m in &row.members {self.remember(format!("blank.labels.{}",report.design.parts[m.part].id),&detail.header_response);}
                        });ui.add_space(5.);
                    }
                });
            }
            Tab::Maps => {
                let plans: Vec<_> = plans
                    .into_iter()
                    .filter(|p| {
                        self.cutting_material.is_empty() || p.material_id == self.cutting_material
                    })
                    .collect();
                if plans.is_empty() {
                    ui.label("No sheet layouts in this view. Hardwood bought by board foot is listed in Batch cut list.");
                    return;
                }
                let mut index = plans
                    .iter()
                    .position(|p| p.id == self.cutting_map)
                    .unwrap_or(0);
                ui.horizontal_wrapped(|ui| {
                    let r = ui.add_enabled(index > 0, egui::Button::new("← Previous"));
                    self.remember("cutting.map.previous", &r);
                    if r.clicked() {
                        index -= 1;
                    }
                    let combo = egui::ComboBox::from_id_salt("cutting.map.choose")
                        .selected_text(format!(
                            "{} · {} of {}",
                            map_name(&report.cuts, &plans[index].id),
                            index + 1,
                            plans.len()
                        ))
                        .show_ui(ui, |ui| {
                            for (i, p) in plans.iter().enumerate() {
                                let r = ui.selectable_value(
                                    &mut index,
                                    i,
                                    map_name(&report.cuts, &p.id),
                                );
                                self.remember(format!("cutting.map.choose.{}", p.id), &r);
                            }
                        });
                    self.remember("cutting.map.choose", &combo.response);
                    let r = ui.add_enabled(index + 1 < plans.len(), egui::Button::new("Next →"));
                    self.remember("cutting.map.next", &r);
                    if r.clicked() {
                        index += 1;
                    }
                });
                let stock = plans[index];
                self.cutting_map = stock.id.clone();
                egui::ScrollArea::vertical().id_salt(("cutting.one_map",&stock.id)).show(ui,|ui|{
                    self.widget_rects.insert("cutting.viewport".into(),input_fields::scroll_viewport(ui));
                    let r=ui.heading(format!("{} · {} pieces",map_name(&report.cuts,&stock.id),stock.placements.len()));self.remember(format!("cutting.map_header.{}",stock.id),&r);
                    ui.label(format!("{} · {} × {} · {} thick",report.project.material(&stock.material_id).map_or("Unknown material",|m|m.name.as_str()),self.measure(stock.width),self.measure(stock.length),self.measure(stock.thickness)));
                    ui.small("Each rectangle is one piece. Match its label to your cabinet plans. Follow the grain arrow.");
                    let response=ui.scope(|ui|self.stock_map(ui,stock,report,&data.aliases)).response;self.remember(format!("cutting.map.{}",stock.id),&response);
                });
            }
            Tab::Unreleased => {
                let items: Vec<_> = data
                    .excluded
                    .iter()
                    .filter(|r| {
                        self.cutting_material.is_empty()
                            || report.design.parts[r.part].material_id == self.cutting_material
                    })
                    .collect();
                ui.label("These pieces are excluded from the cut totals. Their cabinet or stock settings need attention.");
                self.cutting_pager(ui, items.len(), 8);
                egui::ScrollArea::vertical()
                    .id_salt(("cutting.review", self.cutting_page, &self.cutting_page_key))
                    .show(ui, |ui| {
                        self.widget_rects
                            .insert("cutting.viewport".into(), input_fields::scroll_viewport(ui));
                        if items.is_empty() {
                            ui.label("No excluded pieces in this view.");
                        }
                        if !report.cuts.issues.is_empty() {
                            ui.collapsing("Layout checks", |ui| {
                                for issue in &report.cuts.issues {
                                    ui.label(issue);
                                }
                            });
                        }
                        for item in items.into_iter().skip(self.cutting_page * 8).take(8) {
                            let part = &report.design.parts[item.part];
                            card(
                                ui,
                                &format!(
                                    "{} · {} pieces",
                                    data.aliases.cabinet(&part.cabinet_id).unwrap_or("Shared"),
                                    item.quantity
                                ),
                                |ui| {
                                    ui.strong(&part.name);
                                    ui.label(&item.reason);
                                    ui.horizontal_wrapped(|ui| {
                                        if self.button(
                                            ui,
                                            &format!("cutting.excluded.{}", part.id),
                                            "Inspect part",
                                        ) {
                                            self.open_detail(part.id.clone());
                                        }
                                        if self.button(
                                            ui,
                                            &format!("cutting.fix.{}", part.id),
                                            if part.ready {
                                                "Choose material / stock"
                                            } else {
                                                "Review cabinet"
                                            },
                                        ) {
                                            if part.ready {
                                                self.project_setup_open = true;
                                                self.project_setup_tab = 3;
                                                self.catalog.stock_offers = true;
                                            } else {
                                                self.open_detail(part.cabinet_id.clone());
                                            }
                                        }
                                    });
                                },
                            );
                            ui.add_space(8.);
                        }
                    });
            }
        }
    }
    fn cutting_pager(&mut self, ui: &mut egui::Ui, count: usize, size: usize) {
        let pages = count.div_ceil(size).max(1);
        self.cutting_page = self.cutting_page.min(pages - 1);
        ui.horizontal(|ui| {
            let r = ui.add_enabled(self.cutting_page > 0, egui::Button::new("← Previous"));
            self.remember("cutting.page.previous", &r);
            if r.clicked() {
                self.cutting_page -= 1;
            }
            ui.label(format!(
                "Page {} of {} · {} groups",
                self.cutting_page + 1,
                pages,
                count
            ));
            let r = ui.add_enabled(self.cutting_page + 1 < pages, egui::Button::new("Next →"));
            self.remember("cutting.page.next", &r);
            if r.clicked() {
                self.cutting_page += 1;
            }
        });
    }
}

#[cfg(test)]
mod measurement_tests {
    use super::measure;
    use crate::measure::{DisplayUnits, Length};

    #[test]
    fn cut_rows_use_exact_shared_values_in_both_display_modes() {
        for units in [DisplayUnits::Inches, DisplayUnits::Millimeters] {
            assert_eq!(
                measure(Length::inch(1, 16), units),
                match units {
                    DisplayUnits::Inches => "1/16 in",
                    DisplayUnits::Millimeters => "1.5875 mm",
                }
            );
            assert_eq!(
                measure(Length::inch(93, 4), units),
                match units {
                    DisplayUnits::Inches => "23 1/4 in",
                    DisplayUnits::Millimeters => "590.55 mm",
                }
            );
            assert_eq!(
                measure(Length::inch(61, 2), units),
                match units {
                    DisplayUnits::Inches => "30 1/2 in",
                    DisplayUnits::Millimeters => "774.7 mm",
                }
            );
            assert_eq!(measure(Length::mm(533, 1), units), "533 mm");
            assert_eq!(measure(Length::mm(13, 1), units), "13 mm");
            assert_eq!(measure(Length::inch(1, 3), units), "~8.4667 mm");
        }
    }
}
