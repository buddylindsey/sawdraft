// Construction primitives keep assembly references and machining dimensions explicit.
#![allow(clippy::too_many_arguments)]
use crate::{
    construction::{EffectiveConstruction, MaterialRole},
    measure::Length,
    model::*,
};

const Z: Length = Length::ZERO;
fn approved_recipe(p: &ConstructionProfile) -> bool {
    p.recipe == ConstructionRecipe::Diy2026
}
fn mm(n: i64) -> Length {
    Length::mm(n, 1)
}
fn inch(n: i64, d: i64) -> Length {
    Length::inch(n, d)
}

pub fn calculate_safely(p: &Project) -> Design {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(||calculate(p))).unwrap_or_else(|_|Design{
        issues:vec![Issue{severity:Severity::Error,entity_id:p.id.clone(),field:"construction".into(),message:"Calculation could not represent this design. Check measurement precision, dimensions and construction parameters; no parts are ready to cut.".into()}],..Design::default()
    })
}
pub fn calculate(project: &Project) -> Design {
    let mut b = Builder {
        p: project,
        d: Design::default(),
        geometry: Vec::new(),
    };
    for room in &project.rooms {
        if room.width <= Z || room.depth <= Z || room.ceiling <= Z {
            b.issue(
                Severity::Error,
                &room.id,
                "dimensions",
                "Room dimensions and ceiling must be positive.",
            );
        }
        for run in &room.runs {
            b.run(room, run);
        }
        b.scene(room);
    }
    let unresolved: std::collections::BTreeSet<_> =
        b.d.parts
            .iter()
            .filter(|part| project.material(&part.material_id).is_none())
            .map(|part| part.cabinet_id.clone())
            .collect();
    for id in unresolved {
        b.block_cabinet(&id);
        for part in &mut b.d.parts {
            if part.cabinet_id == id || part.shared_with.contains(&id) {
                part.machining.clear();
            }
        }
    }
    // Saved physical work is evidence, including when an older file is migrated on Open.
    for (id, record) in &project.progress {
        if record.state == BuildState::Planned {
            continue;
        }
        if let Some(before) = &record.original {
            let changed = b.d.parts.iter().find(|p| &p.id == id).is_none_or(|after| {
                before.material_id != after.material_id
                    || before.width != after.width
                    || before.length != after.length
                    || before.thickness != after.thickness
                    || before.finished_width != after.finished_width
                    || before.finished_length != after.finished_length
                    || before.finished_thickness != after.finished_thickness
                    || before.quantity != after.quantity
                    || before.grain != after.grain
                    || before.axes != after.axes
                    || before.machining != after.machining
            });
            if changed {
                b.issue(Severity::Warning,id,"physical_progress","Recorded cut/assembled dimensions differ from the current design. Inspect original part dimensions and build history before rework; opening or migrating a file does not change the physical wood.");
            }
        }
    }
    b.d.issues.extend(crate::clearance::issues(project));
    b.d.crowns = crate::crown::requirements(project);
    b.d.issues
        .extend(crate::crown::issues(project, &b.d.crowns));
    b.d
}
struct Builder<'a> {
    p: &'a Project,
    d: Design,
    geometry: Vec<PartGeometry>,
}
// Derived only during calculation: no persisted second geometry or preparation pass.
// Dimension dependencies are distinct from volume/position dependencies so an
// unrelated missing role cannot turn a known invalid size/collision provisional.
struct PartGeometry {
    width_resolved: bool,
    length_resolved: bool,
    volume_resolved: bool,
    illustrative_thickness: Length,
    unresolved_roles: Vec<MaterialRole>,
}
/// Classify a physical blank's own stock, separately from machining dependencies.
pub(crate) fn own_stock_role(role: &str, key: &str) -> MaterialRole {
    use MaterialRole::*;
    match role {
        "finish-panel" | "kick-finish-panel" => Finish,
        "case-back" => Back,
        "drawer-side" | "drawer-box-end" => Drawer,
        "drawer-bottom" => DrawerBottom,
        "front-panel" if key.contains("/door-") => DoorPanel,
        "front-panel" => DrawerPanel,
        _ => Case,
    }
}

impl PartGeometry {
    fn new(
        view: EffectiveConstruction<'_>,
        role: &str,
        key: &str,
        material: Option<&Material>,
        mat: &str,
    ) -> Self {
        use MaterialRole::*;
        let (width, length, position): (&[MaterialRole], &[MaterialRole], &[MaterialRole]) =
            match role {
                "finish-panel" if key == "finish-back" => {
                    if view.finish_sides().into_iter().any(|covered| covered) {
                        (&[Finish], &[], &[Finish])
                    } else {
                        (&[], &[], &[Finish])
                    }
                }
                "finish-panel" => (&[Frame], &[], &[Finish]),
                "kick-finish-panel" => (&[], &[Finish], &[Finish]),
                "case-side" => (&[Frame], &[], &[Case]),
                "case-bottom" | "case-top" => (&[Case], &[Frame], &[Case]),
                "case-back" => (&[Case], &[Case], &[Case]),
                "brace" if key.contains("top-") => (&[Case], &[], &[Case, Frame]),
                "mounting-rail" | "brace" if approved_recipe(view.profile()) => {
                    (&[Case], &[], &[Case])
                }
                "mounting-rail" | "brace" => (&[Case], &[], &[Case, Back]),
                "partition" => (&[Back, Frame], &[Case], &[Case, Back]),
                "shelf" | "fixed-shelf" => (&[Case], &[Back, Frame], &[Case, Back]),
                "drawer-side" => (&[], &[], &[Drawer]),
                "drawer-box-end" => (&[Drawer], &[], &[Drawer]),
                "drawer-bottom" => (&[Drawer], &[Drawer], &[Drawer]),
                "sink-support" if key.ends_with("support-front") => (&[Case], &[], &[Case, Frame]),
                "sink-support" => (&[Case], &[], &[Case, Back]),
                "platform"
                    if (view.finish_base_faces()[0] || view.finish_base_faces()[3])
                        && key.contains("/cross-") =>
                {
                    (&[], &[Case, Finish], &[Case, Finish])
                }
                "platform"
                    if (view.finish_base_faces()[0] && key.ends_with("-front"))
                        || (view.finish_base_faces()[3] && key.ends_with("-rear")) =>
                {
                    (&[], &[], &[Case, Finish])
                }
                "platform" if key.contains("/cross-") => (&[], &[Case], &[Case]),
                "platform" => (&[], &[], &[Case]),
                "front-spacer" => (&[], &[], &[DrawerPanel, Frame]),
                "edge-band" => (&[Case, Back], &[Case, Back], &[Case, Back]),
                _ => (&[], &[], &[]),
            };
        // Keep buying dependencies beside the authoritative geometry dependencies.
        let material_role = own_stock_role(role, key);
        let mut unresolved_roles: Vec<_> = width
            .iter()
            .chain(length)
            .chain(position)
            .copied()
            .chain((view.material_id(material_role) == mat).then_some(material_role))
            .filter(|role| view.family_id(*role).is_some() && view.material(*role).is_none())
            .collect();
        unresolved_roles.sort();
        unresolved_roles.dedup();
        let width_resolved = view.geometry_resolved(width);
        let length_resolved = view.geometry_resolved(length);
        let illustrative_thickness = material.map(|m| m.thickness).unwrap_or_else(|| {
            // A general family can be unresolved for several different nominal
            // roles at once; its ID alone cannot identify the reference thickness.
            if view.material_id(material_role) == mat {
                view.planning_thickness(material_role)
            } else {
                Z
            }
        });
        Self {
            unresolved_roles,
            width_resolved,
            length_resolved,
            volume_resolved: material.is_some()
                && width_resolved
                && length_resolved
                && view.geometry_resolved(position),
            illustrative_thickness,
        }
    }
}
impl Builder<'_> {
    fn machining_requirement(
        &mut self,
        i: usize,
        view: EffectiveConstruction<'_>,
        role: MaterialRole,
    ) {
        if let Some(family_id) = view.family_id(role)
            && view.material(role).is_none()
        {
            let requirements = self
                .d
                .unresolved_plywood
                .entry(self.d.parts[i].id.clone())
                .or_default();
            if !requirements
                .iter()
                .any(|r| r.role == role && r.family_id == family_id)
            {
                requirements.push(UnresolvedPlywoodRequirement {
                    family_id: family_id.into(),
                    role,
                    nominal_thickness: view.nominal_thickness(role),
                });
            }
        }
    }
    fn issue(&mut self, severity: Severity, id: &str, field: &str, message: impl Into<String>) {
        self.d.issues.push(Issue {
            severity,
            entity_id: id.into(),
            field: field.into(),
            message: message.into(),
        });
    }
    fn material_t(&self, id: &str) -> Length {
        self.p.material(id).map(|m| m.thickness).unwrap_or(Z)
    }
    fn part(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        key: &str,
        name: &str,
        role: &str,
        mat: &str,
        w: Length,
        len: Length,
        origin: [Length; 3],
        axes: [Axis; 2],
        step: u32,
    ) -> usize {
        let p = construction.profile();
        let material = self.p.material(mat);
        let t = material.map(|m| m.thickness).unwrap_or(Z);
        let geometry = PartGeometry::new(construction, role, key, material, mat);
        let valid = w > Z && len > Z && t > Z && geometry.volume_resolved;
        if let Some(family) = self.p.plywood_families.iter().find(|f| f.id == mat) {
            self.issue(Severity::Provisional, &c.id, "plywood_variant", format!(
                "{name}: selected plywood family {} ({}) has no required nominal variant. Geometry is for planning only; actual thickness is unresolved.", family.name, family.id));
        }
        if w <= Z
            || len <= Z
            || (material.is_some() && t <= Z)
            || (material.is_none() && !self.p.plywood_families.iter().any(|f| f.id == mat))
        {
            self.issue(
                if (w <= Z && geometry.width_resolved)
                    || (len <= Z && geometry.length_resolved)
                    || (material.is_some() && t <= Z)
                    || (material.is_none() && !self.p.plywood_families.iter().any(|f| f.id == mat))
                {
                    Severity::Error
                } else {
                    Severity::Provisional
                },
                &c.id,
                "parts",
                format!(
                    "{name}: positive dimensions and an actual material thickness are required."
                ),
            );
        }
        let ready = valid && p.verified && !p.source.trim().is_empty();
        let allowance = if matches!(role, "finish-panel" | "kick-finish-panel") {
            construction.finish_trim()
        } else {
            p.edge_allowance.max(Z)
        };
        let i = self.d.parts.len();
        let requirements: Vec<_> = geometry
            .unresolved_roles
            .iter()
            .map(|&role| UnresolvedPlywoodRequirement {
                family_id: construction
                    .family_id(role)
                    .expect("unresolved family requirement")
                    .into(),
                role,
                nominal_thickness: construction.nominal_thickness(role),
            })
            .collect();
        if !requirements.is_empty() {
            self.d
                .unresolved_plywood
                .insert(crate::bookcase::part_id(run, c, key), requirements);
        }
        self.geometry.push(geometry);
        self.d.parts.push(Part{
            id:crate::bookcase::part_id(run,c,key),cabinet_id:c.id.clone(),run_id:run.id.clone(),room_id:room.id.clone(),
            name:name.into(),role:role.into(),material_id:mat.into(),width:w+allowance*2,length:len+allowance*2,thickness:t,
            finished_width:w,finished_length:len,finished_thickness:None,quantity:1,grain:material.map(|m|m.grain).unwrap_or(Grain::Any),
            allow_rotation:material.is_some_and(|m|m.grain==Grain::Any),origin,axes,machining:vec![],ready,
            notes:vec![format!("Construction {} revision {}. Raw blank includes {} allowance at every edge; final dimensions exclude it.",p.id,p.revision,allowance)],
            assembly_step:step,shared_with:vec![],
        });
        // Only sheet edges exposed toward a cabinet front are treated automatically.
        // Frame-hidden case edges and framed/decorative panel edges are intentionally excluded.
        if matches!(role, "shelf" | "fixed-shelf" | "applied-panel")
            && material.is_some_and(|m| m.kind == MaterialKind::Sheet)
            && let Some(edge_id) = construction.edge_material_id()
            && let Some(edge_axis) = axes.iter().position(|a| *a == Axis::Y)
        {
            let edge = self.p.material(edge_id);
            let band = edge.map(|m| m.thickness).unwrap_or(Z);
            let dimension = if edge_axis == 0 { w } else { len };
            if edge.is_none_or(|m| m.kind != MaterialKind::Edging) || band <= Z || band >= dimension
            {
                self.issue(Severity::Error,&c.id,"edge_material","Front edge treatment requires a selected edging material with a positive thickness smaller than the panel.");
                self.d.parts[i].ready = false;
            } else {
                if edge_axis == 0 {
                    self.d.parts[i].finished_width = w - band;
                    self.d.parts[i].width = w - band + allowance * 2;
                } else {
                    self.d.parts[i].finished_length = len - band;
                    self.d.parts[i].length = len - band + allowance * 2;
                }
                let mut edge_origin = origin;
                edge_origin[1] = origin[1] + dimension - band;
                let (ew, el, ea) = if edge_axis == 0 {
                    (t, len, [Axis::X, axes[1]])
                } else {
                    (t, w, [Axis::Z, axes[0]])
                };
                let edge_part = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{key}/front-edge"),
                    &format!("{name} front edging"),
                    "edge-band",
                    edge_id,
                    ew,
                    el,
                    edge_origin,
                    ea,
                    step,
                );
                self.d.parts[edge_part].notes.push(format!("Glue to the visible front edge after trimming the substrate. Finished assembly retains {} × {}; band thickness {} is deducted from the substrate before separate trim allowance.",w,len,band));
                self.d.parts[i].notes.push(format!("Front edge substrate is reduced by {} for edging {}; assembled finished envelope remains {} × {}.",band,edge_id,w,len));
            }
        }
        i
    }
    fn mach(
        &mut self,
        i: usize,
        kind: &str,
        face: &str,
        x: Length,
        y: Length,
        w: Length,
        len: Length,
        depth: Length,
        note: impl Into<String>,
    ) {
        self.d.parts[i].machining.push(Machining {
            kind: kind.into(),
            face: face.into(),
            x,
            y,
            width: w,
            length: len,
            depth,
            note: note.into(),
        });
    }
    // A hardware tree is expanded centrally; callers emit the selected root exactly once.
    fn hw(&mut self, c: &Cabinet, id: &str, q: u32, purpose: &str, ready: bool) -> bool {
        let mut uses = vec![];
        let valid = self.expand_hardware(c, id, q, purpose, &mut vec![], &mut uses);
        for (id, quantity, purpose) in uses {
            self.d.hardware.push(HardwareUse {
                hardware_id: id,
                cabinet_id: c.id.clone(),
                quantity,
                purpose,
                ready: ready && valid,
            });
        }
        valid
    }
    fn expand_hardware(
        &mut self,
        c: &Cabinet,
        id: &str,
        q: u32,
        purpose: &str,
        path: &mut Vec<String>,
        uses: &mut Vec<(String, u32, String)>,
    ) -> bool {
        if q == 0 {
            return true;
        }
        if path.iter().any(|v| v == id) {
            self.issue(Severity::Provisional,&c.id,"hardware",format!("Hardware accessory cycle at '{id}'; resolve the catalog dependency before fabrication."));
            return false;
        }
        let Some(h) = self.p.hardware_item(id) else {
            self.issue(
                Severity::Provisional,
                &c.id,
                "hardware",
                format!("Missing hardware '{id}' for {purpose}."),
            );
            uses.push((id.into(), q, purpose.into()));
            return false;
        };
        let geometric = matches!(
            h.kind,
            HardwareKind::Slide | HardwareKind::Hinge | HardwareKind::ShelfPin
        );
        let mut valid = !geometric || h.verified;
        if !valid {
            self.issue(
                Severity::Provisional,
                &c.id,
                "hardware",
                format!("Verify dimensional hardware '{id}' for {purpose}."),
            );
        }
        uses.push((id.into(), q, purpose.into()));
        path.push(id.into());
        for accessory in &h.accessories {
            if let Some(quantity) = q.checked_mul(accessory.quantity) {
                valid &= self.expand_hardware(
                    c,
                    &accessory.hardware_id,
                    quantity,
                    "required accessory",
                    path,
                    uses,
                );
            } else {
                self.issue(
                    Severity::Provisional,
                    &c.id,
                    "hardware",
                    format!("Accessory quantity overflow under '{id}'; reduce catalog quantities."),
                );
                valid = false;
            }
        }
        path.pop();
        valid
    }
    fn block_since(&mut self, start: usize) {
        for p in &mut self.d.parts[start..] {
            p.ready = false;
        }
    }
    fn run(&mut self, room: &Room, run: &Run) {
        if run.external_top_thickness < Z {
            self.issue(
                Severity::Error,
                &run.id,
                "external_top_thickness",
                "Countertop thickness cannot be negative.",
            );
        }
        if run.effective_ceiling(room.ceiling) <= Z {
            self.issue(
                Severity::Error,
                &run.id,
                "ceiling",
                "Ceiling height must be positive.",
            );
        }
        if run.length <= Z {
            self.issue(
                Severity::Error,
                &run.id,
                "length",
                "Run length must be positive.",
            );
        }
        if ![0, 90, 180, 270].contains(&run.rotation.rem_euclid(360)) {
            self.issue(
                Severity::Error,
                &run.id,
                "rotation",
                "Supported straight runs use 0, 90, 180 or 270 degrees.",
            );
        }
        if run.filler_left < Z || run.filler_right < Z || run.fitting_allowance < Z {
            self.issue(
                Severity::Error,
                &run.id,
                "fillers",
                "Fillers and fitting allowance cannot be negative.",
            );
        }
        for c in &run.cabinets {
            self.cabinet(room, run, c);
        }
        for opening in &run.appliance_openings {
            self.enclosure_panels(room, run, opening);
        }
        for row in [0, 1] {
            let cs: Vec<_> = run.cabinets.iter().filter(|c| c.row == row).collect();
            if cs.is_empty() {
                if run.platform_spans.is_some() {
                    self.platform(room, run, row);
                }
                continue;
            }
            let extent = cs
                .iter()
                .map(|c| c.offset + c.width + crate::placement::side_overhangs(self.p, c)[1])
                .max()
                .unwrap_or(Z)
                + run.filler_right;
            let left = cs
                .iter()
                .map(|c| c.offset - crate::placement::side_overhangs(self.p, c)[0])
                .min()
                .unwrap_or(Z);
            let mut fit_invalid = false;
            let reserve = (run.fitting_allowance - (left - run.filler_left).max(Z)).max(Z);
            let extent = extent + reserve;
            if left < run.filler_left {
                fit_invalid = true;
                self.issue(Severity::Error,&run.id,"fit","Left filler/end panel overlaps the first cabinet; move its offset to leave the required space.");
            }
            if extent > run.length {
                fit_invalid = true;
                self.issue(Severity::Error,&run.id,"fit",format!("Row {} occupies {} including right filler, end panels and allowance, exceeding run {}.",row+1,extent,run.length));
            }
            for (i, c) in cs.iter().enumerate() {
                for other in cs.iter().skip(i + 1) {
                    let a = c.offset - crate::placement::side_overhangs(self.p, c)[0];
                    let ar = c.offset + c.width + crate::placement::side_overhangs(self.p, c)[1];
                    let x = other.offset - crate::placement::side_overhangs(self.p, other)[0];
                    let xr = other.offset
                        + other.width
                        + crate::placement::side_overhangs(self.p, other)[1];
                    let (z, h) = self.elevation_height(run, c);
                    let (oz, oh) = self.elevation_height(run, other);
                    if intersects(a, ar, x, xr) && intersects(z, z + h, oz, oz + oh) {
                        self.issue(
                            Severity::Error,
                            &other.id,
                            "offset",
                            format!("Cabinet or applied panel overlaps {}.", c.name),
                        );
                        self.block_cabinet(&other.id);
                        self.block_cabinet(&c.id);
                    }
                }
            }
            if run.platform.enabled || run.platform_spans.is_some() {
                self.platform(room, run, row);
            }
            self.fillers(room, run, row);
            if fit_invalid {
                for cabinet in &cs {
                    self.block_cabinet(&cabinet.id);
                }
            }
        }
        for issue in crate::layout::conflicts(self.p, &run.id) {
            if issue.severity != Severity::Warning {
                self.block_cabinet(&issue.entity_id);
                if issue.entity_id == run.id {
                    for c in &run.cabinets {
                        self.block_cabinet(&c.id);
                    }
                }
                for c in &run.cabinets {
                    if c.above_appliance
                        .as_ref()
                        .is_some_and(|link| link.opening_id == issue.entity_id)
                        || run.built_ins.iter().any(|g| {
                            g.id == issue.entity_id
                                && g.columns.iter().any(|col| col.modules.contains(&c.id))
                        })
                    {
                        self.block_cabinet(&c.id);
                    }
                }
            }
            self.d.issues.push(issue);
        }
    }
    fn panel_t(&self, c: &Cabinet, s: Surface) -> Length {
        crate::placement::panel_thickness(self.p, c, s)
    }

    fn elevation_height(&self, r: &Run, c: &Cabinet) -> (Length, Length) {
        if c.kind == CabinetKind::Upper {
            (c.mount_height, c.height)
        } else {
            let base = crate::placement::base_height(r, c);
            (base, c.height - base)
        }
    }
    fn block_cabinet(&mut self, id: &str) {
        for p in &mut self.d.parts {
            if p.cabinet_id == id || p.shared_with.iter().any(|shared| shared == id) {
                p.ready = false;
            }
        }
        for h in &mut self.d.hardware {
            if h.cabinet_id == id {
                h.ready = false;
            }
        }
    }
    fn cabinet(&mut self, room: &Room, run: &Run, c: &Cabinet) {
        let start = self.d.parts.len();
        let Some(construction) = self.p.construction(c) else {
            self.issue(
                Severity::Error,
                &c.id,
                "profile_id",
                "Choose an embedded construction profile.",
            );
            return;
        };
        let p = construction.profile();
        let t = construction.planning_thickness(MaterialRole::Case);
        let bt = construction.planning_thickness(MaterialRole::Back);
        let ft = construction.planning_thickness(MaterialRole::Frame);
        let case_known = construction.material(MaterialRole::Case).is_some();
        let case_min = construction.thickness(MaterialRole::Case).known();
        let back_min = construction.thickness(MaterialRole::Back).known();
        let (elevation, h) = self.elevation_height(run, c);
        let w = c.width;
        let il = p.case_inset_left;
        let ir = p.case_inset_right;
        let cw = w - il - ir;
        let apron = supported_apron(c).cloned();
        if il < Z
            || ir < Z
            || cw <= Z
            || cw <= case_min * 2
            || il + case_min > p.frame_width
            || ir + case_min > p.frame_width
            || c.scribe_left < Z
            || c.scribe_right < Z
        {
            self.issue(Severity::Error,&c.id,"case_inset","Case insets and scribe blanks must be nonnegative, leave a usable carcass and keep each side behind its frame stile.");
        }
        if c.square_top_doors
            && (crate::upper_layout::resolved_top_box_height(self.p, room, c) != Ok(c.height))
        {
            self.issue(Severity::Error,&c.id,"square_top_doors","The small upper must retain its configured top height; resize the stack through its shared sizing operation.");
        }
        if c.kind == CabinetKind::Tall
            && c.omit_tall_middle_shelf
            && !crate::bookcase::is_member(run, &c.id)
        {
            self.issue(Severity::Provisional, &c.id, "tall_middle", "This standalone tall box omits the recipe's structural middle shelf. Confirm its structural and installation method before building.");
        }
        let d = c.depth - ft;
        let f = p.frame_width;
        let g = p.back_groove_depth;
        let r = p.case_rabbet_depth;
        let approved = p.recipe == ConstructionRecipe::Diy2026;
        let back_y = p.back_setback;
        let inner_back = back_y + bt;
        let inside_depth = c.depth - inner_back;
        if !p.verified || p.source.trim().is_empty() {
            self.issue(
                Severity::Provisional,
                &c.id,
                "profile",
                "Construction profile needs verified source evidence.",
            );
        }
        if c.width <= Z
            || h <= Z
            || d <= Z
            || (t <= Z && construction.family_id(MaterialRole::Case).is_none())
            || ft <= Z
            || (case_known && f < t)
            || c.row > 1
            || c.offset < Z
            || elevation < Z
        {
            self.issue(Severity::Error,&c.id,"dimensions","Cabinet dimensions, frame width, position and material thickness must form a positive supported assembly.");
        }
        if c.row == 1 && run.kind != RunKind::Island {
            self.issue(
                Severity::Error,
                &c.id,
                "row",
                "Opposing row is only supported for an island.",
            );
        }
        if c.width < c.min_width || c.width > c.max_width {
            self.issue(
                Severity::Error,
                &c.id,
                "width",
                "Cabinet width is outside its specified editable limits.",
            );
        }
        if elevation + h > run.effective_ceiling(room.ceiling) - run.ceiling_allowance {
            self.issue(
                Severity::Error,
                &c.id,
                "height",
                "Cabinet exceeds the ceiling installation envelope.",
            );
        }
        if c.kind == CabinetKind::Upper
            && c.above_appliance.is_none()
            && !run
                .built_ins
                .iter()
                .any(|g| g.columns.iter().any(|col| col.modules.contains(&c.id)))
            && c.mount_height < run.counter_height + run.upper_gap
        {
            self.issue(
                Severity::Warning,
                &c.id,
                "mount_height",
                "Upper is below the run's countertop reference plus upper gap.",
            );
        }
        if g <= Z
            || (!approved && r <= Z)
            || back_y < Z
            || (case_known && (g >= t || (!approved && r >= t)))
            || back_y + back_min >= d
        {
            self.issue(Severity::Error,&c.id,"joinery","Back groove, bottom rabbet or rear setback is incompatible with actual case material.");
        }
        if approved && (h < inch(8, 1) || (case_known && (back_y < t || h < t * 2 + inch(8, 1)))) {
            self.issue(Severity::Error, &c.id, "joinery", "The approved recipe needs room for both 4-inch mounting rails and a rear recess at least as thick as the rails.");
        }
        let enclosed = matches!(c.kind, CabinetKind::Upper | CabinetKind::Tall);
        if approved && !enclosed && (back_y + back_min > inch(4, 1) || d < inch(8, 1)) {
            self.issue(Severity::Error, &c.id, "joinery", "The captured-back groove must fit completely within the 4-inch rear top brace, and the front/rear top braces must not overlap.");
        }
        for (side, x) in [("left", il), ("right", il + cw - t)] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("case-{side}"),
                &format!("{side} carcass side"),
                "case-side",
                construction.material_id(MaterialRole::Case),
                d,
                h,
                [x, Z, Z],
                [Axis::Y, Axis::Z],
                1,
            );
            self.machining_requirement(i, construction, MaterialRole::Back);
            self.mach(
                i,
                "groove",
                "inside",
                back_y,
                Z,
                bt,
                h,
                g,
                "Back groove measured from rear edge; use actual back thickness.",
            );
            if approved {
                self.mach(i,"pocket_joint","inside_front_edge",d,Z,ft,h,Z,"Glue bare mating edges and pocket-screw plywood to back of walnut face frame. Set jig and screw length for actual stock; no freehand hole centers specified.");
            }
            if !enclosed && !approved {
                self.mach(i,"rabbet","inside",Z,Z,d,t,r,"Bottom-edge rabbet: width equals bottom thickness; depth is profile engagement.");
            } else {
                self.mach(i,"pocket_joint","inside",Z,Z,d,t,Z,"Top/bottom butt between sides; drill mating panel pocket holes for actual thickness.");
            }
        }
        let bottom_w = if enclosed || approved {
            cw - t * 2
        } else {
            cw - t * 2 + r * 2
        };
        let bottom_x = il + if enclosed || approved { t } else { t - r };
        let i = self.part(
            room,
            run,
            c,
            construction,
            "case-bottom",
            "carcass bottom",
            "case-bottom",
            construction.material_id(MaterialRole::Case),
            bottom_w,
            d,
            [bottom_x, Z, Z],
            [Axis::X, Axis::Y],
            2,
        );
        self.machining_requirement(i, construction, MaterialRole::Back);
        self.mach(
            i,
            "groove",
            "top",
            Z,
            back_y,
            bottom_w,
            bt,
            g,
            "Back sits in coordinated rear groove.",
        );
        if enclosed || approved {
            self.mach(i,"pocket_holes","underside",Z,Z,t,d,Z,"3/4 inch stock example: 1-1/4 inch pocket screws; reset jig/screw for actual stock.");
        }
        if enclosed {
            let i = self.part(
                room,
                run,
                c,
                construction,
                "case-top",
                "enclosed carcass top",
                "case-top",
                construction.material_id(MaterialRole::Case),
                cw - t * 2,
                d,
                [il + t, Z, h - t],
                [Axis::X, Axis::Y],
                3,
            );
            self.machining_requirement(i, construction, MaterialRole::Back);
            self.mach(
                i,
                "groove",
                "underside",
                Z,
                back_y,
                cw - t * 2,
                bt,
                g,
                "Back top groove.",
            );
            if approved {
                self.mach(i,"pocket_holes","top",Z,Z,t,d,Z,"Glue and pocket-screw top ends between full-height sides. Conceal holes on the case exterior; set jig and screws for actual stock.");
            }
            let rail_width = if approved { inch(4, 1) } else { inch(7, 2) };
            for (name, z) in [("upper", h - t - rail_width), ("lower", t)] {
                let i = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("mount-rail-{name}"),
                    &format!("{name} rear mounting rail"),
                    "mounting-rail",
                    construction.material_id(MaterialRole::Case),
                    cw - t * 2,
                    rail_width,
                    [il + t, if approved { back_y - t } else { inner_back }, z],
                    [Axis::X, Axis::Z],
                    3,
                );
                self.mach(i,"pocket_holes","rear",Z,Z,t,rail_width,Z,if approved {"Glue and pocket-screw rail ends to sides. Mounting fasteners pass through captured back and rail into verified studs/blocking; select site-specific fasteners."} else {"Attach ends to case sides; fastening into wall must pass through rail into verified studs."});
            }
            self.issue(Severity::Warning,&c.id,"mounting","Verify wall substrate, stud locations, fastener schedule and installed loads on site; no structural capacity is certified by this plan.");
            let mount_ready = c.mounting_fasteners.is_some();
            if !mount_ready {
                self.issue(Severity::Provisional,&c.id,"mounting_fasteners","Enter the site-confirmed wall mounting fastener quantity; four is a provisional purchasing allowance.");
            }
            self.hw(
                c,
                "mounting-screw",
                c.mounting_fasteners.unwrap_or(4),
                "wall stud fastening",
                mount_ready,
            );
        } else {
            // Top-front/rear stretchers horizontal; rear lower rail vertical.
            for (name, y, z, axes, bw, bl) in [
                (
                    "top-front",
                    d - inch(4, 1),
                    h - t,
                    [Axis::X, Axis::Y],
                    cw - t * 2,
                    inch(4, 1),
                ),
                (
                    "top-back",
                    Z,
                    h - t,
                    [Axis::X, Axis::Y],
                    cw - t * 2,
                    inch(4, 1),
                ),
                (
                    "rear-upper",
                    if approved { back_y - t } else { inner_back },
                    h - inch(4, 1) - t,
                    [Axis::X, Axis::Z],
                    cw - t * 2,
                    inch(4, 1),
                ),
                (
                    "rear-lower",
                    if approved { back_y - t } else { inner_back },
                    t,
                    [Axis::X, Axis::Z],
                    cw - t * 2,
                    inch(4, 1),
                ),
            ] {
                if name == "top-front" && apron.as_ref().is_some_and(|a| a.remove_front_stretcher) {
                    continue;
                }
                let i = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("brace-{name}"),
                    &format!("{name} brace"),
                    "brace",
                    construction.material_id(MaterialRole::Case),
                    bw,
                    bl,
                    [il + t, y, z],
                    axes,
                    3,
                );
                self.mach(i,"pocket_holes","ends",Z,Z,t,bl,Z,"Glue and pocket screw brace ends; rear braces accept installation fastening into studs.");
                if name == "top-back" {
                    self.machining_requirement(i, construction, MaterialRole::Back);
                    self.mach(i,"groove","underside",Z,back_y,bw,bt,g,"Back top edge engages this coordinated underside groove; stop at the same top groove plane as the side grooves.");
                }
            }
        }
        let back = self.part(
            room,
            run,
            c,
            construction,
            "case-back",
            "grooved carcass back",
            "case-back",
            construction.material_id(MaterialRole::Back),
            cw - t * 2 + g * 2,
            h - t * 2 + g * 2,
            [il + t - g, back_y, t - g],
            [Axis::X, Axis::Z],
            3,
        );
        self.d.parts[back].notes.push("Back groove coordinates are measured from each part's rear/bottom reference edges; dry-fit and square before attaching final brace.".into());
        let extensions = construction.finish_extensions();
        // Inner edges and rail spans retain the nominal frame datums.
        for (side, x, extension) in [
            ("left", -extensions[0], extensions[0]),
            ("right", w - f, extensions[1]),
        ] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("frame-{side}"),
                &format!("{side} face-frame stile"),
                "frame-stile",
                construction.material_id(MaterialRole::Frame),
                f + extension,
                h,
                [x, d, Z],
                [Axis::X, Axis::Z],
                4,
            );
            let scribe = if side == "left" {
                c.scribe_left
            } else {
                c.scribe_right
            };
            self.d.parts[i].width = self.d.parts[i].width + scribe;
            if scribe > Z {
                self.d.parts[i].notes.push(format!("Extra {} scribe stock is on the outer {} edge of this raw blank; trim to the recorded finished width before installation.",scribe,side));
            }
            if let Some(a) = &apron {
                let notch = ((a.opening_width - (w - f * 2)) / 2).max(Z);
                if notch > Z {
                    self.mach(i,"notch","front",if side == "left" {f+extension-notch} else {Z},h-a.opening_height,notch,a.opening_height,ft,"Remove upper inner stile edge for the centered verified apron opening; preserve the outer stile.");
                }
            }
        }
        for (name, z) in [("bottom", Z), ("top", h - f)] {
            if name == "top" && apron.is_some() {
                continue;
            }
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("frame-{name}"),
                &format!("{name} face-frame rail"),
                "frame-rail",
                construction.material_id(MaterialRole::Frame),
                f,
                w - f * 2,
                [f, d, z],
                [Axis::Z, Axis::X],
                4,
            );
            self.mach(
                i,
                "pocket_holes",
                "rear",
                Z,
                Z,
                f,
                ft,
                Z,
                "Rails butt between full-height stiles; glue and pocket screw.",
            );
        }
        let n = c.sections.len();
        if n == 0 {
            self.issue(
                Severity::Error,
                &c.id,
                "sections",
                "Add at least one front section.",
            );
        }
        let total_clear = w - f * (n as i64 + 1);
        let fixed: Length = c
            .sections
            .iter()
            .filter_map(|s| s.width)
            .fold(Z, |a, x| a + x);
        let auto = c.sections.iter().filter(|s| s.width.is_none()).count();
        if fixed > total_clear || (auto == 0 && fixed != total_clear) {
            self.issue(
                Severity::Error,
                &c.id,
                "sections.width",
                "Section clear opening widths plus frame members must exactly fill cabinet width.",
            );
        }
        let auto_w = if auto > 0 {
            (total_clear - fixed) / auto as i64
        } else {
            Z
        };
        let mut sx = f;
        let mut section_bounds = Vec::with_capacity(n);
        for (si, s) in c.sections.iter().enumerate() {
            let sw = s.width.unwrap_or(auto_w);
            if sw <= Z {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "sections.width",
                    "Each section requires a positive clear opening width.",
                );
            }
            if si > 0 {
                let x = sx - f;
                self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{}/stile", s.id),
                    "section dividing face stile",
                    "frame-stile",
                    construction.material_id(MaterialRole::Frame),
                    f,
                    h - f * 2,
                    [x, d, f],
                    [Axis::X, Axis::Z],
                    4,
                );
                let px = x + (f - t) / 2;
                self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{}/partition", s.id),
                    "section carcass partition",
                    "partition",
                    construction.material_id(MaterialRole::Case),
                    d - inner_back,
                    h - t * 2,
                    [px, inner_back, t],
                    [Axis::Y, Axis::Z],
                    3,
                );
            }
            section_bounds.push((s, sx, sw));
            sx = sx + sw + f;
        }
        // Shelf pins in an earlier column also need the partition belonging to
        // the next column. Emit every support before generating section contents.
        for (s, x, width) in section_bounds {
            self.section(
                room,
                run,
                c,
                construction,
                s,
                x,
                width,
                h,
                inside_depth,
                inner_back,
            );
        }
        if c.kind == CabinetKind::Tall
            && !c.omit_tall_middle_shelf
            && !c
                .sections
                .iter()
                .any(|s| s.shelves.iter().any(|sh| sh.kind == ShelfKind::Fixed))
        {
            // A full-width middle shelf is structural; it must not pass through section partitions.
            for s in &c.sections {
                let bounds = self
                    .d
                    .openings
                    .iter()
                    .find(|o| o.cabinet_id == c.id && o.section_id == s.id)
                    .map(|o| (o.x, o.width));
                if let Some((x, sw)) = bounds {
                    let z = h - Length::whole(24);
                    let shelf_x = if c.sections.first().is_some_and(|a| a.id == s.id) {
                        il + t
                    } else {
                        x - (f - t) / 2
                    };
                    let shelf_right = if c.sections.last().is_some_and(|a| a.id == s.id) {
                        w - ir - t
                    } else {
                        x + sw + (f - t) / 2
                    };
                    let i = self.part(
                        room,
                        run,
                        c,
                        construction,
                        &format!("{}/tall-fixed-middle", s.id),
                        "tall cabinet fixed middle shelf",
                        "fixed-shelf",
                        construction.material_id(MaterialRole::Case),
                        shelf_right - shelf_x,
                        d - inner_back,
                        [shelf_x, inner_back, z],
                        [Axis::X, Axis::Y],
                        3,
                    );
                    self.mach(i,"pocket_holes","underside",Z,Z,t,d-inner_back,Z,"Tall pantry reference includes a fixed middle panel; fasten to side/partition, check door/hinge positions.");
                }
            }
        }
        let finish_back = construction.finish_back();
        let finish_thickness = construction.thickness(MaterialRole::Finish).known();
        for ((side, surface, x), covered) in [
            (
                "left",
                c.surfaces.left,
                il - construction.planning_thickness(MaterialRole::Finish),
            ),
            ("right", c.surfaces.right, w - ir),
        ]
        .into_iter()
        .zip(construction.finish_sides())
        {
            if !covered {
                continue;
            }
            if matches!(surface, Surface::PlainPanel | Surface::DecorativePanel) {
                self.issue(Severity::Error, &c.id, "finish_panels",
                    format!("Replace the existing {side} applied panel treatment explicitly before adding a finish covering."));
                continue;
            }
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("finish-{side}"),
                &format!("cabinet finish {side}"),
                "finish-panel",
                construction.material_id(MaterialRole::Finish),
                d,
                h,
                [x, Z, Z],
                [Axis::Y, Axis::Z],
                8,
            );
            self.d.parts[i].grain = Grain::AlongLength;
            self.d.parts[i].allow_rotation = false;
        }
        if finish_back
            && matches!(
                c.surfaces.back,
                Surface::PlainPanel | Surface::DecorativePanel
            )
        {
            self.issue(Severity::Error, &c.id, "finish_panels",
                "Replace the existing back applied panel treatment explicitly before adding a finish covering.");
        } else if finish_back {
            let sides = construction.finish_sides();
            // The back spans the rear case faces plus selected side skins.
            // Missing actual stock keeps these illustrative extents provisional.
            let side_extent = construction.planning_thickness(MaterialRole::Finish);
            let [left_t, right_t] = std::array::from_fn(|i| if sides[i] { side_extent } else { Z });
            let back_width = cw + left_t + right_t;
            let i = self.part(
                room,
                run,
                c,
                construction,
                "finish-back",
                "cabinet finish back",
                "finish-panel",
                construction.material_id(MaterialRole::Finish),
                back_width,
                h,
                [il - left_t, -finish_thickness, Z],
                [Axis::X, Axis::Z],
                8,
            );
            self.d.parts[i].grain = Grain::AlongLength;
            self.d.parts[i].allow_rotation = false;
        }
        for (key, surface, x, axes, pw, pl) in [
            (
                "left",
                c.surfaces.left,
                -self.panel_t(c, c.surfaces.left),
                [Axis::Y, Axis::Z],
                c.depth,
                h,
            ),
            ("right", c.surfaces.right, w, [Axis::Y, Axis::Z], c.depth, h),
            ("back", c.surfaces.back, Z, [Axis::X, Axis::Z], w, h),
        ] {
            if matches!(surface, Surface::PlainPanel | Surface::DecorativePanel) {
                let mat = c
                    .surfaces
                    .panel_material
                    .as_deref()
                    .unwrap_or(construction.material_id(MaterialRole::Case));
                if surface == Surface::DecorativePanel {
                    let (origin, ax) = if key == "back" {
                        ([Z, -self.material_t(mat), Z], [Axis::X, Axis::Z])
                    } else {
                        ([x, Z, Z], axes)
                    };
                    self.decorative_panel(
                        room,
                        run,
                        c,
                        construction,
                        &format!("end-{key}"),
                        mat,
                        pw,
                        pl,
                        origin,
                        ax,
                    );
                } else {
                    let y = if key == "back" {
                        -self.material_t(mat)
                    } else {
                        Z
                    };
                    self.part(
                        room,
                        run,
                        c,
                        construction,
                        &format!("end-{key}"),
                        &format!("applied {key} finish panel"),
                        "applied-panel",
                        mat,
                        pw,
                        pl,
                        [x, y, Z],
                        axes,
                        8,
                    );
                }
            }
        }
        if c.sections
            .iter()
            .flat_map(|s| &s.fronts)
            .any(|front| front.kind == FrontKind::Apron)
            && apron.is_none()
        {
            self.block_since(start);
        }
        self.interior_conflicts(c, start);
        self.sinks(room, run, c, construction, h, inner_back, start);
        // Part assembly_step is a stable construction stage, not a variable recipe index.
        // Keep an empty slot when a stage is inapplicable; presentations omit that slot.
        let fronts: Vec<_> = c.sections.iter().flat_map(|s| &s.fronts).collect();
        let has_drawers = fronts.iter().any(|f| f.kind == FrontKind::Drawer);
        let has_doors = fronts
            .iter()
            .any(|f| matches!(f.kind, FrontKind::Door | FrontKind::DoorPair));
        let has_glass = fronts.iter().any(|f| f.infill == DoorInfill::Glass);
        let tall_tray = fronts.len() == 1
            && fronts[0].kind == FrontKind::Drawer
            && fronts[0].drawer_height.is_some_and(|h| {
                self.d.openings.iter().any(|o| {
                    o.front_id == fronts[0].id
                        && o.front_height > Length::whole(18)
                        && h < o.front_height / 3
                })
            });
        let mut steps=vec![
            "Carcass sides: measure actual stock, cut labeled blanks and machine the specified joints.".into(),
            "Carcass bottom: dry-fit the bottom to the sides and assemble the case square.".into(),
            "Braces and back: install the specified braces and coordinated back panel.".into(),
            "Face frame: assemble rails between stiles and attach the square frame to the case.".into(),
            if tall_tray {"Trash pullout: build the shallow tray to its box dimensions and use the selected slide template. Confirm container fit, load and anti-racking attachment of the tall front; no commercial kit is assumed.".into()}
            else if has_drawers {"Drawer boxes: machine drawer bottoms/hooks with the selected slide template; install runners, locks and boxes.".into()} else {String::new()},
            if fronts.iter().any(|f|f.kind!=FrontKind::Open) {
                if has_glass {"Glass fronts: frame allowances are provisional. Confirm final insert sizing, glass retention and frame joinery before machining these frames; wood center panels are omitted. Use supplier-approved retention and confirm hinges for actual door weight.".into()}
                else if has_doors {"Fronts: assemble the specified fronts and bore/install hinges using the selected verified product dimensions. Fit overlays, reveals and hardware; check movement before finishing.".into()}
                else {"Fronts: assemble and fit the specified fronts, overlays, reveals and hardware. Check movement before finishing.".into()}
            } else {String::new()},
            if c.kind!=CabinetKind::Upper && elevation>Z {"Kick plate and installation: level this cabinet's independent kick plate; verify site mounting before fastening through structural rails into suitable framing.".into()}
            else {"Installation: verify the specified mounting supports, site substrate and fasteners before installation.".into()},
            if self.d.parts[start..].iter().any(|part|part.assembly_step==8) {"Shelves, panels and supports: install the specified components using their machining and site details; verify sink and other supports where applicable.".into()}else{String::new()},
        ];
        if approved {
            steps[0]="Carcass: measure actual plywood, cut full-height sides and the listed rectangular panels. Machine the captured-back grooves for the actual back thickness. No bottom-edge rabbet.".into();
            steps[1]="Box joints: bottom fits between sides with its underside flush with the side ends. Glue and pocket-screw from underneath; enclosed upper tops also fit between sides. Plug exposed underside pockets.".into();
            steps[2]="Back and braces: dry-fit the back in its four grooves and square the box. Glue and pocket-screw the listed brace ends to sides. Vertical mounting rails are behind the back; wall screws pass through back and rails into verified studs/blocking.".into();
            steps[3]="Walnut face frame: glue and pocket-screw rails between full-height stiles. Glue bare mating edges and pocket-screw the plywood case to the rear of the frame; use actual-stock jig settings.".into();
            if has_drawers {
                steps[4]="Drawer boxes: glue and brad-nail butt corners with ends between full-length sides. Capture the 1/2-inch plywood bottom in actual-thickness grooves. Follow the selected runner template; side mounts do not use undermount hook/notch machining.".into();
            }
            if !has_glass && fronts.iter().any(|f| f.kind != FrontKind::Open) {
                steps[5]="Walnut Shaker fronts: glue the rail/stile stub tenons only. Leave plywood centers unglued in their grooves with the specified fit clearance; dry-fit actual material before finishing.".into();
                if has_drawers {
                    steps[5].push_str(" Drawer attachment PROTOTYPE: plane the listed spacer to its fitted thickness. Pull bolts pass through box front, spacer and center into the handle; no separate frame screws. Confirm product drilling/thread/length and bench-test retention/alignment before approving installation.");
                }
            }
        }
        self.d.assemblies.push(Assembly {
            cabinet_id: c.id.clone(),
            width: w,
            carcass_height: h,
            depth: c.depth,
            elevation,
            steps,
        });

        if self
            .d
            .issues
            .iter()
            .any(|i| i.entity_id == c.id && i.severity == Severity::Error)
        {
            self.block_since(start);
        }
    }
    fn section(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        s: &Section,
        x: Length,
        w: Length,
        h: Length,
        inside_depth: Length,
        inner_back: Length,
    ) {
        let p = construction.profile();
        let f = p.frame_width;
        let ft = construction.planning_thickness(MaterialRole::Frame);
        let t = construction.planning_thickness(MaterialRole::Case);
        let apron = supported_apron(c);
        let n = s.fronts.len();
        let clear_h = h - f * (n as i64 + 1);
        let visible_sum = clear_h + p.overlay * (n as i64 * 2);
        let fixed = s
            .fronts
            .iter()
            .filter_map(|f| {
                f.height
                    .or(f.opening_height.map(|height| height + p.overlay * 2))
            })
            .fold(Z, |a, x| a + x);
        let auto = s
            .fronts
            .iter()
            .filter(|f| f.height.is_none() && f.opening_height.is_none())
            .count();
        if n == 0
            || (apron.is_none() && (fixed > visible_sum || (auto == 0 && fixed != visible_sum)))
        {
            self.issue(Severity::Error,&c.id,"front.height","Front heights must fill the section after accounting for face-frame rails and overlays.");
        }
        let auto_h = if auto > 0 {
            (visible_sum - fixed) / auto as i64
        } else {
            Z
        };
        // Front list is top-to-bottom.
        let mut top = if apron.is_some() { h } else { h - f };
        for (fi, front) in s.fronts.iter().enumerate() {
            if front.drawer_rail_width.is_some_and(|width| {
                front.kind != FrontKind::Drawer || width <= Z || width > p.front_frame_width
            }) {
                self.issue(Severity::Error, &c.id, "drawer_rail_width",
                    "Drawer rails need a positive width no larger than the standard front frame width, on a drawer front.");
            }
            if front.infill == DoorInfill::Glass
                && !matches!(front.kind, FrontKind::Door | FrontKind::DoorPair)
            {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "infill",
                    "Glass infill is supported only for doors, not drawers or false fronts.",
                );
            }
            if front.height.is_some() && front.opening_height.is_some() {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "front.height",
                    "Choose either a visible-front lock or a clear-opening lock, not both.",
                );
            }
            let front_h = if let Some(a) = apron {
                let required = if fi == 0 {
                    a.opening_height
                } else {
                    h - a.opening_height - f * 2 + p.overlay * 2
                };
                if front.height.is_some_and(|value| value != required) {
                    self.issue(Severity::Error,&c.id,"apron","Explicit front height conflicts with the verified apron opening and lower door layout.");
                }
                required
            } else {
                front
                    .height
                    .or(front.opening_height.map(|height| height + p.overlay * 2))
                    .unwrap_or(auto_h)
            };
            let oh = if apron.is_some() && fi == 0 {
                front_h
            } else {
                front_h - p.overlay * 2
            };
            let oz = top - oh;
            if oh <= Z {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "front.height",
                    "Visible front height must exceed twice its overlay.",
                );
            }
            let apron_opening = apron.filter(|_| fi == 0);
            let fw = apron_opening
                .map(|a| a.opening_width)
                .unwrap_or(w + p.overlay * 2);
            let mut o = Opening {
                cabinet_id: c.id.clone(),
                section_id: s.id.clone(),
                front_id: front.id.clone(),
                x: apron_opening
                    .map(|a| (c.width - a.opening_width) / 2)
                    .unwrap_or(x),
                z: oz,
                width: apron_opening.map(|a| a.opening_width).unwrap_or(w),
                height: oh,
                front_width: if front.kind == FrontKind::Open { w } else { fw },
                front_height: if front.kind == FrontKind::Open {
                    oh
                } else {
                    front_h
                },
                drawer_inside_width: None,
                drawer_outside_width: None,
                drawer_box_height: None,
            };
            if fi > 0 {
                let rail = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{}/rail", front.id),
                    "front dividing rail",
                    "frame-rail",
                    construction.material_id(MaterialRole::Frame),
                    f,
                    w,
                    [x, c.depth - ft, top],
                    [Axis::Z, Axis::X],
                    4,
                );
                self.mach(rail,"pocket_holes","rear",Z,Z,f,ft,Z,"Dividing rail ends butt to section stiles; opening dimensions include its full width.");
            }
            match front.kind {
                FrontKind::Open => {}
                FrontKind::Drawer => {
                    let box_front_y =
                        self.drawer(room, run, c, construction, front, &mut o, inside_depth);
                    self.shaker(
                        room,
                        run,
                        c,
                        construction,
                        &format!("{}/front", front.id),
                        "drawer front",
                        fw,
                        front_h,
                        [x - p.overlay, c.depth, oz - p.overlay],
                        true,
                        front.horizontal_rail_width(p, front_h),
                        DoorInfill::Wood,
                    );
                    if approved_recipe(p) {
                        self.drawer_attachment(room, run, c, construction, front, &o, box_front_y);
                    }
                    self.pull(c, front, 1);
                }
                FrontKind::Door | FrontKind::DoorPair => {
                    let count = if front.kind == FrontKind::DoorPair {
                        2
                    } else {
                        1
                    };
                    let dw = if count == 2 {
                        (fw - p.door_gap) / 2
                    } else {
                        fw
                    };
                    for door in 0..count {
                        let dx = x - p.overlay + (dw + p.door_gap) * door as i64;
                        let key = format!("{}/door-{}", front.id, door + 1);
                        let start = self.d.parts.len();
                        self.shaker(
                            room,
                            run,
                            c,
                            construction,
                            &key,
                            "door",
                            dw,
                            front_h,
                            [dx, c.depth, oz - p.overlay],
                            false,
                            p.front_frame_width,
                            front.infill,
                        );
                        self.hinges(c, construction, front, &key, start, door == 0, dw, front_h);
                    }
                    self.pull(c, front, count);
                    if front.infill == DoorInfill::Glass {
                        let id = glass_insert_id(
                            &front.id,
                            dw,
                            front_h,
                            p,
                            construction.planning_thickness(MaterialRole::Frame),
                        );
                        self.hw(c, &id, count, "Supplier-sized glass door inserts; confirm final cut size, thickness and retention", true);
                    }
                }
                FrontKind::FalseFront => {
                    self.shaker(
                        room,
                        run,
                        c,
                        construction,
                        &format!("{}/front", front.id),
                        "false drawer front",
                        fw,
                        front_h,
                        [x - p.overlay, c.depth, oz - p.overlay],
                        true,
                        p.front_frame_width,
                        DoorInfill::Wood,
                    );
                }
                FrontKind::Apron => {
                    if apron.is_none() {
                        self.issue(Severity::Provisional,&c.id,"apron","Supply a verified apron opening for one apron sink and one section with apron above doors. Other apron arrangements require a supported construction detail.");
                    }
                    // The sink itself occupies this opening; no wooden Shaker cover is fabricated.
                }
            }
            self.d.openings.push(o);
            top = oz - f;
        }
        for shelf in &s.shelves {
            let clear = if shelf.kind == ShelfKind::Adjustable {
                inch(1, 4)
            } else {
                Z
            };
            let shelf_x = if c.sections.first().is_some_and(|a| a.id == s.id) {
                p.case_inset_left + t
            } else {
                x - (f - t) / 2
            };
            let shelf_right = if c.sections.last().is_some_and(|a| a.id == s.id) {
                c.width - p.case_inset_right - t
            } else {
                x + w + (f - t) / 2
            };
            let shelf_width = shelf_right - shelf_x;
            let depth = shelf.depth.min(c.depth - ft - inner_back);
            let case = construction.thickness(MaterialRole::Case);
            let back = construction.thickness(MaterialRole::Back);
            let known_failure = shelf.depth <= Z
                || shelf.depth > c.depth - ft - p.back_setback - back.known()
                || shelf.elevation < case.known()
                || shelf.elevation + case.known() > h - case.known();
            if known_failure
                || shelf.depth > c.depth - ft - inner_back
                || shelf.elevation < t
                || shelf.elevation + t > h - t
            {
                self.issue(
                    if known_failure { Severity::Error } else { Severity::Provisional },
                    &c.id,
                    "shelf",
                    "Shelf dimensions/elevation extend outside the usable carcass; unresolved thickness is illustrative only.",
                );
            }
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("{}/{}", s.id, shelf.id),
                if shelf.kind == ShelfKind::Fixed {
                    "fixed shelf"
                } else {
                    "adjustable shelf"
                },
                "shelf",
                construction.material_id(MaterialRole::Case),
                shelf_width - clear,
                depth,
                [shelf_x + clear / 2, inner_back, shelf.elevation],
                [Axis::X, Axis::Y],
                3,
            );
            if shelf.kind == ShelfKind::Fixed {
                self.mach(i,"pocket_holes","underside",Z,Z,t,depth,Z,"Fasten shelf ends to side supports/partitions with stock-appropriate pocket screws.");
            } else {
                let id = self
                    .p
                    .effective_hardware_id(c, HardwareKind::ShelfPin)
                    .unwrap_or("shelf-pin");
                let hardware = self.p.hardware_item(id);
                let pin = hardware.and_then(|h| h.pin.as_ref());
                let verified = construction.geometry_resolved(&[
                    MaterialRole::Case,
                    MaterialRole::Back,
                    MaterialRole::Frame,
                ]) && hardware.is_some_and(|h| h.verified)
                    && pin.is_some_and(|r| {
                        r.diameter > Z
                            && r.depth > Z
                            && r.depth < t
                            && r.front_offset > Z
                            && r.rear_offset > Z
                            && r.front_offset + r.rear_offset < depth
                    })
                    && p.shelf_pin_pitch > Z;
                let dependencies = self.hw(c, id, 4, "adjustable shelf supports", verified);
                if !verified || !dependencies {
                    self.d.parts[i].ready = false;
                    self.issue(Severity::Provisional,&c.id,"shelf_pin_id","Select a verified shelf-pin diameter, stopped bore depth and front/rear offsets fitting the actual supports; no unverified bores are generated.");
                } else if let Some(rule) = pin {
                    let support_ids: Vec<usize> = self
                        .d
                        .parts
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| {
                            a.cabinet_id == c.id
                                && matches!(a.role.as_str(), "case-side" | "partition")
                        })
                        .filter(|(_, a)| {
                            a.origin[0] + a.thickness == shelf_x || a.origin[0] == shelf_right
                        })
                        .map(|(j, _)| j)
                        .collect();
                    if support_ids.len() != 2 {
                        self.d.parts[i].ready = false;
                        self.issue(
                            Severity::Error,
                            &c.id,
                            "shelf_pin_id",
                            "Shelf pin supports do not match both actual side/partition faces.",
                        );
                    }
                    for j in support_ids {
                        let reference_y = self.d.parts[j].origin[1];
                        let reference_z = self.d.parts[j].origin[2];
                        for y in [
                            inner_back + rule.rear_offset,
                            inner_back + depth - rule.front_offset,
                        ] {
                            self.mach(j,"shelf_pin","inside",y-reference_y,shelf.elevation-reference_z-rule.diameter/2,rule.diameter,rule.diameter,rule.depth,format!("Selected {} stopped bore, measured from this part's rear/bottom. Round peg top supports shelf at its specified bottom elevation; pitch {}.",id,p.shelf_pin_pitch));
                        }
                    }
                }
            }
        }
    }
    fn pull(&mut self, c: &Cabinet, f: &Front, count: u32) {
        if let Some(id) = f
            .pull_id
            .as_deref()
            .or(self.p.effective_hardware_id(c, HardwareKind::Pull))
            .filter(|id| !id.is_empty())
        {
            self.hw(
                c,
                id,
                count,
                "front handles/knobs; mark hole centers from selected product",
                true,
            );
        }
    }
    fn shaker(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        key: &str,
        label: &str,
        w: Length,
        h: Length,
        origin: [Length; 3],
        drawer: bool,
        rail_width: Length,
        infill: DoorInfill,
    ) {
        let p = construction.profile();
        let f = p.front_frame_width;
        let ten = p.front_tenon;
        let fit = p.panel_fit_clearance;
        let ft = construction.planning_thickness(MaterialRole::Frame);
        if infill == DoorInfill::Glass {
            for (name, role, width, height, offset) in [
                ("stile-left", "front-stile", f, h, [Z, Z, Z]),
                ("stile-right", "front-stile", f, h, [w - f, Z, Z]),
                (
                    "rail-bottom",
                    "front-rail",
                    f,
                    w - f * 2 + ten * 2,
                    [f - ten, Z, Z],
                ),
                (
                    "rail-top",
                    "front-rail",
                    f,
                    w - f * 2 + ten * 2,
                    [f - ten, Z, h - f],
                ),
            ] {
                let rail = role == "front-rail";
                let i = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{key}/{name}"),
                    &format!("glass door {name}"),
                    role,
                    construction.material_id(MaterialRole::Frame),
                    width,
                    height,
                    [origin[0] + offset[0], origin[1], origin[2] + offset[2]],
                    if rail {
                        [Axis::Z, Axis::X]
                    } else {
                        [Axis::X, Axis::Z]
                    },
                    6,
                );
                self.d.parts[i].ready = false;
                self.d.parts[i].notes.push("Provisional frame allowance: confirm glass thickness, retention/rabbet and frame joinery before cutting. Wood center panel is omitted.".into());
            }
            self.issue(Severity::Provisional,&c.id,"glass_infill","Glass front: supplier-sized inserts are counted separately. Confirm final glass size, retention and frame joinery; these frame parts are not released for cutting.");
            return;
        }
        let pm = if drawer {
            construction.material_id(MaterialRole::DrawerPanel)
        } else {
            construction.material_id(MaterialRole::DoorPanel)
        };
        let pt = self.material_t(pm);
        let groove = if pt > inch(1, 4) { inch(1, 4) } else { pt };
        if w <= f * 2
            || h <= rail_width * 2
            || rail_width <= Z
            || rail_width > f
            || ten <= Z
            || ten >= f.min(rail_width)
            || pt > ft
            || fit < Z
            || fit >= ten * 2
            || (p.recipe == ConstructionRecipe::Diy2026 && fit <= Z)
        {
            self.issue(
                Severity::Error,
                &c.id,
                "front_frame_width",
                "Frame-and-panel front is too small for selected rails/stiles or panel thickness.",
            );
        }
        for (name, dx) in [("left", Z), ("right", w - f)] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("{key}/stile-{name}"),
                &format!("{label} {name} stile"),
                "front-stile",
                construction.material_id(MaterialRole::Frame),
                f,
                h,
                [origin[0] + dx, origin[1], origin[2]],
                [Axis::X, Axis::Z],
                6,
            );
            self.machining_requirement(
                i,
                construction,
                if drawer {
                    MaterialRole::DrawerPanel
                } else {
                    MaterialRole::DoorPanel
                },
            );
            self.mach(i,"groove","inner_edge",Z,Z,groove,h,ten,"Centered groove accepts rail tenons and panel tongue; groove width follows actual panel tongue.");
        }
        for (name, dz) in [("bottom", Z), ("top", h - rail_width)] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("{key}/rail-{name}"),
                &format!("{label} {name} rail"),
                "front-rail",
                construction.material_id(MaterialRole::Frame),
                rail_width,
                w - f * 2 + ten * 2,
                [origin[0] + f - ten, origin[1], origin[2] + dz],
                [Axis::Z, Axis::X],
                6,
            );
            self.machining_requirement(
                i,
                construction,
                if drawer {
                    MaterialRole::DrawerPanel
                } else {
                    MaterialRole::DoorPanel
                },
            );
            self.mach(
                i,
                "tenon",
                "both_ends",
                Z,
                Z,
                rail_width,
                ten,
                (ft - groove) / 2,
                "Centered tongue; length includes engagement at both ends.",
            );
            self.mach(
                i,
                "groove",
                "inner_edge",
                Z,
                Z,
                groove,
                w - f * 2 + ten * 2,
                ten,
                "Panel groove.",
            );
        }
        let i = self.part(
            room,
            run,
            c,
            construction,
            &format!("{key}/panel"),
            &format!("{label} panel"),
            "front-panel",
            pm,
            w - f * 2 + ten * 2 - fit,
            h - rail_width * 2 + ten * 2 - fit,
            [
                origin[0] + f - ten + fit / 2,
                origin[1] + (ft - pt) / 2,
                origin[2] + rail_width - ten + fit / 2,
            ],
            [Axis::X, Axis::Z],
            6,
        );
        if p.recipe == ConstructionRecipe::Diy2026 {
            self.d.parts[i].notes.push(format!("Floating plywood center: no glue in panel grooves. Blank has {} total fitting clearance in width and height, centered for equal engagement; test fit actual plywood and finish. Glue rail/stile stub tenons only.", fit));
        }
        if pt > groove {
            self.mach(i,"rabbet","front_perimeter",Z,Z,ten,ten,pt-groove,"Reduce perimeter to groove-width tongue; test fit. Engine uses MDF/ply panel, not solid-wood expansion design.");
        }
    }
    fn decorative_panel(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        key: &str,
        mat: &str,
        w: Length,
        h: Length,
        origin: [Length; 3],
        axes: [Axis; 2],
    ) {
        let p = construction.profile();
        // Applied decorative slab with shallow applied trim, rather than assuming a door's hinge or loads.
        self.part(
            room,
            run,
            c,
            construction,
            key,
            "decorative applied panel substrate",
            "applied-panel",
            mat,
            w,
            h,
            origin,
            axes,
            8,
        );
        let trim = p.front_frame_width;
        for (name, dz) in [("bottom", Z), ("top", h - trim)] {
            let mut o = origin;
            o[2] = o[2] + dz;
            self.part(
                room,
                run,
                c,
                construction,
                &format!("{key}/trim-{name}"),
                "decorative end trim rail",
                "decorative-trim",
                construction.material_id(MaterialRole::Frame),
                trim,
                w,
                o,
                [Axis::Z, axes[0]],
                8,
            );
        }
    }
    fn drawer(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        f: &Front,
        o: &mut Opening,
        inside_depth: Length,
    ) -> Option<Length> {
        let p = construction.profile();
        let start = self.d.parts.len();
        let id = f
            .slide_id
            .as_deref()
            .or(self.p.effective_hardware_id(c, HardwareKind::Slide))
            .unwrap_or("");
        let hardware = self.p.hardware_item(id);
        let Some(slide) = hardware.and_then(|h| h.slide.as_ref()) else {
            self.issue(Severity::Provisional,&f.id,"slide_id","Select a supported slide profile with complete dimensional rules; drawer box is excluded.");
            self.hw(c, id, 1, "drawer runner set", false);
            return None;
        };
        let dt = construction.planning_thickness(MaterialRole::Drawer);
        let bt = construction.planning_thickness(MaterialRole::DrawerBottom);
        let side_mount = slide.mount == SlideMount::SideMount;
        let ow = if side_mount {
            o.width - slide.outside_width_deduction.unwrap_or(Z)
        } else {
            o.width - slide.inside_width_deduction + dt * 2
        };
        let iw = ow - dt * 2;
        let dh = f
            .drawer_height
            .unwrap_or(o.height - slide.top_clearance - slide.bottom_clearance);
        let dl = f.drawer_depth.unwrap_or(slide.drawer_length);
        o.drawer_inside_width = Some(iw);
        o.drawer_outside_width = Some(ow);
        o.drawer_box_height = Some(dh);
        let legacy_h = id == "blum-563h5330b-v15" && hardware.is_some_and(|h| h.sku == "563H5330B");
        let supported_f = hardware.is_some_and(|h| {
            h.sku == "563F5330B"
                && h.verified
                && !h.source.trim().is_empty()
                && h.slide.as_ref() == Some(&crate::construction::blum_f_rules())
        }) && !side_mount;
        let machining_supported = legacy_h || supported_f;
        let ready = machining_supported
            && hardware.is_some_and(|h| h.verified)
            && iw >= slide.minimum_inside_width
            && dt >= slide.min_side_thickness
            && dt <= slide.max_side_thickness
            && inside_depth >= slide.minimum_depth
            && slide.maximum_depth.is_none_or(|m| inside_depth <= m)
            && dh > Z
            && dh <= o.height - slide.top_clearance - slide.bottom_clearance
            && dl == slide.drawer_length
            && p.drawer_bottom_recess == slide.bottom_recess
            && p.drawer_groove_depth > Z
            && p.drawer_groove_depth < dt;
        if !machining_supported {
            self.issue(Severity::Provisional,&f.id,"drawer_machining", if side_mount {"Side-mount box uses the manufacturer's outside-width allowance. Confirm face-frame backing, cabinet depth margin, front setback and screw substrate. Planning top/bottom reserves are not installation approval; no undermount notches or hook bores apply."} else {"Custom slide dimensions are provisional. Use a supported manufacturer machining contract before fabrication."});
        }
        if !ready {
            self.issue(Severity::Provisional,&f.id,"drawer",format!("Drawer {} does not satisfy verified slide width/thickness/depth/height/recess rules. Inside cabinet depth {}, drawer side {}, box height {}. Do not cut its box.",f.id,inside_depth,dt,dh));
        }
        if dh < o.front_height / 3 && o.front_height > Length::whole(18) {
            self.issue(Severity::Provisional,&c.id,"drawer_attachment","Tall pullout front on a shallow tray: confirm container fit, slide load rating and anti-racking/front attachment before building. No commercial waste-kit hardware is assumed.");
        }
        let box_x = o.x + (o.width - ow) / 2;
        let front_y = c.depth - slide.front_setback.unwrap_or(mm(3) / 2);
        let back_y = front_y - dl;
        let box_z = o.z + slide.bottom_clearance;
        let groove = p.drawer_groove_depth;
        for (name, x) in [("left", box_x), ("right", box_x + ow - dt)] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("{}/box-side-{name}", f.id),
                &format!("drawer {name} side"),
                "drawer-side",
                construction.material_id(MaterialRole::Drawer),
                dh,
                dl,
                [x, back_y, box_z],
                [Axis::Z, Axis::Y],
                5,
            );
            self.machining_requirement(i, construction, MaterialRole::DrawerBottom);
            self.mach(i,"groove","inside",p.drawer_bottom_recess,Z,bt,dl,groove,"Bottom groove lower edge equals manufacturer bottom recess, not nominal rounded 1/2 inch.");
        }
        for (name, y) in [("back", back_y), ("front", front_y - dt)] {
            let i = self.part(
                room,
                run,
                c,
                construction,
                &format!("{}/box-{name}", f.id),
                &format!("drawer box {name}"),
                "drawer-box-end",
                construction.material_id(MaterialRole::Drawer),
                iw,
                dh,
                [box_x + dt, y, box_z],
                [Axis::X, Axis::Z],
                5,
            );
            if approved_recipe(p) {
                self.d.parts[i].notes.push("Butt ends between full-length sides; glue the corner joints and pin with brad nails. No locking rabbets or dovetails.".into());
            }
            self.machining_requirement(i, construction, MaterialRole::DrawerBottom);
            self.mach(i,"groove","inside",Z,p.drawer_bottom_recess,iw,bt,groove,"Butt joints between full-length sides: end length equals inside width; do not subtract side thickness a second time.");
            if name == "back" && machining_supported {
                for (side, nx) in [("left", Z), ("right", iw - slide.notch_width)] {
                    self.mach(
                        i,
                        "notch",
                        "rear",
                        nx,
                        Z,
                        slide.notch_width,
                        slide.notch_height,
                        dt,
                        format!(
                            "{side} rear slide clearance; coordinates from rear-view left/bottom."
                        ),
                    );
                }
                if legacy_h {
                    for x in [mm(7), iw - mm(7)] {
                        self.mach(i,"bore","rear",x,mm(11),slide.hook_diameter,slide.hook_diameter,slide.hook_depth,format!("Rear hook; use {} template to establish exact reference and alignment.",slide.template));
                    }
                } else {
                    self.mach(i,"template","rear",Z,Z,slide.hook_diameter,slide.hook_diameter,slide.hook_depth,format!("Rear hook holes: use {}. No freehand hook-hole X coordinate is supplied.",slide.template));
                }
            } else if name == "front" && machining_supported {
                self.mach(i,"template","inside_front_bottom",Z,Z,Z,Z,Z,format!("Use {} for both locking devices; 2.5 mm pilot and installation angle are template-controlled.",slide.template));
            }
        }
        let i = self.part(
            room,
            run,
            c,
            construction,
            &format!("{}/box-bottom", f.id),
            "drawer bottom",
            "drawer-bottom",
            construction.material_id(MaterialRole::DrawerBottom),
            iw + groove * 2,
            dl - dt * 2 + groove * 2,
            [
                box_x + dt - groove,
                back_y + dt - groove,
                box_z + p.drawer_bottom_recess,
            ],
            [Axis::X, Axis::Y],
            5,
        );
        self.d.parts[i].notes.push(if side_mount {
            format!("Outside drawer width {} = clear opening {} minus side-mount allowance {}. Inside width {} subtracts twice actual side {}.",ow,o.width,slide.outside_width_deduction.unwrap_or(Z),iw,dt)
        } else {
            format!("Inside drawer width {} = clear opening {} minus slide deduction {}. Outside width {} adds twice actual side {}.",iw,o.width,slide.inside_width_deduction,ow,dt)
        });
        if !ready {
            self.block_since(start);
        }
        if !self.hw(c, id, 1, "drawer runner pair/set", ready) {
            self.block_since(start);
        }
        if machining_supported && ow > dl * 2 {
            self.issue(Severity::Warning,&f.id,"drawer_width","Blum recommends optional lateral stabilization when drawer width exceeds twice drawer length; this does not increase load capacity.");
        }
        if (bt <= Z && construction.family_id(MaterialRole::DrawerBottom).is_none())
            || p.drawer_bottom_recess + construction.thickness(MaterialRole::DrawerBottom).known()
                >= dh
        {
            self.issue(
                Severity::Error,
                &c.id,
                "drawer_bottom",
                "Drawer bottom groove leaves no usable box wall.",
            );
            self.block_since(start);
        }
        Some(front_y)
    }
    fn drawer_attachment(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        front: &Front,
        opening: &Opening,
        box_front_y: Option<Length>,
    ) {
        let p = construction.profile();
        self.issue(Severity::Provisional, &front.id, "front_attachment_prototype",
            "Pull-bolt-only drawer-front attachment is a prototype pending a physical test. Select the actual handle, hole spacing, bolt thread/length and verify alignment/retention. Sound front stock remains cuttable; installation is not approved.");
        let ft = construction.planning_thickness(MaterialRole::Frame);
        let pt = construction.planning_thickness(MaterialRole::DrawerPanel);
        let rail = front.horizontal_rail_width(p, opening.front_height);
        if let Some(box_y) = box_front_y {
            let target = c.depth + (ft - pt) / 2 - box_y;
            let width = opening.front_width - p.front_frame_width * 2 - p.panel_fit_clearance;
            let available_h = opening.front_height - rail * 2;
            let height = inch(2, 1).min(available_h - p.panel_fit_clearance);
            if width > Z && height > Z && target > Z {
                let i = self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("{}/front/pull-spacer", front.id),
                    "drawer pull spacer · plane to fitted thickness",
                    "front-spacer",
                    construction.material_id(MaterialRole::Frame),
                    height,
                    width,
                    [
                        opening.x - p.overlay + p.front_frame_width + p.panel_fit_clearance / 2,
                        box_y,
                        opening.z - p.overlay + rail + (available_h - height) / 2,
                    ],
                    [Axis::Z, Axis::X],
                    6,
                );
                self.d.parts[i].finished_thickness = Some(target);
                self.d.parts[i].notes.push(format!("Raw stock thickness {}; fitted spacer thickness {} equals panel rear plane minus drawer-box front plane. Center this strip behind the pull within the exposed panel. Check the actual product's fixing locations; no drilling pattern is assumed.",ft,target));
                if target > ft {
                    self.d.parts[i].ready = false;
                    self.issue(Severity::Provisional,&front.id,"spacer_stock","Required spacer exceeds the selected raw stock thickness. Choose suitable stock; no lamination is assumed.");
                } else {
                    self.mach(i,"plane_thickness","broad_face",Z,Z,height,width,ft-target,
                        format!("Plane/sand a fitted spacer to {} finished thickness; dry-fit between box front and recessed center. This does not validate the prototype attachment.",target));
                }
            } else {
                self.issue(Severity::Provisional,&front.id,"spacer_stock","No positive fitted spacer can be calculated within this front's panel opening.");
            }
        }
        let handle_id = front
            .pull_id
            .as_deref()
            .or(self.p.effective_hardware_id(c, HardwareKind::Pull))
            .filter(|s| !s.is_empty());
        let handle = handle_id.and_then(|id| self.p.hardware_item(id));
        if let Some(handle) = handle {
            let count = handle
                .pull
                .as_ref()
                .map(|r| r.fixing_count)
                .or(match handle.kind {
                    HardwareKind::Pull => Some(2),
                    HardwareKind::Knob => Some(1),
                    _ => None,
                });
            if let Some(count) = count {
                let bolt = handle
                    .pull
                    .as_ref()
                    .map(|r| r.bolt_hardware_id.as_str())
                    .filter(|s| !s.is_empty())
                    .or(p.pull_bolt_id.as_deref());
                if let Some(id) = bolt {
                    self.hw(c, id, count, crate::construction::PULL_BOLT_PURPOSE, false);
                }
            }
        } else {
            self.issue(Severity::Provisional,&front.id,"pull_bolts","Select a pull or knob before determining its fixing count; no bolt quantity is assumed.");
        }
    }

    fn hinges(
        &mut self,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        f: &Front,
        key: &str,
        start: usize,
        left: bool,
        w: Length,
        h: Length,
    ) {
        let p = construction.profile();
        let id = f
            .hinge_id
            .as_deref()
            .or(self.p.effective_hardware_id(c, HardwareKind::Hinge))
            .unwrap_or("");
        let hardware = self.p.hardware_item(id);
        let Some(rule) = hardware.and_then(|h| h.hinge.as_ref()) else {
            self.issue(
                Severity::Provisional,
                &c.id,
                "hinge_id",
                "Select verified face-frame hinge rules before cutting door machining.",
            );
            self.block_since(start);
            return;
        };
        let ft = construction.planning_thickness(MaterialRole::Frame);
        let count = f.hinges_per_door;
        let conservative_count = conservative_hinge_count(h);
        let minimum_margin = rule.cup_diameter / 2 + mm(3);
        let margin = if rule.require_spacing_wider_than_door {
            inch(3, 1).min((h - w - mm(1)) / 2).max(minimum_margin)
        } else {
            inch(3, 1)
                .min((h - rule.cup_diameter) / 2)
                .max(minimum_margin)
        };
        let spacing = h - margin * 2;
        let ready = hardware.is_some_and(|h| h.verified)
            && rule.overlay == p.overlay
            && ft <= rule.max_door_thickness
            && rule.cup_depth < ft
            && count >= conservative_count
            && count <= 8
            && spacing > Z
            && if rule.require_spacing_wider_than_door {
                spacing > w
            } else {
                hardware.is_some_and(|h| !h.source.trim().is_empty())
                    && spacing / (count.max(2) as i64 - 1) >= rule.cup_diameter
            };
        if !ready {
            self.issue(Severity::Provisional,&c.id,"hinges_per_door",if rule.require_spacing_wider_than_door {
                "Selected hinge requires outer-hinge spacing greater than door width; these top doors need another sourced hinge profile. Front parts/hinges remain excluded until overlay, thickness, count and spacing are supported."
            } else { "Hinge overlay/thickness/count/spacing or source conflicts: select a verified product profile, keep cup positions distinct and confirm actual door weight." });
            self.block_since(start);
        }
        self.issue(Severity::Warning,&c.id,"door_weight","Confirm actual door weight against Blum's hinge-count guide. Height bands 40/60/80/100 inches are conservative application policy, not a load certification.");
        if !self.hw(c, id, count, "door hinges", ready) {
            self.block_since(start);
        }
        if !ready {
            return;
        }
        let stile_suffix = if left { "/stile-left" } else { "/stile-right" };
        if let Some(i) =
            (start..self.d.parts.len()).find(|&i| self.d.parts[i].id.ends_with(stile_suffix))
        {
            let cup_x = if left {
                rule.cup_center_from_edge
            } else {
                p.front_frame_width - rule.cup_center_from_edge
            };
            for k in 0..count.min(8) {
                let z = if count > 1 {
                    margin + spacing * k as i64 / (count as i64 - 1)
                } else {
                    h / 2
                };
                self.mach(i,"hinge_cup","rear",cup_x,z,rule.cup_diameter,rule.cup_diameter,rule.cup_depth,format!("{key}: cup center from hinged outer edge; 35 mm cup dimensions remain metric."));
                self.mach(i,"hinge_fixings","rear",cup_x-rule.screw_offset,z-rule.screw_spacing/2,rule.screw_spacing,Z,Z,"Use selected screw-on #6 hole pattern; pilot depth follows actual screw and stock.");
            }
        }
    }
    fn planning_part(&self, index: usize) -> Part {
        let mut part = self.d.parts[index].clone();
        if part.thickness == Z {
            part.thickness = self.geometry[index].illustrative_thickness;
        }
        part
    }
    fn interior_conflicts(&mut self, c: &Cabinet, start: usize) {
        let parts = &self.d.parts[start..];
        let mut conflicts = vec![];
        for (i, shelf) in parts
            .iter()
            .enumerate()
            .filter(|(_, part)| matches!(part.role.as_str(), "shelf" | "fixed-shelf"))
        {
            let zone = part_zone(&self.planning_part(start + i));
            for (j, other) in parts.iter().enumerate() {
                if j == i || (matches!(other.role.as_str(), "shelf" | "fixed-shelf") && j < i) {
                    continue;
                }
                if (matches!(other.role.as_str(), "shelf" | "fixed-shelf")
                    || other.role.starts_with("drawer-"))
                    && part_intersects(&self.planning_part(start + j), &zone)
                {
                    conflicts.push((
                        self.geometry[start + i].volume_resolved && self.geometry[start + j].volume_resolved,
                        format!("{} intersects {}. Move/remove the shelf or change the drawer layout; unresolved material geometry is illustrative only.", shelf.name, other.name)
                    ));
                }
            }
        }
        for (resolved, message) in conflicts {
            self.issue(
                if resolved {
                    Severity::Error
                } else {
                    Severity::Provisional
                },
                &c.id,
                "interior.interference",
                message,
            );
            self.block_since(start);
        }
    }
    fn sinks(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        construction: EffectiveConstruction<'_>,
        h: Length,
        inner_back: Length,
        start: usize,
    ) {
        let p = construction.profile();
        if c.kind == CabinetKind::Sink && c.sinks.is_empty() {
            self.issue(Severity::Provisional,&c.id,"sinks","Enter sink manufacturer's minimum cabinet, bowl, mounting and plumbing data; outside width alone cannot establish fit.");
            self.block_since(start);
        }
        let mut zones: Vec<(Zone, bool)> = vec![];
        for sink in &c.sinks {
            if !(1..=2).contains(&sink.faucet_count)
                || sink.shape == SinkShape::Round && sink.width != sink.depth
            {
                self.issue(
                    Severity::Error,
                    &sink.id,
                    "sink.shape",
                    "Round sinks require equal width/depth; faucet count must be one or two.",
                );
            }
            if sink.clearance < Z
                || sink.width <= Z
                || sink.depth <= Z
                || sink.minimum_cabinet.is_some_and(|value| value <= Z)
            {
                self.issue(Severity::Error, &c.id, "sink.clearance", "Sink outside dimensions and supplied minimum cabinet must be positive; mounting clearance cannot be negative.");
                self.block_since(start);
                continue;
            }
            let complete = sink.minimum_cabinet.is_some()
                && sink.bowl_width.is_some()
                && sink.bowl_front_back.is_some()
                && sink.bowl_depth.is_some()
                && sink.installation_verified
                && !sink.source.trim().is_empty()
                && !sink.plumbing.is_empty()
                && sink
                    .plumbing
                    .iter()
                    .all(|zone| zone.width > Z && zone.depth > Z && zone.height > Z)
                && sink.bowl_width.is_some_and(|v| v > Z)
                && sink.bowl_front_back.is_some_and(|v| v > Z)
                && sink.bowl_depth.is_some_and(|v| v > Z);
            if !complete {
                self.issue(Severity::Provisional,&c.id,"sink","Missing verified minimum cabinet/bowl/mounting/plumbing information; sink cabinet remains provisional.");
                self.block_since(start);
            }
            if sink
                .plumbing
                .iter()
                .any(|zone| zone.width <= Z || zone.depth <= Z || zone.height <= Z)
            {
                self.issue(Severity::Provisional,&c.id,"sink.plumbing","Every plumbing reserve needs positive width, depth and height; empty geometry is not installation evidence.");
                self.block_since(start);
            }
            if sink.mount == SinkMount::Apron {
                match supported_apron(c) {
                    Some(a)
                        if a.opening_width >= c.width - p.frame_width * 2
                            && a.opening_width < c.width
                            && a.opening_height > Z
                            && a.opening_height < h - p.frame_width * 2 => {}
                    _ => {
                        self.issue(Severity::Provisional,&c.id,"apron","Verify a positive centered apron opening that leaves outer stiles and lower doors; supported layout is one apron sink, one section, apron above doors.");
                        self.block_since(start);
                    }
                }
            }
            if sink.minimum_cabinet.is_some_and(|m| c.width < m) {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "sink.minimum_cabinet",
                    "Cabinet is narrower than the sink manufacturer's minimum.",
                );
                self.block_since(start);
            }
            let measured = sink.bowl_width.is_some_and(|v| v > Z)
                && sink.bowl_front_back.is_some_and(|v| v > Z)
                && sink.bowl_depth.is_some_and(|v| v > Z);
            let bw = sink.bowl_width.unwrap_or(sink.width);
            let bd = sink.bowl_front_back.unwrap_or(sink.depth);
            let bh = sink.bowl_depth.unwrap_or(Z);
            let zone = Zone {
                name: format!("{} basin clearance", sink.name),
                x: sink.center_x - bw / 2 - sink.clearance,
                y: sink.center_y - bd / 2 - sink.clearance,
                z: h - bh - sink.clearance,
                width: bw + sink.clearance * 2,
                depth: bd + sink.clearance * 2,
                height: bh + sink.clearance,
            };
            let t = construction.planning_thickness(MaterialRole::Case);
            // Nominal planning dimensions are not evidence of an impossible fit.
            // Zero unknown thickness gives the independently known inner boundary;
            // violations beyond it remain errors even while a role is unresolved.
            let exceeds = |case_t, back_t, frame_t| {
                zone.x < p.case_inset_left + case_t
                    || zone.x + zone.width > c.width - p.case_inset_right - case_t
                    || zone.y < p.back_setback + back_t
                    || zone.y + zone.depth > c.depth - frame_t
                    || zone.z < case_t
            };
            let known_t = |role| construction.thickness(role).known();
            let known_failure = exceeds(
                known_t(MaterialRole::Case),
                known_t(MaterialRole::Back),
                known_t(MaterialRole::Frame),
            );
            if !construction.geometry_resolved(&[
                MaterialRole::Case,
                MaterialRole::Back,
                MaterialRole::Frame,
            ]) || known_failure
                || exceeds(
                    t,
                    construction.planning_thickness(MaterialRole::Back),
                    construction.planning_thickness(MaterialRole::Frame),
                )
            {
                let blocking = measured && known_failure;
                self.issue(
                    if blocking { Severity::Error } else { Severity::Provisional },
                    &c.id,
                    "sink.position",
                    if blocking {
                        "Bowl/mounting clearance exceeds the carcass interior."
                    } else if measured {
                        "Bowl/mounting clearance may exceed the nominal planning interior; resolve material thickness to establish fit."
                    } else {
                        "Outside-size planning envelope exceeds the interior; enter actual bowl dimensions to establish fit."
                    },
                );
                self.block_since(start);
            }
            zones.push((zone, measured));
            for plumbing in &sink.plumbing {
                zones.push((plumbing.clone(), true));
            }
            if let Some(support) = &sink.support {
                let available = c.width - p.case_inset_left - p.case_inset_right - t * 2;
                let depth =
                    (c.depth - construction.planning_thickness(MaterialRole::Frame) - inner_back)
                        .max(Z);
                for (name, y) in [
                    ("rear", inner_back),
                    (
                        "front",
                        c.depth
                            - construction.planning_thickness(MaterialRole::Frame)
                            - support.width,
                    ),
                ] {
                    let i = self.part(
                        room,
                        run,
                        c,
                        construction,
                        &format!("{}/support-{name}", sink.id),
                        &format!("sink {name} support"),
                        "sink-support",
                        &support.material_id,
                        available,
                        support.width,
                        [p.case_inset_left + t, y, support.elevation],
                        [Axis::X, Axis::Y],
                        3,
                    );
                    self.d.parts[i].notes.push(support.notes.clone());
                    if !support.verified
                        || self.material_t(&support.material_id) != support.thickness
                        || support.width <= Z
                        || support.width > depth
                        || support.elevation < t
                        || support.elevation + support.thickness > h
                    {
                        self.d.parts[i].ready = false;
                        self.issue(Severity::Provisional,&c.id,"sink.support","Verify the sink support design, stock thickness, mounting and load requirement.");
                        self.block_since(start);
                    }
                }
            } else if sink.mount != SinkMount::DropIn {
                self.issue(Severity::Provisional,&c.id,"sink.support","Undermount/apron sink requires a defined manufacturer-approved support arrangement.");
                self.block_since(start);
            }
        }
        for (zi, (zone, measured)) in zones.iter().enumerate() {
            if zone.width <= Z || zone.depth <= Z || zone.height <= Z {
                continue;
            }
            let conflicts: Vec<_> = self.d.parts[start..]
                .iter()
                .enumerate()
                .filter(|(_, part)| {
                    !matches!(
                        part.role.as_str(),
                        "front-panel" | "front-stile" | "front-rail"
                    )
                })
                .filter(|(i, _)| part_intersects(&self.planning_part(start + i), zone))
                .map(|(i, part)| (part.name.clone(), self.geometry[start + i].volume_resolved))
                .collect();
            if !conflicts.is_empty() {
                let blocking = *measured && conflicts.iter().any(|(_, resolved)| *resolved);
                let names = conflicts
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                self.issue(
                    if blocking { Severity::Error } else { Severity::Provisional },
                    &c.id,
                    "sink.interference",
                    format!("{} {} {}. Resolve material and bowl measurements and verify supports/front layout/interior before building.", zone.name, if blocking { "interferes with" } else { "may interfere with illustrative geometry for" }, names),
                );
                self.block_since(start);
            }
            for (other, other_measured) in zones.iter().skip(zi + 1) {
                if zone.name.contains("basin clearance")
                    && other.name.contains("basin clearance")
                    && zone_intersects(zone, other)
                {
                    self.issue(
                        if *measured && *other_measured { Severity::Error } else { Severity::Provisional },
                        &c.id,
                        "sink.spacing",
                        if *measured && *other_measured {
                            "Sink basin clearance envelopes overlap."
                        } else {
                            "Sink planning envelopes overlap; enter actual bowl dimensions to establish spacing."
                        },
                    );
                    self.block_since(start);
                }
            }
        }
    }
    fn platform(&mut self, room: &Room, run: &Run, row: u8) {
        if let Some(spans) = &run.platform_spans {
            for span in spans
                .iter()
                .filter(|span| span.row == row && span.platform.enabled)
            {
                self.explicit_platform(room, run, span);
            }
            return;
        }
        let mut cs: Vec<_> = run
            .cabinets
            .iter()
            .filter(|c| c.row == row && c.kind != CabinetKind::Upper)
            .collect();
        cs.sort_by_key(|c| c.offset);
        if run.platform.height <= Z || run.platform.support_spacing <= Z {
            self.issue(
                Severity::Error,
                &run.id,
                "platform",
                "Platform height and maximum support spacing must be positive.",
            );
            return;
        }
        let groups: Vec<Vec<&Cabinet>> = cs.into_iter().map(|c| vec![c]).collect();
        for group in groups {
            let platform_start = self.d.parts.len();
            let first = group[0];
            let Some(construction) = self.p.construction(first) else {
                continue;
            };
            let t = construction.planning_thickness(MaterialRole::Case);
            let end = group.last().unwrap();
            let span = end.offset + end.width - first.offset;
            let [front, left, right, back] = construction.finish_base_faces();
            let finish_t = construction.planning_thickness(MaterialRole::Finish);
            // Fixed finished outer planes: rear=0, front=depth-setback.
            // Caps enclose the side interval without changing the saved recess.
            let rear = if back { finish_t } else { Z };
            let front_plane = first.depth - run.platform.setback - if front { finish_t } else { Z };
            let depth = front_plane - rear;
            let ph = run.platform.height;
            if span.inches() / run.platform.support_spacing.inches() > 1000. {
                self.issue(
                    Severity::Error,
                    &first.id,
                    "platform.support_spacing",
                    "Platform would require more than1000 supports; increase support spacing.",
                );
                continue;
            }
            let case = construction.thickness(MaterialRole::Case);
            if depth <= t * 2 || !case.resolved() {
                let known_depth = first.depth
                    - run.platform.setback
                    - if front {
                        construction.thickness(MaterialRole::Finish).known()
                    } else {
                        Z
                    }
                    - if back {
                        construction.thickness(MaterialRole::Finish).known()
                    } else {
                        Z
                    };
                let blocking = known_depth <= case.known() * 2;
                self.issue(
                    if blocking { Severity::Error } else { Severity::Provisional },
                    &first.id,
                    if front || left || right || back { "finish_base" } else { "platform.setback" },
                    "Platform setback and front/back finish coverings must leave depth for two resolved rails and positive cross supports; unresolved thickness is illustrative only.",
                );
                if blocking {
                    continue;
                }
            }
            for (name, y) in [("rear", rear), ("front", front_plane - t)] {
                self.part(
                    room,
                    run,
                    first,
                    construction,
                    &format!("platform/{}-{name}", first.id),
                    &format!("independent kick plate {name} rail"),
                    "platform",
                    construction.material_id(MaterialRole::Case),
                    ph,
                    span,
                    [Z, y, -ph],
                    [Axis::Z, Axis::X],
                    0,
                );
            }
            let mut x = Z;
            let mut support = 0;
            loop {
                self.part(
                    room,
                    run,
                    first,
                    construction,
                    &format!("platform/{}/cross-{support}", first.id),
                    "independent kick plate cross support",
                    "platform",
                    construction.material_id(MaterialRole::Case),
                    ph,
                    depth - t * 2,
                    [x, rear + t, -ph],
                    [Axis::Z, Axis::Y],
                    0,
                );
                if x == span - t || support >= 1000 {
                    break;
                }
                x = (x + run.platform.support_spacing).min(span - t);
                support += 1;
            }
            let lt = if left { finish_t } else { Z };
            let rt = if right { finish_t } else { Z };
            for (selected, face, length, origin, axes) in [
                (
                    front,
                    "front",
                    span + lt + rt,
                    [-lt, front_plane, -ph],
                    [Axis::Z, Axis::X],
                ),
                (
                    back,
                    "back",
                    span + lt + rt,
                    [-lt, Z, -ph],
                    [Axis::Z, Axis::X],
                ),
                (left, "left", depth, [-lt, rear, -ph], [Axis::Z, Axis::Y]),
                (right, "right", depth, [span, rear, -ph], [Axis::Z, Axis::Y]),
            ] {
                if !selected {
                    continue;
                }
                let i = self.part(
                    room,
                    run,
                    first,
                    construction,
                    &format!("platform/{}/finish-{face}", first.id),
                    &format!("kick finish {face}"),
                    "kick-finish-panel",
                    construction.material_id(MaterialRole::Finish),
                    ph,
                    length,
                    origin,
                    axes,
                    1,
                );
                let part = &mut self.d.parts[i];
                part.grain = Grain::AlongLength;
                part.allow_rotation = false;
                part.notes.push("Trim to fitted size before installation. Selected front and back coverings cap the side-return ends between the fixed finished outer planes.".into());
            }
            let ids: Vec<String> = group.iter().map(|c| c.id.clone()).collect();
            for part in &mut self.d.parts[platform_start..] {
                part.shared_with = vec![];
                part.notes.push(format!(
                    "Independent kick-plate assembly for cabinet {}.",
                    ids.join(", ")
                ));
            }
        }
    }
    fn enclosure_panels(&mut self, room: &Room, run: &Run, opening: &ApplianceOpening) {
        if opening.reserved_space {
            return;
        }
        let Some(profile) = self.p.profiles.first().cloned() else {
            if !opening.enclosure_panels.is_empty() {
                self.issue(
                    Severity::Error,
                    &opening.id,
                    "enclosure",
                    "A construction profile is required for panel blank allowances.",
                );
            }
            return;
        };
        let members: Vec<_> = run
            .cabinets
            .iter()
            .filter(|c| {
                c.above_appliance
                    .as_ref()
                    .is_some_and(|link| link.opening_id == opening.id)
            })
            .map(|c| c.id.clone())
            .collect();
        let mut owner = Cabinet::preset(CabinetKind::Upper, "Appliance enclosure");
        owner.id = opening.id.clone();
        owner.profile_override = Some(profile);
        let construction = self.p.construction(&owner).unwrap();
        for panel in &opening.enclosure_panels {
            let thickness = self.material_t(&panel.material_id);
            let x = match panel.side {
                Alignment::Left => opening.offset - thickness,
                Alignment::Right => opening.offset + opening.width,
                Alignment::Center => opening.offset,
            };
            let index = self.part(
                room,
                run,
                &owner,
                construction,
                &format!("enclosure/{}", panel.id),
                "appliance enclosure side panel",
                "enclosure-panel",
                &panel.material_id,
                panel.depth,
                panel.height,
                [x, Z, panel.mount_height],
                [Axis::Y, Axis::Z],
                7,
            );
            let part = &mut self.d.parts[index];
            part.cabinet_id.clear();
            part.shared_with = members.clone();
            part.notes.push(format!("Run-local enclosure panel at offset {}, elevation {}. {}. Confirm fastening and support details from the supplied source; no structural capacity is inferred.",x,panel.mount_height,panel.source));
            if !panel.verified || panel.source.trim().is_empty() {
                self.d.parts[index].ready = false;
                self.issue(Severity::Provisional,&panel.id,"enclosure","Verify panel dimensions, fastening and source before cutting; panel material remains provisional.");
            }
            if panel.side == Alignment::Center
                || panel.mount_height < Z
                || panel.depth <= Z
                || panel.height <= Z
                || panel.mount_height + panel.height > run.effective_ceiling(room.ceiling)
            {
                self.d.parts[index].ready = false;
                self.issue(Severity::Error,&panel.id,"enclosure","Enclosure panels require a left/right side and positive dimensions within the measured floor/ceiling envelope.");
            }
        }
    }
    fn explicit_platform(&mut self, room: &Room, run: &Run, span: &PlatformSpan) {
        let owner = span
            .members
            .iter()
            .find_map(|id| run.cabinets.iter().find(|c| &c.id == id));
        let mut synthetic = Cabinet::preset(CabinetKind::Base, "Independent cabinet kick plate");
        synthetic.id = span.part_prefix.clone();
        // The span owns construction/geometry; the actual cabinet owns portable
        // selections. Resolve finish context on the physical owner before adapting
        // to the synthetic span ID; this derived context is never persisted.
        if let Some(view) = owner.and_then(|c| self.p.construction(c)) {
            let mut settings = owner
                .and_then(|c| c.finish_panels.clone())
                .unwrap_or_default();
            settings.enabled = Some(view.finish_enabled());
            settings.trim_allowance = Some(view.finish_trim());
            settings.material = Some(match view.family_id(MaterialRole::Finish) {
                Some(id) => PlywoodChoice::FamilyId(id.into()),
                None => PlywoodChoice::MaterialId(view.material_id(MaterialRole::Finish).into()),
            });
            synthetic.finish_panels = Some(settings);
        }
        let owner = owner
            .and_then(|c| self.p.construction(c))
            .map(|v| v.owner().root());
        synthetic.plywood_context = owner.map(|c| c.plywood_context.clone()).unwrap_or_default();
        synthetic.plywood_general_id = owner.and_then(|c| c.plywood_general_id.clone());
        synthetic.profile_id = span.profile_id.clone();
        synthetic.profile_override = span.profile_override.clone();
        synthetic.row = span.row;
        synthetic.offset = span.offset;
        synthetic.width = span.width;
        synthetic.depth = span.depth;
        let mut source = run.clone();
        source.platform = span.platform.clone();
        source.platform_spans = None;
        source.cabinets = vec![synthetic];
        let start = self.d.parts.len();
        let issue_start = self.d.issues.len();
        self.platform(room, &source, span.row);
        for issue in &mut self.d.issues[issue_start..] {
            if issue.entity_id == source.cabinets[0].id {
                issue.entity_id = span.id.clone();
            }
        }
        let members: Vec<_> = span
            .members
            .iter()
            .filter(|id| run.cabinets.iter().any(|c| &c.id == *id))
            .cloned()
            .collect();
        let owner = members
            .first()
            .and_then(|id| run.cabinets.iter().find(|c| &c.id == id));
        let delta = owner.map(|c| span.offset - c.offset).unwrap_or(Z);
        for part in &mut self.d.parts[start..] {
            part.cabinet_id = owner.map(|c| c.id.clone()).unwrap_or_default();
            part.shared_with = if members.len() > 1 {
                members.clone()
            } else {
                vec![]
            };
            part.origin[0] = part.origin[0] + delta;
            part.notes.push(format!("Persistent platform span {} at offset {}, width {}. Independent cabinet base; neighboring kick plates have separate identities.",span.id,span.offset,span.width));
        }
    }
    fn fillers(&mut self, room: &Room, run: &Run, row: u8) {
        let cs: Vec<_> = run.cabinets.iter().filter(|c| c.row == row).collect();
        let Some(first) = cs.iter().min_by_key(|c| c.offset) else {
            return;
        };
        let Some(last) = cs.iter().max_by_key(|c| c.offset + c.width) else {
            return;
        };
        for (name, c, width, x) in [
            (
                "left",
                *first,
                run.filler_left,
                -run.filler_left - crate::placement::side_overhangs(self.p, first)[0],
            ),
            (
                "right",
                *last,
                run.filler_right,
                last.width + crate::placement::side_overhangs(self.p, last)[1],
            ),
        ] {
            if width <= Z {
                continue;
            }
            if let Some(construction) = self.p.construction(c) {
                let (_, h) = self.elevation_height(run, c);
                let ft = construction.planning_thickness(MaterialRole::Frame);
                self.part(
                    room,
                    run,
                    c,
                    construction,
                    &format!("filler-{name}"),
                    &format!("{name} run filler"),
                    "filler",
                    construction.material_id(MaterialRole::Frame),
                    width,
                    h,
                    [x, c.depth - ft, Z],
                    [Axis::X, Axis::Z],
                    7,
                );
            }
        }
    }
    fn scene(&mut self, room: &Room) {
        for obstacle in &room.obstacles {
            if crate::placement::obstacle_owner(self.p, obstacle).is_none() {
                self.issue(Severity::Provisional,&obstacle.id,"obstacles.owner",
                    format!("{} has no unambiguous wall assignment. Review it in Room settings before relying on wall fit; it is not reserved on any elevation.",obstacle.name));
            }
        }
        for run in &room.runs {
            for c in &run.cabinets {
                let zones: Vec<_> = crate::placement::installed_zones(self.p, run, c)
                    .iter()
                    .map(|z| crate::placement::local_to_room(run, z))
                    .collect();
                if !crate::placement::cabinet_within_run(self.p, run, c) {
                    self.issue(
                        Severity::Error,
                        &c.id,
                        "placement",
                        "Installed cabinet/front/panel envelope extends beyond this wall or island.",
                    );
                    self.block_cabinet(&c.id);
                }
                for obstacle in &room.obstacles {
                    if !crate::placement::obstacle_affects_face(self.p, run, c.row, obstacle) {
                        continue;
                    }
                    let cl = obstacle.clearance;
                    let other = Zone {
                        name: obstacle.name.clone(),
                        x: obstacle.x - cl,
                        y: obstacle.y - cl,
                        z: obstacle.z - cl,
                        width: obstacle.width + cl * 2,
                        depth: obstacle.depth + cl * 2,
                        height: obstacle.height + cl * 2,
                    };
                    if zones.iter().any(|zone| zone_intersects(zone, &other)) {
                        self.issue(
                            Severity::Error,
                            &c.id,
                            if crate::placement::finished_base_envelope(self.p, run, c).is_some() {
                                "finish_base"
                            } else {
                                "obstacles"
                            },
                            format!("Installed envelope interferes with {}.", obstacle.name),
                        );
                        self.block_cabinet(&c.id);
                    }
                }
            }
        }
    }
}
fn intersects(a: Length, b: Length, x: Length, y: Length) -> bool {
    a < b && x < y && a < y && x < b
}
fn zone_intersects(a: &Zone, b: &Zone) -> bool {
    intersects(a.x, a.x + a.width, b.x, b.x + b.width)
        && intersects(a.y, a.y + a.depth, b.y, b.y + b.depth)
        && intersects(a.z, a.z + a.height, b.z, b.z + b.height)
}
pub(crate) fn part_zone(p: &Part) -> Zone {
    let mut size = [p.assembled_thickness(); 3];
    let axis = |a: Axis| match a {
        Axis::X => 0,
        Axis::Y => 1,
        Axis::Z => 2,
    };
    size[axis(p.axes[0])] = p.finished_width;
    size[axis(p.axes[1])] = p.finished_length;
    Zone {
        name: p.name.clone(),
        x: p.origin[0],
        y: p.origin[1],
        z: p.origin[2],
        width: size[0],
        depth: size[1],
        height: size[2],
    }
}
fn part_intersects(p: &Part, z: &Zone) -> bool {
    let a = part_zone(p);
    if !zone_intersects(&a, z) {
        return false;
    }
    // Through-notches remove material, rather than leaving a false rectangular collision.
    if p.role == "frame-stile" && p.axes == [Axis::X, Axis::Z] {
        let x0 = a.x.max(z.x);
        let x1 = (a.x + a.width).min(z.x + z.width);
        let z0 = a.z.max(z.z);
        let z1 = (a.z + a.height).min(z.z + z.height);
        if p.machining.iter().any(|op| {
            op.kind == "notch"
                && op.depth >= p.thickness
                && a.x + op.x <= x0
                && a.x + op.x + op.width >= x1
                && a.z + op.y <= z0
                && a.z + op.y + op.length >= z1
        }) {
            return false;
        }
    }
    true
}
/// The first supported apron construction detail: a single centered apron above doors.
fn supported_apron(c: &Cabinet) -> Option<&ApronSpec> {
    if c.sinks.len() != 1 || c.sections.len() != 1 {
        return None;
    }
    let sink = &c.sinks[0];
    let fronts = &c.sections[0].fronts;
    if sink.mount != SinkMount::Apron
        || fronts.len() != 2
        || fronts[0].kind != FrontKind::Apron
        || !matches!(fronts[1].kind, FrontKind::Door | FrontKind::DoorPair)
    {
        return None;
    }
    sink.apron.as_ref().filter(|a| {
        a.verified
            && a.opening_width > Z
            && a.opening_width < c.width
            && a.opening_height > Z
            && a.opening_height < c.height
    })
}
