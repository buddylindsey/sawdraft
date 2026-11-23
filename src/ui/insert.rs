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
}
impl DesignerApp {
    pub(super) fn gap_properties(&mut self, ui: &mut egui::Ui, project: &mut Project) -> bool {
        if !self.selected.starts_with("gap:") {
            return false;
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
            });
        }
        let mut draft = self.insert_draft.take().unwrap();
        ui.heading("Add here");
        ui.label(format!(
            "Selected empty space: {} wide",
            self.dimension(gap.end - gap.start)
        ));
        ui.label(format!(
            "From {} to {} along this run · face {}",
            self.dimension(gap.start),
            self.dimension(gap.end),
            gap.row + 1
        ));
        ui.small("Choose an item, set its width and position, then Add here. Nothing is added until you commit.");
        let prior = draft.choice;
        let response = egui::ComboBox::from_id_salt("insert_choice")
            .height(340.)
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
            self.buffers.remove("insert.width");
            self.buffers.remove("insert.offset");
            self.field_errors.remove("insert.width");
            self.field_errors.remove("insert.offset");
        }
        let mut added = false;
        let mut cancel = false;
        if let Some(item) = &mut draft.item {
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
                }
                GapItem::Opening(o) => {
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
                    self.length(
                        ui,
                        "insert.offset",
                        "Position from run start",
                        &mut o.offset,
                    );
                }
            }
            let proposed = if draft.revision != self.session.project.revision {
                Err("The design changed. Reselect empty space before adding.".into())
            } else {
                crate::layout::place_in_gap(project, &draft.target, item)
            };
            match &proposed {
                Ok(_) => {
                    ui.label("Fits this selected space. Neighboring items will stay in place.");
                }
                Err(reason) => {
                    ui.colored_label(Color32::from_rgb(170, 45, 25), reason);
                }
            }
            let has_input_error = self.field_errors.contains_key("insert.width")
                || self.field_errors.contains_key("insert.offset");
            let r = ui.add_enabled(
                proposed.is_ok() && !has_input_error,
                egui::Button::new("Add here"),
            );
            self.remember("insert.add", &r);
            if r.clicked()
                && let Ok(next) = proposed
            {
                let id = item.id().to_owned();
                self.cabinet_id = match item {
                    GapItem::Cabinet(_) => Some(id.clone()),
                    GapItem::Opening(_) => None,
                };
                self.selected = id;
                self.selected_gap = None;
                self.buffers.clear();
                self.field_errors.clear();
                *project = next;
                added = true;
                self.status =
                    "Added in the selected empty space. Select the item to edit its dimensions."
                        .into();
            }
        }
        if self.button(ui, "insert.cancel", "Cancel") {
            cancel = true;
            self.selected = self.run_id.clone();
            self.selected_gap = None;
            self.cabinet_id = None;
            self.clear_input_drafts();
        }
        if !added && !cancel {
            self.insert_draft = Some(draft);
        }
        true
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
