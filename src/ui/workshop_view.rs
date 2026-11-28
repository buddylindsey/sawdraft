use super::appearance::{BORDER, GREEN, INK, SAGE};
use super::*;
use crate::build_packet::{
    AliasMap, BuildChunk, BuildPacket, CabinetBuildSheet, MeasurementKind, format_measurement,
};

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
                        egui::RichText::new(if self.workshop_tab == WorkshopTab::Cutting {
                            "     Print / export cut list"
                        } else {
                            "     Print / export plans"
                        })
                        .font(appearance::bold(ui.ctx(), 16.))
                        .color(Color32::WHITE),
                    )
                    .fill(GREEN)
                    .min_size(Vec2::new(230., 40.)),
                );
                super::shopping_art::printer(ui.painter(), r.rect);
                self.remember("plans.print", &r);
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
                let r = ui.add(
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
        let scoped = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let whole = match self.cached_reports(true) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let aliases = AliasMap::new(&whole.project, &whole.design);
        let packet = BuildPacket::new(&scoped.project, &scoped.design, &aliases);
        ui.small(format!(
            "{} cabinets · {} · revision {}",
            packet.cabinet_sheets.len(),
            self.scope_name(),
            whole.project.revision
        ));
        if self.workshop_tab == WorkshopTab::Cutting {
            self.cutting(ui);
            return;
        }
        if packet.cabinet_sheets.is_empty() {
            ui.add_space(24.);
            heading(ui, "Your cabinet guides will appear here", 23.);
            ui.label("Add a cabinet in Design, or choose a scope containing cabinets.");
            return;
        }
        if !self
            .workshop_cabinet_id
            .as_ref()
            .is_some_and(|id| packet.cabinet_sheets.iter().any(|s| &s.cabinet.id == id))
        {
            self.workshop_cabinet_id = self
                .cabinet_id
                .clone()
                .filter(|id| packet.cabinet_sheets.iter().any(|s| &s.cabinet.id == id))
                .or_else(|| Some(packet.cabinet_sheets[0].cabinet.id.clone()));
        }
        ui.add_space(8.);
        egui::Frame::new().fill(appearance::ROW).stroke(Stroke::new(1.,BORDER)).corner_radius(8).inner_margin(12.).show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui|{
                let current=packet.cabinet_sheets.iter().find(|s|Some(&s.cabinet.id)==self.workshop_cabinet_id.as_ref()).unwrap();
                let (rect,response)=ui.allocate_exact_size(Vec2::new(90.,100.),Sense::hover());
                self.remember("plans.elevation",&response);
                let c=current.cabinet;
                let scale=(80./c.width.inches() as f32).min(96./c.height.inches() as f32);
                let face=Rect::from_center_size(rect.center(),Vec2::new(c.width.inches() as f32*scale,c.height.inches() as f32*scale));
                super::elevation_view::paint_cabinet_face(ui.painter(),face,c,&scoped.project,&scoped.design,false,self.walnut_texture.as_ref());
                ui.add_space(8.);
                ui.vertical(|ui|{
                    let label=format!("{} · {}",aliases.cabinet(&c.id).unwrap_or("X00"),c.name);
                    let combo=egui::ComboBox::from_id_salt("workshop.cabinet.chooser").width(ui.available_width().min(520.))
                        .selected_text(egui::RichText::new(label).font(appearance::bold(ui.ctx(),21.))).show_ui(ui,|ui|{
                        for s in &packet.cabinet_sheets {
                            let r=ui.selectable_value(&mut self.workshop_cabinet_id,Some(s.cabinet.id.clone()),format!("{} · {}",aliases.cabinet(&s.cabinet.id).unwrap_or("X00"),s.cabinet.name));
                            self.remember(format!("plans.cabinet.{}",s.cabinet.id),&r);
                        }
                    });self.remember("plans.cabinet.chooser",&combo.response);
                    ui.strong(format!("{} wide · {} installed height · {} to face-frame front",self.dimension(c.width),self.dimension(c.height),self.dimension(c.depth)));
                    if let Some(a)=current.assembly {
                        ui.label(if c.kind==CabinetKind::Upper {format!("Box height {} · mounting height {} above floor",self.dimension(a.carcass_height),self.dimension(c.mount_height))}
                            else {format!("Box height {} + independent kick plate {}",self.dimension(a.carcass_height),self.dimension(a.elevation))});
                    }
                    ui.small("Fronts project beyond the depth reference. Views below show calculated finished parts.");
                    ui.horizontal_wrapped(|ui|{
                        if self.button(ui,&format!("workshop.assembly.cabinet.{}",c.id),"All sides & details"){self.open_detail(c.id.clone());}
                        if self.button(ui,"plans.edit","Edit in Design"){self.select(c.id.clone());self.destination=Destination::Design;self.workspace=Workspace::Elevation;self.show_details=Some(true);}
                    });
                });
            });
        });
        let sheet = packet
            .cabinet_sheets
            .iter()
            .find(|s| Some(&s.cabinet.id) == self.workshop_cabinet_id.as_ref())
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
                            self.plan_guide(ui, &scoped.project, &scoped.design, sheet);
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
                            self.remember("plans.checks", &checks.header_response);
                            ui.collapsing("Advanced · original recorded physical work", |ui| {
                                for part in &scoped.design.parts {
                                    if part.cabinet_id == sheet.cabinet.id
                                        && whole.project.progress.contains_key(&part.id)
                                    {
                                        ui.strong(&part.name);
                                        self.part_progress_controls(ui, &whole.project, part);
                                    }
                                }
                            });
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
        // One representative side per recipe; mirrored sides do not need duplicate sections.
        let joint_part = chunk
            .parts
            .iter()
            .find(|p| matches!(p.part.role.as_str(), "case-side" | "drawer-side"));
        let joints: Vec<_> = joint_part
            .into_iter()
            .flat_map(|p| {
                p.part
                    .machining
                    .iter()
                    .filter(|m| m.kind == "rabbet" || m.kind == "groove")
                    .map(move |m| (p.part, m))
            })
            .collect();
        let wide = ui.available_width() > 1050.;
        if wide && !joints.is_empty() {
            ui.columns(2, |cols| {
                card(&mut cols[0], "How the parts fit together", |ui| {
                    self.plan_assembly_views(ui, project, chunk)
                });
                card(&mut cols[1], "Joint details", |ui| {
                    self.plan_joints(ui, project, &joints)
                });
            });
        } else {
            card(ui, "How the parts fit together", |ui| {
                self.plan_assembly_views(ui, project, chunk)
            });
            if !joints.is_empty() {
                ui.add_space(10.);
                card(ui, "Joint details", |ui| {
                    self.plan_joints(ui, project, &joints)
                });
            }
        }
        ui.add_space(10.);
        if wide {
            let left = (ui.available_width() - 12.) * 0.62;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(left, 0.),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(left);
                        card(ui, "Parts for this section", |ui| {
                            self.plan_parts(ui, project, chunk)
                        });
                    },
                );
                let right = ui.available_width();
                ui.allocate_ui_with_layout(
                    Vec2::new(right, 0.),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(right);
                        card(ui, "Build this section", |ui| {
                            self.plan_steps(ui, sheet, chunk)
                        });
                    },
                );
            });
        } else {
            card(ui, "Parts for this section", |ui| {
                self.plan_parts(ui, project, chunk)
            });
            ui.add_space(10.);
            card(ui, "Build this section", |ui| {
                self.plan_steps(ui, sheet, chunk)
            });
        }
        if chunk.title == "Drawers" || chunk.title == "Doors and fronts" {
            ui.add_space(10.);
            card(ui, "Individual fronts & openings", |ui| {
                for (index, o) in sheet.openings.iter().enumerate() {
                    ui.strong(format!(
                        "{} · clear opening {} × {} · visible front {} × {}",
                        index + 1,
                        self.dimension(o.width),
                        self.dimension(o.height),
                        self.dimension(o.front_width),
                        self.dimension(o.front_height)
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
                    ui.label(crate::build_packet::format_machining(item.part, m));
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
        let parts: Vec<_> = chunk.parts.iter().map(|p| p.part).collect();
        ui.columns(2, |cols| {
            for (col, view) in cols.iter_mut().zip([
                View::Front,
                if chunk.title == "Kick plate" {
                    View::Top
                } else {
                    View::Right
                },
            ]) {
                let mut scene = drawing::parts_scene(&parts, view);
                let labels: Vec<_> = scene
                    .shapes
                    .iter()
                    .enumerate()
                    .filter_map(|(index, shape)| match shape {
                        Shape::Rect {
                            x,
                            y,
                            w,
                            h,
                            id: Some(id),
                            ..
                        } if *w > 24.
                            && *h > 8.
                            && !scene.shapes[index + 1..].iter().any(|later| match later {
                                Shape::Rect {
                                    x: lx,
                                    y: ly,
                                    w: lw,
                                    h: lh,
                                    ..
                                } => {
                                    x + 2. >= *lx
                                        && x + 2. <= lx + lw
                                        && y + h / 2. >= *ly
                                        && y + h / 2. <= ly + lh
                                }
                                _ => false,
                            }) =>
                        {
                            chunk
                                .parts
                                .iter()
                                .find(|item| item.part.id == *id)
                                .map(|item| (*x + 2., *y + *h / 2., item.alias.clone()))
                        }
                        _ => None,
                    })
                    .collect();
                for (x, y, label) in labels {
                    scene.text(x, y, label, 3.2);
                }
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
            "Finished assembly envelope · opaque views. Part keys below identify every member.",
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
                format_measurement(width, MeasurementKind::Ordinary),
                format_measurement(m.depth, MeasurementKind::Ordinary),
                format_measurement(offset, MeasurementKind::Ordinary)
            ));
            ui.small(format!(
                "{} stock · {}",
                self.dimension(part.thickness),
                m.note
            ));
            ui.add_space(10.);
        }
    }
    fn plan_parts(&mut self, ui: &mut egui::Ui, project: &Project, chunk: &BuildChunk<'_>) {
        let width = (ui.available_width() - 50.).max(300.);
        egui::Grid::new(("plans.parts", chunk.title))
            .num_columns(4)
            .striped(true)
            .spacing([12., 10.])
            .show(ui, |ui| {
                for label in ["PART / KEY", "QTY", "CUT SIZE · W × L", "MATERIAL"] {
                    ui.strong(label);
                }
                ui.end_row();
                for item in chunk.grouped_parts() {
                    let p = item.part;
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.33);
                        let r = ui.link(&p.name);
                        self.remember(format!("part.{}", p.id), &r);
                        if r.clicked() {
                            self.open_detail(p.id.clone());
                        }
                        ui.small(item.aliases.join(", "));
                        if !p.ready {
                            ui.colored_label(appearance::AMBER_INK, "Needs construction review");
                        }
                    });
                    ui.strong(item.aliases.len().to_string());
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.31);
                        ui.strong(format!(
                            "{} × {}",
                            format_measurement(p.width, MeasurementKind::Ordinary),
                            format_measurement(p.length, MeasurementKind::Ordinary)
                        ));
                        ui.small(crate::workshop::grain_label(p.grain, p.allow_rotation));
                        if p.width != p.finished_width || p.length != p.finished_length {
                            ui.small(format!(
                                "Finished {} × {}",
                                format_measurement(p.finished_width, MeasurementKind::Ordinary),
                                format_measurement(p.finished_length, MeasurementKind::Ordinary)
                            ));
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(width * 0.28);
                        ui.label(
                            project
                                .material(&p.material_id)
                                .map_or(p.material_id.as_str(), |m| m.name.as_str()),
                        );
                        ui.small(format!("{} stock", self.dimension(p.thickness)));
                        if p.finished_thickness.is_some() {
                            ui.small(format!(
                                "Plane to {} finished",
                                self.dimension(p.assembled_thickness())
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
    fn plan_drawing(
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
                    text.push_str(&format_measurement(*v, MeasurementKind::Ordinary));
                    if let Some(label) = value.labels.get(index + 1) {
                        text.push_str(label);
                    }
                }
            }
        }
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        self.remember(key, &response);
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
                    painter.rect_filled(r, 0., color(fill));
                    painter.rect_stroke(r, 0., Stroke::new(1.5, INK), egui::StrokeKind::Inside);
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
                    ui.small(format!("Original: {} × {} × {} · {cut} cut, {assembled} assembled of {basis_quantity}",format_measurement(original.width,MeasurementKind::Ordinary),format_measurement(original.length,MeasurementKind::Ordinary),format_measurement(original.thickness,MeasurementKind::Ordinary)));
                } else {
                    ui.small(format!("Original part: {} x {} x {}; current planned: {} x {} x {}. Prior counts: {} cut, {} assembled of {}.", format_measurement(original.width, MeasurementKind::Ordinary), format_measurement(original.length, MeasurementKind::Ordinary), format_measurement(original.thickness, MeasurementKind::Ordinary), format_measurement(part.width, MeasurementKind::Ordinary), format_measurement(part.length, MeasurementKind::Ordinary), format_measurement(part.thickness, MeasurementKind::Ordinary), cut, assembled, basis_quantity));
                }
            }
            let correction = egui::CollapsingHeader::new("Correct recorded quantities")
                .id_salt(format!("{}.correction", prefix))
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
                        self.field_errors.remove(&format!("{}.status", prefix));
                    }
                    Err(error) => {
                        self.field_errors
                            .insert(format!("{}.status", prefix), error);
                    }
                }
            }
        } else {
            self.progress_count_editor(ui, part, (cut, assembled), basis_quantity, false, &prefix);
            let correction=egui::CollapsingHeader::new("Correct recorded quantities")
                .id_salt(format!("{}.correction", prefix))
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
                        self.field_errors.remove(&format!("{prefix}.status"));
                    }
                    Err(error) => {
                        self.field_errors.insert(format!("{prefix}.status"), error);
                    }
                }
            }
        });
    }
}
