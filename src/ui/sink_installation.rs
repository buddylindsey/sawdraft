//! Existing sink installation records, separate from everyday basin dimensions.
use super::*;
impl DesignerApp {
    fn sink_check(
        &mut self,
        ui: &mut egui::Ui,
        sink_id: &str,
        check: crate::application::SinkCheck,
        value: &mut bool,
        label: &str,
    ) {
        let response = ui.checkbox(value, label);
        self.remember(format!("sink.{sink_id}.check.{check:?}"), &response);
        if response.changed() {
            self.sink_checks
                .push(self.session.sink_check_request(sink_id, check, *value));
        }
    }

    pub(super) fn sink_size_preview(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        cabinet: &mut Cabinet,
    ) -> Option<Vec<String>> {
        if cabinet.sinks.is_empty()
            || !self.button(ui, "sink.propose", "Preview cabinet size for sinks")
        {
            return None;
        }
        match crate::planning::propose_sink_size(project, cabinet) {
            Ok(proposal) => {
                *cabinet = proposal.cabinet;
                Some(proposal.explanation)
            }
            Err(error) => {
                self.status = error;
                None
            }
        }
    }
    pub(super) fn sink_installation_settings(
        &mut self,
        ui: &mut egui::Ui,
        cab: &mut Cabinet,
        materials: &[Material],
    ) {
        if cab.sinks.is_empty() {
            return;
        }
        let box_mid_height = cab.height / 2;
        let panel=ui.collapsing("Sink installation details",|ui| {
            ui.small("Use the sink manufacturer's instructions for mounting, supports and plumbing space. Dimensions above remain the source for basin size and position.");
            for (i,sink) in cab.sinks.iter_mut().enumerate() {
                egui::CollapsingHeader::new(format!("Sink {}",i+1)).id_salt(("sink.installation",&sink.id)).default_open(true).show(ui,|ui| {
                    ui.label("Sink model / name");let name=ui.text_edit_singleline(&mut sink.name);self.remember(format!("sink.{i}.name"),&name);
                    let mount=egui::ComboBox::from_id_salt(("sink.mount",&sink.id)).selected_text(sink_mount_name(sink.mount)).show_ui(ui,|ui| {
                        for kind in [SinkMount::DropIn,SinkMount::Undermount,SinkMount::Apron] {ui.selectable_value(&mut sink.mount,kind,sink_mount_name(kind));}
                    });self.remember(format!("sink.{i}.mount"),&mount.response);
                    self.optional_length(ui,&format!("sink.{i}.drop"),"Bowl depth below rim",&mut sink.bowl_depth);
                    self.length(ui,&format!("sink.{i}.clearance"),"Required clearance around bowl",&mut sink.clearance);
                    ui.label("Manufacturer installation instructions / reference");let source=ui.text_edit_singleline(&mut sink.source);self.remember(format!("sink.{i}.source"),&source);
                    self.sink_check(ui, &sink.id, crate::application::SinkCheck::Installation, &mut sink.installation_verified, "Installation information checked against these instructions");
                            if sink.mount==SinkMount::Apron{
                                let mut defined=sink.apron.is_some();
                                let r=ui.checkbox(&mut defined,"Apron front opening specified");self.remember(format!("sink.{i}.apron.enabled"),&r);
                                if r.changed(){sink.apron=if defined{Some(ApronSpec{opening_width:sink.width,opening_height:l("9"),remove_front_stretcher:false,verified:false})}else{None};}
                                if let Some(apron)=&mut sink.apron{
                                    self.length(ui,&format!("sink.{i}.apron.width"),"Apron opening width",&mut apron.opening_width);
                                    self.length(ui,&format!("sink.{i}.apron.height"),"Apron opening height",&mut apron.opening_height);
                                    ui.checkbox(&mut apron.remove_front_stretcher,"Manufacturer requires front stretcher omission");
                                    self.sink_check(ui, &sink.id, crate::application::SinkCheck::Apron, &mut apron.verified, "Apron opening / support instructions checked");
                                }
                            }
                            let mut support_defined=sink.support.is_some();
                            let r=ui.checkbox(&mut support_defined,"Sink support arrangement specified");self.remember(format!("sink.{i}.support.enabled"),&r);
                            if r.changed(){
                                sink.support=if support_defined{
                                    materials.iter().find(|m|m.kind==MaterialKind::Sheet).map(|m|SinkSupport{material_id:m.id.clone(),width:l("3"),thickness:m.thickness,elevation:l("24"),verified:false,notes:String::new()})
                                }else{None};
                            }
                            if let Some(support)=&mut sink.support{
                                ui.label("Support stock");
                                egui::ComboBox::from_id_salt(format!("sink.{i}.support.material")).selected_text(materials.iter().find(|m|m.id==support.material_id).map(|m|m.name.as_str()).unwrap_or("Choose support material")).show_ui(ui,|ui|{
                                    for material in materials{if ui.selectable_value(&mut support.material_id,material.id.clone(),&material.name).changed(){support.thickness=material.thickness;}}
                                });
                                self.length(ui,&format!("sink.{i}.support.width"),"Support member width",&mut support.width);
                                self.length(ui,&format!("sink.{i}.support.thickness"),"Actual support thickness",&mut support.thickness);
                                self.length(ui,&format!("sink.{i}.support.elevation"),"Support height above box bottom",&mut support.elevation);
                                ui.label("Mounting / load / installation reference");ui.text_edit_multiline(&mut support.notes);
                                self.sink_check(ui, &sink.id, crate::application::SinkCheck::Support, &mut support.verified, "Manufacturer-approved support arrangement checked");
                                ui.small("This records supplied construction instructions; it does not certify a load rating.");
                            }
                            ui.small("Outside width alone does not establish cabinet fit. Enter the manufacturer's minimum and actual bowl envelope.");
                            if self.button(ui,&format!("sink.{i}.plumbing"),"+ Plumbing reservation"){sink.plumbing.push(Zone{name:"Drain / supply".into(),x:sink.center_x,y:sink.center_y,z:box_mid_height,width:Length::ZERO,depth:Length::ZERO,height:Length::ZERO});}
                            let mut remove_zone = None;
                            for (zi,z) in sink.plumbing.iter_mut().enumerate(){
                                let zone_panel=ui.collapsing(format!("Plumbing zone {}",zi+1),|ui|{
                                    if z.width <= Length::ZERO || z.depth <= Length::ZERO || z.height <= Length::ZERO { ui.small("Enter the measured size and position. An empty reservation is not installation evidence."); }
                                    let name=ui.text_edit_singleline(&mut z.name);
                                    self.remember(format!("sink.{i}.zone.{zi}.name"), &name);
                                    for (key,label,v) in [("x","From box left",&mut z.x),("y","From box rear",&mut z.y),("z","Above box bottom",&mut z.z),("Width","Width",&mut z.width),("Depth","Depth",&mut z.depth),("Height","Height",&mut z.height)]{self.length(ui,&format!("sink.{i}.zone.{zi}.{key}"),label,v);}
                                    if self.button(ui,&format!("sink.{i}.zone.{zi}.remove"),"Remove plumbing reservation") { remove_zone=Some(zi); }
                                });
                                self.remember_disclosure(format!("sink.{i}.zone.{zi}.open"), &zone_panel);
                            }
                            if let Some(index)=remove_zone { sink.plumbing.remove(index); }

                });
            }
        });
        self.remember_disclosure("cabinet.sink_installation", &panel);
    }
}
fn sink_mount_name(mount: SinkMount) -> &'static str {
    match mount {
        SinkMount::DropIn => "Drop-in",
        SinkMount::Undermount => "Undermount",
        SinkMount::Apron => "Apron / farmhouse",
    }
}
