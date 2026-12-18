//! Owned display snapshot: never self-reference the borrowed workshop summary.
use super::*;
use std::rc::Rc;
pub(super) struct CutRow {
    pub material: String,
    pub thickness: Length,
    pub width: Length,
    pub length: Length,
    pub finished: [Length; 3],
    pub grain: String,
    pub quantity: u64,
    pub members: Vec<CutMember>,
}
pub(super) struct CutMember {
    pub part: usize,
    pub quantity: u32,
    pub plans: Vec<String>,
    pub keys: Vec<String>,
    pub mapped_keys: Vec<String>,
}
pub(super) struct ExcludedRow {
    pub part: usize,
    pub quantity: u32,
    pub reason: String,
}
pub(super) struct CuttingData {
    pub report: Rc<shopping::ReportCache>,
    pub aliases: Rc<crate::build_packet::AliasMap>,
    pub rows: Vec<CutRow>,
    pub excluded: Vec<ExcludedRow>,
    pub mapped: u64,
    pub bulk: u64,
    pub held: u64,
}
impl CuttingData {
    fn new(report: Rc<shopping::ReportCache>, aliases: Rc<crate::build_packet::AliasMap>) -> Self {
        let s = crate::workshop::summarize(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
        );
        let indices: BTreeMap<_, _> = report
            .design
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.as_str(), i))
            .collect();
        let rows = s
            .blank_groups
            .iter()
            .flat_map(|g| {
                g.batches.iter().map(|b| CutRow {
                    material: g.material.id.clone(),
                    thickness: g.thickness,
                    width: b.width,
                    length: b.length,
                    finished: [b.finished_width, b.finished_length, b.finished_thickness],
                    grain: crate::workshop::grain_label(b.grain, b.allow_rotation).into(),
                    quantity: b.quantity,
                    members: b
                        .members
                        .iter()
                        .map(|m| {
                            let instances = report.cut_index.instances(m.part);
                            let keys = instances
                                .iter()
                                .filter(|(_, state)| {
                                    *state != crate::build_packet::CutDisposition::Held
                                })
                                .filter_map(|(n, _)| {
                                    aliases.part(&m.part.id, *n).map(str::to_owned)
                                })
                                .collect();
                            let mapped_keys = instances
                                .iter()
                                .filter(|(_, state)| {
                                    *state == crate::build_packet::CutDisposition::Mapped
                                })
                                .filter_map(|(n, _)| {
                                    aliases.part(&m.part.id, *n).map(str::to_owned)
                                })
                                .collect();
                            CutMember {
                                part: indices[m.part.id.as_str()],
                                quantity: m.quantity,
                                plans: m.plan_ids.clone(),
                                keys,
                                mapped_keys,
                            }
                        })
                        .collect(),
                })
            })
            .collect();
        let excluded = s
            .uncut
            .iter()
            .map(|u| ExcludedRow {
                part: indices[u.part.id.as_str()],
                quantity: u.quantity,
                reason: u.reason.clone(),
            })
            .collect();
        let (mapped, bulk, held) = (
            s.allocated_blanks,
            s.schedule_only_blanks,
            s.unallocated_blanks,
        );
        Self {
            report,
            aliases,
            rows,
            excluded,
            mapped,
            bulk,
            held,
        }
    }
}
impl DesignerApp {
    pub(super) fn cached_cutting_data(&mut self) -> Result<Rc<CuttingData>, String> {
        let report = self.cached_reports(false)?;
        let aliases = Rc::clone(&self.cached_guide()?.aliases);
        if let Some(data) = &self.cutting_data
            && Rc::ptr_eq(&data.report, &report)
            && Rc::ptr_eq(&data.aliases, &aliases)
        {
            return Ok(Rc::clone(data));
        }
        let data = Rc::new(CuttingData::new(report, aliases));
        self.cutting_data = Some(Rc::clone(&data));
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready(app: &mut DesignerApp) -> Rc<CuttingData> {
        let _ = app.cached_cutting_data();
        app.report_jobs.wait_until_idle();
        app.poll_report_jobs();
        app.cached_cutting_data().unwrap()
    }
    #[test]
    fn snapshots_reuse_until_session_scope_or_revision_changes() {
        let p = crate::persistence::parse_project(include_str!(
            "../../examples/planning-additions.cabinet.json"
        ))
        .unwrap();
        let mut app = DesignerApp::new(
            p.clone(),
            Some(std::env::temp_dir().join(format!("cache-{}.json", uuid::Uuid::new_v4()))),
        );
        let first = ready(&mut app);
        assert!(Rc::ptr_eq(&first, &app.cached_cutting_data().unwrap()));
        let pieces: u64 = first.rows.iter().map(|r| r.quantity).sum();
        assert_eq!(pieces, first.mapped + first.bulk);
        assert_eq!(
            first
                .excluded
                .iter()
                .map(|r| u64::from(r.quantity))
                .sum::<u64>(),
            first.held
        );
        assert_eq!(
            pieces + first.held,
            first
                .report
                .design
                .parts
                .iter()
                .map(|p| u64::from(p.quantity))
                .sum::<u64>()
        );
        let mut edited = p.clone();
        edited.name = "Renamed".into();
        app.session
            .apply(app.session.preview_project(edited))
            .unwrap();
        let changed = ready(&mut app);
        assert!(!Rc::ptr_eq(&first, &changed));
        assert!(app.session.undo());
        let undone = ready(&mut app);
        assert!(!Rc::ptr_eq(&changed, &undone));
        assert_eq!(undone.mapped, first.mapped);
        app.output_scope = OutputScope::Run;
        app.output_target = p.rooms[0].runs[0].id.clone();
        let scoped = ready(&mut app);
        assert!(!Rc::ptr_eq(&undone, &scoped));
        assert!(
            scoped
                .report
                .design
                .parts
                .iter()
                .all(|part| part.run_id == app.output_target)
        );
        app.output_scope = OutputScope::Project;
        app.output_target = p.id.clone();
        app.session = Session::new(p);
        let reopened = ready(&mut app);
        assert!(!Rc::ptr_eq(&first, &reopened));
        assert_eq!(reopened.mapped, first.mapped);
    }
}
