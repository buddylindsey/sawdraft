use super::*;
fn profile(ui: &egui::Ui, rect: Rect, style: CrownStyle) {
    let painter = ui.painter();
    let mut contour = vec![rect.left_bottom()];
    let mut mesh = egui::Mesh::default();
    for (a, b, x, y) in crate::crown::profile_bands(style) {
        let bottom = rect.bottom() - rect.height() * a as f32;
        let top = rect.bottom() - rect.height() * b as f32;
        let lo = Pos2::new(
            rect.left() + rect.width() * (0.45 + 0.55 * x as f32),
            bottom,
        );
        let hi = Pos2::new(rect.left() + rect.width() * (0.45 + 0.55 * y as f32), top);
        let base = mesh.vertices.len() as u32;
        for pos in [
            Pos2::new(rect.left(), bottom),
            lo,
            hi,
            Pos2::new(rect.left(), top),
        ] {
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color: Color32::from_rgb(140, 94, 58),
            });
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        contour.extend([lo, hi]);
    }
    painter.add(egui::Shape::mesh(mesh));
    contour.extend([rect.left_top(), rect.left_bottom()]);
    painter.add(egui::Shape::line(contour, Stroke::new(1., appearance::INK)));
}
impl DesignerApp {
    pub(super) fn crown_editor(&mut self, ui: &mut egui::Ui, project: &mut Project, id: &str) {
        let Some(owner) = crate::crown::owner(project, id) else {
            return;
        };
        let previous = crate::crown::spec(project, &owner).cloned();
        let mut style = previous.as_ref().map(|c| c.style);
        ui.separator();
        ui.heading("Crown / top finish");
        let response = egui::ComboBox::from_id_salt(("crown.style", &owner.id))
            .width(ui.available_width())
            .selected_text(style.map_or("None", CrownStyle::label))
            .show_ui(ui, |ui| {
                if self.transition_input_pending() {
                    ui.disable();
                }
                let r = ui.selectable_value(&mut style, None, "None");
                self.remember("crown.style.none", &r);
                for choice in [
                    CrownStyle::SquareStepped,
                    CrownStyle::AngledShaker,
                    CrownStyle::SoftCove,
                ] {
                    let (row, r) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width().max(245.), 44.),
                        Sense::click(),
                    );
                    if style == Some(choice) || r.hovered() {
                        ui.painter().rect_filled(row, 4., appearance::SAGE);
                    }
                    profile(
                        ui,
                        Rect::from_min_size(
                            row.left_top() + Vec2::new(7., 6.),
                            Vec2::new(31., 30.),
                        ),
                        choice,
                    );
                    ui.painter().text(
                        row.left_center() + Vec2::new(48., 0.),
                        egui::Align2::LEFT_CENTER,
                        choice.label(),
                        appearance::bold(ui.ctx(), 14.),
                        appearance::INK,
                    );
                    self.remember(format!("crown.style.{choice:?}"), &r);
                    if r.clicked() {
                        style = Some(choice);
                        ui.close();
                    }
                }
            });
        self.remember("crown.style", &response.response);
        let mut next = style.map(|style| {
            let mut c = previous
                .clone()
                .unwrap_or_else(|| CrownSpec::planning(style));
            c.style = style;
            c
        });
        if let Some(c) = &mut next {
            self.length(ui, "crown.height", "Installed height", &mut c.height);
            self.length(ui, "crown.projection", "Face projection", &mut c.projection);
            ui.small("Crown sits above the box. Automatic height leaves room below the ceiling.");
            ui.small(
                "Style preview · matching trim, backing and installation still need specification.",
            );
        }
        if !owner.group && owner.id != id {
            ui.small("Applies to the top cabinet of this stack.");
        }
        if previous != next {
            match crate::crown::configure(project, id, next) {
                Ok(p) => {
                    *project = p;
                    self.crown_error = None;
                }
                Err(error) => {
                    self.reject_edit(&error);
                    self.crown_error = Some((owner.id.clone(), error));
                }
            }
        }
        if let Some((id, error)) = &self.crown_error
            && *id == owner.id
        {
            let r = ui.colored_label(appearance::RED, format!("Crown not changed: {error}"));
            self.remember("crown.error", &r);
            ui.small("If height is fixed, shorten the cabinet to leave room for crown, or choose automatic height above.");
        }
    }
}
