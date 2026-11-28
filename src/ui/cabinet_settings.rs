//! Shared cabinet settings without a second size/action editor.
use super::*;
impl DesignerApp {
    pub(super) fn cabinet_fitting(&mut self, ui: &mut egui::Ui, cab: &mut Cabinet, island: bool) {
        let fitting = ui.collapsing("Wall fit & size locks", |ui| {
                    self.length(ui,"cabinet.scribe_left","Left scribe allowance",&mut cab.scribe_left);
                    self.length(ui,"cabinet.scribe_right","Right scribe allowance",&mut cab.scribe_right);
                    ui.checkbox(&mut cab.width_locked,"Keep width fixed when fitting");
                    ui.checkbox(&mut cab.height_locked,"Lock cabinet height");
                    ui.checkbox(&mut cab.depth_locked,"Lock cabinet depth");
                    ui.checkbox(&mut cab.position_locked,"Lock cabinet position");
                    if !cab.width_locked {
                        self.length(ui,"cabinet.min_width","Minimum width",&mut cab.min_width);
                        self.length(ui,"cabinet.max_width","Maximum width",&mut cab.max_width);
                    }
                    if island {
                        egui::ComboBox::from_id_salt("cabinet_row").selected_text(format!("Island face {}",cab.row+1)).show_ui(ui,|ui| {
                            ui.selectable_value(&mut cab.row,0,"Face 1");ui.selectable_value(&mut cab.row,1,"Opposing face 2");
                        });
                    }
                if let Some(link) = &mut cab.above_appliance {
                    ui.strong("Refrigerator upper link");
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
                    let response = ui.checkbox(
                        &mut link.auto_height,
                        "Calculate height above clear opening",
                    );
                    self.remember("fridge.auto_height", &response);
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
                    ui.small("Linked to a refrigerator opening. Automatic height and alignment follow its clear opening.");
                    if self.button(ui, "cabinet.detach_fridge", "Detach refrigerator link") {
                        cab.above_appliance = None;
                    }
                }
                });
        self.remember("cabinet.fitting", &fitting.header_response);
    }
    pub(super) fn cabinet_arrangement(
        &mut self,
        ui: &mut egui::Ui,
        cab: &mut Cabinet,
        hardware: &[Hardware],
    ) {
        let arrangement=ui.collapsing("Custom layout",|ui| {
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
                    egui::CollapsingHeader::new(format!("Column {}", si + 1))
                        .id_salt(&section.id)
                        .default_open(si == 0)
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
                                    egui::CollapsingHeader::new("Hardware for this front")
                                        .id_salt(format!("{prefix}.hardware_override"))
                                        .show(ui, |ui| {
                                            let mut slide =
                                                front.slide_id.clone().unwrap_or_default();
                                            choose_hardware(
                                                ui,
                                                &format!("{prefix}.slide"),
                                                "Slide",
                                                &mut slide,
                                                hardware,
                                                HardwareKind::Slide,
                                            );
                                            front.slide_id =
                                                if slide.is_empty() { None } else { Some(slide) };
                                            let mut hinge =
                                                front.hinge_id.clone().unwrap_or_default();
                                            choose_hardware(
                                                ui,
                                                &format!("{prefix}.hinge"),
                                                "Hinge",
                                                &mut hinge,
                                                hardware,
                                                HardwareKind::Hinge,
                                            );
                                            front.hinge_id =
                                                if hinge.is_empty() { None } else { Some(hinge) };
                                            self.optional_hardware(
                                                ui,
                                                &format!("{prefix}.pull"),
                                                "Front handle override",
                                                &mut front.pull_id,
                                                hardware,
                                                HardwareKind::Pull,
                                                true,
                                            );
                                        });
                                });
                            }
                            if let Some(i) = remove_front {
                                section.fronts.remove(i);
                            }
                            if self.button(ui, &format!("section.{si}.shelf"), "+ Shelf") {
                                section.shelves.push(Shelf {
                                    id: new_id("shelf"),
                                    kind: ShelfKind::Adjustable,
                                    elevation: l("12"),
                                    depth: (cab.depth - l("2")).max(l("1")),
                                });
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
        self.remember("cabinet.arrangement", &arrangement.header_response);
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
        let construction=ui.collapsing("Construction & hardware", |ui| {
                    if profiles.len()==1 && profiles[0].id==cab.profile_id {
                        ui.label(if cab.profile_override.is_some(){"Custom settings for this cabinet"}else{"Construction method"});ui.strong(&profiles[0].name);
                    } else {
                    let previous_profile=cab.profile_id.clone();
                    let method=egui::ComboBox::from_id_salt("profile").width((ui.available_width()-8.).max(100.)).truncate()
                        .selected_text(cab.profile_override.as_ref().map(|p| format!("{} (this cabinet)",p.name)).unwrap_or_else(||profiles.iter().find(|p|p.id==cab.profile_id).map(|p|p.name.clone()).unwrap_or_else(||"Choose construction method".into())))
                        .show_ui(ui, |ui| {
                            for p in profiles {
                                let r=ui.selectable_value(&mut cab.profile_id, p.id.clone(), &p.name); self.remember(format!("cabinet.profile.{}",p.id),&r);
                            }
                        });
                    self.remember("cabinet.profile",&method.response);
                    if cab.profile_id!=previous_profile {cab.profile_override=None;}
                    }
                    if profile.as_ref().is_some_and(|p|p.recipe==ConstructionRecipe::Legacy) && cab.kind != CabinetKind::Tall {
                        upgrade = self.button(ui,"construction.upgrade","Preview approved DIY build method");
                        ui.small("Reviews changes to wood, joints and drawer slides. Existing cut parts keep their recorded dimensions.");
                    }
                    choose_hardware(
                        ui,
                        "slide",
                        "Drawer slide",
                        &mut cab.slide_id,
                        hardware,
                        HardwareKind::Slide,
                    );
                    choose_hardware(
                        ui,
                        "hinge",
                        "Door hinge",
                        &mut cab.hinge_id,
                        hardware,
                        HardwareKind::Hinge,
                    );
                    self.optional_hardware(ui,"cabinet.pull","Front handle",&mut cab.pull_id,hardware,HardwareKind::Pull,true);
                    self.optional_hardware(ui,"cabinet.shelf_pin","Shelf support product",&mut cab.shelf_pin_id,hardware,HardwareKind::ShelfPin,true);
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

                    if self.button(ui, "profile.override", "Customize construction")
                        && cab.profile_override.is_none()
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
                    ui.collapsing("Exposed sides",|ui| {
                        surface(ui,"surface_left","Left",&mut cab.surfaces.left);
                        surface(ui,"surface_right","Right",&mut cab.surfaces.right);
                        surface(ui,"surface_back","Back",&mut cab.surfaces.back);
                    });
                    ui.collapsing("Build notes",|ui| {ui.text_edit_multiline(&mut cab.notes);});
                });
        self.remember("cabinet.construction", &construction.header_response);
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
