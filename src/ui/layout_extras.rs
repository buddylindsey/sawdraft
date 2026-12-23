use super::*;

impl DesignerApp {
    pub(super) fn normalize_selection(&mut self) {
        let p = self.session.project();
        let selected = &self.selected;
        let exists = p.id == *selected
            || p.rooms.iter().any(|r| {
                r.id == *selected
                    || r.obstacles.iter().any(|o| o.id == *selected)
                    || r.runs.iter().any(|run| {
                        run.id == *selected
                            || run.appliance_openings.iter().any(|o| o.id == *selected)
                            || run.built_ins.iter().any(|g| g.id == *selected)
                            || run.cabinets.iter().any(|c| {
                                c.id == *selected
                                    || c.sections.iter().any(|s| {
                                        s.id == *selected
                                            || s.fronts.iter().any(|f| f.id == *selected)
                                    })
                                    || c.sinks.iter().any(|s| s.id == *selected)
                            })
                    })
            })
            || self
                .session
                .design()
                .parts
                .iter()
                .any(|part| part.id == *selected);
        if !exists {
            self.selected = self.run_id.clone();
            self.cabinet_id = None;
            self.part_view = false;
        }
        if self
            .cabinet_id
            .as_ref()
            .is_some_and(|id| p.cabinet(id).is_none())
        {
            self.cabinet_id = None;
        }
    }
    pub(super) fn opening_extras(
        &mut self,
        ui: &mut egui::Ui,
        item: &mut ApplianceOpening,
        materials: &[Material],
    ) -> bool {
        let before = item.clone();
        let extras=self.editor_disclosure(ui, "Enclosure panels and reserved service space", "Enclosure panels and reserved service space", false).show(ui,|ui|{
            ui.small("Panels use actual material thickness outside the clear opening. Zones are opening-local, measured from its left/front/floor reference; enter the appliance manual's requirements.");
            for (side,label) in [(Alignment::Left,"Add left enclosure panel"),(Alignment::Right,"Add right enclosure panel")] {
                if !item.enclosure_panels.iter().any(|p|p.side==side) && self.button(ui,&format!("opening.panel.add.{side:?}"),label) && let Some(material)=materials.first(){
                    item.enclosure_panels.push(EnclosurePanel{id:new_id("panel"),side,material_id:material.id.clone(),height:item.height,depth:item.depth,mount_height:item.mount_height,verified:false,source:String::new()});
                }
            }
            let mut remove=None;
            for (i,panel) in item.enclosure_panels.iter_mut().enumerate(){
                ui.push_id(&panel.id,|ui|{
                    ui.strong(format!("{:?} enclosure panel",panel.side));
                    egui::ComboBox::from_id_salt("material").selected_text(materials.iter().find(|m|m.id==panel.material_id).map(|m|m.name.as_str()).unwrap_or("Choose panel material")).show_ui(ui,|ui|{for m in materials {ui.selectable_value(&mut panel.material_id,m.id.clone(),&m.name);}});
                    for (key,label,value) in [("height","Panel height",&mut panel.height),("depth","Panel depth",&mut panel.depth),("mount","Panel bottom elevation",&mut panel.mount_height)] {self.length(ui,&format!("panel.{}.{}",panel.id,key),label,value);}
                    ui.label("Panel construction/mounting source");ui.text_edit_singleline(&mut panel.source);
                    ui.checkbox(&mut panel.verified,"Panel dimensions and fastening verified");
                    if self.button(ui,&format!("opening.panel.{}.remove",panel.id),"Remove panel"){remove=Some(i);}
                });
            }
            if let Some(i)=remove{item.enclosure_panels.remove(i);}
            for (kind,zones) in [("Service",&mut item.service_zones),("Door swing",&mut item.door_swing_zones)] {
                if self.button(ui,&format!("opening.zone.{kind}.add"),&format!("Add {kind} reservation")){zones.push(Zone{name:kind.into(),x:Length::ZERO,y:Length::ZERO,z:Length::ZERO,width:item.width,depth:l("6"),height:item.height});}
                let mut remove=None;
                for (i,zone) in zones.iter_mut().enumerate(){
                    ui.push_id((kind,i),|ui|{
                        ui.text_edit_singleline(&mut zone.name);
                        for (key,label,value) in [("x","Left offset",&mut zone.x),("y","Front offset",&mut zone.y),("z","Bottom elevation",&mut zone.z),("width","Reserved width",&mut zone.width),("depth","Reserved depth",&mut zone.depth),("height","Reserved height",&mut zone.height)] {self.length(ui,&format!("zone.{}.{kind}.{i}.{key}",item.id),label,value);}
                        if self.button(ui,&format!("opening.zone.{kind}.{i}.remove"),"Remove reservation"){remove=Some(i);}
                    });
                }
                if let Some(i)=remove{zones.remove(i);}
            }
        });
        self.remember_disclosure("opening.extras", &extras);
        *item != before
    }
    pub(super) fn built_in_structure(&mut self, ui: &mut egui::Ui, project: &Project, id: &str) {
        let Some((_, group)) = project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .find_map(|r| r.built_ins.iter().find(|g| g.id == id).map(|g| (r, g)))
        else {
            return;
        };
        ui.label(format!(
            "Height: base {} + cabinet modules + trim {} + installation {} = {}",
            group.base_height, group.top_trim, group.ceiling_allowance, group.height
        ));
        if self.button(ui, "builtin.column.add", "Preview another column") {
            match crate::layout::add_built_in_column(project, id) {
                Ok(p) => self.proposal(p, true),
                Err(e) => self.status = e,
            }
        }
        for module in group.columns.iter().flat_map(|col| &col.modules) {
            let name = project
                .cabinet(module)
                .map(|(_, _, c)| c.name.as_str())
                .unwrap_or(module);
            ui.horizontal_wrapped(|ui| {
                ui.label(name);
                if self.button(
                    ui,
                    &format!("builtin.split.{module}"),
                    "Split into stacked modules",
                ) {
                    match crate::layout::split_built_in_module(project, id, module) {
                        Ok(p) => self.proposal(p, true),
                        Err(e) => self.status = e,
                    }
                }
                if self.button(ui, &format!("builtin.remove.{module}"), "Remove module") {
                    match crate::layout::remove_built_in_module(project, id, module) {
                        Ok(p) => self.proposal(p, true),
                        Err(e) => self.status = e,
                    }
                }
            });
        }
    }
}
