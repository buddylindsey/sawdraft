use super::*;

#[test]
fn repeat_audit_wall_and_island_dropdown_creation_stays_reusable_as_lists_grow() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let original = a.session.project().rooms[0].runs[0].clone();
        for count in 2..=10 {
            click(&ctx, &mut a, size, "design.run");
            click(
                &ctx,
                &mut a,
                size,
                if count % 2 == 0 {
                    "space.add_run"
                } else {
                    "space.add_island"
                },
            );
            let text = settle(&ctx, &mut a, size);
            assert_eq!(a.session.project().rooms[0].runs.len(), count, "{text}");
            assert_eq!(a.run_id, a.session.project().rooms[0].runs[count - 1].id);
            assert_eq!(a.session.project().rooms[0].runs[0], original);
        }
    }
}

#[test]
fn repeat_audit_cabinet_duplicate_delete_undo_redo_and_layout_changes() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let id = add_drawers(&ctx, &mut a, size);
        let original = a.session.project().cabinet(&id).unwrap().2.clone();
        for _ in 0..3 {
            click(&ctx, &mut a, size, &format!("drawing.{id}"));
            click(&ctx, &mut a, size, "cabinet.duplicate");
            assert_eq!(a.session.project().rooms[0].runs[0].cabinets.len(), 2);
            let duplicate = a.cabinet_id.clone().unwrap();
            assert_ne!(duplicate, id);
            click(&ctx, &mut a, size, "cabinet.delete");
            assert!(a.session.project().cabinet(&duplicate).is_none());
            click(&ctx, &mut a, size, "undo");
            assert!(a.session.project().cabinet(&duplicate).is_some());
            click(&ctx, &mut a, size, "redo");
            assert!(a.session.project().cabinet(&duplicate).is_none());
            assert_eq!(a.session.project().cabinet(&id).unwrap().2, &original);
        }
        click(&ctx, &mut a, size, &format!("drawing.{id}"));
        for _ in 0..3 {
            for (index, count, first) in [
                (3, 2, FrontKind::Drawer),
                (4, 1, FrontKind::Drawer),
                (1, 2, FrontKind::Drawer),
                (2, 1, FrontKind::DoorPair),
                (0, 3, FrontKind::Drawer),
            ] {
                click(&ctx, &mut a, size, "cabinet.fronts");
                click(&ctx, &mut a, size, &format!("cabinet.fronts.{index}"));
                let c = a.session.project().cabinet(&id).unwrap().2;
                assert_eq!(c.sections[0].fronts.len(), count);
                assert_eq!(c.sections[0].fronts[0].kind, first);
                assert_eq!(
                    (c.width, c.height, c.depth, c.offset),
                    (
                        original.width,
                        original.height,
                        original.depth,
                        original.offset
                    )
                );
            }
        }
    }
}

#[test]
fn repeat_audit_appliance_duplicate_delete_and_reselection() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.1");
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        click(&ctx, &mut a, size, "insert.add");
        let original = a.session.project().rooms[0].runs[0].appliance_openings[0].clone();
        for _ in 0..3 {
            click(&ctx, &mut a, size, &format!("drawing.{}", original.id));
            click(&ctx, &mut a, size, "layout.opening.duplicate");
            assert_eq!(
                a.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .len(),
                2
            );
            let id = a.selected.clone();
            assert_ne!(id, original.id);
            click(&ctx, &mut a, size, "layout.opening.delete");
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings,
                vec![original.clone()]
            );
            click(&ctx, &mut a, size, "undo");
            assert_eq!(
                a.session.project().rooms[0].runs[0]
                    .appliance_openings
                    .len(),
                2
            );
            click(&ctx, &mut a, size, "redo");
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings,
                vec![original.clone()]
            );
        }
    }
}

#[test]
fn repeat_audit_opening_add_remove_and_type_switching() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        for _ in 0..3 {
            for (key, kind) in [
                ("window", ObstacleKind::Window),
                ("door", ObstacleKind::Door),
                ("pass_through", ObstacleKind::PassThrough),
            ] {
                click(&ctx, &mut a, size, "opening.menu");
                click(&ctx, &mut a, size, &format!("opening.add.{key}"));
                edit(&ctx, &mut a, size, "wall.width", "24");
                edit(&ctx, &mut a, size, "wall.offset", "12");
                click(&ctx, &mut a, size, "wall.add");
                assert_eq!(a.session.project().rooms[0].obstacles.len(), 1);
                let o = a.session.project().rooms[0].obstacles[0].clone();
                assert_eq!(o.kind, kind);
                assert_eq!(o.wall_face.as_ref().unwrap().run_id, "wall");
                click(&ctx, &mut a, size, "wall.delete");
                assert!(a.session.project().rooms[0].obstacles.is_empty());
                click(&ctx, &mut a, size, "undo");
                assert_eq!(a.session.project().rooms[0].obstacles, vec![o]);
                click(&ctx, &mut a, size, "redo");
                assert!(a.session.project().rooms[0].obstacles.is_empty());
            }
        }
    }
}

#[test]
fn repeat_audit_sink_add_remove_recenters_without_copying_partitions() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.choice.Sink");
        edit(&ctx, &mut a, size, "insert.width", "60");
        edit(&ctx, &mut a, size, "insert.sinks.0.width", "18");
        click(&ctx, &mut a, size, "insert.add");
        let id = a.cabinet_id.clone().unwrap();
        let first = a.session.project().cabinet(&id).unwrap().2.sinks[0]
            .id
            .clone();
        for _ in 0..3 {
            click(&ctx, &mut a, size, "cabinet.sink.add");
            click(&ctx, &mut a, size, "cabinet.sink.add");
            let c = a.session.project().cabinet(&id).unwrap().2;
            assert_eq!(
                c.sinks.iter().map(|s| s.center_x).collect::<Vec<_>>(),
                [l("10"), l("30"), l("50")]
            );
            assert_eq!(c.sections.len(), 1);
            click(&ctx, &mut a, size, "cabinet.sink.2.remove");
            click(&ctx, &mut a, size, "cabinet.sink.1.remove");
            let c = a.session.project().cabinet(&id).unwrap().2;
            assert_eq!(c.sinks.len(), 1);
            assert_eq!(c.sinks[0].id, first);
            assert_eq!(c.sinks[0].center_x, l("30"));
        }
    }
}

#[test]
fn repeat_audit_catalog_add_rename_close_reopen_remove_and_cancel() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let original = a.session.project().hardware.clone();
        for cycle in 0..3 {
            click(&ctx, &mut a, size, "file.menu");
            click(&ctx, &mut a, size, "settings.project");
            click(&ctx, &mut a, size, "setup.tab.0");
            click(&ctx, &mut a, size, "setup.tab.1");
            if !a.widget_rects.contains_key("hardware.add_pin") {
                click(&ctx, &mut a, size, "project.hardware");
            }
            click(&ctx, &mut a, size, "hardware.add_pin");
            let id = a.session.project().hardware.last().unwrap().id.clone();
            let key = format!("catalog.hardware.{id}.name");
            edit(&ctx, &mut a, size, &key, &format!("Repeat support {cycle}"));
            click(&ctx, &mut a, size, "setup.close");
            click(&ctx, &mut a, size, "file.menu");
            click(&ctx, &mut a, size, "settings.project");
            click(&ctx, &mut a, size, "setup.tab.1");
            assert_eq!(
                a.session.project().hardware_item(&id).unwrap().name,
                format!("Repeat support {cycle}")
            );
            click(&ctx, &mut a, size, &format!("catalog.hardware.{id}.remove"));
            click(&ctx, &mut a, size, "preview.cancel");
            assert!(a.session.project().hardware_item(&id).is_some());
            click(&ctx, &mut a, size, "file.menu");
            click(&ctx, &mut a, size, "settings.project");
            click(&ctx, &mut a, size, "setup.tab.1");
            click(&ctx, &mut a, size, &format!("catalog.hardware.{id}.remove"));
            click(&ctx, &mut a, size, "preview.apply");
            assert_eq!(a.session.project().hardware, original);
            if a.widget_rects.contains_key("setup.close") {
                click(&ctx, &mut a, size, "setup.close");
            }
        }
    }
}

#[test]
fn repeat_audit_navigation_preview_details_and_settings_never_mutate_source() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        let before = a.session.project().clone();
        for _ in 0..3 {
            click(&ctx, &mut a, size, "drawing.preview");
            assert!(!a.widget_rects.contains_key("cabinet.width"));
            click(&ctx, &mut a, size, "drawing.preview");
            click(&ctx, &mut a, size, "cabinet.inspect");
            assert!(a.widget_rects.contains_key("detail.back"));
            for view in ["Back", "Left", "Right", "Top", "Bottom", "Section", "Front"] {
                click(&ctx, &mut a, size, &format!("view.{view}"));
            }
            click(&ctx, &mut a, size, "detail.back");
            for tab in ["Plans", "Shopping", "Design"] {
                click(&ctx, &mut a, size, &format!("destination.{tab}"));
            }
            click(&ctx, &mut a, size, "file.menu");
            click(&ctx, &mut a, size, "settings.project");
            click(&ctx, &mut a, size, "setup.tab.0");
            for tab in [0, 1, 2, 3, 0] {
                click(&ctx, &mut a, size, &format!("setup.tab.{tab}"));
            }
            click(&ctx, &mut a, size, "setup.close");
            assert_eq!(a.session.project(), &before);
        }
    }
}

#[test]
fn repeat_audit_custom_shelf_adds_create_distinct_usable_positions() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        click(&ctx, &mut a, size, "cabinet.arrangement");
        for count in 2..=4 {
            click(&ctx, &mut a, size, "section.0.shelf");
            let c = a.session.project().cabinet("upper").unwrap().2;
            assert_eq!(c.sections[0].shelves.len(), count);
            let mut elevations = c.sections[0]
                .shelves
                .iter()
                .map(|s| s.elevation)
                .collect::<Vec<_>>();
            elevations.sort();
            assert!(
                elevations.windows(2).all(|w| w[1] - w[0] >= l("3/4")),
                "Shelves must not occupy the same physical space: {elevations:?}"
            );
        }
    }
}

#[test]
fn repeat_audit_crown_styles_and_none_restore_the_same_upper_envelope() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        let before = a.session.project().cabinet("upper").unwrap().2.clone();
        for _ in 0..3 {
            for style in [
                CrownStyle::SquareStepped,
                CrownStyle::AngledShaker,
                CrownStyle::SoftCove,
            ] {
                click(&ctx, &mut a, size, "crown.style");
                click(&ctx, &mut a, size, &format!("crown.style.{style:?}"));
                let c = a.session.project().cabinet("upper").unwrap().2;
                assert_eq!(c.crown.as_ref().unwrap().style, style);
                assert_eq!(
                    c.mount_height + c.height + c.crown.as_ref().unwrap().height,
                    l("108")
                );
                click(&ctx, &mut a, size, "crown.style");
                click(&ctx, &mut a, size, "crown.style.none");
                let c = a.session.project().cabinet("upper").unwrap().2;
                assert!(c.crown.is_none());
                assert_eq!(
                    (c.mount_height, c.height),
                    (before.mount_height, before.height)
                );
            }
        }
    }
}

#[test]
fn repeat_audit_stock_add_name_remove_reopens_the_same_workflow() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let before = a.session.project().stocks.clone();
        for cycle in 0..3 {
            click(&ctx, &mut a, size, "file.menu");
            click(&ctx, &mut a, size, "settings.project");
            click(&ctx, &mut a, size, "setup.tab.0");
            click(&ctx, &mut a, size, "setup.tab.3");
            if !a.widget_rects.contains_key("stock.add") {
                click(&ctx, &mut a, size, "project.stocks");
            }
            click(&ctx, &mut a, size, "stock.add");
            let id = a.session.project().stocks.last().unwrap().id.clone();
            edit(
                &ctx,
                &mut a,
                size,
                &format!("catalog.stock.{id}.name"),
                &format!("Offer {cycle}"),
            );
            click(&ctx, &mut a, size, &format!("catalog.stock.{id}.remove"));
            click(&ctx, &mut a, size, "preview.apply");
            assert_eq!(a.session.project().stocks, before);
        }
    }
}

#[test]
fn repeat_audit_appliance_service_and_panel_controls_do_not_become_one_shot() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        click(&ctx, &mut a, size, "design.add");
        click(&ctx, &mut a, size, "insert.category.1");
        click(&ctx, &mut a, size, "insert.choice.Dishwasher");
        edit(&ctx, &mut a, size, "insert.offset", "12");
        click(&ctx, &mut a, size, "insert.add");
        click(&ctx, &mut a, size, "opening.advanced");
        click(&ctx, &mut a, size, "opening.extras");
        for _ in 0..3 {
            for side in [Alignment::Left, Alignment::Right] {
                click(&ctx, &mut a, size, &format!("opening.panel.add.{side:?}"));
            }
            assert_eq!(
                a.session.project().rooms[0].runs[0].appliance_openings[0]
                    .enclosure_panels
                    .len(),
                2
            );
            let panels = a.session.project().rooms[0].runs[0].appliance_openings[0]
                .enclosure_panels
                .clone();
            for panel in panels {
                click(
                    &ctx,
                    &mut a,
                    size,
                    &format!("opening.panel.{}.remove", panel.id),
                );
            }
            for kind in ["Service", "Door swing"] {
                for _ in 0..3 {
                    click(&ctx, &mut a, size, &format!("opening.zone.{kind}.add"));
                }
                let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
                assert_eq!(
                    if kind == "Service" {
                        o.service_zones.len()
                    } else {
                        o.door_swing_zones.len()
                    },
                    3
                );
                for _ in 0..3 {
                    click(&ctx, &mut a, size, &format!("opening.zone.{kind}.0.remove"));
                }
            }
            let o = &a.session.project().rooms[0].runs[0].appliance_openings[0];
            assert!(
                o.service_zones.is_empty()
                    && o.door_swing_zones.is_empty()
                    && o.enclosure_panels.is_empty()
            );
        }
    }
}

#[test]
fn repeat_audit_bookcase_height_shelf_spacing_and_removal_are_reusable() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = app();
        let base = add_drawers(&ctx, &mut a, size);
        for _ in 0..3 {
            click(&ctx, &mut a, size, &format!("drawing.{base}"));
            if !a.widget_rects.contains_key("bookcase.add_above") {
                click(&ctx, &mut a, size, "cabinet.add_above");
            }
            click(&ctx, &mut a, size, "bookcase.add_above");
            let id = a.session.project().rooms[0].runs[0]
                .cabinets
                .iter()
                .find(|c| c.bookcase.is_some())
                .unwrap()
                .id
                .clone();
            assert_eq!(
                sawdraft::bookcase::group(a.session.project(), &id)
                    .unwrap()
                    .3
                    .height,
                l("72")
            );
            for height in ["48", "60", "54"] {
                click(&ctx, &mut a, size, "bookcase.height.custom");
                edit(&ctx, &mut a, size, "bookcase.height", height);
                assert_eq!(
                    sawdraft::bookcase::group(a.session.project(), &id)
                        .unwrap()
                        .3
                        .height,
                    l(height)
                );
            }
            click(&ctx, &mut a, size, "bookcase.height.fill");
            assert_eq!(
                sawdraft::bookcase::group(a.session.project(), &id)
                    .unwrap()
                    .3
                    .height,
                l("72")
            );
            for _ in 0..3 {
                click(&ctx, &mut a, size, "bookcase.space_evenly");
            }
            click(&ctx, &mut a, size, "cabinet.delete");
            assert!(
                !a.session.project().rooms[0].runs[0]
                    .cabinets
                    .iter()
                    .any(|c| c.bookcase.is_some())
            );
            assert!(a.session.project().cabinet(&base).is_some());
        }
    }
}

#[test]
fn repeat_audit_full_shelf_layout_gives_local_error_and_can_retry_after_removal() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        let mut p = a.session.project().clone();
        let c = p.cabinet_mut("upper").unwrap();
        c.height = l("4 1/2");
        c.mount_height = l("54");
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        c.sections[0].shelves.clear();
        for (id, z) in [("a", "3/4"), ("b", "1 1/2"), ("c", "2 1/4"), ("d", "3")] {
            c.sections[0].shelves.push(Shelf {
                id: id.into(),
                kind: ShelfKind::Fixed,
                elevation: l(z),
                depth: l("10"),
            });
        }
        a.session = sawdraft::application::Session::new(p.clone());
        settle(&ctx, &mut a, size);
        click(&ctx, &mut a, size, "drawing.upper");
        click(&ctx, &mut a, size, "cabinet.arrangement");
        for _ in 0..3 {
            click(&ctx, &mut a, size, "section.0.shelf");
            let text = settle(&ctx, &mut a, size);
            assert!(text.contains("No room for another shelf"), "{text}");
            assert_eq!(*a.session.project(), p);
        }
        click(&ctx, &mut a, size, "shelf.b.remove");
        click(&ctx, &mut a, size, "section.0.shelf");
        let c = a.session.project().cabinet("upper").unwrap().2;
        assert_eq!(c.sections[0].shelves.len(), 4);
        assert_eq!(c.sections[0].shelves.last().unwrap().elevation, l("1 1/2"));
        assert!(!a.widget_rects.contains_key("shelf.add.error"));
    }
}

#[test]
fn repeat_audit_plans_cutting_filters_and_price_edits_survive_returning() {
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let ctx = egui::Context::default();
        let mut a = upper_app();
        settle(&ctx, &mut a, size);
        for cycle in 0..3 {
            click(&ctx, &mut a, size, "destination.Plans");
            click(&ctx, &mut a, size, "workshop.tab.cutting");
            for key in [
                "cutting.tab.maps",
                "cutting.tab.unreleased",
                "cutting.tab.blanks",
            ] {
                click(&ctx, &mut a, size, key);
            }
            click(&ctx, &mut a, size, "cutting.material");
            let material = a
                .widget_rects
                .keys()
                .find(|k| {
                    k.starts_with("cutting.material.")
                        && !matches!(
                            k.as_str(),
                            "cutting.material.all" | "cutting.material.viewport"
                        )
                })
                .unwrap()
                .clone();
            click(&ctx, &mut a, size, &material);
            click(&ctx, &mut a, size, "cutting.material");
            click(&ctx, &mut a, size, "cutting.material.all");
            click(&ctx, &mut a, size, "destination.Shopping");
            if !a
                .widget_rects
                .keys()
                .any(|k| k.starts_with("shopping.review.price."))
            {
                click(&ctx, &mut a, size, "shopping.review");
            }
            let key = a
                .widget_rects
                .keys()
                .find(|k| k.starts_with("shopping.review.price."))
                .unwrap()
                .clone();
            click(&ctx, &mut a, size, &key);
            for _ in 0..30 {
                frame(&ctx, &mut a, size, vec![]);
            }
            let key = a
                .widget_rects
                .iter()
                .find(|(k, r)| {
                    k.starts_with("shopping.price.")
                        && a.widget_rects["shopping.viewport"].contains_rect(**r)
                })
                .unwrap()
                .0
                .clone();
            edit(&ctx, &mut a, size, &key, &format!("{}.25", cycle + 10));
            let price = Some((cycle + 10) * 100 + 25);
            let target = key.strip_prefix("shopping.price.").unwrap();
            let actual = if let Some(id) = target.strip_prefix("stock.") {
                a.session
                    .project()
                    .stocks
                    .iter()
                    .find(|s| s.id == id)
                    .unwrap()
                    .price_cents
            } else if let Some(id) = target.strip_prefix("hardware.") {
                a.session.project().hardware_item(id).unwrap().price_cents
            } else {
                a.session.project().hardwood_purchasing[target.strip_prefix("hardwood.").unwrap()]
                    .price_per_board_foot_cents
            };
            assert_eq!(actual, price);
            let before = a.session.project().clone();
            click(&ctx, &mut a, size, "destination.Design");
            assert_eq!(*a.session.project(), before);
        }
    }
}
