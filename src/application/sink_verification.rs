//! Transient checks against the finalized candidate, never persisted approval fingerprints.
use super::*;
use crate::construction::MaterialRole;

#[derive(Clone, Copy, Debug)]
pub enum SinkCheck {
    Installation,
    Apron,
    Support,
}
#[derive(Clone, Debug)]
pub struct SinkCheckRequest {
    pub(super) source_session: uuid::Uuid,
    pub(super) source_revision: u64,
    pub(super) sink_id: String,
    pub(super) check: SinkCheck,
    pub(super) verified: bool,
}

// Preserve product/site facts, excluding approvals and illustrative faucet choices.
fn installation_inputs(sink: &Sink) -> Sink {
    let mut basis = sink.clone();
    basis.installation_verified = false;
    basis.faucet_count = 1;
    basis.faucet_style = FaucetStyle::Compact;
    if let Some(a) = &mut basis.apron {
        a.verified = false;
    }
    if let Some(s) = &mut basis.support {
        s.verified = false;
    }
    basis
}
fn apron_inputs(sink: &Sink) -> Option<ApronSpec> {
    sink.apron.clone().map(|mut a| {
        a.verified = false;
        a
    })
}
fn support_inputs(sink: &Sink) -> Option<SinkSupport> {
    sink.support.clone().map(|mut s| {
        s.verified = false;
        s
    })
}

/// A borrowed view of physical construction inputs; prices and preview appearance are absent.
#[derive(PartialEq)]
struct InteriorBasis<'a> {
    placement: (&'a str, &'a str, Length, Length, i32, Length, u8, Length),
    dimensions: [Length; 4],
    recipe: (CabinetKind, bool),
    slides: Vec<Option<SlideBasis<'a>>>,
    sections: Vec<SectionGeometry>,
    profile: Option<InteriorProfile<'a>>,
    materials: Option<[Option<MaterialBasis<'a>>; 7]>,
}
#[derive(PartialEq)]
struct SectionGeometry {
    width: Option<Length>,
    fronts: Vec<FrontGeometry>,
    shelves: Vec<(ShelfKind, Length, Length)>,
}
#[derive(PartialEq)]
struct FrontGeometry {
    kind: FrontKind,
    height: Option<Length>,
    opening_height: Option<Length>,
    drawer_depth: Option<Length>,
    drawer_height: Option<Length>,
}
#[derive(PartialEq)]
struct InteriorProfile<'a> {
    recipe: ConstructionRecipe,
    materials: [&'a str; 7],
    drawer_bottom: [Length; 2],
    insets: [Length; 2],
    frame_widths: [Length; 2],
    back_setback: Length,
    case_rabbet_depth: Length,
    back_groove_depth: Length,
}
#[derive(PartialEq)]
struct SlideBasis<'a> {
    id: &'a str,
    revision: u32,
    rules: &'a Option<SlideRules>,
}
#[derive(PartialEq)]
struct MaterialBasis<'a> {
    id: &'a str,
    kind: MaterialKind,
    thickness: Length,
}

fn interior_basis<'a>(project: &'a Project, cabinet_id: &str) -> Option<InteriorBasis<'a>> {
    let (room, run, c) = project.cabinet(cabinet_id)?;
    let construction = project.construction(c);
    let material = |m: Option<&'a Material>| {
        m.map(|m| MaterialBasis {
            id: &m.id,
            kind: m.kind,
            thickness: m.thickness,
        })
    };
    Some(InteriorBasis {
        placement: (
            &room.id,
            &run.id,
            run.x,
            run.y,
            run.rotation,
            c.offset,
            c.row,
            c.mount_height,
        ),
        dimensions: [
            c.width,
            c.depth,
            c.height,
            crate::placement::base_height(run, c),
        ],
        recipe: (c.kind, c.omit_tall_middle_shelf),
        slides: c
            .sections
            .iter()
            .flat_map(|s| &s.fronts)
            .filter(|f| f.kind == FrontKind::Drawer)
            .map(|f| {
                f.slide_id
                    .as_deref()
                    .or_else(|| project.effective_hardware_id(c, HardwareKind::Slide))
                    .and_then(|id| project.hardware_item(id))
                    .map(|h| SlideBasis {
                        id: &h.id,
                        revision: h.revision,
                        rules: &h.slide,
                    })
            })
            .collect(),
        sections: c
            .sections
            .iter()
            .map(|s| SectionGeometry {
                width: s.width,
                fronts: s
                    .fronts
                    .iter()
                    .map(|f| FrontGeometry {
                        kind: f.kind,
                        height: f.height,
                        opening_height: f.opening_height,
                        drawer_depth: f.drawer_depth,
                        drawer_height: f.drawer_height,
                    })
                    .collect(),
                shelves: s
                    .shelves
                    .iter()
                    .map(|s| (s.kind, s.elevation, s.depth))
                    .collect(),
            })
            .collect(),
        profile: construction.map(|v| {
            let p = v.profile();
            InteriorProfile {
                recipe: p.recipe,
                materials: [
                    v.material_id(MaterialRole::Case),
                    v.material_id(MaterialRole::Back),
                    v.material_id(MaterialRole::Frame),
                    v.material_id(MaterialRole::Drawer),
                    v.material_id(MaterialRole::DrawerBottom),
                    v.material_id(MaterialRole::DrawerPanel),
                    v.material_id(MaterialRole::DoorPanel),
                ],
                drawer_bottom: [p.drawer_bottom_recess, p.drawer_groove_depth],
                insets: [p.case_inset_left, p.case_inset_right],
                frame_widths: [p.frame_width, p.front_frame_width],
                back_setback: p.back_setback,
                case_rabbet_depth: p.case_rabbet_depth,
                back_groove_depth: p.back_groove_depth,
            }
        }),
        materials: construction.map(|v| {
            [
                material(v.material(MaterialRole::Case)),
                material(v.material(MaterialRole::Back)),
                material(v.material(MaterialRole::Frame)),
                material(v.material(MaterialRole::Drawer)),
                material(v.material(MaterialRole::DrawerBottom)),
                material(v.material(MaterialRole::DrawerPanel)),
                material(v.material(MaterialRole::DoorPanel)),
            ]
        }),
    })
}

pub(super) fn invalidate(previous: &Project, next: &mut Project) {
    let mut flags = Vec::new();
    for c in next
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
    {
        for s in &c.sinks {
            let Some((old_c, old)) = previous
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .flat_map(|r| &r.cabinets)
                .find_map(|c| {
                    c.sinks
                        .iter()
                        .find(|old| old.id == s.id)
                        .map(|old| (c, old))
                })
            else {
                continue;
            };
            let interior_changed =
                interior_basis(previous, &old_c.id) != interior_basis(next, &c.id);
            let material_changed = s
                .support
                .as_ref()
                .and_then(|s| next.material(&s.material_id))
                .map(|m| (&m.id, m.kind, m.thickness))
                != old
                    .support
                    .as_ref()
                    .and_then(|s| previous.material(&s.material_id))
                    .map(|m| (&m.id, m.kind, m.thickness));
            let product_changed = s.name != old.name
                || s.source != old.source
                || s.mount != old.mount
                || s.shape != old.shape
                || s.width != old.width
                || s.depth != old.depth
                || s.bowl_width != old.bowl_width
                || s.bowl_front_back != old.bowl_front_back
                || s.bowl_depth != old.bowl_depth
                || s.center_x != old.center_x
                || s.center_y != old.center_y
                || s.clearance != old.clearance;
            flags.push((
                c.id.clone(),
                s.id.clone(),
                interior_changed
                    || material_changed
                    || installation_inputs(s) != installation_inputs(old),
                interior_changed || product_changed || apron_inputs(s) != apron_inputs(old),
                interior_changed
                    || product_changed
                    || material_changed
                    || support_inputs(s) != support_inputs(old),
            ));
        }
    }
    for (cabinet, id, installation, apron, support) in flags {
        let sink = next
            .cabinet_mut(&cabinet)
            .unwrap()
            .sinks
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap();
        if installation {
            sink.installation_verified = false;
        }
        if apron && let Some(a) = &mut sink.apron {
            a.verified = false;
        }
        if support && let Some(s) = &mut sink.support {
            s.verified = false;
        }
    }
}

pub(super) fn apply_requests(
    project: &mut Project,
    requests: &[SinkCheckRequest],
) -> Result<(), String> {
    for request in requests {
        let sink = project
            .rooms
            .iter_mut()
            .flat_map(|r| &mut r.runs)
            .flat_map(|r| &mut r.cabinets)
            .flat_map(|c| &mut c.sinks)
            .find(|s| s.id == request.sink_id)
            .ok_or("The sink to check no longer exists. Review the current design.")?;
        match request.check {
            SinkCheck::Installation => sink.installation_verified = request.verified,
            SinkCheck::Apron => {
                sink.apron
                    .as_mut()
                    .ok_or("The apron opening to check no longer exists.")?
                    .verified = request.verified
            }
            SinkCheck::Support => {
                sink.support
                    .as_mut()
                    .ok_or("The sink support to check no longer exists.")?
                    .verified = request.verified
            }
        }
    }
    Ok(())
}
