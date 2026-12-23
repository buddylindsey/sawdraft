use super::*;
impl DesignerApp {
    pub(super) fn operating_clearance_editor(&mut self, ui: &mut egui::Ui, p: &mut Project) {
        let id = self
            .cabinet_id
            .clone()
            .unwrap_or_else(|| self.selected.clone());
        if p.cabinet(&id).is_none() {
            return;
        }
        let panel=self.editor_disclosure(ui, "Opening clearance", "Opening clearance", false).show(ui,|ui|{
            ui.small("Closed fit and opening/access are separate. The ½-inch total right fitting reserve is not a universal wall gap. Enter applicable hardware/site evidence.");
            for side in [ClearanceSide::Left,ClearanceSide::Right,ClearanceSide::Front] {
                let current=p.operating_clearances.iter().position(|r|r.cabinet_id==id&&r.side==side);
                if let Some(index)=current {
                    let mut record=p.operating_clearances[index].clone();
                    let mut remove = false;
                    ui.group(|ui|{
                        ui.strong(format!("{side:?} operating reserve"));
                        self.length(ui,&format!("clearance.{side:?}.reserve"),"Space reserved",&mut record.reserved_width);
                        self.length(ui,&format!("clearance.{side:?}.gap"),"Required opening gap",&mut record.required_gap);
                        self.length(ui,&format!("clearance.{side:?}.pull"),"Pull projection",&mut record.pull_projection);
                        let mut angle=record.opening_degrees.unwrap_or(0);
                        ui.horizontal(|ui|{ui.label("Intended opening ° (0 = unknown)");ui.add(egui::DragValue::new(&mut angle).range(0..=180));});
                        record.opening_degrees=(angle>0).then_some(angle);
                        ui.label("Manufacturer/site source");ui.text_edit_singleline(&mut record.source);
                        ui.label("Product/front applicability");ui.text_edit_singleline(&mut record.applicability);
                        ui.label("Wall / casing / access condition");ui.text_edit_singleline(&mut record.site_condition);
                        let mut adjacent=record.adjacent_object_id.clone().unwrap_or_default();
                        let adjacent_name=p.rooms.iter().flat_map(|r|r.runs.iter()).flat_map(|r|r.cabinets.iter().map(|c|(&c.id,&c.name)).chain(r.appliance_openings.iter().map(|o|(&o.id,&o.name)))).chain(p.rooms.iter().flat_map(|r|r.obstacles.iter().map(|o|(&o.id,&o.name)))).find(|(id,_)|**id==adjacent).map(|(_,name)|name.as_str()).unwrap_or(if adjacent.is_empty(){"Wall end / site"}else{"Reference unavailable"});
                        let chooser=egui::ComboBox::from_id_salt(("clearance.adjacent",side as u8)).width((ui.available_width()-8.).max(100.)).truncate().selected_text(adjacent_name).show_ui(ui,|ui|{
                            ui.selectable_value(&mut adjacent,String::new(),"Wall / island end");
                            if let Some((room,run,_))=p.cabinet(&id){for c in run.cabinets.iter().filter(|c|c.id!=id){ui.selectable_value(&mut adjacent,c.id.clone(),&c.name);}for o in &run.appliance_openings{ui.selectable_value(&mut adjacent,o.id.clone(),&o.name);}for o in &room.obstacles{ui.selectable_value(&mut adjacent,o.id.clone(),&o.name);}}
                        });self.remember(format!("clearance.{side:?}.adjacent"),&chooser.response);record.adjacent_object_id=(!adjacent.is_empty()).then_some(adjacent);
                        p.operating_clearances[index]=record.clone();
                        let basis=crate::clearance::verification_basis(p,&record);
                        let current=record.verified_input_basis.as_deref()==Some(basis.as_str());
                        ui.label(if current{"Evidence recorded for current inputs"}else{"Unverified / inputs changed"});
                        let valid=!record.source.trim().is_empty()&&!record.applicability.trim().is_empty()&&!record.site_condition.trim().is_empty()&&record.opening_degrees.is_some()&&record.reserved_width>=record.required_gap+record.pull_projection&&!crate::clearance::geometry_issues(p).iter().any(|i|i.entity_id==id);
                        let action=ui.add_enabled(valid && !current,egui::Button::new(if current {"Verification is current"} else {"Record site verification"}));self.remember(format!("clearance.{side:?}.verify"),&action);
                        if action.clicked(){p.operating_clearances[index].verified_input_basis=Some(basis);}
                        if !valid{ui.small("Complete source, applicability, site and opening inputs; reserve enough space and resolve overlaps.");}
                        remove=self.button(ui,&format!("clearance.{side:?}.remove"),"Remove this opening-clearance check");
                    });
                    if remove { p.operating_clearances.remove(index); }
                } else if self.button(ui,&format!("clearance.{side:?}.add"),&format!("Add {side:?} check")) {
                    p.operating_clearances.push(OperatingClearance{id:format!("clearance-{}",uuid::Uuid::new_v4()),cabinet_id:id.clone(),side,adjacent_object_id:None,reserved_width:Length::ZERO,required_gap:Length::ZERO,opening_degrees:None,pull_projection:Length::ZERO,source:String::new(),applicability:String::new(),site_condition:String::new(),verified_input_basis:None});
                }
            }
            for issue in crate::clearance::issues(p).iter().filter(|i|i.entity_id==id){ui.label(&issue.message);}
        });
        self.remember_disclosure("cabinet.clearances", &panel);
    }
    pub(super) fn run_width_chain(&mut self, ui: &mut egui::Ui, p: &Project) {
        let Some((room, run)) = crate::layout::run(p, &self.run_id) else {
            return;
        };
        let z = if self.layout_band_upper {
            run.counter_height + run.upper_gap
        } else {
            Length::ZERO
        };
        let h = if self.layout_band_upper {
            run.effective_ceiling(room.ceiling) - z - run.ceiling_allowance
        } else {
            run.base_cabinet_height()
        };
        let Some(chain) = crate::clearance::width_chain(p, &run.id, self.face, z, h) else {
            return;
        };
        ui.collapsing(format!("{} fit · {} measured · {} unused",navigation::area_kind(run.kind),self.dimension(chain.measured),self.dimension(chain.remaining)),|ui|{
            for term in chain.terms{ui.label(format!("{} · {} → {} · {}",term.name,self.dimension(term.start),self.dimension(term.end),self.dimension(term.end-term.start)));}
            ui.small("Overlapping reserves share the same space (counted once). Raw stile milling/scribe stock is extra cut stock, not additional installed width.");
            ui.small("Example: 120 in − ½ in total RIGHT fitting reserve − two ¾ in applied ends = 118 in cabinet bodies.");
            for error in chain.conflicts{ui.colored_label(Color32::from_rgb(172,66,32),error);}
        });
    }
}
