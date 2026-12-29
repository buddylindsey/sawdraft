//! Shared cabinet settings without a second size/action editor.
use super::*;
impl DesignerApp {
    pub(super) fn lower_open_compartment_controls(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        cabinet: &mut Cabinet,
        key: &str,
    ) {
        let Some(profile) = project.profile(cabinet) else {
            return;
        };
        let Some((original, _)) =
            crate::planning::lower_open_compartment(cabinet, profile.frame_width)
        else {
            return;
        };
        ui.strong("Lower open compartment");
        let mut height = original;
        self.length(ui, key, "Clear opening height", &mut height);
        if height != original {
            crate::planning::set_lower_open_compartment(cabinet, profile.frame_width, height);
        }
        ui.small("Doors above; fixed divider above the opening. Check your microwave's approved cabinet installation, ventilation and support requirements before building.");
    }

    pub(super) fn cabinet_fitting(&mut self, ui: &mut egui::Ui, cab: &mut Cabinet, island: bool) {
        let fitting = self.editor_disclosure(ui, "Fitting & locks", "Fitting & locks", false).show(ui, |ui| {
                    self.length(ui,"cabinet.scribe_left","Left scribe allowance",&mut cab.scribe_left);
                    self.length(ui,"cabinet.scribe_right","Right scribe allowance",&mut cab.scribe_right);
                    ui.add_enabled(!self.transition_input_pending(), egui::Checkbox::new(&mut cab.width_locked,"Keep width fixed when fitting"));
                    let grouped = self.session.project().rooms.iter().flat_map(|r| &r.runs)
                        .flat_map(|r| &r.built_ins).any(|g| g.columns.iter().any(|c|c.modules.contains(&cab.id)));
                    if cab.above_appliance.is_none() && (cab.kind == CabinetKind::Upper && !cab.square_top_doors || grouped) { let r=ui.add_enabled(!self.transition_input_pending(), egui::Checkbox::new(&mut cab.height_locked,"Keep height during automatic sizing"));self.remember("cabinet.height_locked",&r); }
                    if grouped { ui.checkbox(&mut cab.depth_locked,"Keep depth during built-in resizing"); }
                    ui.checkbox(&mut cab.position_locked,"Lock cabinet position");
                    if !cab.width_locked {
                        self.length(ui,"cabinet.min_width","Minimum width",&mut cab.min_width);
                        self.length(ui,"cabinet.max_width","Maximum width",&mut cab.max_width);
                    }
                    if island && cab.above_appliance.is_none() {
                        let combo=egui::ComboBox::from_id_salt("cabinet_row").selected_text(if cab.row==0 {"Front side"}else{"Back side"}).show_ui(ui,|ui| {
                            for (row,label) in [(0,"Front side"),(1,"Back side")] {let r=ui.selectable_value(&mut cab.row,row,label);self.remember(format!("cabinet.row.{row}"),&r);}
                        });self.remember("cabinet.row",&combo.response);
                    }
                if let Some(link) = &mut cab.above_appliance {
                    ui.strong("Appliance upper link");
                    if island { ui.small("The island face follows the appliance opening."); }
                    ui.horizontal_wrapped(|ui| {
                        for (alignment, label) in [
                            (Alignment::Left, "Left"),
                            (Alignment::Center, "Center"),
                            (Alignment::Right, "Right"),
                        ] {
                            let response =
                                ui.selectable_value(&mut link.alignment, alignment, label);
                            self.remember(format!("fridge.align.{alignment:?}"), &response);
                        }
                    });
                    self.optional_length(
                        ui,
                        "fridge.top_height",
                        "Top alignment elevation (blank = ceiling)",
                        &mut link.top_height,
                    );
                    self.length(
                        ui,
                        "fridge.ceiling_allowance",
                        "Trim / installation allowance below top",
                        &mut link.ceiling_allowance,
                    );
                    ui.small("Linked to a refrigerator or upright freezer opening. Automatic height and alignment follow its clear opening.");
                    if self.button(ui, "cabinet.detach_fridge", "Detach appliance link") {
                        cab.above_appliance = None;
                    }
                }
                });
        self.remember_disclosure("cabinet.fitting", &fitting);
    }
    pub(super) fn cabinet_arrangement(
        &mut self,
        ui: &mut egui::Ui,
        cab: &mut Cabinet,
        hardware: &[Hardware],
    ) -> Option<String> {
        let mut shelf_request = None;
        let arrangement=self.editor_disclosure(ui, "Custom layout", "Custom layout", false).show(ui,|ui| {
                ui.small("Columns sit side by side; fronts are listed top to bottom. Blank widths/heights share the remaining space.");
                ui.small("Choose one height reference: entering a front height clears its opening height, and vice versa. Drawer boxes have separate sizes.");
                if self.button(ui, "section.add", "+ Side-by-side section") {
                    cab.sections.push(Section {
                        id: new_id("section"),
                        width: None,
                        fronts: vec![Front::new(FrontKind::DoorPair)],
                        shelves: vec![],
                    });
                }
                let mut remove_section = None;
                for (si, section) in cab.sections.iter_mut().enumerate() {
                    self.editor_disclosure(ui, format!("Column {}", si + 1), &section.id, si == 0)
                        .show(ui, |ui| {
                            self.optional_length(
                                ui,
                                &format!("section.{si}.width"),
                                "Inside column width",
                                &mut section.width,
                            );
                            ui.horizontal_wrapped(|ui| {
                                if self.button(ui, &format!("section.{si}.drawer"), "+ Drawer") {
                                    section.fronts.push(Front::new(FrontKind::Drawer));
                                }
                                if self.button(ui, &format!("section.{si}.door"), "+ Doors") {
                                    section.fronts.push(Front::new(FrontKind::DoorPair));
                                }
                            });
                            let mut remove_front = None;
                            for (fi, front) in section.fronts.iter_mut().enumerate() {
                                let prefix = format!("front.{si}.{fi}");
                                ui.group(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong(format!("{} {}",front_kind_name(front.kind),fi+1));
                                        if self.button(ui,&format!("front.{}.remove",front.id),"Remove front") {remove_front=Some(fi);}
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Front type");
                                        egui::ComboBox::from_id_salt(&prefix)
                                            .selected_text(front_kind_name(front.kind))
                                            .show_ui(ui, |ui| {
                                                if self.transition_input_pending() { ui.disable(); }
                                                for kind in [
                                                    FrontKind::Drawer,
                                                    FrontKind::Door,
                                                    FrontKind::DoorPair,
                                                    FrontKind::FalseFront,
                                                    FrontKind::Apron,
                                                    FrontKind::Open,
                                                ] {
                                                    ui.selectable_value(
                                                        &mut front.kind,
                                                        kind,
                                                        front_kind_name(kind),
                                                    );
                                                }
                                            });
                                    });
                                    if front.kind != FrontKind::Drawer {
                                        front.drawer_rail_width = None;
                                    }
                                    let before = front.height;
                                    self.optional_length(
                                        ui,
                                        &format!("{prefix}.height"),
                                        "Visible front height",
                                        &mut front.height,
                                    );
                                    if before != front.height && front.height.is_some() {
                                        front.opening_height = None;
                                        self.buffers.remove(&format!("{prefix}.opening_height"));
                                    }
                                    let before = front.opening_height;
                                    self.optional_length(
                                        ui,
                                        &format!("{prefix}.opening_height"),
                                        "Opening behind the front",
                                        &mut front.opening_height,
                                    );
                                    if before != front.opening_height
                                        && front.opening_height.is_some()
                                    {
                                        front.height = None;
                                        self.buffers.remove(&format!("{prefix}.height"));
                                    }
                                    if front.kind == FrontKind::Drawer {
                                        self.optional_length(
                                            ui,
                                            &format!("{prefix}.box_height"),
                                            "Drawer box height",
                                            &mut front.drawer_height,
                                        );
                                        self.optional_length(
                                            ui,
                                            &format!("{prefix}.box_depth"),
                                            "Drawer box depth",
                                            &mut front.drawer_depth,
                                        );
                                    }
                                    if matches!(front.kind, FrontKind::Door | FrontKind::DoorPair) {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label("Hinges per door");
                                            ui.add(
                                                egui::DragValue::new(&mut front.hinges_per_door)
                                                    .range(1..=8),
                                            );
                                        });
                                    }
                                    if matches!(front.kind, FrontKind::Drawer | FrontKind::Door | FrontKind::DoorPair) {
                                    self.editor_disclosure(ui, "Hardware for this front", format!("{prefix}.hardware_override"), false)
                                        .show(ui, |ui| {
                                            let mut slide =
                                                front.slide_id.clone().unwrap_or_default();
                                            if front.kind == FrontKind::Drawer { choose_hardware(
                                                ui,
                                                &format!("{prefix}.slide"),
                                                "Slide",
                                                &mut slide,
                                                hardware,
                                                HardwareKind::Slide,
                                            );
                                            front.slide_id =
                                                if slide.is_empty() { None } else { Some(slide) }; }
                                            let mut hinge =
                                                front.hinge_id.clone().unwrap_or_default();
                                            if matches!(front.kind, FrontKind::Door | FrontKind::DoorPair) { choose_hardware(
                                                ui,
                                                &format!("{prefix}.hinge"),
                                                "Hinge",
                                                &mut hinge,
                                                hardware,
                                                HardwareKind::Hinge,
                                            );
                                            front.hinge_id =
                                                if hinge.is_empty() { None } else { Some(hinge) }; }
                                            if matches!(front.kind, FrontKind::Drawer | FrontKind::Door | FrontKind::DoorPair) { self.optional_hardware(
                                                ui,
                                                &format!("{prefix}.pull"),
                                                "Front handle override",
                                                &mut front.pull_id,
                                                hardware,
                                                HardwareKind::Pull,
                                                true,
                                            ); }
                                        });
                                    }
                                });
                            }
                            if let Some(i) = remove_front {
                                section.fronts.remove(i);
                            }
                            if self.button(ui, &format!("section.{si}.shelf"), "+ Shelf") {
                                shelf_request=Some(section.id.clone());
                            }
                            if let Some((id,error))=&self.shelf_add_error && id==&section.id {
                                let response=ui.colored_label(appearance::RED,error);
                                self.remember("shelf.add.error",&response);
                            }
                            if !section.shelves.is_empty() {ui.small("Shelf heights are measured from the bottom of the cabinet box, excluding the kick plate.");}
                            let mut remove_shelf = None;
                            for (hi, shelf) in section.shelves.iter_mut().enumerate() {
                                ui.group(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(format!("Shelf {}", hi + 1));
                                        egui::ComboBox::from_id_salt(format!("shelf.{si}.{hi}"))
                                            .selected_text(format!("{:?}", shelf.kind))
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut shelf.kind,
                                                    ShelfKind::Adjustable,
                                                    "Adjustable · pins",
                                                );
                                                ui.selectable_value(
                                                    &mut shelf.kind,
                                                    ShelfKind::Fixed,
                                                    "Fixed · jointed",
                                                );
                                            });
                                        if self.button(ui,&format!("shelf.{}.remove",shelf.id),"Remove shelf") {remove_shelf=Some(hi);}
                                    });
                                    self.length(
                                        ui,
                                        &format!("shelf.{si}.{hi}.z"),
                                        "Shelf underside above box bottom",
                                        &mut shelf.elevation,
                                    );
                                    self.length(
                                        ui,
                                        &format!("shelf.{si}.{hi}.depth"),
                                        "Depth",
                                        &mut shelf.depth,
                                    );
                                });
                            }
                            if let Some(i) = remove_shelf {
                                section.shelves.remove(i);
                                self.shelf_add_error=None;
                            }
                            if self.button(ui, &format!("section.{si}.remove"), "Remove column") {
                                remove_section = Some(si);
                            }
                        });
                }
                if let Some(i) = remove_section {
                    cab.sections.remove(i);
                }
                });
        self.remember_disclosure("cabinet.arrangement", &arrangement);
        shelf_request
    }
    pub(super) fn cabinet_construction(
        &mut self,
        ui: &mut egui::Ui,
        cab: &mut Cabinet,
        profiles: &[ConstructionProfile],
        hardware: &[Hardware],
        profile: Option<ConstructionProfile>,
    ) -> bool {
        let mut upgrade = false;
        let construction=self.editor_disclosure(ui, "Construction & hardware", "Construction & hardware", false).show(ui, |ui| {
                    if profiles.len()==1 && profiles[0].id==cab.profile_id {
                        ui.label(if cab.profile_override.is_some(){"Custom settings for this cabinet"}else{"Construction method"});ui.strong(&profiles[0].name);
                    } else {
                    let previous_profile=cab.profile_id.clone();
                    let method=ui.add_enabled_ui(!self.transition_input_pending(), |ui| egui::ComboBox::from_id_salt("profile").width((ui.available_width()-8.).max(100.)).truncate()
                        .selected_text(cab.profile_override.as_ref().map(|p| format!("{} (this cabinet)",p.name)).unwrap_or_else(||profiles.iter().find(|p|p.id==cab.profile_id).map(|p|p.name.clone()).unwrap_or_else(||"Choose construction method".into())))
                        .show_ui(ui, |ui| {
                            for p in profiles {
                                let r=ui.selectable_value(&mut cab.profile_id, p.id.clone(), &p.name); self.remember(format!("cabinet.profile.{}",p.id),&r);
                            }
                        })).inner;
                    self.remember("cabinet.profile",&method.response);
                    if cab.profile_id!=previous_profile {cab.profile_override=None;}
                    }
                    if profile.as_ref().is_some_and(|p|p.recipe==ConstructionRecipe::Legacy) && cab.kind != CabinetKind::Tall {
                        upgrade = self.button(ui,"construction.upgrade","Preview approved DIY build method");
                        ui.small("Reviews changes to wood, joints and drawer slides. Existing cut parts keep their recorded dimensions.");
                    }
                    if cab.sections.iter().flat_map(|s| &s.fronts).any(|f| f.kind==FrontKind::Drawer) { choose_hardware(
                        ui,
                        "slide",
                        "Drawer slide",
                        &mut cab.slide_id,
                        hardware,
                        HardwareKind::Slide,
                    ); }
                    if cab.sections.iter().flat_map(|s| &s.fronts).any(|f| matches!(f.kind,FrontKind::Door | FrontKind::DoorPair)) { choose_hardware(
                        ui,
                        "hinge",
                        "Door hinge",
                        &mut cab.hinge_id,
                        hardware,
                        HardwareKind::Hinge,
                    ); }
                    if cab.sections.iter().flat_map(|s| &s.fronts).any(|f|matches!(f.kind,FrontKind::Drawer|FrontKind::Door|FrontKind::DoorPair)) { self.optional_hardware(ui,"cabinet.pull","Front handle",&mut cab.pull_id,hardware,HardwareKind::Pull,true); }
                    if cab.sections.iter().flat_map(|s| &s.shelves).any(|s|s.kind==ShelfKind::Adjustable) { self.optional_hardware(ui,"cabinet.shelf_pin","Shelf support product",&mut cab.shelf_pin_id,hardware,HardwareKind::ShelfPin,true); }
                    let mut supplied=cab.mounting_fasteners.is_some();
                    let r=ui.checkbox(&mut supplied,"Mounting fastener quantity supplied");self.remember("cabinet.mounting_supplied",&r);
                    if r.changed(){cab.mounting_fasteners=if supplied{Some(4)}else{None};}
                    if let Some(n)=&mut cab.mounting_fasteners{ui.horizontal_wrapped(|ui|{ui.label("Mounting fasteners");let r=ui.add(egui::DragValue::new(n).range(0..=200));self.remember("cabinet.mounting_quantity",&r);});}
                    ui.small("Mounting quantity is site-specific; verify fastener product, substrate and support instructions.");
                    if let Some(p) = &profile {
                        ui.small(format!(
                            "{} · rev {} · {}",
                            p.name,
                            p.revision,
                            if p.verified {
                                "verified parameters"
                            } else {
                                "provisional construction"
                            }
                        ));
                    }

                    if cab.profile_override.is_none()
                        && self.button(ui, "profile.override", "Customize construction")
                    {
                        cab.profile_override = profile.clone();
                    }
                    if cab.profile_override.is_some() && self.button(ui,"profile.reset","Use shared method") {cab.profile_override=None;}
                if let Some(p) = &mut cab.profile_override {
                        self.length(
                            ui,
                            "override.frame",
                            "Frame member width",
                            &mut p.frame_width,
                        );
                        self.length(ui, "override.front_frame", "Door frames & drawer stiles", &mut p.front_frame_width);
                        let mut automatic = p.drawer_rail_default == DrawerRailDefault::HeightAware;
                        let response = ui.checkbox(&mut automatic, "Size drawer rails to front height");
                        self.remember("override.drawer_rails", &response);
                        if response.changed() {
                            p.drawer_rail_default = if automatic { DrawerRailDefault::HeightAware } else { DrawerRailDefault::FullWidth };
                        }
                        self.length(ui,"override.tenon","Shaker stub-tenon engagement",&mut p.front_tenon);
                        self.length(ui,"override.panel_fit","Panel fitting clearance (total)",&mut p.panel_fit_clearance);
                        self.length(ui, "override.overlay", "Front overlay", &mut p.overlay);
                        self.length(ui, "override.gap", "Paired door gap", &mut p.door_gap);
                        self.length(ui,"override.case_inset_left","Left carcass inset",&mut p.case_inset_left);
                        self.length(ui,"override.case_inset_right","Right carcass inset",&mut p.case_inset_right);
                        ui.small("Carcass insets are measured inside the frame envelope; scribe extensions remain separate.");
                        ui.small("These changes apply only to this cabinet.");
                    }
                    self.editor_disclosure(ui, "Exposed sides", "Exposed sides", false).show(ui,|ui| {
                        surface(ui,"surface_left","Left",&mut cab.surfaces.left);
                        surface(ui,"surface_right","Right",&mut cab.surfaces.right);
                        surface(ui,"surface_back","Back",&mut cab.surfaces.back);
                    });
                    self.editor_disclosure(ui, "Build notes", "Build notes", false).show(ui,|ui| {ui.text_edit_multiline(&mut cab.notes);});
                });
        self.remember_disclosure("cabinet.construction", &construction);
        upgrade
    }
}

fn front_kind_name(kind: FrontKind) -> &'static str {
    match kind {
        FrontKind::Drawer => "Drawer",
        FrontKind::Door => "Single door",
        FrontKind::DoorPair => "Pair of doors",
        FrontKind::FalseFront => "Fixed false front",
        FrontKind::Apron => "Sink apron",
        FrontKind::Open => "Open shelf",
    }
}
