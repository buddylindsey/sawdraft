//! Read-only effective construction, approved defaults and explicit adoption.
use crate::{measure::Length, model::*};
use std::collections::BTreeMap;

/// Distinct construction roles, including materials that currently share a profile assignment.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum MaterialRole {
    Case,
    Back,
    Frame,
    Drawer,
    DrawerBottom,
    DrawerPanel,
    DoorPanel,
    /// Independent exposed finish selection; never a construction-profile assignment.
    #[serde(skip)]
    Finish,
}

/// The level supplying the selected plywood, even when its variant is unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlywoodSource {
    Construction,
    Project,
    CabinetType(PlywoodCabinetType),
    Cabinet,
}

#[derive(Clone, Copy)]
pub(crate) enum PlywoodSelection<'a> {
    Family(&'a str),
    Material(&'a str),
}

/// Shared finish selection evidence, independent of any cabinet or profile.
#[derive(Clone, Copy)]
pub struct EffectiveFinishMaterial<'a> {
    project: &'a Project,
    selection: PlywoodSelection<'a>,
    pub source: PlywoodSource,
}
impl<'a> EffectiveFinishMaterial<'a> {
    pub fn family_id(self) -> Option<&'a str> {
        match self.selection {
            PlywoodSelection::Family(id) => Some(id),
            PlywoodSelection::Material(_) => None,
        }
    }
    pub fn material_id(self) -> &'a str {
        match self.selection {
            PlywoodSelection::Family(id) => {
                family_variant_material_id(self.project, id, Some(Length::inch(1, 4))).unwrap_or(id)
            }
            PlywoodSelection::Material(id) => id,
        }
    }
    pub fn material(self) -> Option<&'a Material> {
        self.project.material(self.material_id())
    }
}

/// Origin of the winning cabinet choice, distinct from its effective material.
#[derive(Clone, Copy)]
pub(crate) enum CabinetSelectionOrigin {
    RootRole,
    RootGeneral,
    MemberRole,
    MemberGeneral,
}

/// The user-facing assembly boundary; supporting bases are independent cabinets.
#[derive(Clone, Copy, Debug)]
pub enum ConstructionOwner<'a> {
    Cabinet(&'a Cabinet),
    Bookcase {
        group: &'a BuiltInGroup,
        root: &'a Cabinet,
    },
    FullHeight {
        group: &'a BuiltInGroup,
        root: &'a Cabinet,
    },
}
impl<'a> ConstructionOwner<'a> {
    pub fn root(self) -> &'a Cabinet {
        match self {
            Self::Cabinet(c)
            | Self::Bookcase { root: c, .. }
            | Self::FullHeight { root: c, .. } => c,
        }
    }
}

/// Physical evidence and an illustrative reference are deliberately separate.
/// Unknown stock contributes zero only to conservative known-boundary checks;
/// its illustrative thickness must never establish a fit or release production.
#[derive(Clone, Copy, Debug)]
pub struct ThicknessEvidence {
    pub actual: Option<Length>,
    pub illustrative: Length,
}
impl ThicknessEvidence {
    pub fn known(self) -> Length {
        self.actual.unwrap_or(Length::ZERO)
    }
    pub fn resolved(self) -> bool {
        self.actual.is_some()
    }
}

/// Borrowed construction inputs, with no normalization or persisted selections.
/// Ownership is contextual; the component's own profile still supplies every fallback.
#[derive(Clone, Copy, Debug)]
pub struct EffectiveConstruction<'a> {
    project: &'a Project,
    cabinet: &'a Cabinet,
    profile: &'a ConstructionProfile,
    owner: ConstructionOwner<'a>,
}
impl<'a> EffectiveConstruction<'a> {
    pub fn profile(self) -> &'a ConstructionProfile {
        self.profile
    }
    pub fn owner(self) -> ConstructionOwner<'a> {
        self.owner
    }
    /// Effective portable enablement; physical face intent stays local.
    pub(crate) fn finish_enabled(self) -> bool {
        [self.cabinet, self.owner.root()]
            .into_iter()
            .find_map(|c| c.finish_panels.as_ref()?.enabled)
            .unwrap_or_else(|| {
                self.project
                    .finish_panels
                    .as_ref()
                    .is_some_and(|s| s.enabled)
            })
    }

    pub(crate) fn finish_trim(self) -> Length {
        [self.cabinet, self.owner.root()]
            .into_iter()
            .find_map(|c| c.finish_panels.as_ref()?.trim_allowance)
            .or_else(|| {
                self.project
                    .finish_panels
                    .as_ref()
                    .map(|s| s.trim_allowance)
            })
            .unwrap_or(Length::inch(1, 8))
            .max(Length::ZERO)
    }

    fn finish_faces<const N: usize>(
        self,
        modes: [FinishFaceMode; N],
        target: crate::finish_coverage::FinishCoverageTarget,
        indices: [usize; N],
    ) -> [bool; N] {
        if !self.finish_enabled() {
            return [false; N];
        }
        let auto = if modes.contains(&FinishFaceMode::Auto) {
            crate::finish_coverage::recommended(self.project, self.cabinet, target)
        } else {
            [false; 4]
        };
        std::array::from_fn(|i| match modes[i] {
            FinishFaceMode::Cover => true,
            FinishFaceMode::LeaveUncovered => false,
            FinishFaceMode::Auto => auto[indices[i]],
        })
    }

    pub(crate) fn finish_sides(self) -> [bool; 2] {
        let faces = self
            .cabinet
            .finish_panels
            .as_ref()
            .map(|s| s.faces.clone())
            .unwrap_or_default();
        self.finish_faces(
            [faces.left, faces.right],
            crate::finish_coverage::FinishCoverageTarget::Cabinet,
            [1, 2],
        )
    }

    pub(crate) fn finish_back(self) -> bool {
        let mode = self
            .cabinet
            .finish_panels
            .as_ref()
            .map(|s| s.faces.back)
            .unwrap_or_default();
        self.finish_faces(
            [mode],
            crate::finish_coverage::FinishCoverageTarget::Cabinet,
            [3],
        )[0]
    }

    /// Independent-base faces, ordered front, left, right, back.
    pub(crate) fn finish_base_faces(self) -> [bool; 4] {
        let faces = self
            .cabinet
            .finish_panels
            .as_ref()
            .map(|s| s.base_faces.clone())
            .unwrap_or_default();
        self.finish_faces(
            [faces.front, faces.left, faces.right, faces.back],
            crate::finish_coverage::FinishCoverageTarget::Kick,
            [0, 1, 2, 3],
        )
    }

    /// Only actual thickness establishes an installed outward extension.
    pub(crate) fn finish_extensions(self) -> [Length; 2] {
        let t = self.thickness(MaterialRole::Finish).known();
        let sides = self.finish_sides();
        let insets = [self.profile.case_inset_left, self.profile.case_inset_right];
        std::array::from_fn(|i| {
            if sides[i] {
                (t - insets[i]).max(Length::ZERO)
            } else {
                Length::ZERO
            }
        })
    }

    pub fn fallback_id(self, role: MaterialRole) -> &'a str {
        match role {
            MaterialRole::Case => &self.profile.case_material,
            MaterialRole::Back => &self.profile.back_material,
            MaterialRole::Frame => &self.profile.frame_material,
            MaterialRole::Drawer => &self.profile.drawer_material,
            MaterialRole::DrawerBottom => &self.profile.drawer_bottom_material,
            MaterialRole::DrawerPanel => &self.profile.drawer_panel_material,
            MaterialRole::DoorPanel => &self.profile.door_panel_material,
            MaterialRole::Finish => "walnut-ply14",
        }
    }
    pub const PLYWOOD_ROLES: [MaterialRole; 6] = [
        MaterialRole::Case,
        MaterialRole::Back,
        MaterialRole::Drawer,
        MaterialRole::DrawerBottom,
        MaterialRole::DrawerPanel,
        MaterialRole::DoorPanel,
    ];

    /// Explicit recipes own their requirements; legacy assignments carry exact nominal metadata.
    /// Product names and measured thickness never supply a missing nominal requirement.
    pub fn nominal_thickness(self, role: MaterialRole) -> Option<Length> {
        if role == MaterialRole::Finish {
            return Some(l("1/4"));
        }
        if self.profile.recipe == ConstructionRecipe::Legacy {
            return self
                .project
                .material(self.fallback_id(role))?
                .nominal
                .parse::<Length>()
                .ok()
                .filter(|value| *value > Length::ZERO);
        }
        Some(match role {
            MaterialRole::Case | MaterialRole::Frame | MaterialRole::Drawer => l("3/4"),
            MaterialRole::Back
            | MaterialRole::DoorPanel
            | MaterialRole::DrawerPanel
            | MaterialRole::Finish => l("1/4"),
            MaterialRole::DrawerBottom => l("1/2"),
        })
    }

    pub fn cabinet_type(self) -> PlywoodCabinetType {
        match self.owner {
            ConstructionOwner::Bookcase { .. } => PlywoodCabinetType::Bookcase,
            ConstructionOwner::FullHeight { .. } => PlywoodCabinetType::FullHeight,
            ConstructionOwner::Cabinet(c) => match c.kind {
                CabinetKind::Base | CabinetKind::Sink => PlywoodCabinetType::Base,
                CabinetKind::Upper => PlywoodCabinetType::Upper,
                CabinetKind::Tall => PlywoodCabinetType::FullHeight,
            },
        }
    }

    fn inherited_selection(self, role: MaterialRole) -> (Option<&'a str>, PlywoodSource) {
        plywood_default_selection(self.project, Some(self.cabinet_type()), Some(role))
    }

    /// Root choices precede obsolete portable member pins. Requirements still
    /// come from the component profile, never from the owner's profile.
    pub(crate) fn cabinet_selection(
        self,
        role: MaterialRole,
    ) -> Option<(PlywoodSelection<'a>, CabinetSelectionOrigin)> {
        if matches!(role, MaterialRole::Frame | MaterialRole::Finish) {
            return None;
        }
        use CabinetSelectionOrigin::*;
        for (cabinet, role_origin, general_origin) in [
            (self.owner.root(), RootRole, RootGeneral),
            (self.cabinet, MemberRole, MemberGeneral),
        ] {
            if let Some(choice) = cabinet.plywood_context.get(&role) {
                return Some((
                    match choice {
                        PlywoodChoice::FamilyId(id) => PlywoodSelection::Family(id),
                        PlywoodChoice::MaterialId(id) => PlywoodSelection::Material(id),
                    },
                    role_origin,
                ));
            }
            if let Some(id) = cabinet.plywood_general_id.as_deref() {
                return Some((PlywoodSelection::Family(id), general_origin));
            }
        }
        None
    }

    pub fn finish_material(self) -> EffectiveFinishMaterial<'a> {
        // Portable member pins precede logical-owner pins.
        let local = [self.cabinet, self.owner.root()]
            .into_iter()
            .find_map(|c| c.finish_panels.as_ref()?.material.as_ref());
        match local {
            Some(choice) => EffectiveFinishMaterial {
                project: self.project,
                selection: match choice {
                    PlywoodChoice::FamilyId(id) => PlywoodSelection::Family(id),
                    PlywoodChoice::MaterialId(id) => PlywoodSelection::Material(id),
                },
                source: PlywoodSource::Cabinet,
            },
            None => self.project.finish_material(),
        }
    }

    fn selection(self, role: MaterialRole) -> (PlywoodSelection<'a>, PlywoodSource) {
        if role == MaterialRole::Finish {
            let finish = self.finish_material();
            return (finish.selection, finish.source);
        }
        if let Some((choice, _)) = self.cabinet_selection(role) {
            return (choice, PlywoodSource::Cabinet);
        }
        let (family, source) = self.inherited_selection(role);
        (
            family.map_or_else(
                || PlywoodSelection::Material(self.fallback_id(role)),
                PlywoodSelection::Family,
            ),
            source,
        )
    }

    pub fn material_source(self, role: MaterialRole) -> PlywoodSource {
        self.selection(role).1
    }

    pub fn family_id(self, role: MaterialRole) -> Option<&'a str> {
        match self.selection(role).0 {
            PlywoodSelection::Family(id) => Some(id),
            PlywoodSelection::Material(_) => None,
        }
    }

    fn family_material_id(self, role: MaterialRole, id: &'a str) -> &'a str {
        family_variant_material_id(self.project, id, self.nominal_thickness(role)).unwrap_or(id)
    }

    pub(crate) fn inherited_material_id(self, role: MaterialRole) -> &'a str {
        self.inherited_selection(role).0.map_or_else(
            || self.fallback_id(role),
            |id| self.family_material_id(role, id),
        )
    }

    pub fn material_id(self, role: MaterialRole) -> &'a str {
        match self.selection(role).0 {
            PlywoodSelection::Family(id) => self.family_material_id(role, id),
            PlywoodSelection::Material(id) => id,
        }
    }

    pub fn thickness(self, role: MaterialRole) -> ThicknessEvidence {
        let actual = self.material(role).map(|m| m.thickness);
        let illustrative = actual.unwrap_or_else(|| {
            self.project
                .material(self.fallback_id(role))
                .map(|m| m.thickness)
                .or_else(|| self.nominal_thickness(role))
                .unwrap_or(Length::ZERO)
        });
        ThicknessEvidence {
            actual,
            illustrative,
        }
    }

    pub fn planning_thickness(self, role: MaterialRole) -> Length {
        self.thickness(role).illustrative
    }

    pub fn geometry_resolved(self, roles: &[MaterialRole]) -> bool {
        roles.iter().all(|role| self.thickness(*role).resolved())
    }

    pub fn portable_context(self) -> BTreeMap<MaterialRole, PlywoodChoice> {
        Self::PLYWOOD_ROLES
            .into_iter()
            .map(|role| {
                let choice = match self.family_id(role) {
                    Some(id) => PlywoodChoice::FamilyId(id.into()),
                    None => PlywoodChoice::MaterialId(self.material_id(role).into()),
                };
                (role, choice)
            })
            .collect()
    }
    /// Optional front-edge treatment remains independent of the plywood roles.
    pub fn edge_material_id(self) -> Option<&'a str> {
        self.profile.edge_material.as_deref()
    }
    /// Missing catalog entries stay missing; callers retain their existing error/planning policy.
    pub fn material(self, role: MaterialRole) -> Option<&'a Material> {
        self.project.material(self.material_id(role))
    }
}

/// Match the exact nominal requirement, independently of a product's actual thickness.
fn family_variant_material_id<'a>(
    project: &'a Project,
    id: &str,
    nominal: Option<Length>,
) -> Option<&'a str> {
    project
        .plywood_families
        .iter()
        .find(|f| f.id == id)?
        .variants
        .iter()
        .find(|v| Some(v.nominal_thickness) == nominal)
        .map(|v| v.material_id.as_str())
}

/// Shared project/type family precedence for construction and settings provenance.
pub(crate) fn plywood_default_selection(
    project: &Project,
    kind: Option<PlywoodCabinetType>,
    role: Option<MaterialRole>,
) -> (Option<&str>, PlywoodSource) {
    if role != Some(MaterialRole::Frame) {
        for (defaults, source) in [
            (
                kind.and_then(|kind| project.plywood_type_defaults.get(&kind)),
                kind.map_or(PlywoodSource::Construction, PlywoodSource::CabinetType),
            ),
            (project.plywood_defaults.as_ref(), PlywoodSource::Project),
        ] {
            if let Some(id) = defaults.and_then(|d| {
                role.and_then(|role| d.roles.get(&role))
                    .or(d.general.as_ref())
            }) {
                return (Some(id), source);
            }
        }
    }
    (None, PlywoodSource::Construction)
}

impl Project {
    /// Project finish setup is meaningful even with no cabinets or profiles.
    pub fn finish_material(&self) -> EffectiveFinishMaterial<'_> {
        let (selection, source) = match self.finish_panels.as_ref().map(|s| &s.material) {
            Some(PlywoodChoice::FamilyId(id)) => {
                (PlywoodSelection::Family(id), PlywoodSource::Project)
            }
            Some(PlywoodChoice::MaterialId(id)) => {
                (PlywoodSelection::Material(id), PlywoodSource::Project)
            }
            None => (
                PlywoodSelection::Material("walnut-ply14"),
                PlywoodSource::Construction,
            ),
        };
        EffectiveFinishMaterial {
            project: self,
            selection,
            source,
        }
    }
    pub fn construction<'a>(&'a self, cabinet: &'a Cabinet) -> Option<EffectiveConstruction<'a>> {
        let profile = self.profile(cabinet)?;
        let owner = if let Some((_, _, group, root)) = crate::bookcase::group(self, &cabinet.id) {
            ConstructionOwner::Bookcase { group, root }
        } else if let Some((_, _, group, root)) = crate::full_height::group(self, &cabinet.id) {
            ConstructionOwner::FullHeight { group, root }
        } else {
            ConstructionOwner::Cabinet(cabinet)
        };
        Some(EffectiveConstruction {
            project: self,
            cabinet,
            profile,
            owner,
        })
    }
}

pub const BLUM_F: &str = "blum-563f5330b-v15";
pub const SIDE_MOUNT: &str = "accuride-3634ec-22";
pub const PULL_BOLT_PURPOSE: &str =
    "Drawer pull bolts · prototype allowance; confirm product thread, length and hole spacing";
pub const PULL_BOLT: &str = "pull-bolt-prototype";

/// Bounded published 21-inch face-frame F contract, also used after catalog import.
pub fn blum_f_rules() -> SlideRules {
    SlideRules {
        mount:SlideMount::Undermount, outside_width_deduction:None, front_setback:Some(Length::mm(3,1)),
        inside_width_deduction:Length::mm(49,1),drawer_length:Length::mm(533,1),
        minimum_depth:Length::mm(557,1),maximum_depth:Some(Length::mm(599,1)),
        min_side_thickness:Length::mm(16,1),max_side_thickness:Length::mm(19,1),
        top_clearance:Length::mm(7,1),bottom_clearance:Length::mm(14,1),bottom_recess:Length::mm(13,1),
        minimum_inside_width:Length::mm(170,1),notch_width:Length::mm(35,1),notch_height:Length::mm(13,1),
        hook_diameter:Length::mm(6,1),hook_depth:Length::mm(10,1),
        template:"T65.1600.01, explicitly required by 563F installation instructions; use the physical template for hook references and locking-device angles".into(),
    }
}
pub fn new_project() -> Project {
    let mut p = crate::defaults::legacy_project();
    let mut case = p.material("ply34").unwrap().clone();
    case.id = "diy-ply34".into();
    case.name = "3/4 plywood · 23/32 planning thickness (measure stock)".into();
    case.thickness = l("23/32");
    let mut bottom = p.material("ply14").unwrap().clone();
    bottom.id = "diy-ply12".into();
    bottom.name = "1/2 plywood · drawer bottoms".into();
    bottom.nominal = "1/2 in".into();
    bottom.thickness = l("1/2");
    bottom.rough_thickness = bottom.thickness;
    let mut walnut = p.material("poplar").unwrap().clone();
    walnut.id = "walnut34".into();
    walnut.name = "Walnut · surfaced 3/4 from 4/4 stock".into();
    let mut panel = p.material("ply14").unwrap().clone();
    panel.id = "walnut-ply14".into();
    panel.name = "1/4 walnut plywood · floating front panels".into();
    // Explicit illustrative metadata on new built-ins only; never infer from names.
    walnut.appearance = Some(PlywoodAppearance {
        color: "#76543B".into(),
    });
    panel.appearance = walnut.appearance.clone();
    p.materials
        .retain(|m| matches!(m.id.as_str(), "ply14" | "edging"));
    p.materials.extend([case, bottom, walnut, panel]);
    p.stocks = p
        .materials
        .iter()
        .map(|m| Stock {
            id: format!("stock-{}", m.id),
            name: format!(
                "{} · {}",
                m.name,
                if m.kind == MaterialKind::Sheet {
                    "4 × 8 sheet"
                } else {
                    "6 × 96 board"
                }
            ),
            material_id: m.id.clone(),
            kind: if m.kind == MaterialKind::Sheet {
                StockKind::Sheet
            } else {
                StockKind::Board
            },
            width: Length::whole(if m.kind == MaterialKind::Sheet { 48 } else { 6 }),
            length: Length::whole(96),
            available: None,
            price_cents: None,
            price_unit: if m.kind == MaterialKind::Hardwood {
                PriceUnit::BoardFoot
            } else {
                PriceUnit::Each
            },
            package_quantity: 1,
            existing: false,
            supplier: String::new(),
            source: String::new(),
        })
        .collect();
    p.hardwood_purchasing.clear();
    p.hardwood_purchasing
        .insert("walnut34".into(), HardwoodPurchasing::default());
    let mut f = p.hardware_item("blum-563h5330b-v15").unwrap().clone();
    f.id = BLUM_F.into();
    f.name = "Blum TANDEM 563F · undermount · sides up to 19 mm".into();
    f.sku = "563F5330B".into();
    f.source="Blum TANDEM 2025 v15 pp16–17: 563F5330B. https://d2.blum.com/services/BEC003/tdmbmn_ep_dok_bus_$sen-us_$aof_$v15.pdf; F installation https://d2.blum.com/BEC003/tdm563f_ma_dok_bus_$sen-us_$aof_$v3.pdf pp2–3. Use T65.1600.01; no freehand hook/lock drilling.".into();
    f.slide = Some(blum_f_rules());
    p.hardware.push(f);
    let mut side = p.hardware_item(BLUM_F).unwrap().clone();
    side.id = SIDE_MOUNT.into();
    side.name = "Accuride 3634EC-22 · soft-close side mount · installation review".into();
    side.sku = "3634EC-22".into();
    side.revision = 1;
    side.source="https://www.accuride.com/media/amasty/amfile/attach/eb56617574c60ac8f96ef125ffd073c2.pdf pp1–3. 22-inch member; recommended outside width opening minus 1-9/16. Cabinet depth margin/face-frame backing not specified: installation remains provisional.".into();
    let r = side.slide.as_mut().unwrap();
    r.mount = SlideMount::SideMount;
    r.outside_width_deduction = Some(l("1 9/16"));
    r.inside_width_deduction = Length::ZERO;
    r.drawer_length = Length::whole(22);
    r.minimum_depth = Length::whole(22);
    r.maximum_depth = None;
    r.min_side_thickness = Length::ZERO;
    r.max_side_thickness = Length::ZERO;
    r.top_clearance = l("1/4");
    r.bottom_clearance = l("1/4");
    r.bottom_recess = Length::ZERO;
    r.minimum_inside_width = Length::ZERO;
    r.notch_width = Length::ZERO;
    r.notch_height = Length::ZERO;
    r.hook_diameter = Length::ZERO;
    r.hook_depth = Length::ZERO;
    r.front_setback = None;
    r.template="Use Accuride member fixing pattern; confirm face-frame backing, front setback, cabinet depth margin and screw substrate. 1/4 top/bottom reserves are planning defaults, not maker installation clearances.".into();
    side.verified = false;
    side.accessories.clear();
    p.hardware.push(side);
    let mut bolt = p.hardware_item("mounting-screw").unwrap().clone();
    bolt.id = PULL_BOLT.into();
    bolt.name = "Drawer pull bolts · thread and length to select".into();
    bolt.source="Prototype: bolts through drawer box, fitted spacer and panel. Product thread, length, hole spacing and physical attachment test unresolved.".into();
    bolt.verified = false;
    p.hardware.push(bolt);
    for h in &mut p.hardware {
        if matches!(h.kind, HardwareKind::Pull | HardwareKind::Knob) {
            h.pull = Some(PullRules {
                fixing_count: if h.kind == HardwareKind::Knob { 1 } else { 2 },
                hole_spacing: None,
                bolt_hardware_id: PULL_BOLT.into(),
            });
        }
    }
    let profile = &mut p.profiles[0];
    profile.name = "DIY walnut Shaker · pocket-screwed boxes".into();
    profile.revision = 3;
    profile.recipe = ConstructionRecipe::Diy2026;
    profile.source="Approved SawDraft construction decisions, 2026-11-27; independent dimensions and instructions in docs/CONSTRUCTION.md. Captured-back approach selected from user's local PDF; that PDF is not redistributed. Mounting and prototype pull-bolt attachment require stated checks.".into();
    profile.case_material = "diy-ply34".into();
    profile.frame_material = "walnut34".into();
    profile.drawer_material = "diy-ply34".into();
    profile.drawer_bottom_material = "diy-ply12".into();
    profile.drawer_panel_material = "walnut-ply14".into();
    profile.door_panel_material = "walnut-ply14".into();
    profile.front_frame_width = l("2 1/4");
    profile.front_tenon = l("3/8");
    profile.panel_fit_clearance = l("1/16");
    profile.pull_bolt_id = Some(PULL_BOLT.into());
    profile.case_rabbet_depth = Length::ZERO;
    // Match the actual mounting-rail thickness so its rear bears on the wall plane.
    profile.back_setback = l("23/32");
    p.hardware_defaults.slide_id = Some(BLUM_F.into());
    p
}

/// Deliberate candidate only. Session owns finalization, validation and physical impacts.
pub fn adopt(p: &Project, cabinet_id: &str) -> Result<Project, String> {
    let source = p.cabinet(cabinet_id).ok_or("Select a cabinet")?.2.clone();
    if matches!(source.kind, CabinetKind::Tall)
        || p.rooms
            .iter()
            .flat_map(|r| &r.runs)
            .any(|r| crate::bookcase::is_member(r, cabinet_id))
    {
        return Err("Use this recipe for base, sink and upper cabinets. Bookcase and tall-case joinery still needs a separate decision.".into());
    }
    let template = new_project();
    let mut doc = CabinetDocument {
        format: "cabinet-designer-cabinet".into(),
        format_version: 8,
        cabinet: Cabinet::preset(CabinetKind::Base, "Catalog"),
        source_platform: None,
        profiles: template.profiles,
        materials: template.materials,
        plywood_families: vec![],
        stocks: template.stocks,
        hardware: template.hardware,
        hardwood_purchasing: template.hardwood_purchasing,
        operating_clearances: vec![],
    };
    // Existing handles and mounting products remain selected and untouched.
    doc.hardware.retain(|h| {
        h.id == BLUM_F || h.id == SIDE_MOUNT || h.id == PULL_BOLT || h.id.starts_with("slide-")
    });
    let mut next = p.clone();
    let mut occupied_ids = crate::persistence::validated_project_ids(p)?;
    let mut remap = BTreeMap::new();
    macro_rules! merge {
        ($field:ident,$prefix:expr) => {{
            for incoming in &doc.$field {
                if let Some(old) = next.$field.iter().find(|v| v.id == incoming.id) {
                    if old != incoming {
                        remap.insert(incoming.id.clone(), new_id($prefix));
                    }
                } else if occupied_ids.contains(&incoming.id) {
                    remap.insert(incoming.id.clone(), new_id($prefix));
                }
            }
            if !remap.is_empty() {
                doc = crate::application::remap_document(&doc, &remap)?;
                remap.clear();
            }
            for item in &doc.$field {
                if !next.$field.iter().any(|v| v.id == item.id) {
                    occupied_ids.insert(item.id.clone());
                    next.$field.push(item.clone());
                }
            }
        }};
    }
    merge!(materials, "material");
    merge!(hardware, "hardware");
    merge!(stocks, "stock");
    merge!(profiles, "profile");
    for (id, offer) in doc.hardwood_purchasing {
        next.hardwood_purchasing.entry(id).or_insert(offer);
    }
    let profile = doc.profiles[0].clone();
    let f_id = doc
        .hardware
        .iter()
        .find(|h| h.sku == "563F5330B")
        .ok_or("Missing F slide")?
        .id
        .clone();
    let c = next.cabinet_mut(cabinet_id).unwrap();
    c.profile_id = profile.id.clone();
    c.profile_override = None;
    if c.slide_id.is_empty() || c.slide_id == "blum-563h5330b-v15" {
        c.slide_id = f_id.clone();
    }
    for f in c.sections.iter_mut().flat_map(|s| &mut s.fronts) {
        if f.slide_id.as_deref() == Some("blum-563h5330b-v15") {
            f.slide_id = Some(f_id.clone());
        }
    }
    for span in next
        .rooms
        .iter_mut()
        .flat_map(|r| &mut r.runs)
        .flat_map(|r| r.platform_spans.iter_mut().flatten())
    {
        if span.members == [cabinet_id.to_owned()] {
            span.profile_override = Some(profile.clone());
        }
    }
    crate::persistence::validate_references(&next)?;
    Ok(next)
}

/// Prototype attachment can be cut but cannot be recorded as approved installation.
pub fn prototype_front_part(p: &Project, part: &Part) -> bool {
    p.cabinet(&part.cabinet_id).is_some_and(|(_, run, c)| {
        p.profile(c)
            .is_some_and(|r| r.recipe == ConstructionRecipe::Diy2026)
            && part.role.starts_with("front-")
            && c.sections.iter().flat_map(|s| &s.fronts).any(|f| {
                f.kind == FrontKind::Drawer
                    && part.id.starts_with(&format!(
                        "{}/",
                        crate::bookcase::part_id(run, c, &format!("{}/front", f.id))
                    ))
            })
    })
}

/// Unresolved requirements are shown separately from purchase-ready hardware.
pub fn pending_fasteners(p: &Project, d: &Design) -> Vec<(String, u32)> {
    let mut rows = BTreeMap::<String, u32>::new();
    for h in &d.hardware {
        if !h.ready && h.purpose == PULL_BOLT_PURPOSE {
            let name = p
                .hardware_item(&h.hardware_id)
                .map_or(h.hardware_id.as_str(), |v| v.name.as_str());
            *rows.entry(name.into()).or_default() += h.quantity;
        }
    }
    rows.into_iter().collect()
}

pub fn consumable_notes(p: &Project) -> Vec<&'static str> {
    if !p
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .any(|c| {
            p.profile(c)
                .is_some_and(|r| r.recipe == ConstructionRecipe::Diy2026)
        })
    {
        return vec![];
    }
    vec![
        "Wood glue for case/face-frame joints and Shaker tenons; leave center-panel grooves unglued.",
        "Pocket screws matched to actual stock and jig settings; quantities follow the final hole layout.",
        "Brad nails for drawer-box butt corners; choose length/gauge for actual stock.",
        "Pocket-hole plugs where upper-cabinet underside holes remain visible.",
    ]
}
