//! Illustrative visual cues. Product identity and measured specifications remain textual.
use super::*;
use crate::project_work::ProcurementRow;

pub(super) fn row_tile(p: &Project, row: &ProcurementRow) -> usize {
    match &row.basis {
        SupplyBasis::Hardware { hardware_id, .. } => {
            match p.hardware_item(hardware_id).map(|h| h.kind) {
                Some(HardwareKind::Hinge) => 2,
                Some(HardwareKind::Slide) => 3,
                Some(HardwareKind::Pull | HardwareKind::Knob) => 4,
                Some(HardwareKind::ShelfPin) => 6,
                Some(HardwareKind::GlassInsert) => 7,
                _ => 5,
            }
        }
        SupplyBasis::Sheet { material_id, .. }
        | SupplyBasis::Board { material_id, .. }
        | SupplyBasis::BulkBoardFeet { material_id, .. } => {
            let name = p
                .material(material_id)
                .map(|m| m.name.to_lowercase())
                .unwrap_or_default();
            if name.contains("walnut") {
                8
            } else if name.contains("mdf") {
                11
            } else if name.contains("poplar") {
                10
            } else if name.contains("birch") || name.contains("ply") {
                9
            } else if matches!(row.basis, SupplyBasis::Sheet { .. }) {
                0
            } else {
                1
            }
        }
    }
}
pub(super) fn paint(
    painter: &egui::Painter,
    rect: Rect,
    texture: &egui::TextureHandle,
    tile: usize,
) {
    let x = (tile % 4) as f32 / 4.;
    let y = (tile / 4) as f32 / 3.;
    painter.image(
        texture.id(),
        rect,
        Rect::from_min_max(Pos2::new(x, y), Pos2::new(x + 0.25, y + 1. / 3.)),
        Color32::WHITE,
    );
}
pub(super) fn printer(painter: &egui::Painter, button: Rect) {
    let rect = Rect::from_min_size(
        button.left_center() + Vec2::new(12., -7.),
        Vec2::new(18., 13.),
    );
    let stroke = Stroke::new(1.8, Color32::WHITE);
    painter.rect_stroke(rect, 2., stroke, egui::StrokeKind::Inside);
    for paper in [
        Rect::from_min_max(rect.min + Vec2::new(4., -5.), rect.min + Vec2::new(14., 3.)),
        Rect::from_min_max(rect.min + Vec2::new(4., 8.), rect.min + Vec2::new(14., 18.)),
    ] {
        painter.rect_filled(paper, 0., appearance::GREEN);
        painter.rect_stroke(paper, 0., stroke, egui::StrokeKind::Inside);
    }
}
impl DesignerApp {
    pub(super) fn shopping_art(&mut self, ui: &mut egui::Ui, tile: usize, size: Vec2, key: &str) {
        if self.shopping_texture.is_none() {
            let image =
                image::load_from_memory(include_bytes!("../../assets/shopping/supplies-atlas.png"))
                    .expect("bundled shopping artwork")
                    .to_rgba8();
            self.shopping_texture = Some(ui.ctx().load_texture(
                "shopping-supplies",
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            ));
        }
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        paint(
            ui.painter(),
            rect,
            self.shopping_texture.as_ref().unwrap(),
            tile,
        );
        self.remember(key, &response);
        response
            .on_hover_text("Illustration only · use the item name and specification when buying.");
    }
}
