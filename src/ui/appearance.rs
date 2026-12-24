//! Shared native appearance. See docs/VISUAL_STYLE.md before changing or extending the UI.
//! Measurements and cabinet geometry remain authoritative.
use super::*;

pub(super) const GREEN: Color32 = Color32::from_rgb(32, 103, 49);
pub(super) const INK: Color32 = Color32::from_rgb(25, 29, 26);
pub(super) const PAPER: Color32 = Color32::from_rgb(253, 252, 249);
pub(super) const CONTROL: Color32 = Color32::from_rgb(255, 254, 251);
pub(super) const BORDER: Color32 = Color32::from_rgb(150, 158, 148);
pub(super) const GLASS: Color32 = Color32::from_rgb(219, 234, 231);
pub(super) const WINDOW_FRAME: Color32 = Color32::from_rgb(247, 245, 236);
pub(super) const DRAWING_STROKE: f32 = 1.8;
pub(super) const SELECTED_STROKE: f32 = 4.5;
pub(super) const RED: Color32 = Color32::from_rgb(178, 45, 34);
pub(super) const SAGE: Color32 = Color32::from_rgb(231, 236, 216);
pub(super) const ROW: Color32 = Color32::from_rgb(245, 241, 233);
pub(super) const AMBER: Color32 = Color32::from_rgb(255, 244, 219);
pub(super) const AMBER_INK: Color32 = Color32::from_rgb(126, 77, 22);
pub(super) fn bold(ctx: &egui::Context, size: f32) -> egui::FontId {
    let family = egui::FontFamily::Name("cabinet-bold".into());
    // egui activates newly supplied fonts on the following frame.
    if ctx.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        egui::FontId::new(size, family)
    } else {
        egui::FontId::proportional(size)
    }
}
pub(super) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "cabinet-regular".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/Interface-Regular.ttf"))
            .into(),
    );
    fonts.font_data.insert(
        "cabinet-bold".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/Interface-Bold.ttf")).into(),
    );
    let regular = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    regular.insert(0, "cabinet-regular".into());
    let mut bold = regular.clone();
    bold.insert(0, "cabinet-bold".into());
    fonts
        .families
        .insert(egui::FontFamily::Name("cabinet-bold".into()), bold);
    ctx.set_fonts(fonts);
}
pub(super) fn apply(ctx: &egui::Context, design: bool) {
    let mut v = egui::Visuals::light();
    v.panel_fill = PAPER;
    v.window_fill = CONTROL;
    // Let selected controls use the white selection foreground; ordinary text uses INK below.
    v.override_text_color = None;
    v.selection.bg_fill = GREEN;
    v.selection.stroke = Stroke::new(1., Color32::WHITE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.4, INK);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1., Color32::from_rgb(194, 196, 187));
    for (state, fill) in [
        (&mut v.widgets.inactive, CONTROL),
        (&mut v.widgets.hovered, Color32::from_rgb(239, 245, 234)),
        (&mut v.widgets.active, Color32::from_rgb(219, 235, 214)),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.2, BORDER);
        state.fg_stroke = Stroke::new(1.5, INK);
        state.corner_radius = egui::CornerRadius::same(6);
    }
    v.text_edit_bg_color = Some(Color32::WHITE);
    v.hyperlink_color = GREEN;
    ctx.set_visuals(v);
    let heading = bold(ctx, if design { 26. } else { 18. });
    let button = bold(ctx, if design { 16. } else { 14. });
    ctx.style_mut(|style| {
        control_spacing(&mut style.spacing, design);
        style.text_styles.insert(egui::TextStyle::Heading, heading);
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(if design { 16. } else { 14. }),
        );
        style.text_styles.insert(egui::TextStyle::Button, button);
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(if design { 13. } else { 12. }),
        );
    });
}

/// Shared density for large Design controls and compact menus/forms.
pub(super) fn control_spacing(spacing: &mut egui::style::Spacing, design: bool) {
    spacing.item_spacing = Vec2::new(10., if design { 10. } else { 8. });
    spacing.button_padding =
        Vec2::new(if design { 14. } else { 10. }, if design { 9. } else { 6. });
    spacing.interact_size = Vec2::new(40., if design { 36. } else { 18. });
}

/// Safe illustrative wood color, independent of names and production readiness.
pub(super) const WOOD: Color32 = Color32::from_rgb(118, 84, 59);
fn wood_color(value: &PlywoodAppearance) -> Option<Color32> {
    let hex = value.color.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some(Color32::from_rgb(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}
pub(super) fn material_wood(project: &Project, id: &str) -> Color32 {
    project
        .material(id)
        .and_then(|m| m.appearance.as_ref())
        .and_then(wood_color)
        .unwrap_or(WOOD)
}
pub(super) fn role_wood(
    project: &Project,
    cabinet: &Cabinet,
    role: crate::construction::MaterialRole,
) -> Color32 {
    let Some(effective) = project.construction(cabinet) else {
        return WOOD;
    };
    effective
        .material(role)
        .and_then(|m| m.appearance.as_ref())
        .and_then(wood_color)
        .or_else(|| {
            effective
                .family_id(role)
                .and_then(|id| project.plywood_families.iter().find(|f| f.id == id))
                .and_then(|f| f.appearance.as_ref())
                .and_then(wood_color)
        })
        .unwrap_or(WOOD)
}
