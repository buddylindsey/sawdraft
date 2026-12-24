use super::*;
use crate::construction::MaterialRole;

impl DesignerApp {
    pub(super) fn drawer_rail_editor(
        &mut self,
        ui: &mut egui::Ui,
        front: &mut Front,
        profile: &ConstructionProfile,
        visible_height: Length,
    ) {
        let key = format!("front.{}.rail_width", front.id);
        let effective = front.horizontal_rail_width(profile, visible_height);
        ui.label("Top & bottom rails");
        let response = egui::ComboBox::from_id_salt(&key)
            .width(200.)
            .height(300.)
            .selected_text(if front.drawer_rail_width.is_none() {
                format!("Auto · {}", self.dimension(effective))
            } else {
                self.dimension(effective)
            })
            .show_ui(ui, |ui| {
                let r = ui.selectable_value(&mut front.drawer_rail_width, None, "Automatic");
                self.remember(format!("{key}.auto"), &r);
                for width in [
                    Length::inch(3, 2),
                    Length::inch(7, 4),
                    Length::whole(2),
                    Length::inch(9, 4),
                    Length::inch(5, 2),
                ] {
                    if width < profile.front_frame_width {
                        let r = ui.selectable_value(
                            &mut front.drawer_rail_width,
                            Some(width),
                            self.dimension(width),
                        );
                        self.remember(format!("{key}.{}", width), &r);
                    }
                }
                let r = ui.selectable_value(
                    &mut front.drawer_rail_width,
                    Some(profile.front_frame_width),
                    format!("Full width · {}", self.dimension(profile.front_frame_width)),
                );
                self.remember(format!("{key}.full"), &r);
            });
        self.remember(&key, &response.response);
        ui.small(format!(
            "Vertical stiles stay {} wide.",
            self.dimension(profile.front_frame_width)
        ));
        if profile.drawer_rail_default == DrawerRailDefault::FullWidth
            && front.drawer_rail_width.is_none()
        {
            ui.small("Auto preserves this saved cabinet's full-width rails. Choose a narrower size above to change them.");
        }
    }

    pub(super) fn drawer_properties(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        let Some((_, _, cabinet)) = project.cabinet(self.cabinet_id.as_deref().unwrap_or(""))
        else {
            return false;
        };
        let Some(front) = cabinet
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .find(|f| f.id == self.selected && f.kind == FrontKind::Drawer)
        else {
            return false;
        };
        let hardware = project.hardware.clone();
        let cabinet_id = cabinet.id.clone();
        let parent_id = cabinet_id.clone();
        let front_id = front.id.clone();
        let front_index = cabinet
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .position(|f| f.id == front_id)
            .unwrap_or(0)
            + 1;
        let cabinet_name = cabinet.name.clone();
        let construction = project.construction(cabinet);
        let profile = construction.map(|v| v.profile().clone());
        let drawer_materials = construction.map(|v| {
            (
                v.material_id(MaterialRole::Drawer).to_owned(),
                v.material_id(MaterialRole::DrawerBottom).to_owned(),
            )
        });
        let side_t = construction
            .and_then(|v| v.material(MaterialRole::Drawer))
            .map_or(Length::ZERO, |m| m.thickness);
        let bottom_t = construction
            .and_then(|v| v.material(MaterialRole::DrawerBottom))
            .map_or(Length::ZERO, |m| m.thickness);
        let selected_slide = front.slide_id.clone();
        let selected_pull = front.pull_id.clone();
        let opening = self
            .session
            .design()
            .openings
            .iter()
            .find(|o| o.cabinet_id == cabinet_id && o.front_id == front_id)
            .cloned();
        let parts: Vec<Part> = self
            .session
            .design()
            .parts
            .iter()
            .filter(|p| p.cabinet_id == cabinet_id && p.id.contains(&front_id))
            .cloned()
            .collect();
        let product_id = selected_slide
            .as_deref()
            .map(str::to_owned)
            .or_else(|| {
                project
                    .effective_hardware_id(cabinet, HardwareKind::Slide)
                    .map(str::to_owned)
            })
            .filter(|id| !id.is_empty());
        let slide_product = product_id
            .as_deref()
            .and_then(|id| project.hardware_item(id))
            .cloned();
        let pull_product_id = selected_pull
            .as_deref()
            .map(str::to_owned)
            .or_else(|| {
                project
                    .effective_hardware_id(cabinet, HardwareKind::Pull)
                    .map(str::to_owned)
            })
            .filter(|id| !id.is_empty());
        let pull_product = pull_product_id
            .as_deref()
            .and_then(|id| project.hardware_item(id))
            .cloned();
        let drawer_total = cabinet
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .filter(|f| f.kind == FrontKind::Drawer)
            .count();
        let mut visible_label = format!("{} · drawer {}", cabinet_name, front_index);
        if let Some(o) = &opening {
            visible_label.push_str(&format!(
                " · {} × {}",
                self.dimension(o.front_width),
                self.dimension(o.front_height)
            ));
        }

        ui.heading("Selected drawer");
        ui.strong(&visible_label);
        ui.collapsing("Exact dimensions / technical details", |ui| {
            ui.label(format!("Front ID: {front_id}"));
            if let Some(o) = &opening {
                ui.label(format!(
                    "Exact front {} × {}; opening {} × {}",
                    o.front_width, o.front_height, o.width, o.height
                ));
                for (label, value) in [
                    ("Exact box width", o.drawer_outside_width),
                    ("Exact inside width", o.drawer_inside_width),
                    ("Exact box height", o.drawer_box_height),
                ] {
                    ui.label(format!(
                        "{label}: {}",
                        value
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "Not calculated".into())
                    ));
                }
            }
        });
        ui.small("This selected front and its rectangular box are one drawer assembly.");
        if profile
            .as_ref()
            .is_some_and(|p| p.recipe == ConstructionRecipe::Diy2026)
        {
            ui.colored_label(appearance::AMBER_INK,"Pull-bolt attachment: prototype pending physical test. The fitted spacer and unresolved bolts are included in Plans and Shopping.");
        }
        ui.separator();
        if let Some(o) = &opening {
            ui.strong("Calculated dimensions");
            ui.label(format!(
                "Visible front: {} W × {} H",
                self.dimension(o.front_width),
                self.dimension(o.front_height)
            ));
            ui.label(format!(
                "Clear opening: {} W × {} H",
                self.dimension(o.width),
                self.dimension(o.height)
            ));
            if let (Some(profile), Some(slide), Some(ow), Some(iw), Some(box_h)) = (
                profile.as_ref(),
                slide_product.as_ref().and_then(|h| h.slide.as_ref()),
                o.drawer_outside_width,
                o.drawer_inside_width,
                o.drawer_box_height,
            ) {
                let depth = front.drawer_depth.unwrap_or(slide.drawer_length);
                ui.label(format!(
                    "Assembled box outside: {} W × {} H × {} D",
                    self.dimension(ow),
                    self.dimension(box_h),
                    self.dimension(depth)
                ));
                ui.label(format!(
                    "Usable interior (derived): {} W × {} H × {} D",
                    self.dimension(iw),
                    self.dimension(box_h - profile.drawer_bottom_recess - bottom_t),
                    self.dimension(depth - side_t * 2)
                ));
                ui.collapsing("How the box size is calculated",|ui|{
                ui.small(format!("Width rule: opening {} − slide deduction {} = inside {}; add 2 × actual side thickness {} = outside {}. Bottom recess {} comes from construction profile; bottom thickness {} comes from selected material.",
                    self.dimension(o.width), self.dimension(slide.inside_width_deduction), self.dimension(iw), self.dimension(side_t), self.dimension(ow), self.dimension(profile.drawer_bottom_recess), self.dimension(bottom_t)));
                ui.small(format!("Profile {} · rev {} · {}. Dimensions use selected material thickness and current opening.",
                    profile.name, profile.revision, if profile.verified { "verified profile" } else { "provisional profile" }));
                });
            } else {
                ui.colored_label(Color32::from_rgb(172,94,19), "Box dimensions unavailable: select a slide with dimensional rules and a construction profile.");
            }
        }
        ui.separator();
        ui.strong("Controlling inputs");
        if let Some(cab) = project.cabinet_mut(&cabinet_id)
            && let Some(front) = cab
                .sections
                .iter_mut()
                .flat_map(|s| &mut s.fronts)
                .find(|f| f.id == front_id)
        {
            let previous = front.height;
            self.optional_length(
                ui,
                "drawer.front_height",
                "Lock visible front height",
                &mut front.height,
            );
            if previous != front.height && front.height.is_some() {
                front.opening_height = None;
                self.buffers.remove("drawer.opening_height");
            }
            let previous = front.opening_height;
            self.optional_length(
                ui,
                "drawer.opening_height",
                "Lock clear opening height",
                &mut front.opening_height,
            );
            if previous != front.opening_height && front.opening_height.is_some() {
                front.height = None;
                self.buffers.remove("drawer.front_height");
            }
            if front.height.is_some() && front.opening_height.is_some() {
                ui.colored_label(Color32::RED, "Choose one height control. Front height and clear opening height cannot both be locked.");
            }
            ui.small("Blank height follows the section layout. Explicit front height and explicit clear opening height are mutually exclusive.");
            if let (Some(profile), Some(opening)) = (profile.as_ref(), opening.as_ref()) {
                self.drawer_rail_editor(ui, front, profile, opening.front_height);
            }
            self.optional_length(
                ui,
                "drawer.box_height",
                "Box height override",
                &mut front.drawer_height,
            );
            self.optional_length(
                ui,
                "drawer.depth",
                "Box depth override",
                &mut front.drawer_depth,
            );
            self.optional_hardware(
                ui,
                "drawer.slide",
                "Slide product override",
                &mut front.slide_id,
                &hardware,
                HardwareKind::Slide,
                true,
            );
            self.optional_hardware(
                ui,
                "drawer.pull",
                "Front pull override",
                &mut front.pull_id,
                &hardware,
                HardwareKind::Pull,
                true,
            );
        }
        if let (Some(profile), Some((side, bottom))) = (profile.as_ref(), drawer_materials.as_ref())
        {
            ui.small(format!("Box sides and ends use {}; bottom uses {}. Groove depth {} and bottom recess {} are profile-driven. Supported machining is restricted to the embedded verified slide template; custom slide dimensions may remain provisional.",
                side, bottom, profile.drawer_groove_depth, profile.drawer_bottom_recess));
        }
        ui.horizontal_wrapped(|ui| {
            if self.button(ui, "drawer.equalize", "Equalize drawer fronts")
                && let Some(cab) = project.cabinet_mut(&cabinet_id)
                && let Some(section) = cab
                    .sections
                    .iter_mut()
                    .find(|s| s.fronts.iter().any(|f| f.id == front_id))
            {
                for f in section
                    .fronts
                    .iter_mut()
                    .filter(|f| f.kind == FrontKind::Drawer)
                {
                    f.height = None;
                    f.opening_height = None;
                }
            }
            if self.button(ui, "drawer.back", "Back to cabinet") {
                self.select(parent_id.clone());
            }
        });
        ui.strong("Selected drawer hardware");
        if let Some(h) = slide_product.as_ref() {
            ui.label(format!(
                "Slide: {} · {} · length {} · quantity 1 pair/set · package quantity {}{}",
                h.name,
                h.sku,
                h.slide
                    .as_ref()
                    .map(|s| self.dimension(s.drawer_length))
                    .unwrap_or_else(|| "rules unavailable".into()),
                h.package_quantity,
                h.price_cents
                    .map(|c| format!(
                        " · {} / {}",
                        shopping_view::money(&project.currency, c),
                        shopping_view::hardware_price_unit(h)
                    ))
                    .unwrap_or_default()
            ));
            ui.small(format!(
                "Slide clearances: top {}, bottom {}, width deduction {}.",
                h.slide
                    .as_ref()
                    .map(|s| self.dimension(s.top_clearance))
                    .unwrap_or_default(),
                h.slide
                    .as_ref()
                    .map(|s| self.dimension(s.bottom_clearance))
                    .unwrap_or_default(),
                h.slide
                    .as_ref()
                    .map(|s| if s.mount == SlideMount::SideMount {
                        format!(
                            "{} from outside box",
                            self.dimension(s.outside_width_deduction.unwrap_or(Length::ZERO))
                        )
                    } else {
                        format!(
                            "{} from inside box",
                            self.dimension(s.inside_width_deduction)
                        )
                    })
                    .unwrap_or_default()
            ));
        } else {
            ui.label("Slide: no dimensional product resolved.");
        }
        if let Some(h) = pull_product.as_ref() {
            ui.label(format!(
                "Front hardware: {} · package quantity {}{}",
                h.name,
                h.package_quantity,
                h.price_cents
                    .map(|c| format!(
                        " · {} / {}",
                        shopping_view::money(&project.currency, c),
                        shopping_view::hardware_price_unit(h)
                    ))
                    .unwrap_or_default()
            ));
        } else {
            ui.label("Front pull: no product resolved.");
        }
        ui.small(format!("Drawer hardware quantity is one selected runner pair/set per drawer ({} drawers in cabinet). Costs shown are entered catalog costs; wood allocation is not available here.", drawer_total));
        ui.separator();
        ui.strong("Generated parts for this drawer");
        if parts.iter().any(|p| !p.ready) {
            ui.colored_label(Color32::from_rgb(172,94,19),"PROVISIONAL: affected drawer parts are excluded from ready cutting. Review construction/hardware issues.");
        }
        if parts.is_empty() {
            ui.label("No box/front parts are currently generated for this drawer. Resolve the slide and construction profile inputs.");
        }
        for part in parts {
            ui.push_id(&part.id, |ui| {
                ui.label(format!(
                    "{} · raw {} × {} × {} · finished {} × {} × {}",
                    part.name,
                    self.dimension(part.width),
                    self.dimension(part.length),
                    self.dimension(part.thickness),
                    self.dimension(part.finished_width),
                    self.dimension(part.finished_length),
                    self.dimension(part.thickness)
                ));
                if self.button(
                    ui,
                    &format!("drawer.part.{}", part.id),
                    &format!("Inspect {}", part.name),
                ) {
                    self.open_detail(part.id.clone());
                }
            });
        }
        if opening.is_none() {
            ui.small("Opening has not been calculated yet; calculated sizes refresh after the project update.");
        }
        true
    }
}
