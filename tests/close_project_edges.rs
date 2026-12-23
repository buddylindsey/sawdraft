#![cfg(feature = "gui")]
#[path = "support/close_project.rs"]
mod support;
use eframe::egui;
use sawdraft::application::transitions::{TransitionCommand, TransitionOutcome};
use std::time::Duration;
use support::*;

#[test]
fn close_after_failed_copy_settles_original_without_retrying_copy() {
    if isolated("close_after_failed_copy_settles_original_without_retrying_copy") {
        return;
    }
    for fail_original in [false, true] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        let missing = dir.0.join("missing");
        let copy = missing.join("copy.json");
        fixture(&source);
        let ctx = egui::Context::default();
        let mut app = open(&ctx, &source);
        app.editor_mut()
            .unwrap()
            .set_autosave_clock(Box::new(|| Duration::ZERO));
        let gate = pending::StorageGate::install(app.editor_mut().unwrap());
        let destination = copy.clone();
        app.editor_mut()
            .unwrap()
            .set_save_picker(Box::new(move || Some(destination.clone())));
        type_width(&ctx, &mut app, "42");
        click(&ctx, &mut app, "file.menu");
        click(&ctx, &mut app, "save_as");
        assert!(matches!(
            app.editor().unwrap().transition_outcome(),
            TransitionOutcome::Failed(_)
        ));
        assert_eq!(
            app.editor().unwrap().pending_transition().unwrap().command,
            TransitionCommand::SaveAs
        );
        assert_eq!(app.editor().unwrap().session.path.as_ref(), Some(&source));
        // Making the copy destination writable must not authorize its retry.
        std::fs::create_dir(&missing).unwrap();
        close(&ctx, &mut app);
        assert_eq!(
            app.editor().unwrap().pending_transition().unwrap().command,
            TransitionCommand::Leave
        );
        let ui = pending::Ui {
            ctx: ctx.clone(),
            size: size(),
        };
        let snapshot = gate.started(&ui, app.editor_mut().unwrap());
        assert_eq!(
            snapshot.cabinet("base").unwrap().2.width,
            sawdraft::measure::Length::whole(42)
        );
        owned(&source);
        saved_width(&source, 36);
        assert!(!copy.exists());
        if fail_original {
            gate.finish(Err("original unavailable".into()));
            until(&ctx, &mut app, "original failure keeps editor", |a, _| {
                a.widget_rects.contains_key("autosave.retry")
            });
            let intent = app.editor().unwrap().pending_transition();
            close(&ctx, &mut app);
            assert_eq!(app.editor().unwrap().pending_transition(), intent);
            assert_eq!(gate.count(), 1);
            owned(&source);
            saved_width(&source, 36);
            click(&ctx, &mut app, "autosave.retry");
            assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), snapshot);
        }
        gate.finish(Ok(()));
        welcome(&ctx, &mut app, &source);
        saved_width(&source, 42);
        assert!(!copy.exists());
    }
}

#[test]
fn welcome_capability_survives_editor_open_replacement() {
    if isolated("welcome_capability_survives_editor_open_replacement") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let next = dir.file("next.json");
    fixture(&source);
    fixture(&next);
    let ctx = egui::Context::default();
    let mut app = open(&ctx, &source);
    let identity = app.editor().unwrap().session.instance_id();
    let target = next.clone();
    app.editor_mut()
        .unwrap()
        .set_open_picker(Box::new(move || Some(target.clone())));
    click(&ctx, &mut app, "file.menu");
    click(&ctx, &mut app, "open");
    assert_eq!(app.editor().unwrap().session.path.as_ref(), Some(&next));
    assert_ne!(app.editor().unwrap().session.instance_id(), identity);
    assert!(sawdraft::application::Session::open_owned(&source).is_ok());
    owned(&next);
    type_width(&ctx, &mut app, "42");
    close(&ctx, &mut app);
    welcome(&ctx, &mut app, &next);
    saved_width(&next, 42);
    saved_width(&source, 36);
}
