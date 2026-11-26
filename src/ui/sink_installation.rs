//! Existing sink installation records, separate from everyday basin dimensions.
use super::*;
impl DesignerApp {
    /// Preserve the existing deliberate width/depth proposal; the caller opens review.
    pub(super) fn sink_size_preview(
        &mut self,
        ui: &mut egui::Ui,
        project: &Project,
        cabinet: &mut Cabinet,
    ) -> bool {
        if cabinet.sinks.is_empty()
            || !self.button(ui, "sink.propose", "Preview cabinet size for sinks")
        {
            return false;
        }
        if cabinet.sinks.iter().any(|sink| {
            sink.minimum_cabinet.is_none()
                || sink.bowl_width.is_none()
                || sink.bowl_front_back.is_none()
                || sink.bowl_depth.is_none()
        }) {
            self.status = "Enter manufacturer minimum and bowl width, front-to-back and depth before requesting a sink proposal.".into();
            return false;
        }
        let Some(profile) = project.profile(cabinet) else {
            self.status = "Choose a construction method before sizing the sink cabinet.".into();
            return false;
        };
        let before = cabinet.clone();
        let back_t = project
            .material(&profile.back_material)
            .map_or(l("1/4"), |m| m.thickness);
        let frame_t = project
            .material(&profile.frame_material)
            .map_or(l("3/4"), |m| m.thickness);
        let inner_back = profile.back_setback + back_t;
        let centered_y = cabinet.sinks.len() == 1 && cabinet.sinks[0].center_y == cabinet.depth / 2;
        cabinet.width = cabinet
            .width
            .max(crate::planning::sink_cabinet_width(project, cabinet));
        let required_depth = cabinet
            .sinks
            .iter()
            .map(|sink| {
                let bowl_depth = sink.bowl_front_back.expect("checked above");
                let clear_depth = inner_back + bowl_depth + sink.clearance * 2 + frame_t;
                let positioned_front = if centered_y {
                    clear_depth
                } else {
                    sink.center_y + bowl_depth / 2 + sink.clearance + frame_t
                };
                clear_depth.max(positioned_front)
            })
            .max()
            .unwrap_or(cabinet.depth);
        cabinet.depth = cabinet.depth.max(required_depth);
        crate::planning::sync_sink_positions(cabinet, &before);
        if centered_y {
            cabinet.sinks[0].center_y = (inner_back + cabinet.depth - frame_t) / 2;
        }
        true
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
                    ui.checkbox(&mut sink.installation_verified,"Installation information checked against these instructions");
                            if sink.mount==SinkMount::Apron{
                                let mut defined=sink.apron.is_some();
                                let r=ui.checkbox(&mut defined,"Apron front opening specified");self.remember(format!("sink.{i}.apron.enabled"),&r);
                                if r.changed(){sink.apron=if defined{Some(ApronSpec{opening_width:sink.width,opening_height:l("9"),remove_front_stretcher:false,verified:false})}else{None};}
                                if let Some(apron)=&mut sink.apron{
                                    self.length(ui,&format!("sink.{i}.apron.width"),"Apron opening width",&mut apron.opening_width);
                                    self.length(ui,&format!("sink.{i}.apron.height"),"Apron opening height",&mut apron.opening_height);
                                    ui.checkbox(&mut apron.remove_front_stretcher,"Manufacturer requires front stretcher omission");
                                    ui.checkbox(&mut apron.verified,"Apron opening / support instructions checked");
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
                                ui.checkbox(&mut support.verified,"Manufacturer-approved support arrangement checked");
                                ui.small("This records supplied construction instructions; it does not certify a load rating.");
                            }
                            ui.small("Outside width alone does not establish cabinet fit. Enter the manufacturer's minimum and actual bowl envelope.");
                            if self.button(ui,&format!("sink.{i}.plumbing"),"+ Plumbing reservation"){sink.plumbing.push(Zone{name:"Drain / supply".into(),x:l("12"),y:l("0"),z:l("0"),width:l("8"),depth:l("12"),height:l("24")});}
                            for (zi,z) in sink.plumbing.iter_mut().enumerate(){
                                ui.collapsing(format!("Plumbing zone {}",zi+1),|ui|{
                                    ui.text_edit_singleline(&mut z.name);
                                    for (label,v) in [("x",&mut z.x),("y",&mut z.y),("z",&mut z.z),("Width",&mut z.width),("Depth",&mut z.depth),("Height",&mut z.height)]{self.length(ui,&format!("sink.{i}.zone.{zi}.{label}"),label,v);}
                                });
                            }

                });
            }
        });
        self.remember("cabinet.sink_installation", &panel.header_response);
    }
}
fn sink_mount_name(mount: SinkMount) -> &'static str {
    match mount {
        SinkMount::DropIn => "Drop-in",
        SinkMount::Undermount => "Undermount",
        SinkMount::Apron => "Apron / farmhouse",
    }
}
