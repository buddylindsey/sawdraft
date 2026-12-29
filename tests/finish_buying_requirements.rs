//! #88: accepted finish Parts explain existing purchases, without a second BOM.
//! Numeric oracle: 2*24.25 > 48; 3*30.25 <= 96; 4*30.25 > 96.
#![cfg(feature = "gui")]
#[path = "support/material_settings_ui.rs"]
mod input;
use eframe::egui::{self, Event, Modifiers, Vec2};
use input::Harness;
use sawdraft::{
    application::{PlywoodBuyingProblem, PurchaseBasis, ReportSource, Session},
    construction::MaterialRole,
    defaults, export,
    measure::Length,
    model::*,
    project_work::{self, ProcurementRow, ProcurementSummary},
};
use std::time::{Duration, Instant};

const SIZES: [Vec2; 2] = [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)];
fn n(s: &str) -> Length {
    s.parse().unwrap()
}
fn faces(on: bool, kick: bool) -> CabinetFinishPanels {
    let mode = if on {
        FinishFaceMode::Cover
    } else {
        FinishFaceMode::LeaveUncovered
    };
    CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: mode,
            right: mode,
            back: FinishFaceMode::LeaveUncovered,
        },
        base_faces: FinishBaseFaces {
            front: if kick {
                FinishFaceMode::Cover
            } else {
                FinishFaceMode::LeaveUncovered
            },
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::LeaveUncovered,
            back: FinishFaceMode::LeaveUncovered,
        },
        ..Default::default()
    }
}
fn fixture() -> Project {
    let mut p = defaults::legacy_project();
    p.id = "finish-buying".into();
    p.name = "Finish buying fixture".into();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    let mut run = Run::new("Finish wall", RunKind::Wall);
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = false;
    for (id, offset) in [("a", "12"), ("b", "60")] {
        let mut c = Cabinet::preset(CabinetKind::Upper, id);
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = n("30");
        c.depth = n("24 3/4");
        c.mount_height = n("54");
        c.mounting_fasteners = Some(4);
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.finish_panels = Some(faces(false, false));
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    p.cutting.kerf = Length::ZERO;
    p.cutting.trim = Length::ZERO;
    p.cutting.use_offcuts = false;
    let mut m = p.material("ply14").unwrap().clone();
    m.id = "finish-stock".into();
    m.name = "Walnut finish stock".into();
    m.nominal = "1/4".into();
    m.thickness = n("1/4");
    m.rough_thickness = n("1/4");
    m.purchase_allowance_percent = 0.;
    m.grain = Grain::AlongLength;
    p.materials.push(m);
    let mut offer = p
        .stocks
        .iter()
        .find(|s| s.material_id == "ply14")
        .unwrap()
        .clone();
    offer.id = "finish-offer".into();
    offer.material_id = "finish-stock".into();
    offer.width = n("48");
    offer.length = n("96");
    offer.price_cents = Some(5000);
    offer.price_unit = PriceUnit::Each;
    offer.package_quantity = 1;
    offer.available = None;
    offer.existing = false;
    p.stocks.push(offer);
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("finish-stock".into()),
        trim_allowance: n("1/8"),
    });
    p
}
fn enable(p: Project, kick: bool) -> (Session, ReportSource) {
    let mut s = Session::new(p);
    let before = s.report_source();
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().enabled = true;
    for id in ["a", "b"] {
        let old = next.cabinet(id).unwrap().2.finish_panels.clone().unwrap();
        let mut selected = faces(true, kick);
        selected.material = old.material;
        next.cabinet_mut(id).unwrap().finish_panels = Some(selected);
    }
    let preview = s.preview_project(next);
    assert_eq!(
        s.project(),
        before.project(),
        "preview must not edit accepted state"
    );
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
    (s, before)
}
fn buying(r: &ReportSource) -> ProcurementSummary {
    let c = r.calculations().unwrap();
    project_work::procurement(
        r.project(),
        r.design(),
        &c.cuts,
        &c.estimate,
        &r.project().id,
    )
}
fn sheet<'a>(b: &'a ProcurementSummary, id: &str) -> &'a ProcurementRow {
    let rows: Vec<_> = b
        .rows
        .iter()
        .filter(|r| {
            matches!(&r.basis,
        SupplyBasis::Sheet { material_id, .. } if material_id == id)
        })
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "one combined purchase row per compatible stock group"
    );
    rows[0]
}
fn panels(r: &ReportSource) -> Vec<&Part> {
    r.design()
        .parts
        .iter()
        .filter(|p| p.role == "finish-panel")
        .collect()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "expected {b}, got {a}");
}
fn settle(h: &mut Harness) -> String {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let text = h.settle();
        if !h.app.report_work_pending() && !text.contains("Preparing this report") {
            return text;
        }
        assert!(
            Instant::now() < deadline,
            "Shopping report did not settle: {text}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn shopping(p: Project, size: Vec2) -> Harness {
    let mut h = Harness::new(size, p);
    h.click("destination.Shopping");
    settle(&mut h);
    h
}
// Inspect the text attached to one rendered row, so another group's purpose or
// price cannot accidentally satisfy an assertion. Scroll using actual input.
fn row_text(h: &mut Harness, row: &ProcurementRow) -> String {
    let key = format!("shopping.row.{}", row.id);
    for _ in 0..50 {
        settle(h);
        let target = *h
            .app
            .widget_rects
            .get(&key)
            .unwrap_or_else(|| panic!("Missing purchase row {key}"));
        let viewport = h.app.widget_rects["shopping.viewport"];
        if viewport.contains(target.center()) {
            fn collect(s: &egui::Shape, rect: egui::Rect, out: &mut String) {
                match s {
                    egui::Shape::Text(t) if rect.contains(t.pos) => {
                        out.push_str(t.galley.text());
                        out.push('\n');
                    }
                    egui::Shape::Vec(v) => {
                        for s in v {
                            collect(s, rect, out);
                        }
                    }
                    _ => {}
                }
            }
            let mut text = String::new();
            for shape in &h.shapes {
                collect(&shape.shape, target, &mut text);
            }
            return text;
        }
        h.frame(vec![
            Event::PointerMoved(viewport.center()),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(
                    0.,
                    if target.center().y < viewport.top() {
                        160.
                    } else {
                        -160.
                    },
                ),
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    panic!("Purchase row not reachable by scrolling: {key}");
}
fn pdf(r: &ReportSource) -> String {
    let dir = std::env::temp_dir().join(format!("finish-buying-{}", uuid::Uuid::new_v4()));
    let files = if r.key().purchase_basis == PurchaseBasis::WholeProject {
        export::export_all(r, &dir)
    } else {
        export::export_scoped_plan(r, &dir, false)
    }
    .unwrap();
    let path = files
        .iter()
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("workshop-")
        })
        .unwrap();
    let raw = std::fs::read_to_string(path).unwrap();
    // Same uncompressed PDF text seam as mixed_material_exports.rs. Keep only
    // shopping pages; captions in cabinet guides cannot satisfy purchase checks.
    let text = raw
        .split("\nstream\n")
        .skip(1)
        .map(|s| {
            s.split_once("endstream")
                .unwrap()
                .0
                .lines()
                .filter_map(|l| {
                    let command = l.strip_suffix(") Tj ET")?;
                    Some(
                        command
                            .split_once('(')
                            .unwrap()
                            .1
                            .replace("\\(", "(")
                            .replace("\\)", ")")
                            .replace("\\\\", "\\"),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|s| s.contains("Your shopping list"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::remove_dir_all(dir).unwrap();
    assert!(
        !text.is_empty(),
        "export must contain categorized buying summary"
    );
    text
}
fn purpose(text: &str, expected: &str) {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        normalized.to_lowercase().contains(&expected.to_lowercase()),
        "buying explanation must identify {expected}: {text}"
    );
}

#[test]
fn four_raw_panels_keep_combined_demand_and_explain_project_wall_and_cabinet_scopes() {
    let (s, before) = enable(fixture(), false);
    let r = s.report_source();
    assert_eq!(panels(&r).len(), 4);
    for p in panels(&r) {
        assert_eq!((p.finished_width, p.finished_length), (n("24"), n("30")));
        assert_eq!((p.width, p.length), (n("24 1/4"), n("30 1/4")));
        assert_eq!(p.grain, Grain::AlongLength);
        assert!(!p.allow_rotation);
    }
    let b = buying(&r);
    let row = sheet(&b, "finish-stock");
    close(row.required, 2.);
    close(row.purchase_coverage, 2.);
    assert_eq!(row.net_cost_cents, Some(10000));
    assert_eq!(panels(&before).len(), 0);
    let estimate = &r.calculations().unwrap().estimate;
    assert_eq!(estimate.known_purchase_cents, 10000);
    let allocated = |kind: &str, id: &str| {
        estimate
            .scopes
            .iter()
            .find(|s| s.scope == kind && s.id == id)
            .unwrap()
            .known_purchase_cents
    };
    assert_eq!(allocated("cabinet", "a"), 5000);
    assert_eq!(allocated("cabinet", "b"), 5000);
    assert_eq!(
        allocated("run", "wall"),
        allocated("cabinet", "a") + allocated("cabinet", "b")
    );
    let mut results = vec![pdf(&r)];
    for (kind, id, name, count) in [
        ("run", "wall", "Finish wall", 2.),
        ("cabinet", "a", "a", 1.),
    ] {
        let allocation = r
            .with_scope(kind, id, name, PurchaseBasis::CombinedAllocation)
            .unwrap();
        assert!(std::ptr::eq(
            r.calculations().unwrap(),
            allocation.calculations().unwrap()
        ));
        close(sheet(&buying(&allocation), "finish-stock").required, 2.);
        let dir = std::env::temp_dir().join(format!("finish-allocation-{}", uuid::Uuid::new_v4()));
        let files = export::export_allocation(&allocation, &dir).unwrap();
        assert!(
            !files
                .iter()
                .any(|p| p.file_name().unwrap() == "cut-layouts.csv")
        );
        let csv = std::fs::read_to_string(
            files
                .iter()
                .find(|p| p.file_name().unwrap() == "allocation.csv")
                .unwrap(),
        )
        .unwrap();
        assert!(csv.contains("combined_project_allocation"));
        assert!(csv.contains(id));
        assert!(csv.contains("not a standalone shopping list"));
        std::fs::remove_dir_all(dir).unwrap();
        let independent = r
            .with_scope(kind, id, name, PurchaseBasis::IndependentScope)
            .unwrap();
        close(sheet(&buying(&independent), "finish-stock").required, count);
        let text = pdf(&independent);
        assert!(text.contains(&format!("{count:.0} sheets")), "{text}");
        results.push(text);
    }
    for size in SIZES {
        let mut h = shopping(s.project().clone(), size);
        let accepted = h.app.session.project().clone();
        for (target, count) in [
            ("target.project", "2 sheets"),
            ("target.run.wall", "2 sheets"),
            ("target.cabinet.a", "1 sheet"),
        ] {
            // Return to top before opening the scope chooser.
            h.frame(vec![
                Event::PointerMoved(h.app.widget_rects["shopping.viewport"].center()),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0., 10000.),
                    modifiers: Modifiers::NONE,
                },
            ]);
            settle(&mut h);
            h.click("scope.selector");
            h.click(target);
            settle(&mut h);
            let text = row_text(&mut h, row);
            assert!(text.contains(count), "{text}");
            results.push(text);
        }
        assert_eq!(h.app.session.project(), &accepted);
    }
    for text in results {
        purpose(&text, "Exposed finish panels");
    }
}

#[test]
fn shared_finish_kick_and_back_stock_is_one_purchase_with_wider_hardwood_in_summary() {
    let mut p = fixture();
    p.profiles[0].back_material = "finish-stock".into();
    p.rooms[0].runs[0].platform.enabled = true;
    p.rooms[0].runs[0].platform.height = n("4");
    for c in &mut p.rooms[0].runs[0].cabinets {
        c.kind = CabinetKind::Base;
        c.height = n("34");
        c.mount_height = Length::ZERO;
    }
    p.materials
        .iter_mut()
        .find(|m| m.id == "poplar")
        .unwrap()
        .purchase_allowance_percent = 0.;
    p.hardwood_purchasing
        .get_mut("poplar")
        .unwrap()
        .price_per_board_foot_cents = Some(500);
    let (s, before) = enable(p, true);
    let r = s.report_source();
    let b = buying(&r);
    let row = sheet(&b, "finish-stock");
    close(row.required, 2.);
    close(row.purchase_coverage, 2.);
    assert_eq!(row.net_cost_cents, Some(10000));
    // Four 24.25x30.25 sides plus two backs wider than 24 inches need
    // six grain lanes, three per sheet. Two 4.25-inch-wide kick fronts fit
    // beside the larger panels in the remaining sheet width: still two sheets.
    let hardwood = |r: &ReportSource| {
        r.calculations()
            .unwrap()
            .estimate
            .materials
            .iter()
            .find(|m| m.material_id == "poplar")
            .unwrap()
            .finished_board_feet
    };
    close(
        hardwood(&r) - hardwood(&before),
        4. * 0.25 * 30. * 0.75 / 144.,
    );
    let stock_parts: Vec<_> = r
        .design()
        .parts
        .iter()
        .filter(|p| p.material_id == "finish-stock")
        .collect();
    assert_eq!(
        stock_parts.len(),
        8,
        "four sides, two backs and two base fronts share stock"
    );
    for p in stock_parts {
        let placements = r
            .calculations()
            .unwrap()
            .cuts
            .sheets
            .iter()
            .flat_map(|s| &s.placements)
            .filter(|cut| cut.part_id == p.id)
            .count();
        assert_eq!(
            placements, p.quantity as usize,
            "each physical part enters the shared plan once"
        );
    }
    let old_buying = buying(&before);
    let hardwood_row = |b: &ProcurementSummary| {
        b.rows.iter().find(|row| matches!(&row.basis, SupplyBasis::BulkBoardFeet { material_id, .. } if material_id == "poplar")).unwrap().clone()
    };
    let hw = hardwood_row(&b);
    let old_hw = hardwood_row(&old_buying);
    // Zero blank allowance and zero purchasing reserve: four stiles gain
    // 1/4 x 30 inches, bought at 1-inch rough thickness, $5 per board foot.
    close(hw.required - old_hw.required, 4. * 0.25 * 30. / 144.);
    assert_eq!(hw.net_cost_cents, Some((hw.required * 500.).round() as i64));
    let text = pdf(&r);
    let mut results = vec![text.clone()];
    assert!(
        text.contains(&format!("{:.2} board ft", hw.purchase_coverage)),
        "{text}"
    );
    assert!(text.contains("2 sheets"), "{text}");
    assert!(text.contains("$100.00"), "{text}");
    assert!(
        text.contains("Face frames"),
        "wider stiles remain hardwood: {text}"
    );
    assert_eq!(text.matches("Walnut finish stock").count(), 1);
    for size in SIZES {
        let mut h = shopping(s.project().clone(), size);
        let text = row_text(&mut h, row);
        assert!(text.contains("2 sheets"), "{text}");
        results.push(text);
        let text = row_text(&mut h, &hw);
        assert!(
            text.contains(&format!("{:.2} board ft", hw.purchase_coverage)),
            "{text}"
        );
        purpose(&text, "Face frames");
    }
    for text in results {
        purpose(&text, "Exposed finish panels");
        purpose(&text, "Kick-base coverings");
        purpose(&text, "backs");
    }
}

#[test]
fn purposes_stay_with_compatible_material_and_actual_thickness_groups() {
    let mut p = fixture();
    let mut m = p.material("finish-stock").unwrap().clone();
    m.id = "measured-finish".into();
    m.name = "Walnut finish stock".into();
    m.thickness = n("3/16");
    m.rough_thickness = n("3/16");
    p.materials.push(m);
    let mut offer = p
        .stocks
        .iter()
        .find(|s| s.id == "finish-offer")
        .unwrap()
        .clone();
    offer.id = "measured-offer".into();
    offer.material_id = "measured-finish".into();
    p.stocks.push(offer);
    p.cabinet_mut("b")
        .unwrap()
        .finish_panels
        .as_mut()
        .unwrap()
        .material = Some(PlywoodChoice::MaterialId("measured-finish".into()));
    let (s, _) = enable(p, false);
    let r = s.report_source();
    let b = buying(&r);
    for (id, thickness) in [("finish-stock", "1/4"), ("measured-finish", "3/16")] {
        let row = sheet(&b, id);
        close(row.required, 1.);
        assert!(matches!(row.basis, SupplyBasis::Sheet { thickness: t, .. } if t == n(thickness)));
    }
    let pdf = pdf(&r);
    assert!(
        pdf.contains("1/4 in actual thickness") && pdf.contains("3/16 in actual thickness"),
        "{pdf}"
    );
    let mut results = vec![];
    for size in SIZES {
        let mut h = shopping(s.project().clone(), size);
        for (id, thickness) in [("finish-stock", "1/4"), ("measured-finish", "3/16")] {
            let text = row_text(&mut h, sheet(&b, id));
            assert!(text.contains(&format!("{thickness} in thick")), "{text}");
            assert!(text.contains("1 sheet"), "{text}");
            assert!(!text.contains("Cabinet backs"));
            results.push(text);
        }
        let other = sheet(&b, "ply14");
        let text = row_text(&mut h, other);
        assert!(
            !text.to_lowercase().contains("exposed finish panels"),
            "finish purpose leaked into unrelated back stock: {text}"
        );
    }
    assert_eq!(
        pdf.matches("Exposed finish panels").count(),
        2,
        "each compatible group needs its own finish purpose: {pdf}"
    );
    for text in results {
        purpose(&text, "Exposed finish panels");
    }
}

#[test]
fn positive_zero_and_unknown_prices_preserve_explicit_finish_quantities_and_currency() {
    let mut results = vec![];
    for price in [Some(5000), Some(0), None] {
        let mut p = fixture();
        p.currency = "CAD".into();
        p.stocks
            .iter_mut()
            .find(|s| s.id == "finish-offer")
            .unwrap()
            .price_cents = price;
        let (s, _) = enable(p, false);
        let r = s.report_source();
        let b = buying(&r);
        let row = sheet(&b, "finish-stock");
        close(row.required, 2.);
        close(row.purchase_coverage, 2.);
        assert_eq!(row.net_cost_cents, price.map(|c| 2 * c));
        let problems = r.finish_material_problems("a").unwrap();
        if price.is_none() {
            assert_eq!(
                problems,
                vec![PlywoodBuyingProblem::PriceNeeded {
                    stock_id: "finish-offer".into()
                }]
            );
        } else {
            assert!(problems.is_empty());
        }
        let pdf = pdf(&r);
        assert!(pdf.contains("2 sheets"), "{pdf}");
        if let Some(c) = price {
            assert!(
                pdf.contains(&sawdraft::money::format("CAD", 2 * c)),
                "{pdf}"
            );
        } else {
            assert!(pdf.contains("Price needed"), "{pdf}");
        }
        for size in SIZES {
            let mut h = shopping(s.project().clone(), size);
            let text = row_text(&mut h, row);
            assert!(text.contains("2 sheets"), "{text}");
            if let Some(c) = price {
                assert!(
                    text.contains(&sawdraft::money::format("CAD", 2 * c)),
                    "{text}"
                );
            } else {
                assert!(text.contains("Add price"), "{text}");
            }
            results.push(text);
        }
        results.push(pdf);
    }
    for text in results {
        purpose(&text, "Exposed finish panels");
    }
}

#[test]
fn missing_variant_and_offer_remain_distinct_while_valid_finish_exception_stays_buyable() {
    let mut results = vec![];
    for missing_variant in [false, true] {
        let mut p = fixture();
        // A valid cabinet override must remain useful while project finish setup is incomplete.
        p.cabinet_mut("b")
            .unwrap()
            .finish_panels
            .as_mut()
            .unwrap()
            .material = Some(PlywoodChoice::MaterialId("finish-stock".into()));
        let expected = if missing_variant {
            p.plywood_families.push(PlywoodFamily {
                id: "unresolved".into(),
                name: "Unresolved finish family".into(),
                variants: vec![],
                appearance: None,
            });
            p.finish_panels.as_mut().unwrap().material =
                PlywoodChoice::FamilyId("unresolved".into());
            PlywoodBuyingProblem::MissingVariant {
                family_id: "unresolved".into(),
                role: MaterialRole::Finish,
                nominal_thickness: Some(n("1/4")),
            }
        } else {
            let mut m = p.material("finish-stock").unwrap().clone();
            m.id = "no-offer".into();
            m.name = "Unpriced uncovered offer requirement".into();
            p.materials.push(m);
            p.finish_panels.as_mut().unwrap().material =
                PlywoodChoice::MaterialId("no-offer".into());
            PlywoodBuyingProblem::MissingSheetOffer {
                material_id: "no-offer".into(),
                thickness: n("1/4"),
            }
        };
        let (s, _) = enable(p, false);
        let r = s.report_source();
        assert_eq!(r.finish_material_problems("a").unwrap(), vec![expected]);
        assert!(r.finish_material_problems("b").unwrap().is_empty());
        assert_eq!(
            panels(&r)
                .iter()
                .filter(|p| p.cabinet_id == "a")
                .map(|p| p.quantity)
                .sum::<u32>(),
            2,
            "unresolved finish demand must remain explicit"
        );
        let b = buying(&r);
        let valid = sheet(&b, "finish-stock");
        close(valid.required, 1.);
        assert_eq!(valid.net_cost_cents, Some(5000));
        assert!(
            !b.issues.is_empty(),
            "incomplete setup must retain buying checks"
        );
        for size in SIZES {
            let mut h = shopping(s.project().clone(), size);
            let text = row_text(&mut h, valid);
            assert!(
                text.contains("1 sheet") && text.contains("$50.00"),
                "unaffected stock stays useful: {text}"
            );
            results.push(text);
        }
        let text = pdf(&r);
        assert!(
            text.contains("1 sheet") && text.contains("$50.00"),
            "{text}"
        );
        results.push(text);
    }
    for text in results {
        purpose(&text, "Exposed finish panels");
    }
}
