// Construction primitives keep assembly references and machining dimensions explicit.
#![allow(clippy::too_many_arguments)]
use crate::{measure::Length, model::*};

const Z: Length = Length::ZERO;
fn mm(n: i64) -> Length {
    Length::mm(n, 1)
}
fn inch(n: i64, d: i64) -> Length {
    Length::inch(n, d)
}

pub fn calculate(project: &Project) -> Design {
    let mut b = Builder {
        p: project,
        d: Design::default(),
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
    b.d
}
struct Builder<'a> {
    p: &'a Project,
    d: Design,
}
impl Builder<'_> {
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
        p: &ConstructionProfile,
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
        let material = self.p.material(mat);
        let t = material.map(|m| m.thickness).unwrap_or(Z);
        let valid = w > Z && len > Z && t > Z;
        if !valid {
            self.issue(
                Severity::Error,
                &c.id,
                "parts",
                format!(
                    "{name}: positive dimensions and an actual material thickness are required."
                ),
            );
        }
        let ready = valid && p.verified && !p.source.trim().is_empty();
        let allowance = p.edge_allowance.max(Z);
        let i = self.d.parts.len();
        self.d.parts.push(Part{
            id:format!("{}/{}",c.id,key),cabinet_id:c.id.clone(),run_id:run.id.clone(),room_id:room.id.clone(),
            name:name.into(),role:role.into(),material_id:mat.into(),width:w+allowance*2,length:len+allowance*2,thickness:t,
            finished_width:w,finished_length:len,quantity:1,grain:material.map(|m|m.grain).unwrap_or(Grain::Any),
            allow_rotation:material.is_some_and(|m|m.grain==Grain::Any),origin,axes,machining:vec![],ready,
            notes:vec![format!("Construction {} revision {}. Raw blank includes {} allowance at every edge; final dimensions exclude it.",p.id,p.revision,allowance)],
            assembly_step:step,
        });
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
    fn hw(&mut self, c: &Cabinet, id: &str, q: u32, purpose: &str, ready: bool) {
        if q == 0 {
            return;
        }
        let h = self.p.hardware_item(id);
        let ok = h.is_some_and(|h| h.verified);
        if !ok {
            self.issue(
                Severity::Provisional,
                &c.id,
                "hardware",
                format!("Select and verify hardware '{id}' for {purpose}."),
            );
        }
        self.d.hardware.push(HardwareUse {
            hardware_id: id.into(),
            cabinet_id: c.id.clone(),
            quantity: q,
            purpose: purpose.into(),
            ready: ready && ok,
        });
    }
    fn block_since(&mut self, start: usize) {
        for p in &mut self.d.parts[start..] {
            p.ready = false;
        }
    }
    fn run(&mut self, room: &Room, run: &Run) {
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
        for row in [0, 1] {
            let cs: Vec<_> = run.cabinets.iter().filter(|c| c.row == row).collect();
            if cs.is_empty() {
                continue;
            }
            let extent = cs
                .iter()
                .map(|c| c.offset + c.width + self.panel_t(c, c.surfaces.right))
                .max()
                .unwrap_or(Z)
                + run.filler_right
                + run.fitting_allowance;
            let left = cs
                .iter()
                .map(|c| c.offset - self.panel_t(c, c.surfaces.left))
                .min()
                .unwrap_or(Z);
            if left < run.filler_left {
                self.issue(Severity::Error,&run.id,"fit","Left filler/end panel overlaps the first cabinet; move its offset to leave the required space.");
            }
            if extent > run.length {
                self.issue(Severity::Error,&run.id,"fit",format!("Row {} occupies {} including right filler, end panels and allowance, exceeding run {}.",row+1,extent,run.length));
            }
            for (i, c) in cs.iter().enumerate() {
                for other in cs.iter().skip(i + 1) {
                    let a = c.offset - self.panel_t(c, c.surfaces.left);
                    let ar = c.offset + c.width + self.panel_t(c, c.surfaces.right);
                    let x = other.offset - self.panel_t(other, other.surfaces.left);
                    let xr = other.offset + other.width + self.panel_t(other, other.surfaces.right);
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
            if run.platform.enabled {
                self.platform(room, run, row);
            }
            self.fillers(room, run, row);
        }
    }
    fn panel_t(&self, c: &Cabinet, s: Surface) -> Length {
        if matches!(s, Surface::PlainPanel | Surface::DecorativePanel) {
            c.surfaces
                .panel_material
                .as_deref()
                .and_then(|id| self.p.material(id))
                .map(|m| m.thickness)
                .or_else(|| self.p.profile(c).map(|p| self.material_t(&p.case_material)))
                .unwrap_or(Z)
        } else {
            Z
        }
    }
    fn elevation_height(&self, r: &Run, c: &Cabinet) -> (Length, Length) {
        if c.kind == CabinetKind::Upper {
            (c.mount_height, c.height)
        } else {
            let base = if r.platform.enabled {
                r.platform.height
            } else {
                Z
            };
            (base, c.height - base)
        }
    }
    fn block_cabinet(&mut self, id: &str) {
        for p in &mut self.d.parts {
            if p.cabinet_id == id {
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
        let Some(p) = self.p.profile(c) else {
            self.issue(
                Severity::Error,
                &c.id,
                "profile_id",
                "Choose an embedded construction profile.",
            );
            return;
        };
        let t = self.material_t(&p.case_material);
        let bt = self.material_t(&p.back_material);
        let ft = self.material_t(&p.frame_material);
        let (elevation, h) = self.elevation_height(run, c);
        let w = c.width;
        let d = c.depth - ft;
        let f = p.frame_width;
        let g = p.back_groove_depth;
        let r = p.case_rabbet_depth;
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
            || t <= Z
            || ft <= Z
            || f < t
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
        if elevation + h > room.ceiling - run.ceiling_allowance {
            self.issue(
                Severity::Error,
                &c.id,
                "height",
                "Cabinet exceeds the ceiling installation envelope.",
            );
        }
        if c.kind == CabinetKind::Upper && c.mount_height < run.counter_height + run.upper_gap {
            self.issue(
                Severity::Warning,
                &c.id,
                "mount_height",
                "Upper is below the run's countertop reference plus upper gap.",
            );
        }
        if g <= Z || g >= t || r <= Z || r >= t || back_y < Z || inner_back >= d {
            self.issue(Severity::Error,&c.id,"joinery","Back groove, bottom rabbet or rear setback is incompatible with actual case material.");
        }
        let enclosed = matches!(c.kind, CabinetKind::Upper | CabinetKind::Tall);
        for (side, x) in [("left", Z), ("right", w - t)] {
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("case-{side}"),
                &format!("{side} carcass side"),
                "case-side",
                &p.case_material,
                d,
                h,
                [x, Z, Z],
                [Axis::Y, Axis::Z],
                1,
            );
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
            if !enclosed {
                self.mach(i,"rabbet","inside",Z,Z,d,t,r,"Bottom-edge rabbet: width equals bottom thickness; depth is profile engagement.");
            } else {
                self.mach(i,"pocket_joint","inside",Z,Z,d,t,Z,"Top/bottom butt between sides; drill mating panel pocket holes for actual thickness.");
            }
        }
        let bottom_w = if enclosed {
            w - t * 2
        } else {
            w - t * 2 + r * 2
        };
        let bottom_x = if enclosed { t } else { t - r };
        let i = self.part(
            room,
            run,
            c,
            p,
            "case-bottom",
            "carcass bottom",
            "case-bottom",
            &p.case_material,
            bottom_w,
            d,
            [bottom_x, Z, Z],
            [Axis::X, Axis::Y],
            2,
        );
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
        if enclosed {
            self.mach(i,"pocket_holes","underside",Z,Z,t,d,Z,"3/4 inch stock example: 1-1/4 inch pocket screws; reset jig/screw for actual stock.");
        }
        if enclosed {
            let i = self.part(
                room,
                run,
                c,
                p,
                "case-top",
                "enclosed carcass top",
                "case-top",
                &p.case_material,
                w - t * 2,
                d,
                [t, Z, h - t],
                [Axis::X, Axis::Y],
                3,
            );
            self.mach(
                i,
                "groove",
                "underside",
                Z,
                back_y,
                w - t * 2,
                bt,
                g,
                "Back top groove.",
            );
            for (name, z) in [("upper", h - t - inch(7, 2)), ("lower", t)] {
                let i = self.part(
                    room,
                    run,
                    c,
                    p,
                    &format!("mount-rail-{name}"),
                    &format!("{name} rear mounting rail"),
                    "mounting-rail",
                    &p.case_material,
                    w - t * 2,
                    inch(7, 2),
                    [t, inner_back, z],
                    [Axis::X, Axis::Z],
                    3,
                );
                self.mach(i,"pocket_holes","rear",Z,Z,t,inch(7,2),Z,"Attach ends to case sides; fastening into wall must pass through rail into verified studs.");
            }
            self.issue(Severity::Warning,&c.id,"mounting","Verify wall substrate, stud locations, fastener schedule and installed loads on site; no structural capacity is certified by this plan.");
            self.hw(
                c,
                "mounting-screw",
                4,
                "provisional wall stud fastening allowance; confirm schedule on site",
                false,
            );
        } else {
            // Top-front/rear stretchers horizontal; rear lower rail vertical.
            for (name, y, z, axes, bw, bl) in [
                (
                    "top-front",
                    d - inch(4, 1),
                    h - t,
                    [Axis::X, Axis::Y],
                    w - t * 2,
                    inch(4, 1),
                ),
                (
                    "top-back",
                    Z,
                    h - t,
                    [Axis::X, Axis::Y],
                    w - t * 2,
                    inch(4, 1),
                ),
                (
                    "rear-upper",
                    inner_back,
                    h - inch(4, 1) - t,
                    [Axis::X, Axis::Z],
                    w - t * 2,
                    inch(4, 1),
                ),
                (
                    "rear-lower",
                    inner_back,
                    t,
                    [Axis::X, Axis::Z],
                    w - t * 2,
                    inch(4, 1),
                ),
            ] {
                let i = self.part(
                    room,
                    run,
                    c,
                    p,
                    &format!("brace-{name}"),
                    &format!("{name} brace"),
                    "brace",
                    &p.case_material,
                    bw,
                    bl,
                    [t, y, z],
                    axes,
                    3,
                );
                self.mach(i,"pocket_holes","ends",Z,Z,t,bl,Z,"Glue and pocket screw brace ends; rear braces accept installation fastening into studs.");
            }
        }
        let back = self.part(
            room,
            run,
            c,
            p,
            "case-back",
            "grooved carcass back",
            "case-back",
            &p.back_material,
            w - t * 2 + g * 2,
            h - t * 2 + g * 2,
            [t - g, back_y, t - g],
            [Axis::X, Axis::Z],
            3,
        );
        self.d.parts[back].notes.push("Back groove coordinates are measured from each part's rear/bottom reference edges; dry-fit and square before attaching final brace.".into());
        // Two full-height stiles; rails fit between them.
        for (side, x) in [("left", Z), ("right", w - f)] {
            self.part(
                room,
                run,
                c,
                p,
                &format!("frame-{side}"),
                &format!("{side} face-frame stile"),
                "frame-stile",
                &p.frame_material,
                f,
                h,
                [x, d, Z],
                [Axis::X, Axis::Z],
                4,
            );
        }
        for (name, z) in [("bottom", Z), ("top", h - f)] {
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("frame-{name}"),
                &format!("{name} face-frame rail"),
                "frame-rail",
                &p.frame_material,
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
                    p,
                    &format!("{}/stile", s.id),
                    "section dividing face stile",
                    "frame-stile",
                    &p.frame_material,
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
                    p,
                    &format!("{}/partition", s.id),
                    "section carcass partition",
                    "partition",
                    &p.case_material,
                    d - inner_back,
                    h - t * 2,
                    [px, inner_back, t],
                    [Axis::Y, Axis::Z],
                    3,
                );
            }
            self.section(room, run, c, p, s, sx, sw, h, inside_depth, inner_back);
            sx = sx + sw + f;
        }
        if c.kind == CabinetKind::Tall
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
                        t
                    } else {
                        x - (f - t) / 2
                    };
                    let shelf_right = if c.sections.last().is_some_and(|a| a.id == s.id) {
                        w - t
                    } else {
                        x + sw + (f - t) / 2
                    };
                    let i = self.part(
                        room,
                        run,
                        c,
                        p,
                        &format!("{}/tall-fixed-middle", s.id),
                        "tall cabinet fixed middle shelf",
                        "fixed-shelf",
                        &p.case_material,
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
                    .unwrap_or(&p.case_material);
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
                        p,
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
                        p,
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
        self.sinks(room, run, c, p, h, inner_back, start);
        self.d.assemblies.push(Assembly{cabinet_id:c.id.clone(),width:w,carcass_height:h,depth:c.depth,elevation,steps:vec![
            "1. Measure actual stock; cut labeled blanks and machine coordinated back grooves and bottom rabbets.".into(),
            "2. Dry-fit, glue and assemble carcass square; install partitions, fixed shelves, braces and back.".into(),
            "3. Pocket screw face-frame rails between stiles; attach square frame to case.".into(),
            "4. Level shared platform; verify site mounting and fasten cabinets through structural rails into suitable framing.".into(),
            "5. Machine drawer bottoms/hooks with the selected slide template; install runners, locks and boxes.".into(),
            "6. Assemble frame-and-panel fronts; bore hinge cups; fit overlays, reveals and hardware. Check movement before finishing.".into(),
        ]});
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
        p: &ConstructionProfile,
        s: &Section,
        x: Length,
        w: Length,
        h: Length,
        inside_depth: Length,
        inner_back: Length,
    ) {
        let f = p.frame_width;
        let ft = self.material_t(&p.frame_material);
        let t = self.material_t(&p.case_material);
        let n = s.fronts.len();
        let clear_h = h - f * (n as i64 + 1);
        let visible_sum = clear_h + p.overlay * (n as i64 * 2);
        let fixed = s
            .fronts
            .iter()
            .filter_map(|f| f.height)
            .fold(Z, |a, x| a + x);
        let auto = s.fronts.iter().filter(|f| f.height.is_none()).count();
        if n == 0 || fixed > visible_sum || (auto == 0 && fixed != visible_sum) {
            self.issue(Severity::Error,&c.id,"front.height","Front heights must fill the section after accounting for face-frame rails and overlays.");
        }
        let auto_h = if auto > 0 {
            (visible_sum - fixed) / auto as i64
        } else {
            Z
        };
        // Front list is top-to-bottom.
        let mut top = h - f;
        for (fi, front) in s.fronts.iter().enumerate() {
            let front_h = front.height.unwrap_or(auto_h);
            let oh = front_h - p.overlay * 2;
            let oz = top - oh;
            if oh <= Z {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "front.height",
                    "Visible front height must exceed twice its overlay.",
                );
            }
            let fw = w + p.overlay * 2;
            let mut o = Opening {
                cabinet_id: c.id.clone(),
                section_id: s.id.clone(),
                front_id: front.id.clone(),
                x,
                z: oz,
                width: w,
                height: oh,
                front_width: fw,
                front_height: front_h,
                drawer_inside_width: None,
                drawer_outside_width: None,
                drawer_box_height: None,
            };
            if fi > 0 {
                let rail = self.part(
                    room,
                    run,
                    c,
                    p,
                    &format!("{}/rail", front.id),
                    "front dividing rail",
                    "frame-rail",
                    &p.frame_material,
                    f,
                    w,
                    [x, c.depth - ft, top],
                    [Axis::Z, Axis::X],
                    4,
                );
                self.mach(rail,"pocket_holes","rear",Z,Z,f,ft,Z,"Dividing rail ends butt to section stiles; opening dimensions include its full width.");
            }
            match front.kind {
                FrontKind::Drawer => {
                    self.drawer(room, run, c, p, front, &mut o, inside_depth);
                    self.shaker(
                        room,
                        run,
                        c,
                        p,
                        &format!("{}/front", front.id),
                        "drawer front",
                        fw,
                        front_h,
                        [x - p.overlay, c.depth, oz - p.overlay],
                        true,
                    );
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
                            p,
                            &key,
                            "door",
                            dw,
                            front_h,
                            [dx, c.depth, oz - p.overlay],
                            false,
                        );
                        self.hinges(c, p, front, &key, start, door == 0, dw, front_h);
                    }
                    self.pull(c, front, count);
                }
                FrontKind::FalseFront | FrontKind::Apron => {
                    self.shaker(
                        room,
                        run,
                        c,
                        p,
                        &format!("{}/front", front.id),
                        if front.kind == FrontKind::Apron {
                            "apron presentation front"
                        } else {
                            "false drawer front"
                        },
                        fw,
                        front_h,
                        [x - p.overlay, c.depth, oz - p.overlay],
                        true,
                    );
                    if front.kind == FrontKind::Apron {
                        self.issue(Severity::Provisional,&c.id,"apron","Apron-front opening and removable rails require the sink manufacturer's exact installation detail; front is a presentation until verified.");
                        for part in self
                            .d
                            .parts
                            .iter_mut()
                            .filter(|a| a.id.starts_with(&format!("{}/{}", c.id, front.id)))
                        {
                            part.ready = false;
                        }
                    }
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
                t
            } else {
                x - (f - t) / 2
            };
            let shelf_right = if c.sections.last().is_some_and(|a| a.id == s.id) {
                c.width - t
            } else {
                x + w + (f - t) / 2
            };
            let shelf_width = shelf_right - shelf_x;
            let depth = shelf.depth.min(c.depth - ft - inner_back);
            if shelf.depth <= Z
                || shelf.depth > c.depth - ft - inner_back
                || shelf.elevation < t
                || shelf.elevation + t > h - t
            {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "shelf",
                    "Shelf dimensions/elevation extend outside the usable carcass.",
                );
            }
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("{}/{}", s.id, shelf.id),
                if shelf.kind == ShelfKind::Fixed {
                    "fixed shelf"
                } else {
                    "adjustable shelf"
                },
                "shelf",
                &p.case_material,
                shelf_width - clear,
                depth,
                [shelf_x + clear / 2, inner_back, shelf.elevation],
                [Axis::X, Axis::Y],
                3,
            );
            if shelf.kind == ShelfKind::Fixed {
                self.mach(i,"pocket_holes","underside",Z,Z,t,depth,Z,"Fasten shelf ends to side supports/partitions with stock-appropriate pocket screws.");
            } else {
                self.hw(c, "shelf-pin", 4, "adjustable shelf supports", true);
                let pitch = p.shelf_pin_pitch;
                if pitch <= Z {
                    self.issue(
                        Severity::Error,
                        &c.id,
                        "shelf_pin_pitch",
                        "Shelf-pin pitch must be positive.",
                    );
                } else {
                    self.mach(i,"shelf_pin_reference","case_inside",x,shelf.elevation,mm(5),depth,Z,format!("Four supports at elevation {}; two rows per side, {} pitch. Drill actual selected pin diameter/depth; stop below outside surface. Front/back rows 37 mm from shelf support edges.",shelf.elevation,pitch));
                    // Actual bore marks belong to the two vertical supporting parts.
                    let support_ids: Vec<usize> = self
                        .d
                        .parts
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| {
                            a.cabinet_id == c.id && (a.role == "case-side" || a.role == "partition")
                        })
                        .filter(|(_, a)| {
                            let support_x = a.origin[0];
                            (support_x - x).abs() <= f + t || (support_x - (x + w)).abs() <= f + t
                        })
                        .map(|(j, _)| j)
                        .collect();
                    for j in support_ids {
                        for y in [inner_back + mm(37), inner_back + depth - mm(37)] {
                            self.mach(j,"shelf_pin","inside",y,shelf.elevation,mm(5),mm(5),mm(10),"Nominal 5 mm pin pilot; verify selected pin geometry and use depth stop. Position is measured from case rear/bottom.");
                        }
                    }
                }
            }
        }
    }
    fn pull(&mut self, c: &Cabinet, f: &Front, count: u32) {
        if let Some(id) = f.pull_id.as_ref().or(c.pull_id.as_ref()) {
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
        p: &ConstructionProfile,
        key: &str,
        label: &str,
        w: Length,
        h: Length,
        origin: [Length; 3],
        drawer: bool,
    ) {
        let f = p.front_frame_width;
        let ten = p.front_tenon;
        let ft = self.material_t(&p.frame_material);
        let pm = if drawer {
            &p.drawer_panel_material
        } else {
            &p.door_panel_material
        };
        let pt = self.material_t(pm);
        let groove = if pt > inch(1, 4) { inch(1, 4) } else { pt };
        if w <= f * 2 || h <= f * 2 || ten <= Z || ten >= f || pt > ft {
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
                p,
                &format!("{key}/stile-{name}"),
                &format!("{label} {name} stile"),
                "front-stile",
                &p.frame_material,
                f,
                h,
                [origin[0] + dx, origin[1], origin[2]],
                [Axis::X, Axis::Z],
                6,
            );
            self.mach(i,"groove","inner_edge",Z,Z,groove,h,ten,"Centered groove accepts rail tenons and panel tongue; groove width follows actual panel tongue.");
        }
        for (name, dz) in [("bottom", Z), ("top", h - f)] {
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("{key}/rail-{name}"),
                &format!("{label} {name} rail"),
                "front-rail",
                &p.frame_material,
                f,
                w - f * 2 + ten * 2,
                [origin[0] + f - ten, origin[1], origin[2] + dz],
                [Axis::Z, Axis::X],
                6,
            );
            self.mach(
                i,
                "tenon",
                "both_ends",
                Z,
                Z,
                f,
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
            p,
            &format!("{key}/panel"),
            &format!("{label} panel"),
            "front-panel",
            pm,
            w - f * 2 + ten * 2,
            h - f * 2 + ten * 2,
            [
                origin[0] + f - ten,
                origin[1] + (ft - pt) / 2,
                origin[2] + f - ten,
            ],
            [Axis::X, Axis::Z],
            6,
        );
        if pt > groove {
            self.mach(i,"rabbet","front_perimeter",Z,Z,ten,ten,pt-groove,"Reduce perimeter to groove-width tongue; test fit. Engine uses MDF/ply panel, not solid-wood expansion design.");
        }
    }
    fn decorative_panel(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        p: &ConstructionProfile,
        key: &str,
        mat: &str,
        w: Length,
        h: Length,
        origin: [Length; 3],
        axes: [Axis; 2],
    ) {
        // Applied decorative slab with shallow applied trim, rather than assuming a door's hinge or loads.
        self.part(
            room,
            run,
            c,
            p,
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
                p,
                &format!("{key}/trim-{name}"),
                "decorative end trim rail",
                "decorative-trim",
                &p.frame_material,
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
        p: &ConstructionProfile,
        f: &Front,
        o: &mut Opening,
        inside_depth: Length,
    ) {
        let start = self.d.parts.len();
        let id = f.slide_id.as_deref().unwrap_or(&c.slide_id);
        let hardware = self.p.hardware_item(id);
        let Some(slide) = hardware.and_then(|h| h.slide.as_ref()) else {
            self.issue(Severity::Provisional,&c.id,"slide_id","Select a supported slide profile with complete dimensional rules; drawer box is excluded.");
            self.hw(c, id, 1, "drawer runner set", false);
            return;
        };
        let dt = self.material_t(&p.drawer_material);
        let bt = self.material_t(&p.drawer_bottom_material);
        let iw = o.width - slide.inside_width_deduction;
        let ow = iw + dt * 2;
        let dh = f
            .drawer_height
            .unwrap_or(o.height - slide.top_clearance - slide.bottom_clearance);
        let dl = f.drawer_depth.unwrap_or(slide.drawer_length);
        o.drawer_inside_width = Some(iw);
        o.drawer_outside_width = Some(ow);
        o.drawer_box_height = Some(dh);
        let ready = hardware.is_some_and(|h| h.verified)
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
        if !ready {
            self.issue(Severity::Provisional,&c.id,"drawer",format!("Drawer {} does not satisfy verified slide width/thickness/depth/height/recess rules. Inside cabinet depth {}, drawer side {}, box height {}. Do not cut its box.",f.id,inside_depth,dt,dh));
        }
        let box_x = o.x + (o.width - ow) / 2;
        let front_y = c.depth - mm(3) / 2;
        let back_y = front_y - dl;
        let box_z = o.z + slide.bottom_clearance;
        let groove = p.drawer_groove_depth;
        for (name, x) in [("left", box_x), ("right", box_x + ow - dt)] {
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("{}/box-side-{name}", f.id),
                &format!("drawer {name} side"),
                "drawer-side",
                &p.drawer_material,
                dh,
                dl,
                [x, back_y, box_z],
                [Axis::Z, Axis::Y],
                5,
            );
            self.mach(i,"groove","inside",p.drawer_bottom_recess,Z,bt,dl,groove,"Bottom groove lower edge equals manufacturer bottom recess, not nominal rounded 1/2 inch.");
        }
        for (name, y) in [("back", back_y), ("front", front_y - dt)] {
            let i = self.part(
                room,
                run,
                c,
                p,
                &format!("{}/box-{name}", f.id),
                &format!("drawer box {name}"),
                "drawer-box-end",
                &p.drawer_material,
                iw,
                dh,
                [box_x + dt, y, box_z],
                [Axis::X, Axis::Z],
                5,
            );
            self.mach(i,"groove","inside",Z,p.drawer_bottom_recess,iw,bt,groove,"Butt joints between full-length sides: end length equals inside width; do not subtract side thickness a second time.");
            if name == "back" {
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
                for x in [mm(7), iw - mm(7)] {
                    self.mach(i,"bore","rear",x,mm(11),slide.hook_diameter,slide.hook_diameter,slide.hook_depth,format!("Rear hook; use {} template to establish exact reference and alignment.",slide.template));
                }
            } else {
                self.mach(i,"template","inside_front_bottom",Z,Z,Z,Z,Z,format!("Use {} for both locking devices; 2.5 mm pilot and installation angle are template-controlled.",slide.template));
            }
        }
        let i = self.part(
            room,
            run,
            c,
            p,
            &format!("{}/box-bottom", f.id),
            "drawer bottom",
            "drawer-bottom",
            &p.drawer_bottom_material,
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
        self.d.parts[i].notes.push(format!("Inside drawer width {} = clear opening {} minus slide deduction {}. Outside width {} adds twice actual side {}.",iw,o.width,slide.inside_width_deduction,ow,dt));
        if !ready {
            self.block_since(start);
        }
        self.hw(c, id, 1, "drawer runner pair/set", ready);
        if let Some(hardware) = hardware {
            for accessory in &hardware.accessories {
                self.hw(
                    c,
                    &accessory.hardware_id,
                    accessory.quantity,
                    "slide profile required accessory",
                    ready,
                );
            }
        }
        if ow > dl * 2 {
            self.issue(Severity::Warning,&c.id,"drawer_width","Blum recommends optional lateral stabilization when drawer width exceeds twice drawer length; this does not increase load capacity.");
        }
        if bt <= Z || p.drawer_bottom_recess + bt >= dh {
            self.issue(
                Severity::Error,
                &c.id,
                "drawer_bottom",
                "Drawer bottom groove leaves no usable box wall.",
            );
            self.block_since(start);
        }
    }
    fn hinges(
        &mut self,
        c: &Cabinet,
        p: &ConstructionProfile,
        f: &Front,
        key: &str,
        start: usize,
        left: bool,
        w: Length,
        h: Length,
    ) {
        let id = f.hinge_id.as_deref().unwrap_or(&c.hinge_id);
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
        let ft = self.material_t(&p.frame_material);
        let count = f.hinges_per_door;
        let conservative_count = if h <= Length::whole(40) {
            2
        } else if h <= Length::whole(60) {
            3
        } else if h <= Length::whole(80) {
            4
        } else {
            5
        };
        let minimum_margin = rule.cup_diameter / 2 + mm(3);
        let margin = inch(3, 1).min((h - w - mm(1)) / 2).max(minimum_margin);
        let spacing = h - margin * 2;
        let ready = hardware.is_some_and(|h| h.verified)
            && rule.overlay == p.overlay
            && ft <= rule.max_door_thickness
            && rule.cup_depth < ft
            && count >= conservative_count
            && count <= 8
            && spacing > w;
        if !ready {
            self.issue(Severity::Provisional,&c.id,"hinges_per_door","Hinge overlay/thickness/count/spacing conflicts: use a supported door, place outer hinges farther apart than door width, and verify door weight.");
            self.block_since(start);
        }
        self.issue(Severity::Warning,&c.id,"door_weight","Confirm actual door weight against Blum's hinge-count guide. Height bands 40/60/80/100 inches are conservative application policy, not a load certification.");
        self.hw(c, id, count, "door hinges", ready);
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
    fn sinks(
        &mut self,
        room: &Room,
        run: &Run,
        c: &Cabinet,
        p: &ConstructionProfile,
        h: Length,
        inner_back: Length,
        start: usize,
    ) {
        if c.kind == CabinetKind::Sink && c.sinks.is_empty() {
            self.issue(Severity::Provisional,&c.id,"sinks","Enter sink manufacturer's minimum cabinet, bowl, mounting and plumbing data; outside width alone cannot establish fit.");
            self.block_since(start);
        }
        let mut zones: Vec<(&str, Zone)> = vec![];
        for sink in &c.sinks {
            let complete = sink.minimum_cabinet.is_some()
                && sink.bowl_width.is_some()
                && sink.bowl_front_back.is_some()
                && sink.bowl_depth.is_some()
                && sink.installation_verified
                && !sink.source.trim().is_empty()
                && !sink.plumbing.is_empty();
            if !complete {
                self.issue(Severity::Provisional,&c.id,"sink","Missing verified minimum cabinet/bowl/mounting/plumbing information; sink cabinet remains provisional.");
                self.block_since(start);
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
            let t = self.material_t(&p.case_material);
            if zone.x < t
                || zone.x + zone.width > c.width - t
                || zone.y < inner_back
                || zone.y + zone.depth > c.depth - self.material_t(&p.frame_material)
                || zone.z < t
            {
                self.issue(
                    Severity::Error,
                    &c.id,
                    "sink.position",
                    "Bowl/mounting clearance exceeds the carcass interior.",
                );
                self.block_since(start);
            }
            zones.push((&sink.id, zone));
            for plumbing in &sink.plumbing {
                zones.push((&sink.id, plumbing.clone()));
            }
            if let Some(support) = &sink.support {
                let available = c.width - t * 2;
                let depth = (c.depth - self.material_t(&p.frame_material) - inner_back).max(Z);
                for (name, y) in [
                    ("rear", inner_back),
                    (
                        "front",
                        c.depth - self.material_t(&p.frame_material) - support.width,
                    ),
                ] {
                    let i = self.part(
                        room,
                        run,
                        c,
                        p,
                        &format!("{}/support-{name}", sink.id),
                        &format!("sink {name} support"),
                        "sink-support",
                        &support.material_id,
                        available,
                        support.width,
                        [t, y, support.elevation],
                        [Axis::X, Axis::Y],
                        3,
                    );
                    self.d.parts[i].notes.push(support.notes.clone());
                    if !support.verified
                        || self.material_t(&support.material_id) != support.thickness
                        || support.width > depth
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
        for (zi, (_, zone)) in zones.iter().enumerate() {
            if zone.width <= Z || zone.depth <= Z || zone.height <= Z {
                continue;
            }
            let conflicts: Vec<String> = self.d.parts[start..]
                .iter()
                .filter(|part| {
                    part.role != "sink-support"
                        && part.role != "front-panel"
                        && part.role != "front-stile"
                        && part.role != "front-rail"
                })
                .filter(|part| part_intersects(part, zone))
                .map(|part| part.name.clone())
                .collect();
            if !conflicts.is_empty() {
                self.issue(Severity::Error,&c.id,"sink.interference",format!("{} interferes with {}. Change supports/front layout/interior or supply the manufacturer's opening detail.",zone.name,conflicts.join(", ")));
                self.block_since(start);
            }
            for (_, other) in zones.iter().skip(zi + 1) {
                if zone.name.contains("basin clearance")
                    && other.name.contains("basin clearance")
                    && zone_intersects(zone, other)
                {
                    self.issue(
                        Severity::Error,
                        &c.id,
                        "sink.spacing",
                        "Sink basin clearance envelopes overlap.",
                    );
                    self.block_since(start);
                }
            }
        }
    }
    fn platform(&mut self, room: &Room, run: &Run, row: u8) {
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
        let mut groups: Vec<Vec<&Cabinet>> = vec![];
        for c in cs {
            if let Some(group) = groups.last_mut() {
                let last = group.last().unwrap();
                if last.offset + last.width == c.offset
                    && last.depth == c.depth
                    && last.profile_id == c.profile_id
                {
                    group.push(c);
                    continue;
                }
            }
            groups.push(vec![c]);
        }
        for group in groups {
            let first = group[0];
            let Some(p) = self.p.profile(first) else {
                continue;
            };
            let t = self.material_t(&p.case_material);
            let end = group.last().unwrap();
            let span = end.offset + end.width - first.offset;
            let depth = first.depth - run.platform.setback;
            let ph = run.platform.height;
            if span.inches() / run.platform.support_spacing.inches() > 1000. {
                self.issue(
                    Severity::Error,
                    &run.id,
                    "platform.support_spacing",
                    "Platform would require more than1000 supports; increase support spacing.",
                );
                continue;
            }
            if depth <= t * 2 {
                self.issue(
                    Severity::Error,
                    &run.id,
                    "platform.setback",
                    "Platform setback leaves insufficient depth.",
                );
                continue;
            }
            for (name, y) in [("rear", Z), ("front", depth - t)] {
                self.part(
                    room,
                    run,
                    first,
                    p,
                    &format!("platform/{}-{name}", first.id),
                    &format!("shared platform {name} rail"),
                    "platform",
                    &p.case_material,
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
                    p,
                    &format!("platform/{}/cross-{support}", first.id),
                    "shared platform cross support",
                    "platform",
                    &p.case_material,
                    ph,
                    depth - t * 2,
                    [x, t, -ph],
                    [Axis::Z, Axis::Y],
                    0,
                );
                if x == span - t || support >= 1000 {
                    break;
                }
                x = (x + run.platform.support_spacing).min(span - t);
                support += 1;
            }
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
                -run.filler_left - self.panel_t(first, first.surfaces.left),
            ),
            (
                "right",
                *last,
                run.filler_right,
                last.width + self.panel_t(last, last.surfaces.right),
            ),
        ] {
            if width <= Z {
                continue;
            }
            if let Some(p) = self.p.profile(c) {
                let (_, h) = self.elevation_height(run, c);
                let ft = self.material_t(&p.frame_material);
                self.part(
                    room,
                    run,
                    c,
                    p,
                    &format!("filler-{name}"),
                    &format!("{name} run filler"),
                    "filler",
                    &p.frame_material,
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
        let mut boxes = vec![];
        for run in &room.runs {
            for c in &run.cabinets {
                let (elev, h) = self.elevation_height(run, c);
                let front = self
                    .p
                    .profile(c)
                    .map(|p| self.material_t(&p.frame_material))
                    .unwrap_or(Z);
                let pt = self.panel_t(c, c.surfaces.back);
                let y0 = if c.row == 0 {
                    -pt
                } else {
                    -c.depth - front - run.row_gap
                };
                let y1 = if c.row == 0 {
                    c.depth + front
                } else {
                    -run.row_gap + pt
                };
                let x0 = c.offset - self.panel_t(c, c.surfaces.left);
                let x1 = c.offset + c.width + self.panel_t(c, c.surfaces.right);
                let points =
                    [(x0, y0), (x0, y1), (x1, y0), (x1, y1)].map(|(x, y)| transform(run, x, y));
                let bx = points.iter().map(|p| p.0).min().unwrap();
                let by = points.iter().map(|p| p.1).min().unwrap();
                let ex = points.iter().map(|p| p.0).max().unwrap();
                let ey = points.iter().map(|p| p.1).max().unwrap();
                if bx < Z || by < Z || ex > room.width || ey > room.depth {
                    self.issue(
                        Severity::Error,
                        &c.id,
                        "placement",
                        "Installed cabinet/front/panel envelope extends beyond room bounds.",
                    );
                    self.block_cabinet(&c.id);
                }
                let zone = Zone {
                    name: c.name.clone(),
                    x: bx,
                    y: by,
                    z: elev,
                    width: ex - bx,
                    depth: ey - by,
                    height: h,
                };
                for obstacle in &room.obstacles {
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
                    if zone_intersects(&zone, &other) {
                        self.issue(
                            Severity::Error,
                            &c.id,
                            "obstacles",
                            format!("Installed envelope interferes with {}.", obstacle.name),
                        );
                        self.block_cabinet(&c.id);
                    }
                }
                boxes.push((&c.id, &run.id, zone));
            }
        }
        for (i, (id, rid, zone)) in boxes.iter().enumerate() {
            for (other, orid, oz) in boxes.iter().skip(i + 1) {
                if rid != orid && zone_intersects(zone, oz) {
                    self.issue(
                        Severity::Error,
                        id,
                        "placement",
                        format!("Cabinet envelope overlaps cabinet {other} on another run."),
                    );
                    self.block_cabinet(id);
                    self.block_cabinet(other);
                }
            }
        }
    }
}
fn intersects(a: Length, b: Length, x: Length, y: Length) -> bool {
    a < y && x < b
}
fn zone_intersects(a: &Zone, b: &Zone) -> bool {
    intersects(a.x, a.x + a.width, b.x, b.x + b.width)
        && intersects(a.y, a.y + a.depth, b.y, b.y + b.depth)
        && intersects(a.z, a.z + a.height, b.z, b.z + b.height)
}
fn part_intersects(p: &Part, z: &Zone) -> bool {
    let mut size = [p.thickness; 3];
    let axis = |a: Axis| match a {
        Axis::X => 0,
        Axis::Y => 1,
        Axis::Z => 2,
    };
    size[axis(p.axes[0])] = p.finished_width;
    size[axis(p.axes[1])] = p.finished_length;
    let a = Zone {
        name: p.name.clone(),
        x: p.origin[0],
        y: p.origin[1],
        z: p.origin[2],
        width: size[0],
        depth: size[1],
        height: size[2],
    };
    zone_intersects(&a, z)
}
fn transform(r: &Run, x: Length, y: Length) -> (Length, Length) {
    let (x, y) = match r.rotation.rem_euclid(360) {
        90 => (-y, x),
        180 => (-x, -y),
        270 => (y, -x),
        _ => (x, y),
    };
    (r.x + x, r.y + y)
}
