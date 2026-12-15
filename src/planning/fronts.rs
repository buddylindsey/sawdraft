//! The ordinary base layouts used by both insertion and the contextual editor.
use crate::model::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseFrontLayout {
    ThreeDrawers,
    DrawerDoors,
    Doors,
    TwoDrawers,
    Trash,
}
pub const BASE_FRONT_LAYOUTS: [BaseFrontLayout; 5] = [
    BaseFrontLayout::ThreeDrawers,
    BaseFrontLayout::DrawerDoors,
    BaseFrontLayout::Doors,
    BaseFrontLayout::TwoDrawers,
    BaseFrontLayout::Trash,
];
impl BaseFrontLayout {
    pub fn label(self) -> &'static str {
        match self {
            Self::ThreeDrawers => "Three-drawer cabinet",
            Self::DrawerDoors => "Drawer above doors",
            Self::Doors => "Doors-only cabinet",
            Self::TwoDrawers => "Two-drawer cabinet",
            Self::Trash => "One-drawer trash pullout",
        }
    }
    /// Apply to one full-width section. Multi-section/custom cases remain unchanged.
    /// Only recognized generated labels are changed. User labels remain verbatim.
    pub fn apply(self, cabinet: &mut Cabinet) {
        if cabinet.sections.len() != 1 {
            return;
        }
        let (root, suffix) = generated_root(&cabinet.name);
        if BASE_FRONT_LAYOUTS
            .iter()
            .any(|layout| layout.label() == root)
        {
            cabinet.name = format!("{}{suffix}", self.label());
        }
        cabinet.sections[0].fronts = match self {
            Self::ThreeDrawers => (0..3).map(|_| Front::new(FrontKind::Drawer)).collect(),
            Self::TwoDrawers => super::drawer_fronts(2),
            Self::Trash => super::drawer_fronts(1),
            Self::DrawerDoors => {
                let mut drawer = Front::new(FrontKind::Drawer);
                drawer.height = Some(crate::measure::Length::whole(6));
                vec![drawer, Front::new(FrontKind::DoorPair)]
            }
            Self::Doors => vec![Front::new(FrontKind::DoorPair)],
        };
    }
}
fn generated_root(name: &str) -> (&str, &str) {
    if let Some((root, suffix)) = name.rsplit_once(" · ")
        && suffix.parse::<u32>().is_ok_and(|n| n >= 2)
    {
        return (root, &name[root.len()..]);
    }
    (name.trim_end_matches(" copy"), "")
}
/// Avoid copy chains and collisions while retaining custom names and deliberate numbers.
pub fn duplicate_cabinet_name(project: &Project, source: &str) -> String {
    let names: Vec<_> = project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .map(|c| c.name.as_str())
        .collect();
    let (candidate, _) = generated_root(source);
    let root = if BASE_FRONT_LAYOUTS.iter().any(|l| l.label() == candidate)
        || names.contains(&candidate)
    {
        candidate
    } else {
        source
    };
    (2..)
        .map(|n| format!("{root} · {n}"))
        .find(|n| !names.contains(&n.as_str()))
        .unwrap()
}
