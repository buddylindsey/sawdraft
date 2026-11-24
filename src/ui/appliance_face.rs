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
        let inner = rect.shrink((rect.width() * 0.045).clamp(2., 7.));
        let dark = Color32::from_rgb(48, 56, 55);
        let line = Stroke::new(1.3, appearance::BORDER);
        match opening.kind {
            ApplianceKind::Range => {
                let oven = Rect::from_min_max(
                    Pos2::new(inner.left(), rect.top() + rect.height() * 0.33),
                    Pos2::new(inner.right(), rect.bottom() - rect.height() * 0.12),
                );
                painter.rect_filled(oven, 3., dark);
                painter.rect_stroke(
                    oven.shrink(4.),
                    2.,
                    Stroke::new(1., Color32::from_gray(100)),
                    egui::StrokeKind::Inside,
                );
                for i in 0..4 {
                    painter.circle_filled(
                        Pos2::new(
                            inner.left() + inner.width() * (i as f32 + 0.5) / 4.,
                            rect.top() + rect.height() * 0.14,
                        ),
                        (rect.width() * 0.035).clamp(1., 4.),
                        dark,
                    );
                }
                handle(painter, rect, rect.top() + rect.height() * 0.27);
            }
            ApplianceKind::Refrigerator => {
                let freezer = rect.top() + rect.height() * 0.72;
                painter.line_segment(
                    [
                        Pos2::new(rect.left(), freezer),
                        Pos2::new(rect.right(), freezer),
                    ],
                    line,
                );
                painter.line_segment(
                    [
                        Pos2::new(rect.center().x, rect.top()),
                        Pos2::new(rect.center().x, freezer),
                    ],
                    line,
                );
                for side in [-1., 1.] {
                    let x = rect.center().x + side * (rect.width() * 0.06).max(3.);
                    let y = rect.top() + rect.height() * 0.38;
                    painter.line_segment(
                        [Pos2::new(x, y), Pos2::new(x, y + rect.height() * 0.16)],
                        Stroke::new(2.5, dark),
                    );
                }
                handle(painter, rect, freezer + rect.height() * 0.08);
            }
            ApplianceKind::Dishwasher => {
                painter.rect_filled(
                    Rect::from_min_max(
                        inner.left_top(),
                        Pos2::new(inner.right(), inner.top() + (rect.height() * 0.065).max(3.)),
                    ),
                    1.,
                    dark,
                );
                handle(painter, rect, rect.top() + rect.height() * 0.17);
            }
            ApplianceKind::IceMachine => {
                painter.rect_filled(
                    Rect::from_min_max(
                        inner.left_top(),
                        Pos2::new(inner.right(), rect.top() + rect.height() * 0.18),
                    ),
                    2.,
                    dark,
                );
                for i in 0..4 {
                    let y = rect.bottom() - rect.height() * 0.08 - i as f32 * 3.;
                    painter.line_segment(
                        [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
                        Stroke::new(1., appearance::BORDER),
                    );
                }
                handle(painter, rect, rect.top() + rect.height() * 0.28);
            }
            ApplianceKind::Other => {
                let label = opening.name.to_lowercase();
                if label.contains("fridge")
                    || label.contains("refrigerator")
                    || label.contains("beverage")
                {
                    let glass = inner.shrink2(Vec2::new(rect.width() * 0.08, rect.height() * 0.09));
                    painter.rect_filled(glass, 2., Color32::from_rgb(64, 80, 77));
                    for i in 1..4 {
                        let y = glass.top() + glass.height() * i as f32 / 4.;
                        painter.line_segment(
                            [Pos2::new(glass.left(), y), Pos2::new(glass.right(), y)],
                            Stroke::new(1., Color32::from_gray(120)),
                        );
                    }
                    handle(painter, rect, rect.top() + rect.height() * 0.15);
                } else {
                    handle(painter, rect, rect.top() + rect.height() * 0.12);
                }
            }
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
    let mut job = egui::text::LayoutJob::simple(
        opening.name.clone(),
        appearance::bold(painter.ctx(), if rect.width() < 90. { 10. } else { 14. }),
        appearance::INK,
        (rect.width() - 8.).max(10.),
    );
    job.wrap.max_rows = 2;
    job.wrap.overflow_character = Some('…');
    let label = painter.layout_job(job);
    let pos = rect.center() - label.size() / 2.;
    painter.rect_filled(
        Rect::from_min_size(pos, label.size()).expand2(Vec2::new(3., 2.)),
        2.,
        appearance::CONTROL,
    );
    painter.galley(pos, label, appearance::INK);
}
fn handle(painter: &egui::Painter, rect: Rect, y: f32) {
    let half = (rect.width() * 0.26).clamp(3., 22.);
    painter.line_segment(
        [
            Pos2::new(rect.center().x - half, y),
            Pos2::new(rect.center().x + half, y),
        ],
        Stroke::new(2.5, appearance::INK),
    );
}
