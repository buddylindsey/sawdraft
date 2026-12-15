//! Editable planning examples, not product installation specifications.
use crate::{layout, measure::Length, model::*};

impl ApplianceKind {
    pub const ALL: [Self; 13] = [
        Self::Dishwasher,
        Self::Washer,
        Self::Dryer,
        Self::Refrigerator,
        Self::Freezer,
        Self::Range,
        Self::RangeHood,
        Self::Cooktop,
        Self::WallOven,
        Self::Microwave,
        Self::WineCooler,
        Self::IceMachine,
        Self::Other,
    ];
    /// Historical opening storage also carries non-cabinet room elements.
    pub const MISC: [Self; 4] = [
        Self::Television,
        Self::Fireplace,
        Self::Mirror,
        Self::CustomElement,
    ];
    pub fn is_misc_element(self) -> bool {
        matches!(
            self,
            Self::Television | Self::Fireplace | Self::Mirror | Self::CustomElement
        )
    }
    pub fn supports_linked_upper(self) -> bool {
        matches!(self, Self::Refrigerator | Self::Freezer)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Dishwasher => "Dishwasher",
            Self::Refrigerator => "Refrigerator",
            Self::Freezer => "Upright freezer",
            Self::Range => "Range / stove",
            Self::RangeHood => "Range hood / vent",
            Self::Cooktop => "Cooktop",
            Self::WallOven => "Wall oven",
            Self::Microwave => "Microwave",
            Self::WineCooler => "Wine / beverage cooler",
            Self::IceMachine => "Ice machine",
            Self::Other => "Custom appliance",
            Self::Television => "TV",
            Self::Fireplace => "Fireplace",
            Self::CustomElement => "Custom element",
            Self::Mirror => "Mirror",
            Self::Washer => "Washer",
            Self::Dryer => "Dryer",
        }
    }
}

impl ApplianceOpening {
    pub fn supports_linked_upper(&self) -> bool {
        !self.reserved_space && self.kind.supports_linked_upper()
    }
}

pub fn preset(kind: ApplianceKind, run: &Run, row: u8, offset: Length) -> ApplianceOpening {
    let (width, height, depth, bottom) = match kind {
        ApplianceKind::Washer | ApplianceKind::Dryer => (l("27"), l("39"), l("30"), Length::ZERO),
        ApplianceKind::Mirror => (l("24"), l("36"), l("1"), l("40")),
        ApplianceKind::Television => (l("48"), l("27"), l("4"), l("48")),
        ApplianceKind::Fireplace => (l("48"), l("32"), l("16"), Length::ZERO),
        ApplianceKind::CustomElement => (l("24"), l("24"), l("12"), Length::ZERO),
        ApplianceKind::Range => (l("30"), l("36"), l("25"), Length::ZERO),
        ApplianceKind::Refrigerator => (l("36"), l("72"), l("30"), Length::ZERO),
        ApplianceKind::Freezer => (l("30"), l("72"), l("30"), Length::ZERO),
        ApplianceKind::RangeHood => (l("30"), l("18"), l("20"), l("66")),
        ApplianceKind::Cooktop => (l("30"), l("1"), l("21"), run.counter_height),
        ApplianceKind::WallOven => (l("30"), l("28"), l("24"), l("28")),
        ApplianceKind::Microwave => (l("24"), l("17"), l("16"), l("54")),
        ApplianceKind::IceMachine => (l("15"), l("34"), l("24"), Length::ZERO),
        ApplianceKind::Dishwasher => (l("24"), l("34"), l("24"), Length::ZERO),
        ApplianceKind::WineCooler | ApplianceKind::Other => {
            (l("24"), run.base_cabinet_height(), l("24"), Length::ZERO)
        }
    };
    ApplianceOpening {
        id: new_id("opening"),
        name: kind.label().into(),
        kind,
        row,
        offset,
        width,
        height,
        depth,
        mount_height: bottom,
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
        reserved_space: false,
        service_zones: vec![],
        door_swing_zones: vec![],
        enclosure_panels: vec![],
    }
}

/// Reacquire only the real gap at the draft's explicit horizontal position and height.
/// No fallback to another interval and no exemptions for appliances over cabinets.
pub fn target(
    p: &Project,
    run_id: &str,
    opening: &ApplianceOpening,
) -> Result<layout::Gap, String> {
    let (room, run) = layout::run(p, run_id).ok_or("Choose an existing run")?;
    if opening.width <= Length::ZERO
        || opening.height <= Length::ZERO
        || opening.depth <= Length::ZERO
        || opening.mount_height < Length::ZERO
        || opening.mount_height + opening.height > run.effective_ceiling(room.ceiling)
    {
        return Err(
            "Enter positive dimensions and keep the item between floor and ceiling.".into(),
        );
    }
    layout::gaps(p, run_id, opening.row, opening.mount_height, opening.height)
        .into_iter().find(|g| g.start <= opening.offset && opening.offset + opening.width <= g.end)
        .ok_or_else(|| "No free space at this position and height. Adjust the position, width or bottom above floor.".into())
}

pub fn place(p: &Project, run_id: &str, opening: &ApplianceOpening) -> Result<Project, String> {
    let gap = target(p, run_id, opening)?;
    layout::place_in_gap(p, &gap, &layout::GapItem::opening(opening.clone()))
}
