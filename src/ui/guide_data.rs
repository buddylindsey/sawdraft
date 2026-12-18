//! Immutable guide inputs. Viewing instructions never prepares purchase/cutting reports.
use super::*;
use crate::build_packet::AliasMap;
use std::rc::Rc;

type GuideKey = (uuid::Uuid, String, u64, String, String);
pub(super) struct GuideData {
    key: GuideKey,
    pub project: Project,
    pub design: Design,
    pub aliases: Rc<AliasMap>,
}
impl DesignerApp {
    pub(super) fn cached_guide(&mut self) -> Result<Rc<GuideData>, String> {
        let key = (
            self.session.instance_id(),
            self.session.project().id.clone(),
            self.session.project().revision,
            self.scope_kind().into(),
            self.output_target.clone(),
        );
        if let Some(cache) = &self.guide_cache
            && cache.key == key
        {
            return Ok(Rc::clone(cache));
        }
        // Scope changes retain the whole-project labels. Source changes regenerate them.
        let aliases = self
            .guide_cache
            .as_ref()
            .filter(|c| c.key.0 == key.0 && c.key.1 == key.1 && c.key.2 == key.2)
            .map(|c| Rc::clone(&c.aliases))
            .unwrap_or_else(|| {
                Rc::new(AliasMap::new(self.session.project(), self.session.design()))
            });
        let (project, design) = crate::application::scoped_export(
            self.session.project(),
            self.session.design(),
            &key.3,
            &key.4,
        )?;
        let data = Rc::new(GuideData {
            key,
            project,
            design,
            aliases,
        });
        self.guide_cache = Some(Rc::clone(&data));
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> DesignerApp {
        DesignerApp::new(
            crate::defaults::demo_project(),
            Some(std::env::temp_dir().join(format!("guide-cache-{}.json", uuid::Uuid::new_v4()))),
        )
    }
    #[test]
    fn guide_inputs_are_reused_without_cutting_reports_and_invalidate_for_edits_undo_and_open() {
        let mut app = app();
        let original = app.session.project().clone();
        let first = app.cached_guide().unwrap();
        app.destination = Destination::Plans;
        let ctx = egui::Context::default();
        for _ in 0..8 {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            );
            assert!(Rc::ptr_eq(&first, &app.cached_guide().unwrap()));
            assert!(
                app.project_reports_cache.is_none() && app.scope_reports_cache.is_none(),
                "Guides must never prepare optimizer/pricing reports"
            );
            assert_eq!(
                app.report_jobs.submissions(),
                0,
                "Guide navigation must not schedule report calculations"
            );
        }
        assert_eq!(*app.session.project(), original);
        let mut edited = original.clone();
        edited.materials[0].name = "Changed sheet material".into();
        let preview = app.session.preview_project(edited);
        app.session.apply(preview).unwrap();
        let changed = app.cached_guide().unwrap();
        assert!(!Rc::ptr_eq(&first, &changed));
        assert_eq!(changed.project.materials[0].name, "Changed sheet material");
        app.session.undo();
        let undo = app.cached_guide().unwrap();
        assert_eq!(undo.project.materials[0].name, original.materials[0].name);
        assert!(!Rc::ptr_eq(&undo, &changed));
        app.session.redo();
        assert_eq!(
            app.cached_guide().unwrap().project.materials[0].name,
            "Changed sheet material"
        );
        // Same project ID/revision, different document: Open/Recovery must replace the snapshot.
        let previous = app.cached_guide().unwrap();
        let mut reopened = app.session.project().clone();
        reopened.rooms[0].runs[0].cabinets[0].width = Length::whole(31);
        app.session = Session::new(reopened);
        let opened = app.cached_guide().unwrap();
        assert!(!Rc::ptr_eq(&previous, &opened));
        assert_eq!(opened.design.parts, app.session.design().parts);
        assert_ne!(opened.design.parts, previous.design.parts);
    }

    #[test]
    fn scoped_guides_keep_whole_house_part_labels_and_reports_share_snapshots() {
        let mut app = app();
        let whole = app.cached_guide().unwrap();
        let id = whole.project.rooms[0].runs[0].cabinets[0].id.clone();
        app.output_scope = OutputScope::Cabinet;
        app.output_target = id.clone();
        let scoped = app.cached_guide().unwrap();
        assert!(!Rc::ptr_eq(&whole, &scoped));
        assert!(Rc::ptr_eq(&whole.aliases, &scoped.aliases));
        let (expected, design) = crate::application::scoped_export(
            app.session.project(),
            app.session.design(),
            "cabinet",
            &id,
        )
        .unwrap();
        assert_eq!(scoped.project, expected);
        assert_eq!(scoped.design.parts, design.parts);
        let a = wait_for_report(&mut app, false);
        let b = wait_for_report(&mut app, false);
        assert!(
            Rc::ptr_eq(&a, &b),
            "Scrolling must not clone the full cutting/purchase report"
        );
        app.output_target = "removed-cabinet".into();
        assert!(
            app.cached_guide().is_err(),
            "A deleted scope must not show stale plans"
        );
    }

    #[test]
    fn allocation_basis_keeps_the_visible_report_scoped_and_reuses_its_warm_whole_source() {
        let mut app = app();
        let cabinet_id = app.session.project().rooms[0].runs[0].cabinets[0]
            .id
            .clone();
        app.output_scope = OutputScope::Cabinet;
        app.output_target = cabinet_id.clone();
        let scoped = wait_for_report(&mut app, false);
        assert!(scoped.project.cabinet(&cabinet_id).is_some());
        assert_eq!(
            scoped
                .project
                .rooms
                .iter()
                .flat_map(|r| &r.runs)
                .map(|r| r.cabinets.len())
                .sum::<usize>(),
            1
        );

        app.purchase_basis = super::super::shopping::PurchaseBasis::Allocation;
        let selected = wait_for_report(&mut app, false);
        assert!(
            Rc::ptr_eq(&scoped, &selected),
            "allocation display retains its scoped rows"
        );
        let whole = wait_for_report(&mut app, true);
        assert!(whole.project.cabinet(&cabinet_id).is_some());
        let source = app.report_source_for_export().unwrap();
        assert_eq!(
            source.key().purchase_basis,
            crate::application::PurchaseBasis::CombinedAllocation
        );
        assert!(
            source.calculations_ready(),
            "allocation export shares the warm whole-project calculation bundle"
        );
    }

    fn wait_for_report(app: &mut DesignerApp, full: bool) -> Rc<super::shopping::ReportCache> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        loop {
            app.poll_report_jobs();
            if let Ok(report) = app.cached_reports(full) {
                return report;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "report worker did not settle"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}
