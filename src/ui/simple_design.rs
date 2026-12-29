//! The everyday homeowner workflow. Domain changes still use the project operations.
use super::*;
use crate::layout;

pub(super) struct WallDraft {
    kind: ObstacleKind,
    name: String,
    offset: Length,
    width: Length,
    height: Length,
    sill: Length,
}
impl DesignerApp {
    pub(super) fn simple_run_toolbar(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Room");
            let rooms = project.rooms.clone();
            let room_name = rooms
                .iter()
                .find(|r| r.id == self.room_id)
                .map(|r| r.name.as_str())
                .unwrap_or("Choose room");
            let r = ui
                .scope(|ui| {
                    ui.set_max_width(if ui.ctx().content_rect().width() < 1200. {
                        140.
                    } else {
                        165.
                    });
                    // Reset cached popup bounds/scroll when the collection changes;
                    // otherwise egui can keep clipping to the previous shorter list.
                    egui::ComboBox::from_id_salt(("design_room", rooms.len()))
                        // Keep the creation footer outside the bounded room list.
                        .height(360.)
                        .truncate()
                        .width(if ui.ctx().content_rect().width() < 1200. {
                            140.
                        } else {
                            165.
                        })
                        .selected_text(room_name)
                        .show_ui(ui, |ui| {
                            let room_list = egui::ScrollArea::vertical()
                                .id_salt("design_room_list")
                                .max_height(240.)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for room in &rooms {
                                        let r = ui.selectable_label(
                                            room.id == self.room_id,
                                            format!(
                                                "{} · {}",
                                                room.name,
                                                navigation::room_areas(room)
                                            ),
                                        );
                                        self.remember(format!("room.{}", room.id), &r);
                                        if r.clicked() && !self.transition_input_pending() {
                                            self.select(room.id.clone());
                                            self.workspace = Workspace::Elevation;
                                            self.show_details = Some(false);
                                            ui.close();
                                        }
                                    }
                                });
                            self.widget_rects
                                .insert("design.rooms.viewport".into(), room_list.inner_rect);
                            if self.clean_elevation_preview() {
                                return;
                            }
                            ui.separator();
                            if self.button(ui, "space.add_room", "+ New room") {
                                self.queue_ui_action(UiActionKind::AddRoom);
                                ui.close();
                            }
                        })
                })
                .inner;
            self.remember("design.room", &r.response);
            r.response.on_hover_text(room_name);
            if let Some(room) = rooms.iter().find(|r| r.id == self.room_id) {
                let run_name = room
                    .runs
                    .iter()
                    .find(|r| r.id == self.run_id)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| "No walls yet".into());
                ui.label(
                    if room
                        .runs
                        .iter()
                        .any(|r| r.id == self.run_id && r.kind == RunKind::Island)
                    {
                        "Island"
                    } else {
                        "Wall"
                    },
                );
                let r = ui
                    .scope(|ui| {
                        ui.set_max_width(if ui.ctx().content_rect().width() < 1200. {
                            185.
                        } else {
                            225.
                        });
                        egui::ComboBox::from_id_salt(("design_run", &room.id, room.runs.len()))
                            .height(440.)
                            .truncate()
                            .width(if ui.ctx().content_rect().width() < 1200. {
                                185.
                            } else {
                                225.
                            })
                            .selected_text(&run_name)
                            .show_ui(ui, |ui| {
                                ui.label(format!(
                                    "In {} · {}",
                                    room.name,
                                    navigation::room_areas(room)
                                ));
                                ui.separator();
                                let areas = egui::ScrollArea::vertical()
                                    .id_salt("design_area_list")
                                    .max_height(240.)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        for run in &room.runs {
                                            let r = ui.selectable_label(
                                                run.id == self.run_id,
                                                format!(
                                                    "{} · {}",
                                                    navigation::area_kind(run.kind),
                                                    run.name
                                                ),
                                            );
                                            self.remember(format!("run.{}", run.id), &r);
                                            if r.clicked() && !self.transition_input_pending() {
                                                self.select(run.id.clone());
                                                self.workspace = Workspace::Elevation;
                                                self.show_details = Some(false);
                                                ui.close();
                                            }
                                        }
                                    });
                                self.widget_rects
                                    .insert("design.runs.viewport".into(), areas.inner_rect);
                                if self.clean_elevation_preview() {
                                    return;
                                }
                                ui.separator();
                                if self.button(ui, "space.add_run", "+ Add wall") {
                                    self.queue_ui_action(UiActionKind::AddRun {
                                        room_id: room.id.clone(),
                                        kind: RunKind::Wall,
                                    });
                                    ui.close();
                                }
                                if self.button(ui, "space.add_island", "+ Add island") {
                                    self.queue_ui_action(UiActionKind::AddRun {
                                        room_id: room.id.clone(),
                                        kind: RunKind::Island,
                                    });
                                    ui.close();
                                }
                            })
                    })
                    .inner;
                self.remember("design.run", &r.response);
                r.response.on_hover_text(&run_name);
            }
            if self.clean_elevation_preview() {
                return;
            }
            if self.button(ui, "space.add_wall_direct", "+ Wall") {
                self.queue_ui_action(UiActionKind::AddRun {
                    room_id: self.room_id.clone(),
                    kind: RunKind::Wall,
                });
            }
            let add = ui.menu_button("", |ui| {
                if self.button(ui, "space.add_island_direct", "Add island") {
                    self.queue_ui_action(UiActionKind::AddRun {
                        room_id: self.room_id.clone(),
                        kind: RunKind::Island,
                    });
                    ui.close();
                }
            });
            let center = add.response.rect.center();
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    center + Vec2::new(-4., -2.),
                    center + Vec2::new(4., -2.),
                    center + Vec2::new(0., 3.),
                ],
                appearance::INK,
                Stroke::NONE,
            ));
            self.remember("space.add_options", &add.response);
            if self.button(ui, "setup.room", "Room settings") {
                self.select(self.room_id.clone());
                self.show_details = Some(true);
            }
            if self.button(ui, "finish.review.open", "Review exposed surfaces") {
                self.open_finish_review();
            }
        });
        if self.clean_elevation_preview() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if let Some((room, run)) = layout::run(project, &self.run_id) {
                if run.kind != RunKind::Island {
                    self.face = 0;
                    self.island_view = None;
                }
                let inherited = room.ceiling;
                let run_id = run.id.clone();
                let settings_label = if run.kind == RunKind::Island {
                    "Island settings"
                } else {
                    "Wall settings"
                };
                let mut length = run.length;
                let mut ceiling = run.effective_ceiling(inherited);
                self.length(
                    ui,
                    "design.run_length",
                    if run.kind == RunKind::Island {
                        "Island length"
                    } else {
                        "Wall length"
                    },
                    &mut length,
                );
                if ceiling.inches() % 12. == 0. {
                    self.buffers
                        .entry("design.ceiling".into())
                        .or_insert_with(|| format!("{:.0} ft", ceiling.inches() / 12.));
                }
                self.length(ui, "design.ceiling", "Ceiling height", &mut ceiling);
                if let Some(run) = project
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .find(|r| r.id == run_id)
                {
                    run.length = length;
                    if ceiling != run.effective_ceiling(inherited) {
                        run.ceiling_override = Some(ceiling);
                    }
                }
                if self.button(ui, "design.add", "+ Add cabinet") {
                    self.begin_add(project);
                }
                let add = ui.menu_button(
                    egui::RichText::new("+ Add opening")
                        .font(appearance::bold(ui.ctx(), 16.))
                        .color(appearance::GREEN),
                    |ui| {
                        for (key, label, kind) in [
                            ("door", "Room door", ObstacleKind::Door),
                            (
                                "pass_through",
                                "Pass-through doorway",
                                ObstacleKind::PassThrough,
                            ),
                            ("window", "Window", ObstacleKind::Window),
                        ] {
                            if self.button(ui, &format!("opening.add.{key}"), label) {
                                self.start_wall_opening(kind);
                                ui.close();
                            }
                        }
                        ui.separator();
                        if self.button(ui, "opening.add.appliance", "Appliance…") {
                            self.begin_appliance(project, ApplianceKind::Dishwasher);
                            ui.close();
                        }
                        let misc = ui.menu_button("Misc elements", |ui| {
                            for kind in ApplianceKind::MISC {
                                if self.button(ui, &format!("opening.add.{kind:?}"), kind.label()) {
                                    self.begin_appliance(project, kind);
                                    ui.close();
                                }
                            }
                        });
                        self.remember("opening.misc", &misc.response);
                        if self.button(ui, "opening.add.reserved", "Reserved empty space") {
                            self.begin_reserved_space(project);
                            ui.close();
                        }
                    },
                );
                self.remember("opening.menu", &add.response);
                let more = ui.menu_button(settings_label, |ui| {
                    if self.button(ui, "design.countertop", "Countertop look…") {
                        self.show_countertop_options = true;
                        ui.close();
                    }
                    if self.button(ui, "space.run_details", "Name & fitting") {
                        self.select(self.run_id.clone());
                        self.show_details = Some(true);
                        ui.close();
                    }
                    if self.button(ui, "space.room_details", "Room name & dimensions") {
                        self.select(self.room_id.clone());
                        self.show_details = Some(true);
                        ui.close();
                    }
                    let r = ui.checkbox(&mut self.snap_enabled, "Snap to edges");
                    self.remember("layout.snap", &r);
                    let mut details = self.show_details.unwrap_or(false);
                    let r = ui.checkbox(&mut details, "Show editor");
                    self.remember("panels.details", &r);
                    if r.changed() && !self.transition_input_pending() {
                        self.show_details = Some(details);
                    }
                });
                self.remember("space.menu", &more.response);
            }
        });
    }

    fn compact_cabinet_plywood(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        ui.push_id("cabinet_plywood", |ui| {
            appearance::control_spacing(ui.spacing_mut(), false);
            self.cabinet_plywood(ui, project);
            self.cabinet_finish(ui, project);
        });
    }

    pub(super) fn simple_inspector(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.multi.ids.len() <= 1 {
            self.cabinet_plywood_notice(ui, project);
        }
        self.widget_rects
            .insert("details.viewport".into(), input_fields::scroll_viewport(ui));
        if self.multi.ids.len() > 1 {
            self.multiple_inspector(ui, project);
            return;
        }
        if self.full_height_inspector(ui, project) || self.bookcase_inspector(ui, project) {
            self.compact_cabinet_plywood(ui, project);
            return;
        }
        if self.wall_inspector(ui, project) || self.simple_appliance_inspector(ui, project) {
            return;
        }
        if self.cabinet_id.is_none() {
            if !self.simple_space_settings(ui, project) {
                self.properties(ui, project);
            }
            return;
        }
        let id = self.cabinet_id.clone().unwrap();
        if self.selected != id {
            // Component editing is intentional, reached from Drawer sizes or detailed inspection.
            if self.button(ui, "details.parent", "← Whole cabinet") {
                self.select(id.clone());
            }
            self.drawer_properties(ui, project);
            self.compact_cabinet_plywood(ui, project);
            return;
        }
        let Some((_, run, cabinet)) = project.cabinet(&id) else {
            return;
        };
        let auto_height_available = cabinet.kind == CabinetKind::Upper
            && run.auto_upper_height
            && cabinet.above_appliance.is_none();
        let automatic = auto_height_available && !cabinet.height_locked;
        let linked = cabinet.above_appliance.is_some();
        let linked_opening_top = cabinet.above_appliance.as_ref().and_then(|link| {
            run.appliance_openings
                .iter()
                .find(|o| o.id == link.opening_id)
                .map(|o| o.mount_height + o.height)
        });
        let mut cabinet = cabinet.clone();
        let original_width = cabinet.width;
        let original_depth = cabinet.depth;
        let mut restore_auto_height = false;
        let square_stack = cabinet.stack_group.as_ref().is_some_and(|group| {
            project
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.cabinets)
                .any(|c| c.square_top_doors && c.stack_group.as_ref() == Some(group))
        });
        let name = ui.add(
            egui::TextEdit::singleline(&mut cabinet.name)
                .font(appearance::bold(
                    ui.ctx(),
                    if ui.ctx().content_rect().width() < 1200. {
                        20.
                    } else {
                        24.
                    },
                ))
                .desired_width(ui.available_width())
                .margin(egui::Margin::symmetric(8, 7)),
        );
        self.remember("cabinet.name", &name);
        name.on_hover_text("Cabinet name · click to rename");
        ui.add_space(8.);
        let narrow = ui.ctx().content_rect().width() < 1200.;
        ui.horizontal_top(|ui| {
            let preview_width = if narrow { 55. } else { 90. };
            ui.allocate_ui_with_layout(
                Vec2::new(preview_width, if narrow { 120. } else { 145. }),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.cabinet_preview(ui, project, &id, if narrow { 120. } else { 145. }),
            );
            ui.vertical(|ui| {
                self.length(ui, "cabinet.width", "Width", &mut cabinet.width);
                if linked {
                    let link = cabinet.above_appliance.as_mut().unwrap();
                    let mut automatic = link.auto_height && !cabinet.height_locked;
                    let r = ui.checkbox(&mut automatic, "Fit height to top alignment");
                    self.remember("fridge.auto_height", &r);
                    if r.changed() {
                        link.auto_height = automatic;
                        cabinet.height_locked = !automatic;
                    }
                    let before = cabinet.height;
                    self.length(ui, "cabinet.height", "Height", &mut cabinet.height);
                    if cabinet.height != before {
                        link.auto_height = false;
                        cabinet.height_locked = true;
                    }
                } else if automatic || cabinet.square_top_doors {
                    ui.horizontal(|ui| {
                        ui.label("Height");
                        ui.strong(self.dimension(cabinet.height));
                    });
                    if !cabinet.square_top_doors
                        && self.button(ui, "cabinet.manual_height", "Edit this cabinet's height")
                    {
                        cabinet.height_locked = true;
                    }
                } else if !linked {
                    self.length(ui, "cabinet.height", "Height", &mut cabinet.height);
                    if auto_height_available
                        && cabinet.height_locked
                        && self.button(ui, "cabinet.auto_height", "Use automatic height")
                    {
                        cabinet.height_locked = false;
                        restore_auto_height = true;
                    }
                } else {
                    ui.label(format!(
                        "Height {} · follows appliance",
                        self.dimension(cabinet.height)
                    ));
                }
                self.length(ui, "cabinet.depth", "Depth", &mut cabinet.depth);
                if let Some(profile) = project.profile(&cabinet)
                    && let Some((_, divider)) =
                        crate::planning::lower_open_compartment(&cabinet, profile.frame_width)
                {
                    cabinet.sections[0].shelves[divider].depth =
                        cabinet.sections[0].shelves[divider].depth + cabinet.depth - original_depth;
                }
                if cabinet.kind == CabinetKind::Upper {
                    let before = cabinet.mount_height;
                    let mut requested_mount = before;
                    self.length(ui, "cabinet.mount", "Above floor", &mut requested_mount);
                    // A linked mount is derived from the clear opening plus its gap.
                    // Write that input so preparation does not erase the user's edit.
                    if requested_mount != before {
                        if let (Some(top), Some(link)) =
                            (linked_opening_top, cabinet.above_appliance.as_mut())
                        {
                            link.gap_above_opening = requested_mount - top;
                        } else {
                            cabinet.mount_height = requested_mount;
                        }
                    }
                }
            });
        });
        ui.add_space(10.);
        self.lower_open_compartment_controls(ui, project, &mut cabinet, "cabinet.open_compartment");
        if let Some(link) = &mut cabinet.above_appliance {
            self.length(
                ui,
                "fridge.gap",
                "Extra gap above clear appliance opening",
                &mut link.gap_above_opening,
            );
            ui.small("The opening already includes required appliance clearances. Add only the extra visible space you want here.");
        }
        let top_height_action = self.top_height_controls(ui, project, &id);
        if cabinet.sections.len() == 1
            && !matches!(cabinet.kind, CabinetKind::Sink | CabinetKind::Upper)
        {
            let fronts = &cabinet.sections[0].fronts;
            let current = if fronts.len() == 3 && fronts.iter().all(|f| f.kind == FrontKind::Drawer)
            {
                0
            } else if fronts.len() == 2
                && fronts[0].kind == FrontKind::Drawer
                && fronts[1].kind == FrontKind::DoorPair
            {
                1
            } else if fronts.len() == 1 && fronts[0].kind == FrontKind::DoorPair {
                2
            } else if fronts.len() == 2 && fronts.iter().all(|f| f.kind == FrontKind::Drawer) {
                3
            } else if fronts.len() == 1 && fronts[0].kind == FrontKind::Drawer {
                4
            } else {
                5
            };
            ui.strong("Replace cabinet layout");
            let mut choice = current;
            let response = egui::ComboBox::from_id_salt("cabinet.fronts")
                .width(ui.available_width())
                .height(280.)
                .selected_text(
                    [
                        "3 drawers",
                        "Drawer above doors",
                        "Doors only",
                        "2 drawers",
                        "1 drawer / trash pullout",
                        "Custom doors & drawers",
                    ][current],
                )
                .show_ui(ui, |ui| {
                    for (index, label) in [
                        "3 drawers",
                        "Drawer above doors",
                        "Doors",
                        "2 drawers",
                        "1 drawer / trash pullout",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let r = ui
                            .add_enabled_ui(!self.transition_input_pending(), |ui| {
                                ui.selectable_value(&mut choice, index, *label)
                            })
                            .inner;
                        self.remember(format!("cabinet.fronts.{index}"), &r);
                    }
                });
            self.remember("cabinet.fronts", &response.response);
            ui.small(
                "Keeps width, height, depth and position. Choose different drawers or doors above.",
            );
            if choice != current && !self.transition_input_pending() {
                crate::planning::BASE_FRONT_LAYOUTS[choice].apply(&mut cabinet);
            }
        }
        if square_stack {
            ui.small("Width edits apply to both boxes in this upper stack.");
        }
        if cabinet.kind == CabinetKind::Upper {
            if cabinet.sections.len() == 1 && cabinet.sections[0].fronts.len() == 1 {
                let front = &mut cabinet.sections[0].fronts[0];
                ui.horizontal(|ui| {
                    ui.label("Doors");
                    for (kind, label, key) in [
                        (FrontKind::Door, "1", "one"),
                        (FrontKind::DoorPair, "2", "two"),
                    ] {
                        let r = ui.selectable_value(&mut front.kind, kind, label);
                        self.remember(format!("cabinet.doors.{key}"), &r);
                    }
                });
            }
            if cabinet.square_top_doors {
                ui.small("Small top cabinet · the lower box fills the remaining upper height.");
                if self
                    .session
                    .design()
                    .issues
                    .iter()
                    .any(|i| i.entity_id == id && i.field == "hinges_per_door")
                {
                    ui.colored_label(Color32::from_rgb(149,83,34),"Choose a hinge profile approved for these top doors before cutting these fronts.");
                }
            }
            let mut glass = cabinet
                .sections
                .iter()
                .flat_map(|s| &s.fronts)
                .any(|f| f.infill == DoorInfill::Glass);
            let response = ui.checkbox(&mut glass, "Glass door fronts");
            self.remember("cabinet.glass", &response);
            if response.changed() {
                for front in cabinet
                    .sections
                    .iter_mut()
                    .flat_map(|s| &mut s.fronts)
                    .filter(|f| matches!(f.kind, FrontKind::Door | FrontKind::DoorPair))
                {
                    front.infill = if glass {
                        DoorInfill::Glass
                    } else {
                        DoorInfill::Wood
                    };
                }
            }
        }
        let mut sink_size_notes = None;
        if cabinet.kind == CabinetKind::Sink || !cabinet.sinks.is_empty() {
            for front in cabinet
                .sections
                .iter_mut()
                .filter_map(|s| s.fronts.first_mut())
                .filter(|f| f.kind == FrontKind::FalseFront)
            {
                let height = front
                    .height
                    .map(|h| self.dimension(h))
                    .unwrap_or_else(|| "custom / automatic".into());
                ui.label(format!("Top false drawer front · {height}"));
                if (front.height != Some(l("6")) || front.opening_height.is_some())
                    && self.button(
                        ui,
                        &format!("cabinet.sink_front.{}.standard", front.id),
                        "Use standard 6-inch front",
                    )
                {
                    front.height = Some(l("6"));
                    front.opening_height = None;
                }
            }
            let before = project.cabinet(&id).unwrap().2;
            crate::planning::sync_sink_positions(&mut cabinet, before);
            self.sink_layout_controls(ui, &mut cabinet, "cabinet.sink");
            sink_size_notes = self.sink_size_preview(ui, project, &mut cabinet);
            let suggested = crate::planning::sink_cabinet_width(project, &cabinet);
            if suggested > cabinet.width {
                ui.small(format!(
                    "Planning width: {}. Check the sink manufacturer's minimum cabinet.",
                    self.dimension(suggested)
                ));
            }
        }
        if let Some(target) = project.cabinet_mut(&id) {
            *target = cabinet.clone();
        }
        if restore_auto_height {
            if let Err(error) = crate::upper_layout::resize_uppers(project, &self.run_id) {
                self.status = error;
            }
            cabinet = project.cabinet(&id).unwrap().2.clone();
        }
        if square_stack && cabinet.width != original_width {
            match crate::planning::set_stack_width(project, &id, cabinet.width) {
                Ok(next) => {
                    *project = next;
                    cabinet = project.cabinet(&id).unwrap().2.clone();
                }
                Err(error) => self.status = error,
            }
        }
        if cabinet
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .any(|f| f.kind == FrontKind::Drawer)
        {
            let profile = project.profile(&cabinet).cloned();
            let drawers = self
                .editor_disclosure(ui, "Drawer sizes & style", "Drawer sizes & style", false)
                .show(ui, |ui| {
                    for (index, front) in cabinet
                        .sections
                        .iter_mut()
                        .flat_map(|s| &mut s.fronts)
                        .enumerate()
                        .filter(|(_, f)| f.kind == FrontKind::Drawer)
                    {
                        ui.strong(format!("Drawer {}", index + 1));
                        self.optional_length(
                            ui,
                            &format!("front.{}.height", front.id),
                            "Front height (auto)",
                            &mut front.height,
                        );
                        if let Some(profile) = &profile
                            && let Some(opening) = self
                                .session
                                .design()
                                .openings
                                .iter()
                                .find(|o| o.front_id == front.id)
                        {
                            self.drawer_rail_editor(ui, front, profile, opening.front_height);
                        }
                        self.optional_length(
                            ui,
                            &format!("front.{}.box_height", front.id),
                            "Box height (auto)",
                            &mut front.drawer_height,
                        );
                        self.optional_length(
                            ui,
                            &format!("front.{}.depth", front.id),
                            "Box depth (auto)",
                            &mut front.drawer_depth,
                        );
                        if self.button(
                            ui,
                            &format!("cabinet.drawer.{}", front.id),
                            "More drawer details",
                        ) {
                            self.select(front.id.clone());
                        }
                    }
                });
            self.remember_disclosure("cabinet.drawer_sizes", &drawers);
        }
        if let Some(target) = project.cabinet_mut(&id) {
            *target = cabinet.clone();
        }
        if let Some((height, scope)) = top_height_action {
            match crate::upper_layout::set_top_box_height(project, &id, height, scope) {
                Ok(next) => {
                    *project = next;
                    self.resolve_input_error("upper.top_height");
                }
                Err(error) => {
                    self.reject_edit(&error);
                    self.field_errors.insert("upper.top_height".into(), error);
                }
            }
        }
        self.compact_cabinet_plywood(ui, project);
        self.crown_editor(ui, project, &id);
        if self.detail_return.is_none()
            && self.button(ui, "cabinet.inspect", "View all sides & parts")
        {
            self.open_detail(id.clone());
        }
        let position = self
            .editor_disclosure(ui, "Position", "Position", false)
            .show(ui, |ui| {
                let island = project
                    .cabinet(&id)
                    .is_some_and(|(_, r, _)| r.kind == RunKind::Island);
                if let Some(c) = project.cabinet_mut(&id) {
                    if c.above_appliance.is_none() {
                        self.length(ui, "cabinet.offset", "From wall start", &mut c.offset);
                    } else {
                        ui.label("Position follows the appliance below.");
                    }
                    self.cabinet_fitting(ui, c, island);
                }
                self.alignment_controls(ui, project);
                self.operating_clearance_editor(ui, project);
            });
        self.remember_disclosure("cabinet.more", &position);
        let profiles = project.profiles.clone();
        let hardware = project.hardware.clone();
        let profile = project
            .cabinet(&id)
            .and_then(|(_, _, c)| project.profile(c))
            .cloned();
        let mut upgrade = false;
        let mut shelf_request = None;
        if let Some(c) = project.cabinet_mut(&id) {
            upgrade = self.cabinet_construction(ui, c, &profiles, &hardware, profile);
            shelf_request = self.cabinet_arrangement(ui, c, &hardware);
        }
        if let Some(section) = shelf_request {
            match crate::planning::add_shelf(project, &id, &section) {
                Ok(next) => {
                    *project = next;
                    self.shelf_add_error = None;
                }
                Err(error) => {
                    self.status = error.clone();
                    self.shelf_add_error = Some((section, error));
                }
            }
        }
        if upgrade {
            match crate::construction::adopt(project, &id) {
                Ok(next) => self.proposal(next, true),
                Err(error) => self.status = error,
            }
        }
        let materials = project.materials.clone();
        if let Some(c) = project.cabinet_mut(&id) {
            self.sink_installation_settings(ui, c, &materials);
        }
        self.base_properties(ui, project, &id);
        if cabinet.kind == CabinetKind::Base
            || (cabinet.kind == CabinetKind::Upper
                && cabinet.stack_group.is_none()
                && cabinet.above_appliance.is_none())
        {
            let additions = self
                .editor_disclosure(
                    ui,
                    "Add above this cabinet",
                    "Add above this cabinet",
                    false,
                )
                .show(ui, |ui| {
                    if cabinet.kind == CabinetKind::Base
                        && self.button(ui, "bookcase.add_above", "Add bookcase above")
                    {
                        match crate::bookcase::add(
                            project,
                            &self.run_id,
                            cabinet.row,
                            cabinet.offset,
                            cabinet.width,
                            Some(&id),
                        ) {
                            Ok((next, root_id)) => {
                                *project = next;
                                self.cabinet_id = Some(root_id.clone());
                                self.select(root_id);
                                self.show_details = Some(true);
                                self.status = "Bookcase added above the selected base.".into();
                                return;
                            }
                            Err(error) => self.status = error,
                        }
                    }
                    if cabinet.kind == CabinetKind::Base
                        && self.button(ui, "appliance.add_cooktop", "Add cooktop above cabinet")
                    {
                        self.begin_appliance(project, ApplianceKind::Cooktop);
                    }
                    if cabinet.kind == CabinetKind::Upper
                        && cabinet.stack_group.is_none()
                        && cabinet.above_appliance.is_none()
                        && self.button(ui, "cabinet.stack", "Add small top cabinet")
                    {
                        match crate::planning::stack_upper(project, &id, DoorInfill::Wood) {
                            Ok(next) => {
                                *project = next;
                                self.clear_input_drafts();
                            }
                            Err(error) => self.status = error,
                        }
                    }
                });
            self.remember_disclosure("cabinet.add_above", &additions);
        }
        if let Some(notes) = sink_size_notes {
            self.proposal(project.clone(), true);
            if let Some(preview) = &mut self.pending {
                preview.annotate(notes);
            }
        }
    }

    pub(super) fn simple_cabinet_actions(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.multi.ids.len() > 1 {
            self.multiple_actions(ui);
            return;
        }
        if let Some((_, run, opening)) = layout::appliance(project, &self.selected)
            && !opening.reserved_space
        {
            let id = opening.id.clone();
            let run_id = run.id.clone();
            let linked = run.cabinets.iter().any(|c| {
                c.above_appliance
                    .as_ref()
                    .is_some_and(|l| l.opening_id == id)
            });
            if linked {
                ui.small("Duplicate copies the appliance only. Its upper stays with the original.");
            }
            ui.horizontal(|ui| {
                if self.button(ui, "layout.opening.duplicate", "Duplicate") {
                    self.multi.action =
                        Some(multi_selection::Action::DuplicateAppliance(id.clone()));
                }
                if !linked && self.button(ui, "layout.opening.delete", "Delete") {
                    for run in project.rooms.iter_mut().flat_map(|r| &mut r.runs) {
                        run.appliance_openings.retain(|o| o.id != id);
                    }
                    self.select(run_id);
                    self.show_details = Some(false);
                }
            });
            return;
        }
        let Some(id) = self.cabinet_id.clone() else {
            return;
        };
        let mut duplicate = false;
        let mut delete = false;
        ui.horizontal(|ui| {
            duplicate = self.button(ui, "cabinet.duplicate", "Duplicate");
            delete = self.button(ui, "cabinet.delete", "Delete");
        });
        if duplicate {
            self.simple_duplicate(project, &id);
        }
        if delete {
            self.remove_selected_cabinet(project);
        }
    }

    pub(super) fn remove_selected_cabinet(&mut self, project: &mut Project) {
        if self.transition_input_pending() {
            return;
        }
        let Some(id) = self.cabinet_id.clone() else {
            return;
        };
        match layout::delete_cabinet(project, &id) {
            Ok(next) => {
                *project = next;
                self.cabinet_id = None;
                self.selected = self.run_id.clone();
                self.show_details = Some(false);
                self.status =
                    "Cabinet deleted. Click the empty space to add something else.".into();
            }
            Err(error) => self.status = error,
        }
        self.clear_input_drafts();
        self.drag_start = None;
    }

    fn simple_duplicate(&mut self, project: &mut Project, id: &str) {
        if crate::full_height::group(project, id).is_some() {
            match crate::full_height::duplicate(project, id) {
                Ok((next, root)) => {
                    *project = next;
                    self.select(root);
                    self.status = "Full-height unit duplicated.".into();
                }
                Err(error) => self.status = error,
            }
            return;
        }
        if crate::bookcase::group(project, id).is_some() {
            match crate::bookcase::duplicate(project, id) {
                Ok((next, root_id)) => {
                    *project = next;
                    self.cabinet_id = Some(root_id.clone());
                    self.select(root_id);
                    self.status = "Bookcase duplicated.".into();
                }
                Err(error) => self.status = error,
            }
            return;
        }
        self.multi.action = Some(multi_selection::Action::Duplicate(vec![id.to_owned()]));
    }

    pub(super) fn start_wall_opening(&mut self, kind: ObstacleKind) {
        self.clear_input_drafts();
        self.wall_dialog = Some(WallDraft {
            kind,
            name: kind.label().into(),
            offset: self.selected_gap.as_ref().map_or(Length::ZERO, |g| g.start),
            width: l(if kind.is_floor_opening() { "36" } else { "48" }),
            height: l(if kind.is_floor_opening() { "80" } else { "36" }),
            sill: l(if kind.is_floor_opening() { "0" } else { "42" }),
        });
    }

    pub(super) fn wall_opening_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        let Some(mut draft) = self.wall_dialog.take() else {
            return;
        };
        let mut close = false;
        egui::Window::new(format!("Add {}", draft.kind.label().to_lowercase()))
            .collapsible(false)
            .resizable(false)
            .default_width(350.)
            .show(ctx, |ui| {
                let r = ui.text_edit_singleline(&mut draft.name);
                self.remember("wall.name", &r);
                self.length(
                    ui,
                    "wall.offset",
                    "From wall / island start",
                    &mut draft.offset,
                );
                self.length(ui, "wall.width", "Width", &mut draft.width);
                self.length(ui, "wall.height", "Height", &mut draft.height);
                if draft.kind == ObstacleKind::Window {
                    self.length(ui, "wall.sill", "Above floor", &mut draft.sill);
                }
                ui.add_space(8.);
                if self.button(ui, "wall.add", "Add opening") {
                    match layout::add_wall_opening(
                        project,
                        &self.run_id,
                        self.face,
                        draft.kind,
                        &draft.name,
                        draft.offset,
                        draft.width,
                        draft.height,
                        draft.sill,
                    ) {
                        Ok(next) => {
                            let id = next
                                .rooms
                                .iter()
                                .flat_map(|r| &r.obstacles)
                                .find(|o| {
                                    !project
                                        .rooms
                                        .iter()
                                        .flat_map(|r| &r.obstacles)
                                        .any(|old| old.id == o.id)
                                })
                                .map(|o| o.id.clone());
                            *project = next;
                            if let Some(id) = id {
                                self.selected = id;
                                self.cabinet_id = None;
                                self.show_details = Some(true);
                            }
                            close = true;
                            self.status = "Wall opening added.".into();
                        }
                        Err(error) => {
                            self.status = error;
                        }
                    }
                }
                if !self.status.is_empty() {
                    ui.small(&self.status);
                }
                close |= self.button(ui, "wall.cancel", "Cancel");
            });
        close |= ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if !close {
            self.wall_dialog = Some(draft);
        }
    }

    pub(super) fn add_refrigerator_upper(&mut self, project: &mut Project, opening_id: &str) {
        match layout::add_fridge_upper(project, opening_id) {
            Ok(next) => {
                let (room, run, cabinet) = next
                    .rooms
                    .iter()
                    .find_map(|room| {
                        room.runs.iter().find_map(|run| {
                            run.cabinets
                                .iter()
                                .find(|c| {
                                    c.above_appliance
                                        .as_ref()
                                        .is_some_and(|link| link.opening_id == opening_id)
                                })
                                .map(|cabinet| (room, run, cabinet))
                        })
                    })
                    .expect("added linked appliance upper");
                self.room_id = room.id.clone();
                self.run_id = run.id.clone();
                self.face = cabinet.row;
                self.selected = cabinet.id.clone();
                self.cabinet_id = Some(cabinet.id.clone());
                self.layout_band_upper = true;
                self.selected_gap = None;
                self.part_view = false;
                self.show_details = Some(true);
                self.drag_start = None;
                self.width_dialog = None;
                self.clear_input_drafts();
                *project = next;
                self.status =
                    "Cabinet added above appliance. Edit its width or depth in Details.".into();
            }
            Err(error) => self.status = error,
        }
    }

    fn simple_appliance_inspector(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        let Some((run_id, opening)) = project.rooms.iter().flat_map(|r| &r.runs).find_map(|run| {
            run.appliance_openings
                .iter()
                .find(|o| o.id == self.selected && !o.reserved_space)
                .map(|o| (run.id.clone(), o.clone()))
        }) else {
            return false;
        };
        ui.heading(&opening.name);
        let id = opening.id.clone();
        if let Some(item) = project
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .find(|r| r.id == run_id)
            .and_then(|r| r.appliance_openings.iter_mut().find(|o| o.id == id))
        {
            let r = ui.text_edit_singleline(&mut item.name);
            self.remember("layout.opening.name", &r);
            self.length(
                ui,
                "layout.opening.width",
                if item.kind.is_misc_element() {
                    "Width"
                } else {
                    "Opening width"
                },
                &mut item.width,
            );
            self.length(ui, "layout.opening.height", "Height", &mut item.height);
            self.length(ui, "layout.opening.depth", "Depth", &mut item.depth);
            self.length(
                ui,
                "layout.opening.bottom",
                "Bottom above floor",
                &mut item.mount_height,
            );
            self.length(
                ui,
                "layout.opening.offset",
                "From wall / island start",
                &mut item.offset,
            );
        }
        let linked = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.cabinets)
            .find(|c| {
                c.above_appliance
                    .as_ref()
                    .is_some_and(|link| link.opening_id == id)
            })
            .map(|c| (c.id.clone(), c.name.clone()));
        if opening.kind == ApplianceKind::Range
            && self.button(ui, "appliance.add_hood", "Add hood above range")
        {
            self.begin_appliance(project, ApplianceKind::RangeHood);
        }
        if opening.supports_linked_upper() {
            if let Some((cabinet_id, name)) = &linked {
                if self.button(
                    ui,
                    "layout.opening.inspect_fridge_upper",
                    &format!("Edit {name}"),
                ) {
                    self.select(cabinet_id.clone());
                }
            } else if self.button(
                ui,
                "layout.opening.add_fridge_upper",
                &format!("Add cabinet above {}", opening.kind.label().to_lowercase()),
            ) {
                self.add_refrigerator_upper(project, &id);
            }
        }
        if opening.kind.is_misc_element() {
            ui.small("Visual planning only. Reserves this space; no cabinet parts or purchase quantities are added.");
            if opening.kind == ApplianceKind::Fireplace {
                ui.small("Confirm heat, venting and combustible clearances with the fireplace manufacturer before building nearby. Include required space in these dimensions.");
            }
            return true;
        }
        let materials = project.materials.clone();
        let advanced = self
            .editor_disclosure(
                ui,
                "Appliance details & clearances",
                "Appliance details & clearances",
                false,
            )
            .show(ui, |ui| {
                if let Some(item) = project
                    .rooms
                    .iter_mut()
                    .flat_map(|r| &mut r.runs)
                    .flat_map(|r| &mut r.appliance_openings)
                    .find(|o| o.id == id)
                {
                    self.appliance_installation_fields(ui, item, &materials);
                }
            });
        self.remember_disclosure("opening.advanced", &advanced);
        true
    }

    fn wall_inspector(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        let Some((_, run)) = layout::run(project, &self.run_id) else {
            return false;
        };
        let Some(obstacle) = project
            .rooms
            .iter()
            .flat_map(|r| &r.obstacles)
            .find(|o| o.id == self.selected)
            .cloned()
        else {
            return false;
        };
        if !obstacle.kind.is_wall_opening() {
            ui.heading(&obstacle.name);
            ui.small(format!("Site record · {:?}", obstacle.kind));
            if let Some(face) = crate::placement::obstacle_owner(project, &obstacle) {
                let name = layout::run(project, &face.run_id)
                    .map(|(_, r)| r.name.as_str())
                    .unwrap_or("Unknown wall");
                ui.label(format!("On {name}"));
            } else {
                ui.colored_label(
                    appearance::AMBER_INK,
                    "No wall assigned. Assign this record to the wall selected above.",
                );
                if self.button(ui, "site.assign", "Assign to this wall") {
                    match layout::assign_site_record(project, &self.run_id, self.face, &obstacle.id)
                    {
                        Ok(next) => {
                            *project = next;
                            self.clear_input_drafts();
                        }
                        Err(error) => self.reject_edit(&error),
                    }
                }
            }
            ui.label(format!(
                "{} wide × {} deep × {} high",
                self.dimension(obstacle.width),
                self.dimension(obstacle.depth),
                self.dimension(obstacle.height)
            ));
            ui.label(format!(
                "Bottom {} · clearance {}",
                self.dimension(obstacle.z),
                self.dimension(obstacle.clearance)
            ));
            ui.small("Assignment preserves the saved site measurements.");
            return true;
        }
        let Some(zone) = crate::placement::raw_obstacle_in_run(project, run, self.face, &obstacle)
            .or_else(|| {
                obstacle
                    .wall_face
                    .is_none()
                    .then(|| {
                        let mut body = obstacle.clone();
                        body.clearance = Length::ZERO;
                        crate::placement::project_obstacle_in_run(project, run, self.face, &body)
                    })
                    .flatten()
            })
        else {
            return false;
        };
        ui.heading(obstacle.kind.label());
        if obstacle.wall_face.is_some() {
            ui.small(format!("On {}", run.name));
        }
        if obstacle.wall_face.is_none() {
            ui.colored_label(
                appearance::AMBER_INK,
                "No wall assigned. Choose the wall this opening belongs to.",
            );
            if self.button(ui, "wall.assign", "Assign to this wall") {
                match layout::assign_wall_opening(project, &self.run_id, self.face, &obstacle.id) {
                    Ok(next) => {
                        *project = next;
                        self.clear_input_drafts();
                    }
                    Err(error) => self.reject_edit(&error),
                }
            }
        }
        let mut name = obstacle.name.clone();
        let response = ui.text_edit_singleline(&mut name);
        self.remember("wall.name", &response);
        let mut offset = zone.x;
        let mut width = zone.width;
        let mut height = obstacle.height;
        let mut sill = obstacle.z;
        self.length(ui, "wall.offset", "From wall / island start", &mut offset);
        self.length(ui, "wall.width", "Width", &mut width);
        self.length(ui, "wall.height", "Height", &mut height);
        if obstacle.kind == ObstacleKind::Window {
            self.length(ui, "wall.sill", "Above floor", &mut sill);
        }
        if (offset, width, height, sill) != (zone.x, zone.width, obstacle.height, obstacle.z) {
            match layout::edit_wall_opening(
                project,
                &self.run_id,
                self.face,
                &obstacle.id,
                offset,
                width,
                height,
                sill,
            ) {
                Ok(next) => *project = next,
                Err(error) => self.reject_edit(&error),
            }
        }
        if name != obstacle.name
            && let Some(o) = project
                .rooms
                .iter_mut()
                .flat_map(|r| &mut r.obstacles)
                .find(|o| o.id == obstacle.id)
        {
            o.name = name;
        }
        ui.add_space(16.);
        if self.button(ui, "wall.delete", "Delete opening") {
            match layout::delete_wall_opening(project, &obstacle.id) {
                Ok(next) => {
                    *project = next;
                    self.selected = self.run_id.clone();
                    self.show_details = Some(false);
                }
                Err(error) => self.status = error,
            }
        }
        true
    }

    pub(super) fn cabinet_preview(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        id: &str,
        height: f32,
    ) {
        let Some((_, _, c)) = project.cabinet(id) else {
            return;
        };
        let (area, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let scale = ((area.width() - 20.) / c.width.inches() as f32)
            .min((height - 10.) / c.height.inches() as f32);
        let size = Vec2::new(
            c.width.inches() as f32 * scale,
            c.height.inches() as f32 * scale,
        );
        let rect = Rect::from_center_size(area.center(), size);
        let painter = ui.painter_at(area);
        super::elevation_view::paint_cabinet_face(
            &painter,
            rect,
            c,
            project,
            self.session.design(),
            false,
            self.walnut_texture.as_ref(),
        );
    }
}

impl DesignerApp {
    pub(super) fn simple_wall_fit(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let Some((room, run)) = layout::run(project, &self.run_id) else {
            return;
        };
        let run_id = run.id.clone();
        let z = if self.layout_band_upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let height = if self.layout_band_upper {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        let free = layout::gaps(project, &run.id, self.face, z, height)
            .iter()
            .map(|g| g.end - g.start)
            .fold(Length::ZERO, |a, b| a + b);
        ui.horizontal_wrapped(|ui| {
            if self.island_view.is_none() {
                for (upper, label) in [(false, "Bases"), (true, "Uppers")] {
                    let r = ui.selectable_value(&mut self.layout_band_upper, upper, label);
                    self.remember(format!("fit.band.{upper}"), &r);
                }
            }
            ui.label(format!(
                "{} free of {}",
                self.dimension(free),
                self.dimension(run.length)
            ));
            if self.button(ui, "fit.settings", "Fitting settings") {
                self.select(run_id.clone());
                self.show_details = Some(true);
            }
        });
        self.run_width_chain(ui, project);
    }
}
