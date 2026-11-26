//! Schematic appliance finishes contained by the accepted opening envelope.
use super::*;
pub(super) fn paint(
    painter: &egui::Painter,
    rect: Rect,
    opening: &ApplianceOpening,
    selected: bool,
) {
    if opening.reserved_space {
        painter.rect_filled(rect, 2., appearance::PAPER);
        painter.rect_stroke(
            rect,
            2.,
            Stroke::new(
                if selected {
                    appearance::SELECTED_STROKE
                } else {
                    1.
                },
                if selected {
                    appearance::GREEN
                } else {
                    appearance::BORDER
                },
            ),
            egui::StrokeKind::Inside,
        );
    } else {
        for step in 0..12 {
            let shade = 226 + (8. - (step as f32 - 5.).abs()).max(0.) as u8;
            let band = Rect::from_min_max(
                Pos2::new(rect.left() + rect.width() * step as f32 / 12., rect.top()),
                Pos2::new(
                    rect.left() + rect.width() * (step + 1) as f32 / 12.,
                    rect.bottom(),
                ),
            );
            painter.rect_filled(band, 0., Color32::from_rgb(shade, shade + 1, shade));
        }
        painter.rect_stroke(
            rect,
            1.,
            Stroke::new(
                if selected {
                    appearance::SELECTED_STROKE
                } else {
                    appearance::DRAWING_STROKE
                },
                if selected {
                    appearance::GREEN
                } else {
                    appearance::INK
                },
            ),
            egui::StrokeKind::Inside,
        );
    }
}
pub(super) fn label(
    painter: &egui::Painter,
    rect: Rect,
    opening: &ApplianceOpening,
    selected: bool,
) {
    if selected {
        painter.rect_stroke(
            rect,
            1.,
            Stroke::new(appearance::SELECTED_STROKE, appearance::GREEN),
            egui::StrokeKind::Inside,
        );
    }
    let mut job = egui::text::LayoutJob::simple(
        opening.name.clone(),
        appearance::bold(painter.ctx(), if rect.width() < 90. { 10. } else { 14. }),
        appearance::INK,
        (rect.width() - 8.).max(10.),
    );
    // At small elevation scales, avoid splitting an appliance name into fragments.
    job.wrap.max_rows = if rect.width() < 90. { 1 } else { 2 };
    job.wrap.overflow_character = Some('…');
    let label = painter.layout_job(job);
    let pos = if opening.kind == ApplianceKind::Cooktop {
        Pos2::new(
            rect.center().x - label.size().x / 2.,
            rect.top() - label.size().y - 4.,
        )
    } else {
        rect.center() - label.size() / 2.
    };
    painter.rect_filled(
        Rect::from_min_size(pos, label.size()).expand2(Vec2::new(3., 2.)),
        2.,
        appearance::CONTROL,
    );
    painter.galley(pos, label, appearance::INK);
}
