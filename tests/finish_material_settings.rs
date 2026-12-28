//! #82 actual-input acceptance. Extend the existing buffered materials editor.
//! Observation-only keys on real widgets (no new mutation API):
//! plywood.project.finish and details.plywood.finish are family pickers using
//! .option.<id> and .options, with .effective/.source labels.
//! details.plywood.finish.reset is material-only Use default. Reuse existing
//! plywood.apply/cancel and details.plywood.customize/apply/cancel actions.
//! Repair routes retain plywood.repair.{variant.<family>.finish,offer.<id>,
//! price.<stock>} and the existing catalog/stock fields and buffered actions.
#![cfg(feature = "gui")]
#[path = "support/finish_material_ui.rs"]
mod support;
use sawdraft::{
    application::{PlywoodBuyingProblem, Session},
    persistence,
};
use support::*;

#[test]
fn project_finish_exception_and_use_default_follow_accepted_sources() {
    for size in SIZES {
        let mut p = fixture();
        p.cabinet_mut("b").unwrap().finish_panels = Some(CabinetFinishPanels {
            faces: FinishPanelFaces {
                left: FinishFaceMode::LeaveUncovered,
                ..Default::default()
            },
            ..Default::default()
        });
        let mut h = Harness::new(size, p);
        let before = h.app.session.project().clone();
        materials(&mut h);
        choose(&mut h, "plywood.project.finish", "walnut");
        assert_eq!(
            h.app.session.project(),
            &before,
            "finish selection must be buffered"
        );
        click(&mut h, "plywood.apply");
        selection(
            h.app.session.project(),
            "a",
            "walnut-14",
            PlywoodSource::Project,
            l("7/32"),
        );
        assert!(label(&mut h, "plywood.project.finish.effective").contains("walnut"));
        assert!(label(&mut h, "plywood.project.finish.source").contains("project"));
        click(&mut h, "setup.close");
        h.click("drawing.b");
        assert!(label(&mut h, "details.plywood.finish.source").contains("project"));
        click(&mut h, "details.plywood.customize");
        choose(&mut h, "details.plywood.finish", "maple");
        selection(
            h.app.session.project(),
            "b",
            "walnut-14",
            PlywoodSource::Project,
            l("7/32"),
        );
        click(&mut h, "details.plywood.apply");
        selection(
            h.app.session.project(),
            "a",
            "walnut-14",
            PlywoodSource::Project,
            l("7/32"),
        );
        selection(
            h.app.session.project(),
            "b",
            "maple-14",
            PlywoodSource::Cabinet,
            Length::mm(6, 1),
        );
        assert!(label(&mut h, "details.plywood.finish.effective").contains("maple"));
        assert!(label(&mut h, "details.plywood.finish.source").contains("custom"));
        let exception = h.saved();
        // Reopening uses the saved model, including the exception's exact 6 mm.
        let mut reopened = Harness::new(size, exception.clone());
        drop(h);
        reopened.click("drawing.b");
        assert!(label(&mut reopened, "details.plywood.finish.effective").contains("maple"));
        click(&mut reopened, "details.plywood.customize");
        click(&mut reopened, "details.plywood.finish.reset");
        assert_eq!(
            reopened.app.session.project(),
            &exception,
            "Use default is buffered"
        );
        click(&mut reopened, "details.plywood.apply");
        let after = reopened.saved();
        selection(&after, "b", "walnut-14", PlywoodSource::Project, l("7/32"));
        assert!(label(&mut reopened, "details.plywood.finish.source").contains("project"));
        let local = after
            .cabinet("b")
            .unwrap()
            .2
            .finish_panels
            .as_ref()
            .unwrap();
        assert!(local.material.is_none());
        assert_eq!(local.faces.left, FinishFaceMode::LeaveUncovered);
        unchanged_nonfinish(&before, &after);
        assert!(reopened.app.session.undo());
        selection(
            reopened.app.session.project(),
            "b",
            "maple-14",
            PlywoodSource::Cabinet,
            Length::mm(6, 1),
        );
        assert!(reopened.app.session.redo());
    }
}

#[test]
fn finish_missing_quarter_variant_repairs_in_existing_editor_from_both_scopes() {
    for size in SIZES {
        for details in [false, true] {
            let mut p = configured();
            p.plywood_families
                .iter_mut()
                .find(|f| f.id == "walnut")
                .unwrap()
                .variants
                .clear();
            let mut h = Harness::new(size, p);
            let before = h.app.session.project().clone();
            if details {
                h.click("drawing.a");
            } else {
                materials(&mut h);
            }
            let key = "plywood.repair.variant.walnut.finish";
            wait_control(&mut h, key);
            click(&mut h, key);
            assert_eq!(
                h.app.session.project(),
                &before,
                "opening repair must not create a variant"
            );
            assert!(label(&mut h, "catalog.family.name").contains("walnut"));
            // The family was empty: repair must seed nominal 1/4, not Case 3/4.
            click(&mut h, "catalog.variant.0.material");
            click(&mut h, "catalog.variant.0.material.walnut-14");
            click(&mut h, "catalog.variant.0.actual");
            h.edit("catalog.variant.0.actual", "7/32");
            click(&mut h, "catalog.family.apply");
            let after = h.saved();
            let variants = &after
                .plywood_families
                .iter()
                .find(|f| f.id == "walnut")
                .unwrap()
                .variants;
            assert_eq!(variants.len(), 1);
            assert_eq!(variants[0].nominal_thickness, l("1/4"));
            assert_eq!(variants[0].material_id, "walnut-14");
            selection(&after, "a", "walnut-14", PlywoodSource::Project, l("7/32"));
            assert!(
                h.app
                    .session
                    .report_source()
                    .finish_material_problems("a")
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(after.finish_panels, before.finish_panels);
            assert_eq!(after.stocks, before.stocks);
            assert_eq!(after.rooms, before.rooms);
            assert_eq!(after.plywood_defaults, before.plywood_defaults);
        }
    }
}

#[test]
fn finish_buying_repairs_preserve_unknown_price_and_accept_explicit_zero() {
    for size in SIZES {
        for details in [false, true] {
            let mut p = configured();
            p.stocks.retain(|s| s.material_id != "walnut-14");
            let mut h = Harness::new(size, p);
            let before = h.app.session.project().clone();
            if details {
                h.click("drawing.b");
            } else {
                materials(&mut h);
            }
            let key = "plywood.repair.offer.walnut-14";
            wait_control(&mut h, key);
            click(&mut h, key);
            assert_eq!(h.app.session.project(), &before);
            click(&mut h, "stock.add");
            let id = h
                .app
                .widget_rects
                .keys()
                .filter_map(|k| k.strip_prefix("catalog.stock.")?.strip_suffix(".name"))
                .find(|id| !before.stocks.iter().any(|s| s.id == *id))
                .expect("new offer name input")
                .to_owned();
            for (field, value) in [("width", "48"), ("length", "96")] {
                let key = format!("stock.{id}.{field}");
                click(&mut h, &key);
                h.edit(&key, value);
            }
            assert_eq!(
                h.app.session.project(),
                &before,
                "offer edits must be buffered"
            );
            click(&mut h, "stock.apply");
            let unknown = h.saved();
            let added: Vec<_> = unknown
                .stocks
                .iter()
                .filter(|s| !before.stocks.iter().any(|old| old.id == s.id))
                .collect();
            assert_eq!(added.len(), 1);
            assert_eq!(added[0].material_id, "walnut-14");
            assert_eq!(
                (added[0].width, added[0].length, added[0].price_cents),
                (l("48"), l("96"), None)
            );
            assert_eq!(
                h.app
                    .session
                    .report_source()
                    .finish_material_problems("b")
                    .unwrap(),
                vec![PlywoodBuyingProblem::PriceNeeded {
                    stock_id: id.clone()
                }]
            );
            click(&mut h, "setup.close");
            if details {
                h.click("drawing.b");
            } else {
                materials(&mut h);
            }
            let price_key = format!("plywood.repair.price.{id}");
            wait_control(&mut h, &price_key);
            click(&mut h, &price_key);
            assert!(
                h.app
                    .widget_rects
                    .contains_key(&format!("price.{id}.known")),
                "repair must select the exact offer's price editor"
            );
            click(&mut h, &format!("price.{id}.known"));
            assert_eq!(h.app.session.project(), &unknown);
            click(&mut h, "stock.apply");
            let zero = h.saved();
            assert_eq!(
                zero.stocks.iter().find(|s| s.id == id).unwrap().price_cents,
                Some(0)
            );
            assert!(
                h.app
                    .session
                    .report_source()
                    .finish_material_problems("b")
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(zero.finish_panels, before.finish_panels);
            assert_eq!(zero.rooms, before.rooms);
            assert_eq!(zero.plywood_defaults, before.plywood_defaults);
            assert_eq!(zero.profiles, before.profiles);
            assert_eq!(zero.materials, before.materials);
            // Accepted zero and setup survive ordinary save/reopen too.
            let reopened = Session::new(persistence::load_project(&h.path).unwrap());
            assert!(
                reopened
                    .report_source()
                    .finish_material_problems("b")
                    .unwrap()
                    .is_empty()
            );
        }
    }
}
