//! Shop-readable cutting presentation over the existing scoped workshop summary.
use super::appearance::{AMBER, AMBER_INK, BORDER, GREEN, ROW, SAGE};
use super::workshop_view::{card, heading};
use super::*;
use crate::build_packet::AliasMap;
use crate::workshop::{BlankBatch, BlankGroup, WorkshopSummary};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Blanks,
    Maps,
    Unreleased,
}
pub(super) fn measure(v: Length, units: crate::measure::DisplayUnits) -> String {
    units.format(v)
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
        .unwrap_or_else(|| "Stock layout".into())
}
impl DesignerApp {
    pub(super) fn measure(&self, value: Length) -> String {
        measure(value, self.units)
    }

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
        let whole = match self.cached_reports(true) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let aliases = AliasMap::new(&whole.project, &whole.design);
        // A linked map must remain visible even after a previous material filter.
        if let Some(stock) = report
            .cuts
            .sheets
            .iter()
            .chain(&report.cuts.boards)
            .find(|s| s.id == self.selected)
            && !self.cutting_material.is_empty()
            && self.cutting_material != stock.material_id
        {
            self.cutting_material = stock.material_id.clone();
        }
        if !self.cutting_material.is_empty()
            && !summary
                .blank_groups
                .iter()
                .any(|g| g.material.id == self.cutting_material)
            && !summary
                .stock_batches
                .iter()
                .any(|g| g.material.id == self.cutting_material)
            && !summary
                .uncut
                .iter()
                .any(|u| u.part.material_id == self.cutting_material)
        {
            self.cutting_material.clear();
        }
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            for (tab, label, key) in [
                (Tab::Blanks, "Cut sizes", "cutting.tab.blanks"),
                (Tab::Maps, "Sheet & board maps", "cutting.tab.maps"),
                (Tab::Unreleased, "Missing parts", "cutting.tab.unreleased"),
            ] {
                let r = ui.add(
                    egui::Button::new(
                        egui::RichText::new(label).font(appearance::bold(ui.ctx(), 15.)),
                    )
                    .fill(if self.cutting_tab == tab {
                        SAGE
                    } else {
                        appearance::CONTROL
                    })
                    .min_size(Vec2::new(115., 34.)),
                );
                self.remember(key, &r);
                if r.clicked() {
                    self.cutting_tab = tab;
                    if tab == Tab::Maps
                        && let Some(stock) = summary
                            .stock_batches
                            .iter()
                            .find(|g| {
                                self.cutting_material.is_empty()
                                    || g.material.id == self.cutting_material
                            })
                            .and_then(|g| g.plans.first())
                    {
                        self.selected = stock.id.clone();
                    }
                }
            }
            ui.separator();
            let selected = report
                .project
                .material(&self.cutting_material)
                .map_or("All materials", |m| m.name.as_str());
            let combo = egui::ComboBox::from_id_salt("cutting.material")
                .width(235.)
                .height(320.)
                .truncate()
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    self.widget_rects
                        .insert("cutting.material.viewport".into(), ui.clip_rect());
                    let r = ui.selectable_value(
                        &mut self.cutting_material,
                        String::new(),
                        "All materials",
                    );
                    self.remember("cutting.material.all", &r);
                    for material in &report.project.materials {
                        if summary
                            .blank_groups
                            .iter()
                            .any(|g| g.material.id == material.id)
                            || summary
                                .stock_batches
                                .iter()
                                .any(|g| g.material.id == material.id)
                            || summary
                                .uncut
                                .iter()
                                .any(|u| u.part.material_id == material.id)
                        {
                            let r = ui.selectable_value(
                                &mut self.cutting_material,
                                material.id.clone(),
                                &material.name,
                            );
                            self.remember(format!("cutting.material.{}", material.id), &r);
                        }
                    }
                });
            self.remember("cutting.material", &combo.response);
            combo.response.on_hover_text(selected);
        });
        if !self.cutting_material.is_empty() {
            ui.small("Material filter applies to the list and maps · totals cover the full selected scope.");
        }
        ui.add_space(8.);
        egui::ScrollArea::vertical().id_salt(("cutting",self.cutting_tab as u8,&self.cutting_material.clone())).show(ui,|ui|{
            self.widget_rects.insert("cutting.viewport".into(),ui.clip_rect());
        self.cut_summary(ui, &report, &summary);
        ui.add_space(8.);
        if summary.unallocated_blanks > 0 || !report.cuts.issues.is_empty() {
            egui::Frame::new()
                .fill(AMBER)
                .corner_radius(7)
                .inner_margin(10.)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            AMBER_INK,
                            if summary.unallocated_blanks > 0 {
                                format!(
                                    "{} parts missing from the cut list · this cut list is incomplete",
                                    summary.unallocated_blanks
                                )
                            } else {
                                "Cutting checks need review before using these layouts".into()
                            },
                        );
                        if self.button(ui, "cutting.review", "Review before cutting →") {
                            self.cutting_tab = Tab::Unreleased;
                            self.cutting_material.clear();
                        }
                    });
                });
            ui.add_space(8.);
        }
            match self.cutting_tab {
                Tab::Blanks=>{
                    heading(ui,"Cut sizes",22.);
                    ui.small("Raw W × L below · ≈ marks display approximation. Inches use exact fractions when possible, otherwise 3 decimals; millimeters use 2 decimals. Calculations, input, saved data and exports retain exact values.");ui.add_space(10.);
                    if !summary.blank_groups.iter().any(|g|self.cutting_material.is_empty()||g.material.id==self.cutting_material){ui.label("No parts to cut yet. Review missing parts for the affected construction or stock requirement.");}
                    for group in &summary.blank_groups {
                        if !self.cutting_material.is_empty()&&group.material.id!=self.cutting_material{continue;}
                        self.cut_blank_group(ui,group,&report,&aliases);ui.add_space(14.);
                    }
                }
                Tab::Maps=>{
                    heading(ui,"Stock layouts by stock size",22.);
                    ui.small("Each map is one physical sheet or measured board. Bulk hardwood has a size schedule, without invented board shapes.");ui.add_space(10.);
                    if !summary.stock_batches.iter().any(|g|self.cutting_material.is_empty()||g.material.id==self.cutting_material){ui.label("No physical stock layouts. Ready bulk hardwood remains in Cut sizes; missing parts are in Missing parts.");}
                    for batch in &summary.stock_batches {
                        if !self.cutting_material.is_empty()&&batch.material.id!=self.cutting_material{continue;}
                        self.cut_material_heading(ui,batch.material,batch.thickness,&format!("{} layouts · {} × {} stock",batch.plans.len(),self.measure(batch.width),self.measure(batch.length)));
                        for stock in &batch.plans {
                            let name=map_name(&report.cuts,&stock.id);
                            let map=egui::Frame::new().fill(appearance::PAPER).stroke(Stroke::new(1.,BORDER)).corner_radius(8).inner_margin(12.).show(ui,|ui|{
                                ui.set_min_width((ui.available_width()-4.).max(100.));
                                let header=ui.horizontal_wrapped(|ui|{
                                    let h=ui.label(egui::RichText::new(&name).font(appearance::bold(ui.ctx(),21.)));
                                    self.remember(format!("cutting.map_header.{}",stock.id),&h);h.clone().on_hover_text(format!("Layout reference: {} · revision {}",stock.id,report.project.revision));
                                    ui.label(format!("{} · {} blanks",if stock.existing{"Already owned"}else{"New-stock layout"},stock.placements.len()));h.rect
                                }).inner;
                                ui.small(format!("{} · {} thick · {} × {} stock",batch.material.name,self.measure(batch.thickness),self.measure(stock.width),self.measure(stock.length)));
                                self.stock_map(ui,stock,&report,&aliases);header
                            });
                            self.remember(format!("cutting.map.{}",stock.id),&map.response);
                            if self.selected==stock.id {
                                ui.scroll_to_rect(map.response.rect,Some(egui::Align::TOP));
                                let viewport=ui.clip_rect();
                                let visible=if map.response.rect.height()<=viewport.height(){viewport.expand(1.).contains_rect(map.response.rect)}else{map.inner.min.y>=viewport.min.y-1.&&map.inner.min.y<=viewport.min.y+24.};
                                if visible{self.selected.clear();}
                            }
                            ui.add_space(12.);
                        }
                    }
                    ui.small("The optimizer compares feasible grain-aware layouts. A global optimum is not guaranteed. Maps are layouts, not an executable saw sequence.");
                }
                Tab::Unreleased=>{
                    heading(ui,"Parts missing from the cut list",22.);
                    ui.small("These quantities are excluded from the ready schedule. Resolve their construction, material or stock requirements before cutting.");ui.add_space(10.);
                    if !summary.uncut.iter().any(|u|self.cutting_material.is_empty()||u.part.material_id==self.cutting_material){ui.label("No missing parts in this view. Ready bulk hardwood is listed in the size schedule; it has no invented board map.");}
                    if !report.cuts.issues.is_empty(){card(ui,"Cutting checks",|ui|for issue in &report.cuts.issues{ui.colored_label(AMBER_INK,issue);});ui.add_space(12.);}
                    for uncut in &summary.uncut {
                        if !self.cutting_material.is_empty()&&uncut.part.material_id!=self.cutting_material{continue;}
                        egui::Frame::new().fill(ROW).stroke(Stroke::new(1.,BORDER)).corner_radius(6).inner_margin(12.).show(ui,|ui|{
                            ui.horizontal_wrapped(|ui|{
                                heading(ui,&format!("{} × {}",uncut.quantity,uncut.part.name),18.);
                                ui.label(format!("{} · {}",aliases.cabinet(&uncut.part.cabinet_id).unwrap_or("Wall / island"),crate::workshop::cabinet_name(&report.project,uncut.part)));
                            });
                            ui.colored_label(AMBER_INK,&uncut.reason);
                            if self.button(ui,&format!("cutting.excluded.{}",uncut.part.id),"Inspect part →"){self.open_detail(uncut.part.id.clone());}
                        });ui.add_space(8.);
                    }
                }
            }
        });
    }
    fn cut_summary(
        &mut self,
        ui: &mut egui::Ui,
        report: &shopping::ReportCache,
        summary: &WorkshopSummary<'_>,
    ) {
        egui::Frame::new()
            .fill(SAGE)
            .corner_radius(8)
            .inner_margin(12.)
            .show(ui, |ui| {
                let width = (ui.available_width() - 32.) / 3.;
                ui.horizontal_top(|ui| {
                    for (tile, value, caption, key) in [
                        (
                            0,
                            summary.allocated_blanks.to_string(),
                            "blanks on physical stock maps",
                            "cutting.summary.mapped",
                        ),
                        (
                            1,
                            summary.schedule_only_blanks.to_string(),
                            "hardwood blanks · size schedule only",
                            "cutting.summary.bulk",
                        ),
                        (
                            0,
                            format!(
                                "{} sheets · {} boards",
                                report.cuts.sheets.len(),
                                report.cuts.boards.len()
                            ),
                            "mapped stock · buying totals are in Shopping",
                            "cutting.summary.stock",
                        ),
                    ] {
                        ui.allocate_ui_with_layout(
                            Vec2::new(width, if width < 350. { 58. } else { 76. }),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                self.shopping_art(ui, tile, Vec2::new(54., 54.), key);
                                ui.vertical(|ui| {
                                    ui.set_width((width - 64.).max(100.));
                                    heading(ui, &value, if width < 350. { 23. } else { 28. });
                                    ui.label(caption);
                                });
                            },
                        );
                    }
                });
            });
    }
    pub(super) fn cut_material_heading(
        &mut self,
        ui: &mut egui::Ui,
        material: &Material,
        thickness: Length,
        caption: &str,
    ) {
        ui.horizontal(|ui| {
            let tile = if material.kind == MaterialKind::Hardwood {
                1
            } else {
                0
            };
            self.shopping_art(
                ui,
                tile,
                Vec2::new(57., 48.),
                &format!("cutting.art.{}", material.id),
            );
            ui.vertical(|ui| {
                heading(
                    ui,
                    &format!("{} · {} thick", material.name, self.measure(thickness)),
                    21.,
                );
                ui.small(caption);
            });
        });
        ui.add_space(6.);
    }
    fn cut_blank_group(
        &mut self,
        ui: &mut egui::Ui,
        group: &BlankGroup<'_>,
        report: &shopping::ReportCache,
        aliases: &AliasMap,
    ) {
        let quantity: u64 = group.batches.iter().map(|b| b.quantity).sum();
        self.cut_material_heading(
            ui,
            group.material,
            group.thickness,
            &format!(
                "{quantity} ready blanks · {} cut sizes",
                group.batches.len()
            ),
        );
        egui::Frame::new()
            .fill(appearance::PAPER)
            .stroke(Stroke::new(1., BORDER))
            .corner_radius(8)
            .inner_margin(10.)
            .show(ui, |ui| {
                let width = (ui.available_width() - 44.).max(400.);
                let columns = [width * 0.07, width * 0.26, width * 0.42, width * 0.25];
                let mut rip = None;
                for (index, batch) in group.batches.iter().enumerate() {
                    if rip != Some(batch.width) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Rip width {}",
                                    self.measure(batch.width)
                                ))
                                .font(appearance::bold(ui.ctx(), 17.))
                                .color(GREEN),
                            );
                            ui.small("W × L are raw cutting dimensions");
                        });
                        rip = Some(batch.width);
                        ui.add_space(4.);
                        egui::Frame::new()
                            .fill(SAGE)
                            .inner_margin(6.)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for (label, w) in [
                                        "QTY",
                                        "CUT SIZE · W × L",
                                        "PART / CABINET",
                                        "WHERE TO CUT",
                                    ]
                                    .into_iter()
                                    .zip(columns)
                                    {
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(w, 18.),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                ui.set_width(w);
                                                ui.strong(label);
                                            },
                                        );
                                    }
                                });
                            });
                    }
                    egui::Frame::new()
                        .fill(if index % 2 == 0 {
                            ROW
                        } else {
                            appearance::PAPER
                        })
                        .inner_margin(6.)
                        .show(ui, |ui| {
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(columns[0], 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(columns[0]);
                                        heading(ui, &batch.quantity.to_string(), 22.);
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(columns[1], 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(columns[1]);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} × {}",
                                                self.measure(batch.width),
                                                self.measure(batch.length)
                                            ))
                                            .font(appearance::bold(ui.ctx(), 17.)),
                                        );
                                        ui.small(crate::workshop::grain_label(
                                            batch.grain,
                                            batch.allow_rotation,
                                        ));
                                        if batch.finished_thickness != group.thickness {
                                            ui.small(format!(
                                                "Plane to {} finished thickness",
                                                self.measure(batch.finished_thickness)
                                            ));
                                        }
                                        if batch.width != batch.finished_width
                                            || batch.length != batch.finished_length
                                        {
                                            ui.strong(format!(
                                                "Finish to {} × {}",
                                                self.measure(batch.finished_width),
                                                self.measure(batch.finished_length)
                                            ));
                                        }
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(columns[2], 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(columns[2]);
                                        let first = &batch.members[0];
                                        ui.strong(&first.part.name);
                                        let cabinets: BTreeSet<_> = batch
                                            .members
                                            .iter()
                                            .map(|m| {
                                                format!(
                                                    "{} · {}",
                                                    aliases
                                                        .cabinet(&m.part.cabinet_id)
                                                        .unwrap_or("Wall / island"),
                                                    crate::workshop::cabinet_name(
                                                        &report.project,
                                                        m.part
                                                    )
                                                )
                                            })
                                            .collect();
                                        let cabinet_label = cabinets
                                            .iter()
                                            .take(2)
                                            .cloned()
                                            .collect::<Vec<_>>()
                                            .join(" / ");
                                        ui.label(format!(
                                            "{cabinet_label}{}",
                                            if cabinets.len() > 2 {
                                                format!(" + {} more", cabinets.len() - 2)
                                            } else {
                                                String::new()
                                            }
                                        ));
                                        if batch.members.len() > 1 {
                                            ui.small(format!(
                                                "{} matching part groups",
                                                batch.members.len()
                                            ));
                                        }
                                        let details = egui::CollapsingHeader::new("Parts & maps")
                                            .id_salt(("cutting.batch", &first.part.id))
                                            .show(ui, |ui| {
                                                self.cut_members(ui, batch, report, aliases)
                                            });

                                        for m in &batch.members {
                                            self.remember(
                                                format!("blank.labels.{}", m.part.id),
                                                &details.header_response,
                                            );
                                        }
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    Vec2::new(columns[3], 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(columns[3]);
                                        let mapped: u32 = batch
                                            .members
                                            .iter()
                                            .map(|m| m.allocated_quantity)
                                            .sum();
                                        let bulk: u32 = batch
                                            .members
                                            .iter()
                                            .map(|m| m.schedule_only_quantity)
                                            .sum();
                                        if mapped > 0 {
                                            ui.label(format!("{mapped} on maps"));
                                        }
                                        if bulk > 0 {
                                            ui.label(format!("{bulk} from bulk hardwood"));
                                            ui.small(
                                                "Select boards wide/long enough for these blanks.",
                                            );
                                        }
                                        let ids: BTreeSet<_> = batch
                                            .members
                                            .iter()
                                            .flat_map(|m| &m.plan_ids)
                                            .collect();
                                        for id in ids.iter().take(2) {
                                            let r = ui.link(map_name(&report.cuts, id));
                                            self.remember(
                                                format!(
                                                    "cutting.batch.map.{}.{}",
                                                    batch.members[0].part.id, id
                                                ),
                                                &r,
                                            );
                                            if r.clicked() {
                                                self.selected = (*id).clone();
                                                self.cutting_tab = Tab::Maps;
                                            }
                                        }
                                        if ids.len() > 2 {
                                            ui.small(format!(
                                                "{} maps · expand Parts & maps",
                                                ids.len()
                                            ));
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(4.);
                }
            });
    }
    fn cut_members(
        &mut self,
        ui: &mut egui::Ui,
        batch: &BlankBatch<'_>,
        report: &shopping::ReportCache,
        aliases: &AliasMap,
    ) {
        for member in &batch.members {
            let r = ui.link(format!("{} × {}", member.quantity, member.part.name));
            self.remember(format!("blank.part.{}", member.part.id), &r);
            if r.clicked() {
                self.open_detail(member.part.id.clone());
            }
            let placed: BTreeSet<_> = report
                .cuts
                .sheets
                .iter()
                .chain(&report.cuts.boards)
                .flat_map(|s| &s.placements)
                .filter(|p| p.part_id == member.part.id)
                .map(|p| p.instance)
                .collect();
            let keys = placed
                .iter()
                .filter_map(|n| aliases.part(&member.part.id, *n))
                .collect::<Vec<_>>()
                .join(", ");
            // A partially allocated group must not label excluded instances as ready.
            if !keys.is_empty() {
                let r = ui.small(format!("Mapped keys: {keys}"));
                self.remember(format!("blank.mapped_keys.{}", member.part.id), &r);
            }
            if member.schedule_only_quantity > 0 {
                let keys = (1..=member.part.quantity)
                    .filter(|n| !placed.contains(n))
                    .take(member.schedule_only_quantity as usize)
                    .filter_map(|n| aliases.part(&member.part.id, n))
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.small(format!("Schedule-only keys: {keys}"));
            }
            ui.small(format!(
                "{} mapped · {} schedule-only",
                member.allocated_quantity, member.schedule_only_quantity
            ));
            ui.horizontal_wrapped(|ui| {
                for plan in &member.plan_ids {
                    if self.button(
                        ui,
                        &format!("blank.map.{}.{}", member.part.id, plan),
                        &format!("Open {} →", map_name(&report.cuts, plan)),
                    ) {
                        self.selected = plan.clone();
                        self.cutting_tab = Tab::Maps;
                    }
                }
            });
        }
    }
}
