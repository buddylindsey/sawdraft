//! Derived issue ownership shared by estimates and captured scope exports.
use crate::model::{Design, Project};
use std::collections::{BTreeMap, BTreeSet};

type Scope = (String, String);
#[derive(Clone, Debug, Default)]
pub struct ScopeOwnership {
    entities: BTreeMap<String, BTreeSet<Scope>>,
}
impl ScopeOwnership {
    pub fn captured(project: &Project, design: &Design) -> Self {
        design
            .scope_ownership
            .clone()
            .unwrap_or_else(|| Self::new(project, design))
    }
    fn add(&mut self, entity: &str, scopes: &BTreeSet<Scope>) {
        self.entities
            .entry(entity.into())
            .or_default()
            .extend(scopes.iter().cloned());
    }
    fn location(room: &str, run: &str, cabinet: &str) -> BTreeSet<Scope> {
        [("room", room), ("run", run), ("cabinet", cabinet)]
            .into_iter()
            .filter(|(_, id)| !id.is_empty())
            .map(|(scope, id)| (scope.into(), id.into()))
            .collect()
    }
    pub fn new(project: &Project, design: &Design) -> Self {
        let mut index = Self::default();
        let mut all = BTreeSet::new();
        for room in &project.rooms {
            let mut room_scopes = Self::location(&room.id, "", "");
            for run in &room.runs {
                let mut run_scopes = Self::location(&room.id, &run.id, "");
                for c in &run.cabinets {
                    let scopes = Self::location(&room.id, &run.id, &c.id);
                    index.add(&c.id, &scopes);
                    for section in &c.sections {
                        index.add(&section.id, &scopes);
                        for front in &section.fronts {
                            index.add(&front.id, &scopes);
                        }
                        for shelf in &section.shelves {
                            index.add(&shelf.id, &scopes);
                        }
                    }
                    for sink in &c.sinks {
                        index.add(&sink.id, &scopes);
                    }
                    run_scopes.extend(scopes);
                }
                for group in &run.built_ins {
                    let mut scopes = Self::location(&room.id, &run.id, "");
                    scopes.insert(("built_in".into(), group.id.clone()));
                    for id in group.columns.iter().flat_map(|c| &c.modules) {
                        scopes.extend(Self::location(&room.id, &run.id, id));
                    }
                    index.add(&group.id, &scopes);
                }
                for span in run.platform_spans.iter().flatten() {
                    let mut scopes = Self::location(&room.id, &run.id, "");
                    for id in &span.members {
                        scopes.extend(Self::location(&room.id, &run.id, id));
                    }
                    index.add(&span.id, &scopes);
                }
                for opening in &run.appliance_openings {
                    let mut scopes = Self::location(&room.id, &run.id, "");
                    for c in &run.cabinets {
                        if c.above_appliance
                            .as_ref()
                            .is_some_and(|link| link.opening_id == opening.id)
                        {
                            scopes.extend(Self::location(&room.id, &run.id, &c.id));
                        }
                    }
                    index.add(&opening.id, &scopes);
                    for panel in &opening.enclosure_panels {
                        index.add(&panel.id, &scopes);
                    }
                }
                index.add(&run.id, &run_scopes);
                room_scopes.extend(run_scopes);
            }
            for obstacle in &room.obstacles {
                let scopes = obstacle
                    .wall_face
                    .as_ref()
                    .and_then(|face| index.entities.get(&face.run_id))
                    .cloned()
                    .unwrap_or_else(|| room_scopes.clone());
                index.add(&obstacle.id, &scopes);
            }
            index.add(&room.id, &room_scopes);
            all.extend(room_scopes);
        }
        index.add(&project.id, &all);
        for part in &design.parts {
            let mut scopes = Self::location(&part.room_id, &part.run_id, &part.cabinet_id);
            for id in &part.shared_with {
                if let Some(owners) = index.entities.get(id) {
                    scopes.extend(owners.iter().cloned());
                }
            }
            index.add(&part.id, &scopes);
            index.add(&part.material_id, &scopes);
            for stock in project
                .stocks
                .iter()
                .filter(|s| s.material_id == part.material_id)
            {
                index.add(&stock.id, &scopes);
            }
            for requirement in design
                .unresolved_plywood
                .get(&part.id)
                .into_iter()
                .flatten()
            {
                index.add(&requirement.family_id, &scopes);
            }
        }
        for usage in &design.hardware {
            if let Some(scopes) = index.entities.get(&usage.cabinet_id).cloned() {
                index.add(&usage.hardware_id, &scopes);
            }
        }
        for crown in &design.crowns {
            let scopes = index
                .entities
                .get(&crown.owner_id)
                .or_else(|| index.entities.get(&crown.cabinet_id))
                .or_else(|| index.entities.get(&crown.run_id))
                .cloned();
            if let Some(scopes) = scopes {
                index.add(&crown.id, &scopes);
            }
        }
        index
    }
    /// Unknown identities are conservative: independence has not been established.
    pub fn affects(&self, entity: &str, scope: &str, id: &str) -> bool {
        scope == "project"
            || self.entities.get(entity).is_none_or(|scopes| {
                if scope == "built_in" {
                    scopes.contains(&(scope.into(), id.into()))
                        || self.entities.get(id).is_none_or(|group| {
                            group.iter().any(|s| s.0 == "cabinet" && scopes.contains(s))
                        })
                } else {
                    scopes.contains(&(scope.into(), id.into()))
                }
            })
    }
}
