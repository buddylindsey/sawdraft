//! Compact controls for measured sinks and the externally supplied countertop's appearance.
use super::*;
impl DesignerApp {
    pub(super) fn sink_layout_controls(
        &mut self,
        ui: &mut egui::Ui,
        c: &mut Cabinet,
        prefix: &str,
    ) {
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("Sinks ({})", c.sinks.len()));
            if self.button(ui, &format!("{prefix}.add"), "+ Add sink") {
                let template = c.sinks.last().cloned().unwrap_or_else(|| {
                    let mut sink = default_sink(c.width);
                    if self
                        .session
                        .project()
                        .rooms
                        .iter()
                        .find(|r| r.id == self.room_id)
                        .is_some_and(|r| r.name.to_lowercase().contains("kitchen"))
                    {
                        sink.faucet_style = FaucetStyle::Gooseneck;
                    }
                    sink
                });
                crate::planning::add_sink(c, template);
                self.clear_input_drafts();
            }
            if !c.sinks.is_empty() && self.button(ui, &format!("{prefix}.even"), "Space evenly") {
                crate::planning::distribute_sinks(c);
                self.clear_input_drafts();
            }
        });
        ui.small("Centers divide the width evenly; no cabinet partitions are added.");
        if !crate::planning::evenly_spaced_sinks(c) {
            ui.small("Custom positions retained. Widening alone may not fix spacing; use Space evenly or edit each center.");
        }
        let mut remove = None;
        let count = c.sinks.len();
        for (i, sink) in c.sinks.iter_mut().enumerate() {
            let key = format!("{prefix}.{i}");
            let header = self
                .editor_disclosure(
                    ui,
                    format!("Sink {} · center {}", i + 1, self.dimension(sink.center_x)),
                    (&sink.id, prefix),
                    count == 1,
                )
                .show(ui, |ui| self.sink_controls(ui, sink, &key));
            self.remember(format!("{key}.details"), &header.header_response);
            if self.button(
                ui,
                &format!("{key}.remove"),
                &format!("Remove sink {}", i + 1),
            ) {
                remove = Some(sink.id.clone());
            }
        }
        if let Some(id) = remove {
            crate::planning::remove_sink(c, &id);
            self.clear_input_drafts();
        }
    }

    pub(super) fn sink_controls(&mut self, ui: &mut egui::Ui, sink: &mut Sink, prefix: &str) {
        let before = sink.clone();
        ui.add_enabled_ui(!self.transition_input_pending(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (shape, label, key) in [
                    (
                        SinkShape::Rectangular,
                        "Rectangular / square",
                        "rectangular",
                    ),
                    (SinkShape::Round, "Round", "round"),
                ] {
                    let r = ui.selectable_value(&mut sink.shape, shape, label);
                    self.remember(format!("{prefix}.shape.{key}"), &r);
                }
            });
        });
        if sink.shape != before.shape {
            sink.bowl_width = None;
            sink.bowl_front_back = None;
            sink.bowl_depth = None;
            sink.support = None;
            sink.apron = None;
        }
        if sink.shape != before.shape && sink.shape == SinkShape::Round {
            sink.width = sink.width.min(sink.depth);
            sink.depth = sink.width;
        }
        self.length(
            ui,
            &format!("{prefix}.width"),
            if sink.shape == SinkShape::Round {
                "Diameter"
            } else {
                "Sink width"
            },
            &mut sink.width,
        );
        if sink.shape == SinkShape::Round {
            sink.depth = sink.width;
        } else {
            self.length(
                ui,
                &format!("{prefix}.depth"),
                "Front to back",
                &mut sink.depth,
            );
        }
        ui.horizontal(|ui| {
            ui.label("Faucets");
            for count in [1, 2] {
                let r = ui.selectable_value(&mut sink.faucet_count, count, format!("{count}"));
                self.remember(format!("{prefix}.faucets.{count}"), &r);
            }
        });
        let response = egui::ComboBox::from_id_salt(format!("{prefix}.faucet_style"))
            .selected_text(if sink.faucet_style == FaucetStyle::Gooseneck {
                "Tall-neck kitchen faucet"
            } else {
                "Compact faucet"
            })
            .show_ui(ui, |ui| {
                for (style, label, key) in [
                    (FaucetStyle::Gooseneck, "Tall-neck kitchen", "gooseneck"),
                    (FaucetStyle::Compact, "Compact", "compact"),
                ] {
                    let r = ui.selectable_value(&mut sink.faucet_style, style, label);
                    self.remember(format!("{prefix}.faucet.{key}"), &r);
                }
            });
        self.remember(format!("{prefix}.faucet"), &response.response);
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().min(220.), 80.),
            Sense::hover(),
        );
        let fit = ((rect.width() - 20.) / sink.width.inches().max(1.) as f32)
            .min(60. / sink.depth.inches().max(1.) as f32);
        let outline = Rect::from_center_size(
            rect.center(),
            Vec2::new(
                sink.width.inches() as f32 * fit,
                sink.depth.inches() as f32 * fit,
            ),
        );
        let painter = ui.painter_at(rect);
        if sink.shape == SinkShape::Round {
            painter.circle(
                outline.center(),
                outline.width() / 2.,
                appearance::GLASS,
                Stroke::new(1.8, appearance::INK),
            );
        } else {
            painter.rect_filled(outline, 3., appearance::GLASS);
            painter.rect_stroke(
                outline,
                3.,
                Stroke::new(1.8, appearance::INK),
                egui::StrokeKind::Inside,
            );
        }
        for i in 0..sink.faucet_count {
            let x = outline.left()
                + outline.width() * (i as f32 + 1.) / (sink.faucet_count as f32 + 1.);
            painter.circle_filled(Pos2::new(x, outline.top() - 5.), 2.5, appearance::INK);
        }
        ui.small("Top view · faucet symbols are illustrative.");
        let details = self
            .editor_disclosure(ui, "Placement & sizing", "Placement & sizing", false)
            .show(ui, |ui| {
                self.length(
                    ui,
                    &format!("{prefix}.center_x"),
                    "Center from cabinet left",
                    &mut sink.center_x,
                );
                self.length(
                    ui,
                    &format!("{prefix}.center_y"),
                    "Center from rear",
                    &mut sink.center_y,
                );
                self.optional_length(
                    ui,
                    &format!("{prefix}.minimum"),
                    "Minimum cabinet width",
                    &mut sink.minimum_cabinet,
                );
                self.optional_length(
                    ui,
                    &format!("{prefix}.bowl_width"),
                    "Bowl width",
                    &mut sink.bowl_width,
                );
                self.optional_length(
                    ui,
                    &format!("{prefix}.bowl_depth"),
                    "Bowl front to back",
                    &mut sink.bowl_front_back,
                );
            });
        self.remember(format!("{prefix}.placement"), &details.header_response);
    }
    pub(super) fn countertop_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        if !self.show_countertop_options {
            return;
        }
        let mut open = true;
        egui::Window::new("Countertop look").open(&mut open).default_width(360.).resizable(false).show(ctx,|ui| {
            let Some(run)=project.rooms.iter_mut().flat_map(|r|&mut r.runs).find(|r|r.id==self.run_id)else{return;};
            let r=ui.checkbox(&mut run.countertop_visible,"Show countertop");self.remember("countertop.visible",&r);
            self.length(ui,"countertop.thickness","Thickness",&mut run.external_top_thickness);
            ui.horizontal(|ui|{ui.label("Color");let r=ui.color_edit_button_srgb(&mut run.countertop_color);self.remember("countertop.color",&r);});
            ui.label("For the room preview. Countertop materials and fabrication are handled separately.");
            ui.small("Existing cabinet heights stay fixed; the preview rests on their actual tops. New base sizes use this wall or island's height reference minus this thickness.");
            if self.button(ui,"countertop.close","Done"){self.show_countertop_options=false;}
        });
        self.show_countertop_options &= open;
    }
}
