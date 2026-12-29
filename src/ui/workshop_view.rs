use super::appearance::{BORDER, GREEN, INK, SAGE};
use super::*;
use crate::build_packet::{
    BuildChunk, BuildPacket, CabinetBuildSheet, MeasurementKind, format_fabrication_measurement,
    format_measurement,
};

fn shop_measurement(value: crate::measure::Length, units: crate::measure::DisplayUnits) -> String {
    format_fabrication_measurement(value, units, MeasurementKind::Ordinary)
}

fn title(name: &str) -> &str {
    match name {
        "Carcass" => "Cabinet box",
        "Drawers" => "Drawer boxes",
        "Doors and fronts" => "Doors & fronts",
        _ => name,
    }
}
pub(super) fn heading(ui: &mut egui::Ui, text: &str, size: f32) {
    ui.label(
        egui::RichText::new(text)
            .font(appearance::bold(ui.ctx(), size))
            .color(INK),
    );
}
pub(super) fn card(ui: &mut egui::Ui, label: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(appearance::PAPER)
        .stroke(Stroke::new(1., BORDER))
        .corner_radius(8)
        .inner_margin(12.)
        .show(ui, |ui| {
            let width = ui.available_width();
            let (r, _) = ui.allocate_exact_size(Vec2::new(width, 30.), Sense::hover());
            ui.painter().rect_filled(r, 4., SAGE);
            ui.painter().text(
                r.left_center() + Vec2::new(9., 0.),
                egui::Align2::LEFT_CENTER,
                label,
                appearance::bold(ui.ctx(), 17.),
                INK,
            );
            ui.add_space(8.);
            body(ui);
        });
}

/// Original schematic section icons; never a source of fabrication dimensions.
fn section_icon(p: &egui::Painter, r: Rect, section: usize) {
    let stroke = Stroke::new(1.4, INK);
    let wood = Color32::from_rgb(211, 185, 139);
    let walnut = Color32::from_rgb(114, 77, 47);
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        Rect::from_min_size(r.min + Vec2::new(x, y), Vec2::new(w, h))
    };
    let member = |r: Rect, c: Color32| {
        p.rect_filled(r, 1., c);
        p.rect_stroke(r, 1., stroke, egui::StrokeKind::Inside);
    };
    match section {
        0 => {
            member(rect(1., 13., 32., 12.), wood);
        }
        1 => {
            member(rect(2., 1., 30., 26.), wood);
            member(rect(6., 5., 22., 18.), appearance::PAPER);
            p.line_segment(
                [r.min + Vec2::new(7., 21.), r.min + Vec2::new(27., 21.)],
                stroke,
            );
        }
        2 => {
            for x in [3., 27.] {
                member(rect(x, 1., 4., 26.), wood);
            }
            for y in [1., 12., 23.] {
                member(rect(7., y, 20., 4.), wood);
            }
        }
        3 => {
            member(rect(2., 8., 30., 18.), wood);
            member(rect(5., 4., 24., 16.), appearance::PAPER);
            member(rect(2., 19., 30., 7.), wood);
        }
        4 => {
            member(rect(3., 1., 28., 26.), walnut);
            member(rect(8., 6., 18., 16.), Color32::from_rgb(150, 109, 73));
            p.line_segment(
                [r.min + Vec2::new(12., 4.), r.min + Vec2::new(23., 4.)],
                Stroke::new(2., INK),
            );
        }
        _ => {
            p.line_segment(
                [r.min + Vec2::new(3., 13.), r.min + Vec2::new(31., 13.)],
                Stroke::new(4., INK),
            );
            for x in [7., 27.] {
                p.line_segment(
                    [r.min + Vec2::new(x, 13.), r.min + Vec2::new(x, 21.)],
                    Stroke::new(3., INK),
                );
            }
        }
    }
}

impl DesignerApp {
    pub(super) fn workshop(&mut self, ui: &mut egui::Ui, _project: &mut Project) {
        ui.add_space(6.);
        ui.horizontal(|ui| {
            heading(
                ui,
                if self.workshop_tab == WorkshopTab::Cutting {
                    "Cut your parts"
                } else {
                    "Build your cabinets"
                },
                if ui.available_width() < 1100. {
                    28.
                } else {
                    34.
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(
                    egui::Button::new(
                        egui::RichText::new("     Export PDF & lists…")
                            .font(appearance::bold(ui.ctx(), 16.))
                            .color(Color32::WHITE),
                    )
                    .fill(GREEN)
                    .min_size(Vec2::new(230., 40.)),
                );
                super::shopping_art::printer(ui.painter(), r.rect);
                self.remember("plans.print", &r);
                r.clone().on_hover_text(
                    "Save this scope's PDF packet and CSV lists. Open the PDF to print.",
                );
                if r.clicked() {
                    self.export();
                }
            });
        });
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            for (tab, label, key) in [
                (
                    WorkshopTab::Assembly,
                    "Cabinet guides",
                    "workshop.tab.assembly",
                ),
                (WorkshopTab::Cutting, "Cut list", "workshop.tab.cutting"),
            ] {
                let active = self.workshop_tab == tab;
                let r = ui.add_enabled(
                    !self.transition_input_pending(),
                    egui::Button::new(
                        egui::RichText::new(label).font(appearance::bold(ui.ctx(), 16.)),
                    )
                    .fill(if active { SAGE } else { appearance::CONTROL })
                    .min_size(Vec2::new(120., 34.)),
                );
                self.remember(key, &r);
                if r.clicked() {
                    self.workshop_tab = tab;
                }
            }
            ui.separator();
            self.contextual_target(ui);
        });
        if self.workshop_tab == WorkshopTab::Cutting {
            self.cutting(ui);
            return;
        }
        let scoped = match self.cached_guide() {
            Ok(data) => data,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let aliases = &scoped.aliases;
        let cabinets: Vec<_> = scoped
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .collect();
        ui.small(format!(
            "{} cabinets · {} · revision {}",
            cabinets.len(),
            self.scope_name(),
            scoped.project.revision
        ));
        if cabinets.is_empty() {
            ui.add_space(24.);
            heading(ui, "Your cabinet guides will appear here", 23.);
            ui.label("Add a cabinet in Design, or choose a scope containing cabinets.");
            return;
        }
        if !self
            .workshop_cabinet_id
            .as_ref()
            .is_some_and(|id| cabinets.iter().any(|c| &c.id == id))
        {
            self.workshop_cabinet_id = self
                .cabinet_id
                .clone()
                .filter(|id| cabinets.iter().any(|c| &c.id == id))
                .or_else(|| Some(cabinets[0].id.clone()));
        }
        ui.add_space(8.);
        egui::Frame::new()
            .fill(appearance::ROW)
            .stroke(Stroke::new(1., BORDER))
            .corner_radius(8)
            .inner_margin(12.)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let c = *cabinets
                        .iter()
                        .find(|c| Some(&c.id) == self.workshop_cabinet_id.as_ref())
                        .unwrap();
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(64., 76.), Sense::hover());
                    self.remember("plans.elevation", &response);
                    let scale = (58. / c.width.inches() as f32).min(72. / c.height.inches() as f32);
                    let face = Rect::from_center_size(
                        rect.center(),
                        Vec2::new(
                            c.width.inches() as f32 * scale,
                            c.height.inches() as f32 * scale,
                        ),
                    );
                    super::elevation_view::paint_cabinet_face(
                        ui.painter(),
                        face,
                        c,
                        &scoped.project,
                        &scoped.design,
                        false,
                        self.walnut_texture.as_ref(),
                    );
                    ui.add_space(8.);
                    ui.vertical(|ui| {
                        let label =
                            format!("{} · {}", aliases.cabinet(&c.id).unwrap_or("X00"), c.name);
                        ui.horizontal(|ui| {
                            let combo = egui::ComboBox::from_id_salt("workshop.cabinet.chooser")
                                .width((ui.available_width() - 300.).clamp(240., 520.))
                                .selected_text(
                                    egui::RichText::new(label)
                                        .font(appearance::bold(ui.ctx(), 21.)),
                                )
                                .show_ui(ui, |ui| {
                                    if self.transition_input_pending() {
                                        ui.disable();
                                    }
                                    for c in &cabinets {
                                        let r = ui.selectable_value(
                                            &mut self.workshop_cabinet_id,
                                            Some(c.id.clone()),
                                            format!(
                                                "{} · {}",
                                                aliases.cabinet(&c.id).unwrap_or("X00"),
                                                c.name
                                            ),
                                        );
                                        self.remember(format!("plans.cabinet.{}", c.id), &r);
                                    }
                                });
                            self.remember("plans.cabinet.chooser", &combo.response);
                            ui.horizontal_wrapped(|ui| {
                                if self.button(
                                    ui,
                                    &format!("workshop.assembly.cabinet.{}", c.id),
                                    "All sides & details",
                                ) {
                                    self.open_detail(c.id.clone());
                                }
                                if self.button(ui, "plans.edit", "Edit in Design") {
                                    self.select(c.id.clone());
                                    self.destination = Destination::Design;
                                    self.workspace = Workspace::Elevation;
                                    self.show_details = Some(true);
                                }
                            });
                        });
                        let fitted_width = scoped
                            .project
                            .cabinet(&c.id)
                            .map_or(c.width, |(_, run, _)| {
                                crate::placement::envelope(&scoped.project, run, c).width
                            });
                        ui.strong(format!(
                            "{} finished wide · {} installed height · {} to face-frame front",
                            self.dimension(fitted_width),
                            self.dimension(c.height),
                            self.dimension(c.depth)
                        ));
                        if let Some(a) = scoped
                            .design
                            .assemblies
                            .iter()
                            .find(|a| a.cabinet_id == c.id)
                        {
                            ui.label(if c.kind == CabinetKind::Upper {
                                format!(
                                    "Box height {} · mounting height {} above floor",
                                    self.dimension(a.carcass_height),
                                    self.dimension(c.mount_height)
                                )
                            } else {
                                format!(
                                    "Box height {} + independent kick plate {}",
                                    self.dimension(a.carcass_height),
                                    self.dimension(a.elevation)
                                )
                            });
                        }
                    });
                });
            });
        let sheet = BuildPacket::for_cabinet(
            &scoped.project,
            &scoped.design,
            aliases,
            self.workshop_cabinet_id.as_deref().unwrap(),
        )
        .unwrap();
        if self.workshop_section != "Hardware"
            && !sheet
                .chunks
                .iter()
                .any(|c| c.title == self.workshop_section)
        {
            self.workshop_section = sheet.chunks.first().map_or("Hardware", |c| c.title).into();
        }
        ui.add_space(12.);
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            let nav_width = if ui.available_width() < 1100. {
                170.
            } else {
                215.
            };
            ui.allocate_ui_with_layout(
                Vec2::new(nav_width, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(nav_width);
                    heading(ui, "Build sections", 22.);
                    ui.add_space(8.);
                    for (index, name) in [
                        "Kick plate",
                        "Carcass",
                        "Face frame",
                        "Drawers",
                        "Doors and fronts",
                        "Hardware",
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let available =
                            name == "Hardware" || sheet.chunks.iter().any(|c| c.title == name);
                        let active = self.workshop_section == name;
                        let r = ui.add_enabled(
                            available,
                            egui::Button::new("")
                                .fill(if active { SAGE } else { appearance::CONTROL })
                                .stroke(Stroke::new(
                                    if active { 2. } else { 1. },
                                    if active { GREEN } else { BORDER },
                                ))
                                .min_size(Vec2::new(
                                    nav_width,
                                    if height < 430. { 32. } else { 60. },
                                )),
                        );
                        let icon = Rect::from_center_size(
                            r.rect.left_center() + Vec2::new(25., 0.),
                            Vec2::new(34., 28.),
                        );
                        section_icon(ui.painter(), icon, index);
                        ui.painter().text(
                            r.rect.left_center() + Vec2::new(49., 0.),
                            egui::Align2::LEFT_CENTER,
                            title(name),
                            appearance::bold(ui.ctx(), if nav_width < 200. { 14. } else { 16. }),
                            if available { INK } else { Color32::GRAY },
                        );
                        self.remember(format!("plans.section.{index}"), &r);
                        r.clone()
                            .on_hover_text(format!("{} · {}", index + 1, title(name)));
                        if r.clicked() {
                            self.workshop_section = name.into();
                        }
                    }
                    ui.add_space(12.);
                    if height > 430. {
                        ui.small("Read by section. Part keys match your cut list.");
                    }
                },
            );
            ui.add_space(12.);
            let width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(width, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(width);
                    egui::ScrollArea::vertical()
                        .id_salt((
                            "plans.guide",
                            &sheet.cabinet.id,
                            &self.workshop_section.clone(),
                        ))
                        .show(ui, |ui| {
                            self.widget_rects.insert(
                                "workshop.viewport".into(),
                                input_fields::scroll_viewport(ui),
                            );
                            self.plan_guide(ui, &scoped.project, &scoped.design, &sheet);
                            if !sheet.local_checks.is_empty() {
                                let checks = ui.collapsing(
                                    format!(
                                        "Construction & installation checks ({})",
                                        sheet.local_checks.len()
                                    ),
                                    |ui| {
                                        for check in &sheet.local_checks {
                                            ui.label(check);
                                        }
                                    },
                                );
                                self.remember_disclosure("plans.checks", &checks);
                            }
                            if scoped.design.parts.iter().any(|part| {
                                part.cabinet_id == sheet.cabinet.id
                                    && scoped.project.progress.contains_key(&part.id)
                            }) {
                                let work = self
                                    .editor_disclosure(
                                        ui,
                                        "Recorded building progress",
                                        "Recorded building progress",
                                        false,
                                    )
                                    .show(ui, |ui| {
                                        for part in &scoped.design.parts {
                                            if part.cabinet_id == sheet.cabinet.id
                                                && scoped.project.progress.contains_key(&part.id)
                                            {
                                                ui.strong(&part.name);
                                                self.part_progress_controls(
                                                    ui,
                                                    &scoped.project,
                                                    part,
                                                );
                                            }
                                        }
                                    });
                                self.remember_disclosure("plans.recorded_work", &work);
                            }
                        });
                },
            );
        });
    }

    fn plan_guide(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        design: &Design,
        sheet: &CabinetBuildSheet<'_>,
    ) {
        heading(ui, title(&self.workshop_section), 28.);
        if let Some(profile) = project.profile(sheet.cabinet) {
            ui.small(format!(
                "Current construction recipe: {} · revision {}",
                profile.name, profile.revision
            ));
        }
        let pending = sheet
            .chunks
            .iter()
            .flat_map(|c| &c.parts)
            .filter(|p| !p.part.ready)
            .count();
        if pending > 0 {
            ui.colored_label(appearance::AMBER_INK,format!("{pending} part groups need review · construction & installation checks are below this guide."));
        }
        ui.add_space(8.);
        if self.workshop_section == "Hardware" {
            self.plan_hardware(ui, project, sheet);
            return;
        }
        let Some(chunk) = sheet
            .chunks
            .iter()
            .find(|c| c.title == self.workshop_section)
        else {
            return;
        };
        let groups = chunk.grouped_parts();
        if !self
            .guide_part_id
            .as_ref()
            .is_some_and(|id| groups.iter().any(|g| &g.part.id == id))
        {
            self.guide_part_id = groups
                .iter()
                .find(|g| matches!(g.part.role.as_str(), "case-side" | "drawer-side"))
                .or_else(|| groups.first())
                .map(|g| g.part.id.clone());
        }
        let wide = ui.available_width() > 1150.;
        if wide {
            ui.columns(2, |cols| {
                card(&mut cols[0], "1  Cut these parts", |ui| {
                    self.plan_parts(ui, project, chunk)
                });
                card(&mut cols[1], "Where it fits", |ui| {
                    if let Some(item) = groups
                        .iter()
                        .find(|g| Some(&g.part.id) == self.guide_part_id.as_ref())
                    {
                        ui.strong(format!("{} · {}", item.aliases.join(", "), item.label()));
                    }
                    self.plan_assembly_views(ui, project, chunk);
                });
            });
        } else {
            card(ui, "1  Cut these parts", |ui| {
                self.plan_parts(ui, project, chunk)
            });
        }
        ui.add_space(10.);
        let selected = groups
            .iter()
            .find(|g| Some(&g.part.id) == self.guide_part_id.as_ref())
            .unwrap();
        card(ui, "2  Machine the selected part", |ui| {
            self.plan_machining(ui, project, selected)
        });
        if !wide {
            ui.add_space(10.);
            card(ui, "Where it fits", |ui| {
                ui.strong(format!(
                    "{} · {}",
                    selected.aliases.join(", "),
                    selected.label()
                ));
                self.plan_assembly_views(ui, project, chunk);
            });
        }
        ui.add_space(10.);
        let method = ui.collapsing("Assembly method & notes", |ui| {
            self.plan_steps(ui, sheet, chunk)
        });
        self.remember_disclosure("plans.method", &method);
        if chunk.title == "Drawers" || chunk.title == "Doors and fronts" {
            ui.add_space(10.);
            ui.collapsing("Individual fronts & openings", |ui| {
                for (index, o) in sheet.openings.iter().enumerate() {
                    ui.strong(format!(
                        "{} · clear opening {} × {} · visible front {} × {}",
                        index + 1,
                        shop_measurement(o.width, self.units),
                        shop_measurement(o.height, self.units),
                        shop_measurement(o.front_width, self.units),
                        shop_measurement(o.front_height, self.units)
                    ));
                    if let (Some(inside), Some(outside)) =
                        (o.drawer_inside_width, o.drawer_outside_width)
                    {
                        ui.label(format!(
                            "Drawer inside {} · outside {} · box height {}",
                            format_measurement(inside, MeasurementKind::MetricCritical),
                            format_measurement(outside, MeasurementKind::MetricCritical),
                            o.drawer_box_height
                                .map(|h| format_measurement(h, MeasurementKind::MetricCritical))
                                .unwrap_or_else(|| "unresolved".into())
                        ));
                    }
                    ui.add_space(6.);
                }
            });
        }
        ui.add_space(10.);
        ui.collapsing("Part drawings & all machining", |ui| {
            for item in chunk.grouped_parts() {
                ui.strong(&item.part.name);
                for m in &item.part.machining {
                    ui.label(crate::build_packet::format_machining_in_units(
                        item.part, m, self.units,
                    ));
                    ui.small(&m.note);
                }
                let scene = crate::build_packet::part_scene(project, design, &item.part.id, true);
                self.plan_drawing(
                    ui,
                    scene,
                    project,
                    &format!("plans.part.{}", item.part.id),
                    280.,
                );
            }
        });
    }
    fn plan_machining(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        item: &crate::build_packet::GroupedBuildPart<'_>,
    ) {
        let part = item.part;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{} · {}", item.aliases.join(", "), item.label()));
            if self.button(ui, "plans.inspect-part", "Inspect all details") {
                self.open_detail(part.id.clone());
            }
        });
        let finish = matches!(part.role.as_str(), "finish-panel" | "kick-finish-panel");
        if finish {
            ui.strong(format!(
                "Cut blank {} × {}",
                shop_measurement(part.width, self.units),
                shop_measurement(part.length, self.units)
            ));
            ui.strong(format!(
                "Trim to {} × {}",
                shop_measurement(part.finished_width, self.units),
                shop_measurement(part.finished_length, self.units)
            ));
            ui.label("Grain along length; no rotation");
        }
        if part.machining.is_empty() {
            ui.label(if finish {
                "No machining specified."
            } else {
                "No machining specified. Cut to the sizes above."
            });
            return;
        }
        if !finish && (part.width != part.finished_width || part.length != part.finished_length) {
            ui.strong(format!(
                "Trim to {} × {} before machining. References below use finished edges.",
                shop_measurement(part.finished_width, self.units),
                shop_measurement(part.finished_length, self.units)
            ));
        }
        let edge = |axis| match axis {
            Axis::X => "left end",
            Axis::Y => "rear edge",
            Axis::Z => "bottom edge",
        };
        ui.small(format!(
            "Drawn left = {} · drawn bottom = {}. Use the face named for each cut.",
            edge(part.axes[0]),
            edge(part.axes[1])
        ));
        ui.horizontal_top(|ui| {
            let picture = ui.available_width().min(250.);
            ui.allocate_ui_with_layout(
                Vec2::new(picture, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(picture);
                    self.plan_drawing(
                        ui,
                        crate::build_packet::machining_scene(part),
                        project,
                        "plans.machining",
                        210.,
                    );
                },
            );
            let width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(width, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(width);
                    let operations = ui.scope(|ui| self.plan_operations(ui, part));
                    self.remember("plans.operations", &operations.response);
                },
            );
        });
        let joints: Vec<_> = part
            .machining
            .iter()
            .filter(|m| {
                (part.role == "case-side" && matches!(m.kind.as_str(), "groove" | "rabbet"))
                    || (part.role == "drawer-side" && m.kind == "groove")
            })
            .map(|m| (part, m))
            .collect();
        if !joints.is_empty() {
            ui.add_space(6.);
            self.plan_joints(ui, project, &joints);
        }
    }
    fn plan_operations(&self, ui: &mut egui::Ui, part: &Part) {
        let measure = |v| shop_measurement(v, self.units);
        for (index, m) in part.machining.iter().enumerate() {
            ui.separator();
            ui.strong(format!(
                "{}  {} · {}",
                index + 1,
                m.kind.replace('_', " "),
                m.face.replace('_', " ")
            ));
            if matches!(
                m.kind.as_str(),
                "pocket_holes" | "pocket_joint" | "template"
            ) {
                ui.label(crate::build_packet::format_machining_in_units(
                    part, m, self.units,
                ));
                if m.kind == "template" {
                    ui.label(&m.note);
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "From drawn left {} · from drawn bottom {}",
                        measure(m.x),
                        measure(m.y)
                    ));
                    if !crate::build_packet::machining_has_face_footprint(m) {
                        ui.small(
                            "No face footprint shown; follow the named face / edge and method.",
                        );
                    }
                    ui.strong(format!(
                        "{} wide × {} long × {} deep",
                        measure(m.width),
                        measure(m.length),
                        measure(m.depth)
                    ));
                });
                if !m.note.is_empty() {
                    ui.label(&m.note);
                }
            }
        }
        let notes: Vec<_> = part
            .machining
            .iter()
            .filter(|m| matches!(m.kind.as_str(), "pocket_holes" | "pocket_joint"))
            .collect();
        if !notes.is_empty() || !part.notes.is_empty() {
            ui.collapsing("Joint method & part notes", |ui| {
                for op in notes {
                    ui.label(&op.note);
                }
                for note in &part.notes {
                    ui.label(note);
                }
            });
        }
    }
    fn plan_steps(&self, ui: &mut egui::Ui, sheet: &CabinetBuildSheet<'_>, chunk: &BuildChunk<'_>) {
        if let Some(assembly) = sheet.assembly {
            let stages: &[usize] = match chunk.title {
                "Kick plate" => &[6],
                "Carcass" => &[0, 1, 2, 7],
                "Face frame" => &[3],
                "Drawers" => &[4],
                _ => &[5],
            };
            for &index in stages {
                if let Some(step) = assembly.steps.get(index).filter(|s| !s.is_empty()) {
                    ui.label(format!("{}. {}", index + 1, step));
                    ui.add_space(6.);
                }
            }
        }
        ui.small("Use the part drawings for machining references. Dry-fit before glue or final fastening.");
    }
    fn plan_assembly_views(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        chunk: &BuildChunk<'_>,
    ) {
        ui.columns(2, |cols| {
            for (col, view) in cols.iter_mut().zip([
                View::Front,
                if chunk.title == "Kick plate"
                    || chunk.parts.iter().any(|p| {
                        p.part.role == "finish-panel"
                            && Some(&p.part.id) == self.guide_part_id.as_ref()
                    })
                {
                    View::Top
                } else {
                    View::Right
                },
            ]) {
                let selected_ids: Vec<_> = chunk
                    .grouped_parts()
                    .into_iter()
                    .find(|g| Some(&g.part.id) == self.guide_part_id.as_ref())
                    .map(|g| g.sources.into_iter().map(|p| p.id.as_str()).collect())
                    .unwrap_or_default();
                let scene = crate::build_packet::assembly_preview_scene(chunk, view, &selected_ids);
                self.plan_drawing(
                    col,
                    scene,
                    project,
                    &format!("plans.assembly.{}.{view:?}", chunk.title),
                    300.,
                );
            }
        });
        ui.small(
            "Match the full labels on your pieces. Highlighted wood shows the selected parts, including hidden members. Dimensions = finished assembly.",
        );
    }
    fn plan_joints(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        joints: &[(&Part, &Machining)],
    ) {
        for (part, m) in joints {
            ui.strong(if part.role == "drawer-side" {
                "Drawer bottom groove · inside face"
            } else if m.kind == "rabbet" {
                "Bottom rabbet · inside face"
            } else {
                "Back groove · inside face"
            });
            let mut scene = if part.role == "drawer-side" {
                crate::build_packet::drawer_joint_scene(part)
            } else {
                crate::build_packet::joint_scene(part, m)
            };
            scene.shapes.retain(|s| !matches!(s, Shape::Text { .. }));
            scene.width = 225.;
            scene.height = 100.;
            self.plan_drawing(
                ui,
                scene,
                project,
                &format!("plans.joint.{}.{}", part.id, m.kind),
                85.,
            );
            let (offset, width, edge) = if part.role == "drawer-side" {
                (m.x, m.width, "bottom")
            } else if m.kind == "rabbet" {
                (m.y, m.length, "bottom")
            } else {
                (m.x, m.width, "rear")
            };
            ui.label(format!(
                "Cut {} wide × {} deep · near edge {} from {edge}",
                shop_measurement(width, self.units),
                shop_measurement(m.depth, self.units),
                shop_measurement(offset, self.units)
            ));
            ui.small(format!(
                "{} stock · section through the cut",
                shop_measurement(part.thickness, self.units)
            ));
            ui.add_space(10.);
        }
    }
    fn plan_parts(&mut self, ui: &mut egui::Ui, project: &Project, chunk: &BuildChunk<'_>) {
        ui.small("Select a row to see its machining and position in the assembly.");
        let width = (ui.available_width() - 76.).max(300.);
        egui::Grid::new(("plans.parts", chunk.title))
            .num_columns(4)
            .striped(true)
            .spacing([10., 7.])
            .show(ui, |ui| {
                for label in ["PART / KEY", "QTY", "CUT SIZE · W × L", "MATERIAL"] {
                    ui.strong(label);
                }
                ui.end_row();
                for item in chunk.grouped_parts() {
                    let p = item.part;
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.36);
                        let r = ui.selectable_label(
                            self.guide_part_id.as_deref() == Some(&p.id),
                            item.label(),
                        );
                        self.remember(format!("plans.part-select.{}", p.id), &r);
                        if r.clicked() {
                            self.guide_part_id = Some(p.id.clone());
                        }
                        ui.small(item.aliases.join(", "));
                        if !p.ready {
                            ui.colored_label(appearance::AMBER_INK, "Needs construction review");
                        }
                    });
                    ui.strong(item.aliases.len().to_string());
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.30);
                        ui.strong(format!(
                            "{} × {}",
                            shop_measurement(p.width, self.units),
                            shop_measurement(p.length, self.units)
                        ));
                        ui.small(crate::workshop::grain_label(p.grain, p.allow_rotation));
                        if p.width != p.finished_width || p.length != p.finished_length {
                            ui.small(format!(
                                "Finished {} × {}",
                                shop_measurement(p.finished_width, self.units),
                                shop_measurement(p.finished_length, self.units)
                            ));
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.30);
                        let material = project
                            .material(&p.material_id)
                            .map_or(p.material_id.as_str(), |m| m.name.as_str());
                        ui.add(egui::Label::new(material).truncate())
                            .on_hover_text(material);
                        ui.small(format!(
                            "{} stock",
                            shop_measurement(p.thickness, self.units)
                        ));
                        if p.finished_thickness.is_some() {
                            ui.small(format!(
                                "Plane to {} finished",
                                shop_measurement(p.assembled_thickness(), self.units)
                            ));
                        }
                    });
                    ui.end_row();
                }
            });
    }
    fn plan_hardware(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        sheet: &CabinetBuildSheet<'_>,
    ) {
        card(ui, "Hardware & installation dimensions", |ui| {
            if sheet.hardware.is_empty() {
                ui.label("No hardware is calculated for this cabinet.");
            }
            for usage in &sheet.hardware {
                let item = project.hardware_item(&usage.hardware_id);
                ui.strong(format!(
                    "{} × {}",
                    usage.quantity,
                    item.map_or("Unspecified hardware", |h| h.name.as_str())
                ));
                if let Some(slide) = item.and_then(|h| h.slide.as_ref()) {
                    ui.label(format!(
                        "Inside-width deduction {} · drawer length {}",
                        format_measurement(
                            slide.inside_width_deduction,
                            MeasurementKind::MetricCritical
                        ),
                        format_measurement(slide.drawer_length, MeasurementKind::MetricCritical)
                    ));
                    ui.label(format!(
                        "Notch {} × {} · hook bore {} / depth {}",
                        format_measurement(slide.notch_width, MeasurementKind::MetricCritical),
                        format_measurement(slide.notch_height, MeasurementKind::MetricCritical),
                        format_measurement(slide.hook_diameter, MeasurementKind::MetricCritical),
                        format_measurement(slide.hook_depth, MeasurementKind::MetricCritical)
                    ));
                }
                ui.add_space(12.);
            }
        });
    }
    pub(super) fn plan_drawing(
        &mut self,
        ui: &mut egui::Ui,
        mut scene: Scene,
        _project: &Project,
        key: &str,
        height: f32,
    ) {
        for shape in &mut scene.shapes {
            if let Shape::Text {
                text, measurement, ..
            } = shape
                && let Some(value) = measurement.take()
            {
                *text = value.labels.first().cloned().unwrap_or_default();
                for (index, v) in value.values.iter().enumerate() {
                    text.push_str(&crate::build_packet::format_cut_measurement(*v, self.units));
                    if let Some(label) = value.labels.get(index + 1) {
                        text.push_str(label);
                    }
                }
            }
        }
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        self.remember(key, &response);
        if !ui.is_rect_visible(rect) {
            return;
        }
        let scale = ((rect.width() - 12.) / scene.width as f32)
            .min((rect.height() - 12.) / scene.height as f32);
        let origin =
            rect.center() - Vec2::new(scene.width as f32, scene.height as f32) * scale / 2.;
        let point = |x: f64, y: f64| origin + Vec2::new(x as f32, y as f32) * scale;
        let painter = ui.painter_at(rect);
        for (index, shape) in scene.shapes.iter().enumerate() {
            match shape {
                Shape::Rect {
                    x,
                    y,
                    w,
                    h,
                    label,
                    fill,
                    ..
                } => {
                    let r =
                        Rect::from_min_size(point(*x, *y), Vec2::new(*w as f32, *h as f32) * scale);
                    let ghost = key.starts_with("plans.assembly.")
                        && !matches!(fill.as_str(), "#9abb91" | "#dce6d4");
                    if !ghost {
                        painter.rect_filled(r, 0., color(fill));
                    }
                    let stroke_width = 1.5_f32
                        .min(r.width().abs() / 3.)
                        .min(r.height().abs() / 3.)
                        .max(0.25);
                    painter.rect_stroke(
                        r,
                        0.,
                        Stroke::new(
                            stroke_width,
                            if ghost {
                                BORDER
                            } else if matches!(fill.as_str(), "#9abb91" | "#dce6d4") {
                                GREEN
                            } else {
                                INK
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    ui.interact(r, egui::Id::new((key, index)), Sense::hover())
                        .on_hover_text(label);
                }
                Shape::Line { x1, y1, x2, y2, .. } => {
                    painter.line_segment([point(*x1, *y1), point(*x2, *y2)], Stroke::new(1., INK));
                }
                Shape::Text {
                    x, y, text, size, ..
                } => {
                    let font = appearance::bold(ui.ctx(), (*size as f32 * scale).clamp(11., 18.));
                    painter.text(point(*x, *y), egui::Align2::LEFT_TOP, text, font, INK);
                }
                Shape::Circle { x, y, r, fill, .. } => {
                    painter.circle(
                        point(*x, *y),
                        *r as f32 * scale,
                        color(fill),
                        Stroke::new(1.5, INK),
                    );
                }
                Shape::Polygon { points, fill, .. } => {
                    painter.add(egui::Shape::convex_polygon(
                        points.iter().map(|p| point(p[0], p[1])).collect(),
                        color(fill),
                        Stroke::new(1.5, INK),
                    ));
                }
            }
        }
    }

    pub(super) fn part_progress_controls(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        part: &Part,
    ) {
        let record = project.progress.get(&part.id);
        let current = self.session.design().parts.iter().any(|p| p.id == part.id);
        let stale = record.is_some_and(|r| {
            !current || r.fingerprint != crate::application::part_fingerprint(part)
        });
        let (cut, assembled) = record
            .map(|r| r.quantities(part.quantity))
            .unwrap_or((0, 0));
        let basis_quantity = record
            .and_then(|r| r.original.as_ref().map(|original| original.quantity))
            .unwrap_or(part.quantity);
        let prefix = format!("workshop.progress.{}", part.id);
        if stale {
            ui.colored_label(
                Color32::from_rgb(160, 65, 24),
                "Needs review · physical counts are tied to the original part dimensions.",
            );
            if !current {
                ui.label("Removed from current design; original recorded dimensions remain authoritative for this work.");
            }
            if let Some(original) = record.and_then(|r| r.original.as_ref()) {
                if !current {
                    ui.small(format!("Original: {} × {} × {} · {cut} cut, {assembled} assembled of {basis_quantity}",shop_measurement(original.width,self.units),shop_measurement(original.length,self.units),shop_measurement(original.thickness,self.units)));
                } else {
                    ui.small(format!("Original part: {} x {} x {}; current planned: {} x {} x {}. Prior counts: {} cut, {} assembled of {}.", shop_measurement(original.width,self.units), shop_measurement(original.length,self.units), shop_measurement(original.thickness,self.units), shop_measurement(part.width,self.units), shop_measurement(part.length,self.units), shop_measurement(part.thickness,self.units), cut, assembled, basis_quantity));
                }
            }
            let correction = self
                .editor_disclosure(
                    ui,
                    "Correct recorded quantities",
                    format!("{}.correction", prefix),
                    false,
                )
                .show(ui, |ui| {
                    ui.label(format!(
                        "Edits are explicit corrections against the original {}-piece part basis.",
                        basis_quantity
                    ));
                    self.progress_count_editor(
                        ui,
                        part,
                        (cut, assembled),
                        basis_quantity,
                        true,
                        &format!("{prefix}.correction"),
                    );
                });
            self.remember(
                format!("{prefix}.correction.open"),
                &correction.header_response,
            );
            if current
                && self.button(
                    ui,
                    &format!("{}.supersede", prefix),
                    "Archive prior basis and start replacement work",
                )
            {
                match self.session.supersede_part_progress(&part.id) {
                    Ok(()) => {
                        self.project_reports_cache = None;
                        self.scope_reports_cache = None;
                        self.buffers.remove(&format!("{}.cut", prefix));
                        self.buffers.remove(&format!("{}.assembled", prefix));
                        self.resolve_input_error(&format!("{}.status", prefix));
                    }
                    Err(error) => {
                        self.field_errors
                            .insert(format!("{}.status", prefix), error);
                    }
                }
            }
        } else {
            self.progress_count_editor(ui, part, (cut, assembled), basis_quantity, false, &prefix);
            let correction=self.editor_disclosure(ui, "Correct recorded quantities", format!("{}.correction", prefix), false)
                .show(ui, |ui| {
                    ui.label("Use a correction when an earlier work count was entered incorrectly; this is recorded in build history.");
                    self.progress_count_editor(ui,part,(cut,assembled),basis_quantity,true,&format!("{prefix}.correction"));
                });
            self.remember(
                format!("{prefix}.correction.open"),
                &correction.header_response,
            );
        }
        if let Some(error) = self
            .field_errors
            .get(&format!("{prefix}.correction.status"))
        {
            ui.colored_label(Color32::RED, error);
        }
        if let Some(error) = self.field_errors.get(&format!("{}.status", prefix)) {
            ui.colored_label(Color32::RED, error);
        }
        if current
            && self.button(
                ui,
                &format!("workshop.assembly.inspect.{}", part.id),
                "Inspect part",
            )
        {
            self.open_detail(part.id.clone());
        }
    }

    fn progress_count_editor(
        &mut self,
        ui: &mut egui::Ui,
        part: &Part,
        accepted: (u32, u32),
        maximum: u32,
        correction: bool,
        prefix: &str,
    ) {
        let (accepted_cut, accepted_assembled) = accepted;
        let cut_key = format!("{prefix}.cut");
        let assembled_key = format!("{prefix}.assembled");
        ui.horizontal_wrapped(|ui| {
            ui.label("Recorded physical quantities");
            let cut_default = accepted_cut.to_string();
            let cut_response = {
                let draft = self.buffers.entry(cut_key.clone()).or_insert(cut_default);
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .id_salt(&cut_key)
                        .desired_width(52.)
                        .hint_text("cut"),
                )
            };
            self.remember(&cut_key, &cut_response);
            // Count validation reports one aggregate error; Fix it must focus
            // an actual editable quantity rather than the non-widget status key.
            self.alias_input_field(format!("{prefix}.status"), &cut_key);
            let assembled_default = accepted_assembled.to_string();
            let assembled_response = {
                let draft = self
                    .buffers
                    .entry(assembled_key.clone())
                    .or_insert(assembled_default);
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .id_salt(&assembled_key)
                        .desired_width(52.)
                        .hint_text("assembled"),
                )
            };
            self.remember(&assembled_key, &assembled_response);
            ui.label(format!("of {maximum}"));
            let button_key = if correction {
                format!("{prefix}.correct")
            } else {
                format!("{prefix}.record")
            };
            if self.button(
                ui,
                &button_key,
                if correction {
                    "Correct recorded quantities"
                } else {
                    "Record work"
                },
            ) {
                let cut = self
                    .buffers
                    .get(&cut_key)
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let assembled = self
                    .buffers
                    .get(&assembled_key)
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let result = match (cut, assembled) {
                    (Some(cut), Some(assembled)) if assembled <= cut && cut <= maximum => {
                        if correction {
                            self.session
                                .correct_part_quantities(&part.id, cut, assembled)
                        } else {
                            self.session
                                .record_part_quantities(&part.id, cut, assembled)
                        }
                    }
                    (Some(_), Some(_)) => Err(
                        "Counts must satisfy assembled <= cut <= original part quantity.".into(),
                    ),
                    _ => Err("Enter whole-number cut and assembled quantities.".into()),
                };
                match result {
                    Ok(()) => {
                        self.project_reports_cache = None;
                        self.scope_reports_cache = None;
                        self.buffers.retain(|key, _| {
                            !key.starts_with(&format!("workshop.progress.{}.", part.id))
                        });
                        self.resolve_input_error(&format!("{prefix}.status"));
                    }
                    Err(error) => {
                        self.field_errors.insert(format!("{prefix}.status"), error);
                    }
                }
            }
        });
    }
}
