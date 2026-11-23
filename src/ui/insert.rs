use super::*;
use crate::layout::{Gap, GapItem};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum InsertChoice {
    ThreeDrawers,
    DrawerDoors,
    Doors,
    Sink,
    Upper,
    Range,
    Dishwasher,
    IceMachine,
    Refrigerator,
    UndercounterFridge,
    UndercounterAppliance,
    Reserved,
}
impl InsertChoice {
    fn label(self) -> &'static str {
        match self {
            Self::ThreeDrawers => "Three-drawer cabinet",
            Self::DrawerDoors => "Drawer above doors",
            Self::Doors => "Doors-only cabinet",
            Self::Sink => "Sink cabinet",
            Self::Upper => "Upper cabinet",
            Self::Range => "Range / stove",
            Self::Dishwasher => "Dishwasher",
            Self::IceMachine => "Ice machine",
            Self::Refrigerator => "Refrigerator",
            Self::UndercounterFridge => "Undercounter refrigerator",
            Self::UndercounterAppliance => "Undercounter appliance (custom label)",
            Self::Reserved => "Reserved empty space",
        }
    }
}
#[derive(Clone)]
pub(super) struct InsertDraft {
    target: Gap,
    revision: u64,
    choice: Option<InsertChoice>,
    item: Option<GapItem>,
    requested_width: Option<Length>,
    just_opened: bool,
}
impl InsertDraft {
    pub(super) fn sized_cabinet(
        target: Gap,
        revision: u64,
        requested_width: Length,
        cabinet: Cabinet,
    ) -> Self {
        Self {
            target,
            revision,
            choice: None,
            item: Some(GapItem::cabinet(cabinet)),
            requested_width: Some(requested_width),
            just_opened: true,
        }
    }
}
impl DesignerApp {
    pub(super) fn gap_properties(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        if !self.selected.starts_with("gap:") {
            return false;
        }
        if self.width_dialog.is_some() {
            ui.label("Choose the cabinet width in the dialog.");
            return true;
        }
        let Some(gap) = self.selected_gap.clone() else {
            ui.label("This empty area changed. Select an empty area in the drawing again.");
            return true;
        };
        if self.insert_draft.as_ref().is_none_or(|d| d.target != gap) {
            self.insert_draft = Some(InsertDraft {
                target: gap.clone(),
                revision: self.session.project.revision,
                choice: None,
                item: None,
                requested_width: None,
                just_opened: false,
            });
        }
        let mut draft = self.insert_draft.take().unwrap();
        ui.heading("Add here");
        self.insertion_target(ui, &gap);
        ui.small("Choose an item and its dimensions. Nothing is added until you commit.");
        let prior = draft.choice;
        let response = egui::ComboBox::from_id_salt("insert_choice")
            .height(420.)
            .selected_text(
                draft
                    .choice
                    .map(|c| c.label())
                    .unwrap_or("Choose what goes here"),
            )
            .show_ui(ui, |ui| {
                let choices = if gap.z == Length::ZERO {
                    vec![
                        InsertChoice::ThreeDrawers,
                        InsertChoice::DrawerDoors,
                        InsertChoice::Doors,
                        InsertChoice::Sink,
                        InsertChoice::Range,
                        InsertChoice::Dishwasher,
                        InsertChoice::IceMachine,
                        InsertChoice::Refrigerator,
                        InsertChoice::UndercounterFridge,
                        InsertChoice::UndercounterAppliance,
                        InsertChoice::Reserved,
                    ]
                } else {
                    vec![InsertChoice::Upper, InsertChoice::Reserved]
                };
                for choice in choices {
                    let r = ui.selectable_value(&mut draft.choice, Some(choice), choice.label());
                    self.remember(format!("insert.choice.{choice:?}"), &r);
                }
            });
        self.remember("insert.choice", &response.response);
        if draft.choice != prior {
            draft.item = draft.choice.map(|choice| make_item(project, &gap, choice));
            self.clear_insertion_fields();
        }
        let added = self.insertion_form(ui, project, &mut draft);
        let cancel = self.button(ui, "insert.cancel", "Cancel");
        if cancel {
            self.selected = self.run_id.clone();
            self.selected_gap = None;
            self.cabinet_id = None;
            self.clear_insertion_fields();
        }
        if !added && !cancel {
            self.insert_draft = Some(draft);
        }
        true
    }
    pub(super) fn cabinet_width_dialog(&mut self, ctx: &egui::Context, project: &mut Project) {
        let Some(mut draft) = self.width_dialog.take() else {
            return;
        };
        let opening = draft.just_opened;
        draft.just_opened = false;
        let mut added = false;
        let mut cancel = false;
        let response=egui::Modal::new(egui::Id::new("cabinet_width_dialog")).show(ctx,|ui| {
            ui.set_width(430.);
            ui.heading("Choose cabinet width");
            if let Some(requested)=draft.requested_width {ui.label(format!("The {} preset is too wide for this empty area.",self.dimension(requested)));}
            self.insertion_target(ui,&draft.target);
            ui.small("A fitting width is suggested below. Adjust it before adding; neighboring cabinets will stay in place.");
            added=self.insertion_form(ui,project,&mut draft);
            cancel=self.button(ui,"insert.cancel","Cancel");
        });
        if !opening {
            cancel |= response.should_close();
        }
        if cancel {
            self.clear_insertion_fields();
        }
        if !added && !cancel {
            self.width_dialog = Some(draft);
        }
    }
    fn insertion_target(&self, ui: &mut egui::Ui, gap: &Gap) {
        ui.label(format!(
            "Available width: {} · from {} to {} · face {}",
            self.dimension(gap.end - gap.start),
            self.dimension(gap.start),
            self.dimension(gap.end),
            gap.row + 1
        ));
    }
    fn clear_insertion_fields(&mut self) {
        self.buffers.retain(|key, _| !key.starts_with("insert."));
        self.dirty_fields.retain(|key| !key.starts_with("insert."));
        self.field_errors
            .retain(|key, _| !key.starts_with("insert."));
        self.field_attempts
            .retain(|key, _| !key.starts_with("insert."));
    }
    fn insertion_form(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
        draft: &mut InsertDraft,
    ) -> bool {
        let Some(item) = draft.item.as_mut() else {
            return false;
        };
        match item {
            GapItem::Cabinet(c) => {
                self.length(ui, "insert.width", "Cabinet width", &mut c.width);
                self.length(
                    ui,
                    "insert.offset",
                    "Position from run start",
                    &mut c.offset,
                );
                if let Some(sink) = c.sinks.first_mut() {
                    sink.center_x = c.width / 2;
                }
                if let Ok(fit) = crate::layout::fit_cabinet_to_gap(project, &draft.target, c) {
                    ui.label(format!("Suggested maximum cabinet width: {} (includes space for panels and scribes)",self.dimension(fit.width)));
                    if (c.width != fit.width || c.offset != fit.offset)
                        && self.button(
                            ui,
                            "insert.use_suggested",
                            &format!("Use {}", self.dimension(fit.width)),
                        )
                    {
                        **c = fit;
                        self.clear_insertion_fields();
                    }
                }
            }
            GapItem::Opening(o) => {
                ui.horizontal(|ui| {
                    ui.label(if o.reserved_space {
                        "Label"
                    } else {
                        "Appliance label"
                    });
                    let r = ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(180.));
                    self.remember("insert.name", &r);
                });
                self.length(
                    ui,
                    "insert.width",
                    if o.reserved_space {
                        "Reserved width"
                    } else {
                        "Clear opening width"
                    },
                    &mut o.width,
                );
                self.length(ui, "insert.height", "Clear opening height", &mut o.height);
                self.length(ui, "insert.depth", "Clear opening depth", &mut o.depth);
                self.length(
                    ui,
                    "insert.offset",
                    "Position from run start",
                    &mut o.offset,
                );
                if !o.reserved_space {
                    ui.small("Planning dimensions only. Confirm the selected appliance and required clearances before building.");
                }
            }
        }
        let proposed = if draft.revision != self.session.project.revision {
            Err("The design changed. Reselect empty space before adding.".into())
        } else if matches!(item,GapItem::Opening(o) if o.name.trim().is_empty()) {
            Err("Enter a label for this opening.".into())
        } else {
            crate::layout::place_in_gap(project, &draft.target, item)
        };
        match &proposed {
            Ok(_) => {
                ui.label("Fits this selected space. Neighboring items will stay in place.");
            }
            Err(error) => {
                ui.colored_label(Color32::from_rgb(170, 45, 25), error);
            }
        }
        let has_error = self
            .field_errors
            .keys()
            .any(|key| key.starts_with("insert."));
        let r = ui.add_enabled(
            proposed.is_ok() && !has_error,
            egui::Button::new("Add here"),
        );
        self.remember("insert.add", &r);
        if r.clicked()
            && let Ok(next) = proposed
        {
            self.cabinet_id = match item {
                GapItem::Cabinet(c) => Some(c.id.clone()),
                GapItem::Opening(_) => None,
            };
            self.selected = item.id().to_owned();
            self.selected_gap = None;
            self.insert_draft = None;
            self.part_view = false;
            self.clear_insertion_fields();
            *project = next;
            self.status =
                "Added in the selected empty space. Select the item to edit its details.".into();
            return true;
        }
        false
    }
}
fn make_item(p: &Project, gap: &Gap, choice: InsertChoice) -> GapItem {
    let (_, run) = crate::layout::run(p, &gap.run_id).unwrap();
    if matches!(
        choice,
        InsertChoice::ThreeDrawers
            | InsertChoice::DrawerDoors
            | InsertChoice::Doors
            | InsertChoice::Sink
            | InsertChoice::Upper
    ) {
        let kind = match choice {
            InsertChoice::Sink => CabinetKind::Sink,
            InsertChoice::Upper => CabinetKind::Upper,
            _ => CabinetKind::Base,
        };
        let mut c = Cabinet::preset(kind, choice.label());
        c.offset = gap.start;
        c.row = gap.row;
        if let Some(profile) = p.profiles.first() {
            c.profile_id = profile.id.clone();
        }
        c.slide_id.clear();
        c.hinge_id.clear();
        c.pull_id = None;
        c.shelf_pin_id = None;
        if kind == CabinetKind::Upper {
            c.mount_height = gap.z;
            c.height = gap.height;
            c.depth = l("12");
        } else {
            c.height = run.counter_height - run.external_top_thickness;
        }
        if choice == InsertChoice::DrawerDoors {
            c.sections[0].fronts = vec![
                Front::new(FrontKind::Drawer),
                Front::new(FrontKind::DoorPair),
            ];
            c.sections[0].fronts[0].height = Some(l("6"));
        }
        if choice == InsertChoice::Doors {
            c.sections[0].fronts = vec![Front::new(FrontKind::DoorPair)];
        }
        if choice == InsertChoice::Sink {
            c.sinks.push(default_sink(c.width));
        }
        GapItem::cabinet(c)
    } else {
        let (kind, width, height, depth) = match choice {
            InsertChoice::Range => (ApplianceKind::Range, l("30"), l("36"), l("25")),
            InsertChoice::Dishwasher => (ApplianceKind::Dishwasher, l("24"), l("34"), l("24")),
            InsertChoice::IceMachine => (ApplianceKind::IceMachine, l("15"), l("34"), l("24")),
            InsertChoice::Refrigerator => (ApplianceKind::Refrigerator, l("36"), l("72"), l("30")),
            InsertChoice::UndercounterFridge | InsertChoice::UndercounterAppliance => (
                ApplianceKind::Other,
                l("24"),
                run.counter_height - run.external_top_thickness,
                l("24"),
            ),
            _ => (
                ApplianceKind::Other,
                gap.end - gap.start,
                gap.height,
                l("24"),
            ),
        };
        GapItem::opening(ApplianceOpening {
            id: new_id("opening"),
            name: choice.label().into(),
            kind,
            row: gap.row,
            offset: gap.start,
            width,
            height,
            depth,
            mount_height: gap.z,
            body_width: None,
            body_depth: None,
            body_height: None,
            clearance_left: None,
            clearance_right: None,
            clearance_top: None,
            clearance_back: None,
            model: String::new(),
            source: String::new(),
            clearances_verified: false,
            reserved_space: choice == InsertChoice::Reserved,
            service_zones: vec![],
            door_swing_zones: vec![],
            enclosure_panels: vec![],
        })
    }
}
