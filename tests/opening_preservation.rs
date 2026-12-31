#![cfg(feature = "gui")]
//! #114: ordinary owned opening is observation, including in-memory migration.
#[path = "support/close_project.rs"]
mod support;

use eframe::egui;
use sawdraft::{
    application::Session, defaults, measure::Length, model::*, persistence, ui::DesktopApp,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};
use support::*;

fn rich_project() -> Project {
    let mut p = defaults::legacy_project();
    let mut run = Run::new("Measured wall", RunKind::Wall);
    run.length = Length::whole(120);
    for (id, offset) in [("base", 12), ("inherited", 60)] {
        let mut c = Cabinet::preset(CabinetKind::Base, id);
        c.id = id.into();
        // Independent expectation: 30 + 1/16 = 481/16 inches.
        c.width = Length::inch(481, 16);
        c.height = Length::whole(35);
        c.offset = Length::whole(offset);
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    let mut measured = p.material("ply34").unwrap().clone();
    measured.id = "measured-sheet".into();
    measured.thickness = Length::inch(23, 32);
    p.materials.push(measured);
    for (id, material, nominal) in [
        ("measured-family", "measured-sheet", Length::inch(3, 4)),
        ("override-family", "ply34", Length::inch(3, 4)),
        ("finish-family", "ply14", Length::inch(1, 4)),
    ] {
        let mut variants = vec![PlywoodVariant {
            nominal_thickness: nominal,
            material_id: material.into(),
        }];
        if id != "finish-family" {
            // General choices also supply back/panel/drawer requirements. Keep
            // those stock assignments explicit so the recorded side is ready.
            for (nominal_thickness, material_id) in [
                (Length::inch(1, 4), "ply14"),
                (Length::inch(1, 2), "mdf12"),
                (Length::inch(5, 8), "drawer58"),
            ] {
                variants.push(PlywoodVariant {
                    nominal_thickness,
                    material_id: material_id.into(),
                });
            }
        }
        p.plywood_families.push(PlywoodFamily {
            id: id.into(),
            name: id.into(),
            variants,
            appearance: None,
        });
    }
    p.plywood_defaults = Some(PlywoodDefaults {
        general: Some("measured-family".into()),
        ..Default::default()
    });
    p.finish_panels = Some(FinishPanelSettings {
        enabled: true,
        material: PlywoodChoice::FamilyId("finish-family".into()),
        trim_allowance: Length::inch(1, 8),
    });
    let mut profile = p.profiles[0].clone();
    profile.revision = 37;
    let c = p.cabinet_mut("base").unwrap();
    c.profile_override = Some(profile);
    c.plywood_general_id = Some("override-family".into());
    c.finish_panels = Some(CabinetFinishPanels {
        faces: FinishPanelFaces {
            left: FinishFaceMode::LeaveUncovered,
            right: FinishFaceMode::Cover,
            ..Default::default()
        },
        material: Some(PlywoodChoice::MaterialId("ply14".into())),
        ..Default::default()
    });
    let mut session = Session::new(p);
    let side = session
        .design()
        .parts
        .iter()
        .find(|p| p.cabinet_id == "base" && p.role == "case-side" && p.ready)
        .unwrap_or_else(|| {
            panic!(
                "fixture must have a ready side: {:?}",
                session.design().issues
            )
        })
        .id
        .clone();
    session.record_part_quantities(&side, 1, 1).unwrap();
    session.project().clone()
}

fn protected_files(path: &Path, project: &Project) -> Vec<(PathBuf, Vec<u8>)> {
    let mut paths = vec![path.to_owned()];
    for i in 1..=5 {
        let backup = path.with_file_name(format!(
            "{}.bak{i}",
            path.file_name().unwrap().to_str().unwrap()
        ));
        let mut older = project.clone();
        older.name = format!("Distinct backup {i}");
        std::fs::write(&backup, serde_json::to_vec(&older).unwrap()).unwrap();
        paths.push(backup);
    }
    let recovery = persistence::recovery_path(path);
    let mut differing = project.clone();
    differing.name = "Different recovery, same revision".into();
    std::fs::write(&recovery, serde_json::to_vec(&differing).unwrap()).unwrap();
    paths.push(recovery);
    paths
        .into_iter()
        .map(|p| {
            let bytes = std::fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect()
}

fn unchanged(files: &[(PathBuf, Vec<u8>)]) {
    for (path, bytes) in files {
        assert_eq!(
            &std::fs::read(path).unwrap(),
            bytes,
            "changed {}",
            path.display()
        );
    }
}

fn browsing(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    files: &[(PathBuf, Vec<u8>)],
) -> Arc<AtomicU64> {
    let clock = Arc::new(AtomicU64::new(0));
    let reads = clock.clone();
    let writes = Arc::new(AtomicUsize::new(0));
    let observed = writes.clone();
    let editor = app.editor_mut().unwrap();
    editor.set_autosave_clock(Box::new(move || {
        Duration::from_secs(reads.load(Ordering::SeqCst))
    }));
    editor.set_autosave_writer(Box::new(move |project, path| {
        observed.fetch_add(1, Ordering::SeqCst);
        persistence::save_project(project, path)
    }));
    for (i, destination) in ["Plans", "Shopping", "Design"].iter().enumerate() {
        click(ctx, app, &format!("destination.{destination}"));
        clock.store(i as u64 + 1, Ordering::SeqCst);
        let text = settle(ctx, app);
        assert!(text.lines().any(|line| line.trim() == "Saved"), "{text}");
        assert!(!app.widget_rects.contains_key("recovery.restore"));
        assert!(!app.editor().unwrap().session.dirty);
        assert_eq!(
            writes.load(Ordering::SeqCst),
            0,
            "viewing scheduled a write"
        );
        unchanged(files);
    }
    clock
}

#[test]
fn direct_open_browse_and_accepted_edit_preserve_exact_facts_and_filename() {
    if isolated("direct_open_browse_and_accepted_edit_preserve_exact_facts_and_filename") {
        return;
    }
    let expected = rich_project();
    for extension in ["cabinet", "cabinet.json", "json"] {
        let dir = Scratch::new();
        let path = dir.file(&format!("Exact house.{extension}"));
        // Deliberately noncanonical bytes make an opening-only serialization visible.
        std::fs::write(
            &path,
            format!("{}\n\n", serde_json::to_string_pretty(&expected).unwrap()),
        )
        .unwrap();
        let files = protected_files(&path, &expected);
        let ctx = egui::Context::default();
        let mut app = DesktopApp::with_startup_path(Some(path.clone()));
        assert_eq!(app.editor().unwrap().session.project(), &expected);
        let session = &app.editor().unwrap().session;
        assert_eq!(session.path.as_ref(), Some(&path));
        let base = session.project().cabinet("base").unwrap().2;
        assert_eq!(base.width, Length::inch(481, 16));
        assert_eq!(base.profile_override.as_ref().unwrap().revision, 37);
        let progress = session.project().progress.values().collect::<Vec<_>>();
        assert_eq!(progress.len(), 1);
        assert_eq!(progress[0].cut_quantity, Some(1));
        assert_eq!(progress[0].assembled_quantity, Some(1));
        assert_eq!(progress[0].original.as_ref().unwrap().role, "case-side");
        for (id, material, thickness) in [
            ("base", "ply34", Length::inch(3, 4)),
            ("inherited", "measured-sheet", Length::inch(23, 32)),
        ] {
            let side = session
                .design()
                .parts
                .iter()
                .find(|p| p.cabinet_id == id && p.role == "case-side")
                .unwrap();
            assert_eq!((&*side.material_id, side.thickness), (material, thickness));
        }
        let clock = browsing(&ctx, &mut app, &files);
        // The same accepted-state seam must still autosave an actual edit.
        let session = &mut app.editor_mut().unwrap().session;
        let mut renamed = session.project().clone();
        renamed.name = "Accepted rename".into();
        session.apply(session.preview_project(renamed)).unwrap();
        clock.store(4, Ordering::SeqCst);
        until(&ctx, &mut app, "accepted edit must autosave", |a, _| {
            !a.editor().unwrap().session.dirty
        });
        let mut saved = app.editor().unwrap().session.project().clone();
        assert_eq!(saved.name, "Accepted rename");
        assert_eq!(app.editor().unwrap().session.path.as_ref(), Some(&path));
        assert_eq!(
            persistence::load_project(&path).unwrap(),
            saved,
            "accepted edit must reach the original file before Close"
        );
        let mut unrelated = expected.clone();
        unrelated.name = saved.name.clone();
        unrelated.revision = saved.revision;
        assert_eq!(saved, unrelated, "rename changed unrelated facts");
        let session = &mut app.editor_mut().unwrap().session;
        assert!(session.undo());
        assert_eq!(session.project().progress, expected.progress);
        assert!(session.redo());
        assert_eq!(session.project().progress, expected.progress);
        // Undo and Redo are accepted design operations, each advancing revision.
        saved.revision += 2;
        assert_eq!(session.project(), &saved);
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &path);
        let reopened = Session::open_owned(&path).unwrap();
        assert_eq!(reopened.path.as_ref(), Some(&path));
        assert_eq!(reopened.project(), &saved);
        assert_eq!(std::fs::read(&files[6].0).unwrap(), files[6].1);
    }
}

#[test]
fn direct_legacy_open_migrates_only_in_memory_at_idle_ticks() {
    if isolated("direct_legacy_open_migrates_only_in_memory_at_idle_ticks") {
        return;
    }
    for extension in ["cabinet", "cabinet.json", "json"] {
        let dir = Scratch::new();
        let path = dir.file(&format!("Legacy house.{extension}"));
        let mut legacy: serde_json::Value =
            serde_json::from_str(include_str!("../examples/house.cabinet.json")).unwrap();
        assert_eq!(legacy["format_version"], 1);
        legacy["rooms"][0]["runs"][0]["cabinets"][0]["width"] = "30 1/16 in".into();
        std::fs::write(&path, serde_json::to_vec_pretty(&legacy).unwrap()).unwrap();
        let files = protected_files(&path, &rich_project());
        let ctx = egui::Context::default();
        let mut app = DesktopApp::with_startup_path(Some(path.clone()));
        let project = app.editor().unwrap().session.project();
        assert_eq!(
            project.rooms[0].runs[0].cabinets[0].width,
            Length::inch(481, 16)
        );
        assert!(project.format_version > 1);
        let accepted = project.clone();
        browsing(&ctx, &mut app, &files);
        assert_eq!(app.editor().unwrap().session.project(), &accepted);
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &path);
        unchanged(&files);
    }
}
