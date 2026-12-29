use crate::measure::Length;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HardwareDefaults {
    pub slide_id: Option<String>,
    pub hinge_id: Option<String>,
    pub pull_id: Option<String>,
    pub shelf_pin_id: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PinRules {
    pub diameter: Length,
    pub depth: Length,
    pub front_offset: Length,
    pub rear_offset: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ApronSpec {
    pub opening_width: Length,
    pub opening_height: Length,
    pub remove_front_stretcher: bool,
    pub verified: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ApplianceKind {
    Range,
    Dishwasher,
    IceMachine,
    Refrigerator,
    Freezer,
    RangeHood,
    Cooktop,
    WallOven,
    Microwave,
    WineCooler,
    Other,
    Television,
    Fireplace,
    CustomElement,
    Mirror,
    Washer,
    Dryer,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Alignment {
    Left,
    Center,
    Right,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ApplianceOpening {
    pub id: String,
    pub name: String,
    pub kind: ApplianceKind,
    pub row: u8,
    pub offset: Length,
    pub width: Length,
    pub depth: Length,
    pub mount_height: Length,
    pub height: Length,
    pub body_width: Option<Length>,
    pub body_depth: Option<Length>,
    pub body_height: Option<Length>,
    pub clearance_left: Option<Length>,
    pub clearance_right: Option<Length>,
    pub clearance_top: Option<Length>,
    pub clearance_back: Option<Length>,
    pub model: String,
    pub source: String,
    pub clearances_verified: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub reserved_space: bool,
    #[serde(default)]
    pub service_zones: Vec<Zone>,
    #[serde(default)]
    pub door_swing_zones: Vec<Zone>,
    #[serde(default)]
    pub enclosure_panels: Vec<EnclosurePanel>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FridgeLink {
    #[serde(default, skip_serializing_if = "length_is_zero")]
    pub gap_above_opening: Length,
    pub opening_id: String,
    pub alignment: Alignment,
    pub auto_height: bool,
    pub top_height: Option<Length>,
    pub ceiling_allowance: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuiltInColumn {
    pub width: Option<Length>,
    pub modules: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FullHeightSpec {
    pub drawer_front_height: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuiltInGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_height: Option<FullHeightSpec>,
    pub id: String,
    pub name: String,
    pub row: u8,
    pub offset: Length,
    pub width: Length,
    pub depth: Length,
    pub height: Length,
    pub base_height: Length,
    pub top_trim: Length,
    pub ceiling_allowance: Length,
    pub side_allowance: Length,
    pub auto_height: bool,
    pub construction_verified: bool,
    pub source: String,
    pub columns: Vec<BuiltInColumn>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crown: Option<CrownSpec>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlatformSpan {
    pub part_prefix: String,
    pub platform: Platform,
    pub id: String,
    pub row: u8,
    pub offset: Length,
    pub width: Length,
    pub depth: Length,
    pub profile_id: String,
    pub profile_override: Option<ConstructionProfile>,
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EnclosurePanel {
    pub id: String,
    pub side: Alignment,
    pub material_id: String,
    pub height: Length,
    pub depth: Length,
    pub mount_height: Length,
    pub verified: bool,
    pub source: String,
}

impl ApplianceOpening {
    pub fn valid_plain_reservation(&self) -> bool {
        !self.reserved_space
            || (self.kind == ApplianceKind::Other
                && self.enclosure_panels.is_empty()
                && self.service_zones.is_empty()
                && self.door_swing_zones.is_empty()
                && [
                    self.body_width,
                    self.body_depth,
                    self.body_height,
                    self.clearance_left,
                    self.clearance_right,
                    self.clearance_top,
                    self.clearance_back,
                ]
                .iter()
                .all(Option::is_none)
                && self.model.is_empty()
                && self.source.is_empty()
                && !self.clearances_verified)
    }
}
fn is_false(value: &bool) -> bool {
    !*value
}
pub fn new_id(prefix: &str) -> String {
    format!("{prefix}-{}", &uuid::Uuid::new_v4().to_string()[..8])
}
pub fn l(value: &str) -> Length {
    value.parse().expect("valid built-in measurement")
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub format: String,
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub revision: u64,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_box_height: Option<Length>,
    pub rooms: Vec<Room>,
    pub profiles: Vec<ConstructionProfile>,
    pub materials: Vec<Material>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plywood_families: Vec<PlywoodFamily>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plywood_defaults: Option<PlywoodDefaults>,
    /// Optional finish intent; absence retains pre-feature construction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_panels: Option<FinishPanelSettings>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plywood_type_defaults: BTreeMap<PlywoodCabinetType, PlywoodDefaults>,
    pub stocks: Vec<Stock>,
    pub hardware: Vec<Hardware>,
    pub cutting: CuttingSettings,
    #[serde(default)]
    pub hardware_defaults: HardwareDefaults,
    pub progress: BTreeMap<String, ProgressRecord>,
    pub build_history: Vec<BuildChange>,
    #[serde(default)]
    pub hardwood_purchasing: BTreeMap<String, HardwoodPurchasing>,
    #[serde(default)]
    pub material_records: Vec<MaterialRecord>,
    #[serde(default)]
    pub workshop_handoff: Option<WorkshopHandoff>,
    #[serde(default)]
    pub operating_clearances: Vec<OperatingClearance>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub width: Length,
    pub depth: Length,
    pub ceiling: Length,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_box_height: Option<Length>,
    pub runs: Vec<Run>,
    pub obstacles: Vec<Obstacle>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub id: String,
    pub name: String,
    pub kind: RunKind,
    pub x: Length,
    pub y: Length,
    pub rotation: i32,
    /// Local measured ceiling; absent values inherit the room measurement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling_override: Option<Length>,
    pub length: Length,
    pub row_gap: Length,
    #[serde(default)]
    pub auto_upper_height: bool,
    pub counter_height: Length,
    pub external_top_thickness: Length,
    #[serde(
        default = "default_countertop_color",
        skip_serializing_if = "is_default_countertop_color"
    )]
    pub countertop_color: [u8; 3],
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub countertop_visible: bool,
    pub upper_gap: Length,
    pub ceiling_allowance: Length,
    pub platform: Platform,
    pub filler_left: Length,
    pub filler_right: Length,
    pub fitting_allowance: Length,
    pub cabinets: Vec<Cabinet>,
    #[serde(default)]
    pub appliance_openings: Vec<ApplianceOpening>,
    #[serde(default)]
    pub built_ins: Vec<BuiltInGroup>,
    /// None derives independent per-cabinet bases from run defaults; Some stores individual base settings.
    #[serde(default)]
    pub platform_spans: Option<Vec<PlatformSpan>>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    Wall,
    Island,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Platform {
    pub enabled: bool,
    pub height: Length,
    pub setback: Length,
    pub support_spacing: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Obstacle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall_face: Option<WallFace>,
    pub id: String,
    pub name: String,
    pub kind: ObstacleKind,
    pub x: Length,
    pub y: Length,
    pub width: Length,
    pub depth: Length,
    pub z: Length,
    pub height: Length,
    pub clearance: Length,
}
/// Owning elevation and plane-only reservation; measured volumes remain room-relative.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WallFace {
    pub run_id: String,
    pub row: u8,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObstacleKind {
    Door,
    PassThrough,
    Window,
    Appliance,
    Plumbing,
}
impl ObstacleKind {
    pub fn is_wall_opening(self) -> bool {
        matches!(self, Self::Door | Self::PassThrough | Self::Window)
    }
    pub fn is_floor_opening(self) -> bool {
        matches!(self, Self::Door | Self::PassThrough)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Door => "Room door",
            Self::PassThrough => "Pass-through doorway",
            Self::Window => "Window",
            Self::Appliance => "Appliance",
            Self::Plumbing => "Plumbing",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cabinet {
    pub id: String,
    pub name: String,
    pub kind: CabinetKind,
    pub row: u8,
    pub offset: Length,
    pub mount_height: Length,
    pub width: Length,
    pub height: Length,
    pub depth: Length,
    pub width_locked: bool,
    pub min_width: Length,
    pub max_width: Length,
    pub profile_id: String,
    pub profile_override: Option<ConstructionProfile>,
    /// General plywood family for this logical construction owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plywood_general_id: Option<String>,
    /// Explicit per-role choices, including captured portable material context.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plywood_context: BTreeMap<crate::construction::MaterialRole, PlywoodChoice>,
    pub slide_id: String,
    pub hinge_id: String,
    pub pull_id: Option<String>,
    pub sections: Vec<Section>,
    pub sinks: Vec<Sink>,
    pub surfaces: Surfaces,
    /// Face and independent-base intent stays with this stable cabinet owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_panels: Option<CabinetFinishPanels>,
    pub notes: String,
    #[serde(default)]
    pub scribe_left: Length,
    #[serde(default)]
    pub scribe_right: Length,
    pub stack_group: Option<String>,
    #[serde(default)]
    pub stack_order: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub square_top_doors: bool,
    /// Height override for a managed small-top stack. The legacy flag marks membership;
    /// square door aspect is only the fallback when no local/room/project height is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_box_height: Option<Length>,
    pub shelf_pin_id: Option<String>,
    pub mounting_fasteners: Option<u32>,
    #[serde(default)]
    pub height_locked: bool,
    #[serde(default)]
    pub depth_locked: bool,
    #[serde(default)]
    pub position_locked: bool,
    pub above_appliance: Option<FridgeLink>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bookcase: Option<BookcaseSpec>,
    /// Physical box policy, retained when a module is exported outside its planning group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub omit_tall_middle_shelf: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crown: Option<CrownSpec>,
}
/// Installed planning profile; product/stock and construction remain explicit requirements.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CrownStyle {
    SquareStepped,
    AngledShaker,
    SoftCove,
}
impl CrownStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::SquareStepped => "Square stepped cap",
            Self::AngledShaker => "Angled Shaker crown",
            Self::SoftCove => "Soft cove crown",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrownSpec {
    pub style: CrownStyle,
    pub height: Length,
    pub projection: Length,
}
impl CrownSpec {
    pub fn planning(style: CrownStyle) -> Self {
        Self {
            style,
            height: Length::whole(4),
            projection: Length::whole(1),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CrownRequirement {
    pub id: String,
    pub owner_id: String,
    pub cabinet_id: String,
    pub run_id: String,
    pub name: String,
    pub spec: CrownSpec,
    pub row: u8,
    pub offset: Length,
    pub width: Length,
    pub depth: Length,
    pub bottom: Length,
    pub left_extension: Length,
    pub right_extension: Length,
    pub left_return: bool,
    pub right_return: bool,
    pub coverage: Length,
}
/// Bookcase intent on the first module of a single-column built-in group.
/// Geometry and member order remain owned by BuiltInGroup, shelves by Section.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BookcaseSpec {
    pub base_cabinet_id: Option<String>,
    pub match_base_width: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CabinetKind {
    Base,
    Upper,
    Tall,
    Sink,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub width: Option<Length>,
    pub fronts: Vec<Front>,
    pub shelves: Vec<Shelf>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Front {
    pub id: String,
    pub kind: FrontKind,
    pub height: Option<Length>,
    pub opening_height: Option<Length>,
    pub drawer_depth: Option<Length>,
    pub drawer_height: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawer_rail_width: Option<Length>,
    pub slide_id: Option<String>,
    pub hinge_id: Option<String>,
    pub pull_id: Option<String>,
    pub hinges_per_door: u32,
    #[serde(default, skip_serializing_if = "DoorInfill::is_wood")]
    pub infill: DoorInfill,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FrontKind {
    Drawer,
    Door,
    DoorPair,
    FalseFront,
    Apron,
    Open,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DoorInfill {
    #[default]
    Wood,
    Glass,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SinkShape {
    #[default]
    Rectangular,
    Round,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FaucetStyle {
    Gooseneck,
    #[default]
    Compact,
}
impl DoorInfill {
    fn is_wood(&self) -> bool {
        *self == Self::Wood
    }
}
impl SinkShape {
    fn is_rectangular(&self) -> bool {
        *self == Self::Rectangular
    }
}
impl FaucetStyle {
    fn is_compact(&self) -> bool {
        *self == Self::Compact
    }
}
fn is_true(value: &bool) -> bool {
    *value
}
fn is_one_faucet(value: &u8) -> bool {
    *value == 1
}
fn is_default_countertop_color(value: &[u8; 3]) -> bool {
    *value == default_countertop_color()
}
/// Appearance-only inputs do not stale fabrication or operating-clearance fingerprints.
/// Skipped defaults retain the pre-v5 serialization order for legacy evidence.
pub(crate) fn fabrication_source(p: &Project) -> Project {
    let mut p = p.clone();
    for material in &mut p.materials {
        material.appearance = None;
    }
    for family in &mut p.plywood_families {
        family.appearance = None;
    }
    for run in p.rooms.iter_mut().flat_map(|r| &mut r.runs) {
        run.countertop_color = default_countertop_color();
        run.countertop_visible = true;
        for sink in run.cabinets.iter_mut().flat_map(|c| &mut c.sinks) {
            sink.faucet_count = 1;
            sink.faucet_style = FaucetStyle::Compact;
        }
    }
    p
}
fn default_one_faucet() -> u8 {
    1
}
fn default_countertop_color() -> [u8; 3] {
    [155, 158, 158]
}
fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shelf {
    pub id: String,
    pub kind: ShelfKind,
    pub elevation: Length,
    pub depth: Length,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShelfKind {
    Fixed,
    Adjustable,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Surfaces {
    pub left: Surface,
    pub right: Surface,
    pub back: Surface,
    pub panel_material: Option<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    Unfinished,
    FinishedCarcass,
    PlainPanel,
    DecorativePanel,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sink {
    pub id: String,
    pub name: String,
    pub mount: SinkMount,
    #[serde(default, skip_serializing_if = "SinkShape::is_rectangular")]
    pub shape: SinkShape,
    #[serde(default = "default_one_faucet", skip_serializing_if = "is_one_faucet")]
    pub faucet_count: u8,
    #[serde(default, skip_serializing_if = "FaucetStyle::is_compact")]
    pub faucet_style: FaucetStyle,
    pub width: Length,
    pub depth: Length,
    pub bowl_width: Option<Length>,
    pub bowl_front_back: Option<Length>,
    pub bowl_depth: Option<Length>,
    pub minimum_cabinet: Option<Length>,
    pub center_x: Length,
    pub center_y: Length,
    pub clearance: Length,
    pub source: String,
    pub installation_verified: bool,
    pub support: Option<SinkSupport>,
    pub plumbing: Vec<Zone>,
    pub apron: Option<ApronSpec>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SinkMount {
    DropIn,
    Undermount,
    Apron,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SinkSupport {
    pub material_id: String,
    pub width: Length,
    pub thickness: Length,
    pub elevation: Length,
    pub verified: bool,
    pub notes: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub name: String,
    pub x: Length,
    pub y: Length,
    pub z: Length,
    pub width: Length,
    pub depth: Length,
    pub height: Length,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ConstructionProfile {
    pub id: String,
    pub name: String,
    pub revision: u32,
    pub source: String,
    pub verified: bool,
    pub case_material: String,
    pub back_material: String,
    pub frame_material: String,
    pub drawer_material: String,
    pub drawer_bottom_material: String,
    pub drawer_panel_material: String,
    pub door_panel_material: String,
    #[serde(default)]
    pub case_inset_left: Length,
    #[serde(default)]
    pub case_inset_right: Length,
    pub frame_width: Length,
    pub front_frame_width: Length,
    #[serde(default, skip_serializing_if = "DrawerRailDefault::is_full_width")]
    pub drawer_rail_default: DrawerRailDefault,
    #[serde(default, skip_serializing_if = "ConstructionRecipe::is_legacy")]
    pub recipe: ConstructionRecipe,
    #[serde(default, skip_serializing_if = "length_is_zero")]
    pub panel_fit_clearance: Length,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_bolt_id: Option<String>,
    pub overlay: Length,
    pub door_gap: Length,
    pub back_setback: Length,
    pub case_rabbet_depth: Length,
    pub back_groove_depth: Length,
    pub drawer_bottom_recess: Length,
    pub drawer_groove_depth: Length,
    pub front_tenon: Length,
    pub shelf_pin_pitch: Length,
    pub edge_allowance: Length,
    pub edge_material: Option<String>,
}
fn length_is_zero(v: &Length) -> bool {
    *v == Length::ZERO
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConstructionRecipe {
    #[default]
    Legacy,
    Diy2026,
}
impl ConstructionRecipe {
    pub fn is_legacy(&self) -> bool {
        *self == Self::Legacy
    }
}

/// Missing policy preserves the physical dimensions of saved construction profiles.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DrawerRailDefault {
    #[default]
    FullWidth,
    HeightAware,
}
impl DrawerRailDefault {
    fn is_full_width(&self) -> bool {
        *self == Self::FullWidth
    }
}

/// Broad logical cabinet types; front arrangements do not change membership.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum PlywoodCabinetType {
    Base,
    Upper,
    FullHeight,
    Bookcase,
}

/// Sparse project selections. An absent role inherits general, then construction.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlywoodDefaults {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<crate::construction::MaterialRole, String>,
}

/// Standalone clones capture both family selections and construction fallbacks.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PlywoodChoice {
    FamilyId(String),
    MaterialId(String),
}

/// Dormant project selections. No catalog or fabrication defaults are seeded on load.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FinishPanelSettings {
    pub enabled: bool,
    pub material: PlywoodChoice,
    pub trim_allowance: Length,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FinishFaceMode {
    #[default]
    Auto,
    Cover,
    LeaveUncovered,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FinishPanelFaces {
    pub left: FinishFaceMode,
    pub right: FinishFaceMode,
    pub back: FinishFaceMode,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FinishBaseFaces {
    pub front: FinishFaceMode,
    pub left: FinishFaceMode,
    pub right: FinishFaceMode,
    pub back: FinishFaceMode,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CabinetFinishPanels {
    #[serde(default)]
    pub faces: FinishPanelFaces,
    #[serde(default)]
    pub base_faces: FinishBaseFaces,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<PlywoodChoice>,
    /// Captured portable source context; absent values inherit owner/project settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim_allowance: Option<Length>,
}

/// Optional catalog grouping. Nominal keys are requirements, not measured thicknesses.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlywoodFamily {
    pub id: String,
    pub name: String,
    pub variants: Vec<PlywoodVariant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<PlywoodAppearance>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlywoodVariant {
    pub nominal_thickness: Length,
    pub material_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlywoodAppearance {
    pub color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Material {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<PlywoodAppearance>,
    pub id: String,
    pub name: String,
    pub kind: MaterialKind,
    pub nominal: String,
    pub thickness: Length,
    pub rough_thickness: Length,
    pub grain: Grain,
    pub purchase_allowance_percent: f64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    Sheet,
    Hardwood,
    Edging,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Grain {
    AlongLength,
    Any,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    pub id: String,
    pub name: String,
    pub material_id: String,
    pub kind: StockKind,
    pub width: Length,
    pub length: Length,
    pub available: Option<u32>,
    pub price_cents: Option<i64>,
    pub price_unit: PriceUnit,
    pub package_quantity: u32,
    pub existing: bool,
    pub supplier: String,
    pub source: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StockKind {
    Sheet,
    Board,
    Offcut,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PriceUnit {
    Each,
    Pair,
    Set,
    Package,
    BoardFoot,
    LinearFoot,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hardware {
    pub id: String,
    pub name: String,
    pub sku: String,
    pub kind: HardwareKind,
    pub revision: u32,
    pub source: String,
    pub verified: bool,
    pub price_cents: Option<i64>,
    pub price_unit: PriceUnit,
    pub package_quantity: u32,
    pub supplier: String,
    pub slide: Option<SlideRules>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull: Option<PullRules>,
    pub hinge: Option<HingeRules>,
    pub accessories: Vec<AccessoryRequirement>,
    pub pin: Option<PinRules>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HardwareKind {
    Slide,
    Hinge,
    Pull,
    Knob,
    ShelfPin,
    Mounting,
    GlassInsert,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SlideRules {
    #[serde(default, skip_serializing_if = "SlideMount::is_undermount")]
    pub mount: SlideMount,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_width_deduction: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_setback: Option<Length>,
    pub inside_width_deduction: Length,
    pub drawer_length: Length,
    pub minimum_depth: Length,
    pub maximum_depth: Option<Length>,
    pub min_side_thickness: Length,
    pub max_side_thickness: Length,
    pub top_clearance: Length,
    pub bottom_clearance: Length,
    pub bottom_recess: Length,
    pub minimum_inside_width: Length,
    pub notch_width: Length,
    pub notch_height: Length,
    pub hook_diameter: Length,
    pub hook_depth: Length,
    pub template: String,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SlideMount {
    #[default]
    Undermount,
    SideMount,
}
impl SlideMount {
    fn is_undermount(&self) -> bool {
        *self == Self::Undermount
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PullRules {
    pub fixing_count: u32,
    pub hole_spacing: Option<Length>,
    pub bolt_hardware_id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HingeRules {
    pub overlay: Length,
    pub cup_diameter: Length,
    pub cup_depth: Length,
    pub cup_center_from_edge: Length,
    pub screw_spacing: Length,
    pub screw_offset: Length,
    pub max_door_thickness: Length,
    pub opening_degrees: u32,
    /// Product-specific: COMPACT requires spacing greater than leaf width.
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub require_spacing_wider_than_door: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AccessoryRequirement {
    pub hardware_id: String,
    pub quantity: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CuttingSettings {
    pub kerf: Length,
    pub trim: Length,
    pub max_panel_width: Length,
    pub max_panel_length: Length,
    pub prefer_low_cost: bool,
    pub use_offcuts: bool,
    pub lumber_trim: Length,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProgressRecord {
    pub state: BuildState,
    #[serde(default)]
    pub cut_quantity: Option<u32>,
    #[serde(default)]
    pub assembled_quantity: Option<u32>,
    pub fingerprint: String,
    pub original: Option<Part>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BuildState {
    Planned,
    Cut,
    Assembled,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BuildChange {
    #[serde(default)]
    pub cut_quantity: Option<u32>,
    #[serde(default)]
    pub assembled_quantity: Option<u32>,
    pub revision: u64,
    pub part_id: String,
    pub before: Part,
    pub after: Option<Part>,
    pub state: BuildState,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HardwoodMode {
    BulkBoardFeet,
    MeasuredBoards,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HardwoodPurchasing {
    pub mode: HardwoodMode,
    pub price_per_board_foot_cents: Option<i64>,
    pub supplier: String,
    pub source: String,
}
impl Default for HardwoodPurchasing {
    fn default() -> Self {
        Self {
            mode: HardwoodMode::BulkBoardFeet,
            price_per_board_foot_cents: None,
            supplier: String::new(),
            source: String::new(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SupplyBasis {
    BulkBoardFeet {
        material_id: String,
        rough_thickness: Length,
    },
    Board {
        material_id: String,
        rough_thickness: Length,
        width: Length,
        length: Length,
    },
    Sheet {
        material_id: String,
        thickness: Length,
        width: Length,
        length: Length,
    },
    Hardware {
        hardware_id: String,
        revision: u32,
        unit: PriceUnit,
        package_quantity: u32,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MaterialRecord {
    pub id: String,
    pub scope_id: String,
    pub basis: SupplyBasis,
    pub available_quantity: f64,
    pub ordered_quantity: f64,
    pub received_quantity: f64,
    pub source: String,
    pub recorded_revision: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorkshopHandoff {
    pub recorded_revision: u64,
    pub source_basis: String,
    pub parts: Vec<Part>,
    pub requirement_basis: String,
    pub unresolved_checks: Vec<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClearanceSide {
    Left,
    Right,
    Front,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OperatingClearance {
    pub id: String,
    pub cabinet_id: String,
    pub side: ClearanceSide,
    pub adjacent_object_id: Option<String>,
    pub reserved_width: Length,
    pub required_gap: Length,
    pub opening_degrees: Option<u16>,
    pub pull_projection: Length,
    pub source: String,
    pub applicability: String,
    pub site_condition: String,
    pub verified_input_basis: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CabinetDocument {
    #[serde(default)]
    pub operating_clearances: Vec<OperatingClearance>,
    #[serde(default)]
    pub hardwood_purchasing: BTreeMap<String, HardwoodPurchasing>,
    pub format: String,
    pub format_version: u32,
    pub cabinet: Cabinet,
    pub source_platform: Option<Platform>,
    pub profiles: Vec<ConstructionProfile>,
    pub materials: Vec<Material>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plywood_families: Vec<PlywoodFamily>,
    pub stocks: Vec<Stock>,
    pub hardware: Vec<Hardware>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub id: String,
    pub cabinet_id: String,
    pub run_id: String,
    pub room_id: String,
    pub name: String,
    pub role: String,
    pub material_id: String,
    pub width: Length,
    pub length: Length,
    pub thickness: Length,
    pub finished_width: Length,
    pub finished_length: Length,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_thickness: Option<Length>,
    pub quantity: u32,
    pub grain: Grain,
    pub allow_rotation: bool,
    pub origin: [Length; 3],
    pub axes: [Axis; 2],
    pub machining: Vec<Machining>,
    pub ready: bool,
    pub notes: Vec<String>,
    pub assembly_step: u32,
    #[serde(default)]
    pub shared_with: Vec<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    X,
    Y,
    Z,
}
impl Part {
    pub fn assembled_thickness(&self) -> Length {
        self.finished_thickness.unwrap_or(self.thickness)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Machining {
    pub kind: String,
    pub face: String,
    pub x: Length,
    pub y: Length,
    pub width: Length,
    pub length: Length,
    pub depth: Length,
    pub note: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HardwareUse {
    pub hardware_id: String,
    pub cabinet_id: String,
    pub quantity: u32,
    pub purpose: String,
    pub ready: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    pub entity_id: String,
    pub field: String,
    pub message: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Provisional,
    Warning,
}
/// Captured construction requirement, derived with the part's actual profile.
#[derive(Clone, Debug)]
pub struct UnresolvedPlywoodRequirement {
    pub family_id: String,
    pub role: crate::construction::MaterialRole,
    pub nominal_thickness: Option<Length>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Design {
    #[serde(skip)]
    pub scope_ownership: Option<crate::scope_ownership::ScopeOwnership>,
    #[serde(skip)]
    pub unresolved_plywood: BTreeMap<String, Vec<UnresolvedPlywoodRequirement>>,
    pub parts: Vec<Part>,
    pub hardware: Vec<HardwareUse>,
    pub issues: Vec<Issue>,
    pub openings: Vec<Opening>,
    pub assemblies: Vec<Assembly>,
    #[serde(default)]
    pub crowns: Vec<CrownRequirement>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Opening {
    pub cabinet_id: String,
    pub section_id: String,
    pub front_id: String,
    pub x: Length,
    pub z: Length,
    pub width: Length,
    pub height: Length,
    pub front_width: Length,
    pub front_height: Length,
    pub drawer_inside_width: Option<Length>,
    pub drawer_outside_width: Option<Length>,
    pub drawer_box_height: Option<Length>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Assembly {
    pub cabinet_id: String,
    pub width: Length,
    pub carcass_height: Length,
    pub depth: Length,
    pub elevation: Length,
    /// Indexed by stable physical construction stage minus one; empty stages are inapplicable.
    pub steps: Vec<String>,
}

impl Project {
    pub fn bulk_hardwood(&self, material_id: &str) -> Option<&HardwoodPurchasing> {
        if !self
            .material(material_id)
            .is_some_and(|m| m.kind == MaterialKind::Hardwood)
        {
            return None;
        }
        static DEFAULT_BULK: std::sync::LazyLock<HardwoodPurchasing> =
            std::sync::LazyLock::new(HardwoodPurchasing::default);
        self.hardwood_purchasing
            .get(material_id)
            .or_else(|| (self.format_version >= 3).then_some(&*DEFAULT_BULK))
            .filter(|p| p.mode == HardwoodMode::BulkBoardFeet)
    }
    pub fn effective_hardware_id<'a>(
        &'a self,
        c: &'a Cabinet,
        kind: HardwareKind,
    ) -> Option<&'a str> {
        let id = match kind {
            HardwareKind::Slide => {
                if c.slide_id.is_empty() {
                    self.hardware_defaults.slide_id.as_deref()
                } else {
                    Some(c.slide_id.as_str())
                }
            }
            HardwareKind::Hinge => {
                if c.hinge_id.is_empty() {
                    self.hardware_defaults.hinge_id.as_deref()
                } else {
                    Some(c.hinge_id.as_str())
                }
            }
            HardwareKind::Pull | HardwareKind::Knob => c
                .pull_id
                .as_deref()
                .or(self.hardware_defaults.pull_id.as_deref()),
            HardwareKind::ShelfPin => c
                .shelf_pin_id
                .as_deref()
                .or(self.hardware_defaults.shelf_pin_id.as_deref()),
            _ => None,
        };
        id.filter(|id| !id.is_empty())
    }

    pub fn material(&self, id: &str) -> Option<&Material> {
        self.materials.iter().find(|x| x.id == id)
    }
    pub fn hardware_item(&self, id: &str) -> Option<&Hardware> {
        self.hardware.iter().find(|x| x.id == id)
    }
    pub fn cabinet(&self, id: &str) -> Option<(&Room, &Run, &Cabinet)> {
        for room in &self.rooms {
            for run in &room.runs {
                if let Some(c) = run.cabinets.iter().find(|c| c.id == id) {
                    return Some((room, run, c));
                }
            }
        }
        None
    }
    pub fn cabinet_mut(&mut self, id: &str) -> Option<&mut Cabinet> {
        self.rooms
            .iter_mut()
            .flat_map(|r| r.runs.iter_mut())
            .flat_map(|r| r.cabinets.iter_mut())
            .find(|c| c.id == id)
    }
    pub fn profile<'a>(&'a self, c: &'a Cabinet) -> Option<&'a ConstructionProfile> {
        c.profile_override
            .as_ref()
            .or_else(|| self.profiles.iter().find(|p| p.id == c.profile_id))
    }
}
/// A supplier insert allowance is specific to one front and its current leaf geometry.
pub fn glass_insert_id(
    front_id: &str,
    width: Length,
    height: Length,
    profile: &ConstructionProfile,
    frame_thickness: Length,
) -> String {
    format!(
        "glass/{front_id}/{width}/{height}/{}/{}/{}/{}/{}",
        profile.id,
        profile.revision,
        profile.front_frame_width,
        profile.front_tenon,
        frame_thickness
    )
    .replace([' ', '/'], "_")
}
/// Default count screening, not a door-weight or mounting certification.
pub fn conservative_hinge_count(height: Length) -> u32 {
    if height <= Length::whole(40) {
        2
    } else if height <= Length::whole(60) {
        3
    } else if height <= Length::whole(80) {
        4
    } else {
        5
    }
}
impl Front {
    /// Horizontal decorative rails only; cabinet face frames and vertical stiles
    /// retain their profile dimensions. Height is the resolved visible front.
    pub fn horizontal_rail_width(&self, profile: &ConstructionProfile, height: Length) -> Length {
        if self.kind != FrontKind::Drawer {
            return profile.front_frame_width;
        }
        self.drawer_rail_width
            .unwrap_or_else(|| match profile.drawer_rail_default {
                DrawerRailDefault::FullWidth => profile.front_frame_width,
                DrawerRailDefault::HeightAware => profile
                    .front_frame_width
                    .min(Length::inch(3, 2).max(height / 4)),
            })
    }

    pub fn new(kind: FrontKind) -> Self {
        Self {
            id: new_id("front"),
            kind,
            height: None,
            opening_height: None,
            drawer_depth: None,
            drawer_height: None,
            drawer_rail_width: None,
            slide_id: None,
            hinge_id: None,
            pull_id: None,
            hinges_per_door: 2,
            infill: DoorInfill::Wood,
        }
    }
}
impl Cabinet {
    pub fn preset(kind: CabinetKind, name: &str) -> Self {
        let fronts = match kind {
            CabinetKind::Base => vec![Front::new(FrontKind::Drawer); 3],
            CabinetKind::Sink => vec![
                Front {
                    height: Some(Length::whole(6)),
                    ..Front::new(FrontKind::FalseFront)
                },
                Front::new(FrontKind::DoorPair),
            ],
            CabinetKind::Tall => vec![Front::new(FrontKind::DoorPair); 2],
            _ => vec![Front::new(FrontKind::DoorPair)],
        };
        let fronts = fronts
            .into_iter()
            .map(|mut f| {
                f.id = new_id("front");
                f
            })
            .collect();
        Self {
            id: new_id("cab"),
            name: name.into(),
            kind,
            row: 0,
            offset: Length::ZERO,
            mount_height: if kind == CabinetKind::Upper {
                Length::whole(54)
            } else {
                Length::ZERO
            },
            width: Length::whole(36),
            height: match kind {
                CabinetKind::Upper => Length::whole(36),
                CabinetKind::Tall => Length::whole(84),
                _ => l("34 1/2"),
            },
            depth: Length::whole(if kind == CabinetKind::Upper { 12 } else { 24 }),
            width_locked: true,
            min_width: Length::whole(9),
            max_width: Length::whole(60),
            plywood_context: BTreeMap::new(),
            plywood_general_id: None,
            finish_panels: None,
            profile_id: "house-face-frame-v1".into(),
            profile_override: None,
            slide_id: String::new(),
            hinge_id: "blum-38n355b08-v18".into(),
            pull_id: Some("pull".into()),
            sections: vec![Section {
                id: new_id("section"),
                width: None,
                fronts,
                shelves: vec![],
            }],
            sinks: vec![],
            surfaces: Surfaces {
                left: Surface::FinishedCarcass,
                right: Surface::FinishedCarcass,
                back: Surface::Unfinished,
                panel_material: None,
            },
            notes: String::new(),
            scribe_left: Length::ZERO,
            scribe_right: Length::ZERO,
            stack_group: None,
            stack_order: 0,
            square_top_doors: false,
            top_box_height: None,
            shelf_pin_id: None,
            mounting_fasteners: None,
            height_locked: false,
            depth_locked: false,
            position_locked: false,
            above_appliance: None,
            bookcase: None,
            omit_tall_middle_shelf: false,
            crown: None,
        }
    }
}
impl Run {
    pub fn new(name: &str, kind: RunKind) -> Self {
        Self {
            id: new_id("run"),
            name: name.into(),
            kind,
            x: Length::whole(12),
            y: Length::whole(12),
            rotation: 0,
            ceiling_override: None,
            length: Length::whole(144),
            row_gap: Length::ZERO,
            auto_upper_height: true,
            counter_height: Length::whole(36),
            external_top_thickness: l("1"),
            countertop_color: default_countertop_color(),
            countertop_visible: true,
            upper_gap: Length::whole(18),
            ceiling_allowance: Length::ZERO,
            platform: Platform {
                enabled: true,
                height: Length::whole(4),
                setback: Length::whole(4),
                support_spacing: Length::whole(36),
            },
            filler_left: Length::ZERO,
            filler_right: Length::ZERO,
            fitting_allowance: if kind == RunKind::Island {
                Length::ZERO
            } else {
                l("1/2")
            },
            cabinets: vec![],
            appliance_openings: vec![],
            built_ins: vec![],
            platform_spans: None,
        }
    }
    pub fn base_cabinet_height(&self) -> Length {
        self.counter_height - self.external_top_thickness
    }
    pub fn upper_height(&self, ceiling: Length) -> Length {
        self.effective_ceiling(ceiling)
            - self.counter_height
            - self.upper_gap
            - self.ceiling_allowance
    }
    pub fn effective_ceiling(&self, room_ceiling: Length) -> Length {
        self.ceiling_override.unwrap_or(room_ceiling)
    }
}
impl Room {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_id("room"),
            name: name.into(),
            width: Length::whole(240),
            depth: Length::whole(180),
            ceiling: Length::whole(108),
            top_box_height: None,
            runs: vec![],
            obstacles: vec![],
        }
    }
}

impl ProgressRecord {
    pub fn quantities(&self, quantity: u32) -> (u32, u32) {
        let quantity = self
            .original
            .as_ref()
            .map(|p| p.quantity)
            .unwrap_or(quantity);
        let cut = self
            .cut_quantity
            .unwrap_or(if self.state == BuildState::Planned {
                0
            } else {
                quantity
            });
        let assembled = self
            .assembled_quantity
            .unwrap_or(if self.state == BuildState::Assembled {
                quantity
            } else {
                0
            });
        (cut, assembled)
    }
}
