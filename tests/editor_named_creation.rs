#![cfg(feature = "gui")]
#[path = "support/editor_named_creation.rs"]
mod support;
use eframe::egui;
use sawdraft::{
    application::Session, application::transitions::TransitionOutcome, measure::Length,
    model::BuildState, persistence,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::Duration;
use support::*;

#[test]
fn new_from_editor_saves_active_width_before_owned_named_activation() {
    if isolated("new_from_editor_saves_active_width_before_owned_named_activation") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let mut expected = fixture(&source);
    let ctx = egui::Context::default();
    let mut app = open(&ctx, &source);
    app.editor_mut()
        .unwrap()
        .set_autosave_clock(Box::new(|| Duration::ZERO));
    let identity = app.editor().unwrap().session.instance_id();
    type_width(&ctx, &mut app, "42");
    request_new(&ctx, &mut app);
    form(&ctx, &mut app);
    assert_eq!(app.editor().unwrap().session.instance_id(), identity);
    owned(&source);
    let folder = dir.file("Chosen folder");
    std::fs::create_dir(&folder).unwrap();
    let chosen = folder.clone();
    app.set_new_folder_picker(Box::new(move |_| Some(chosen.clone())));
    edit(&ctx, &mut app, "new.name", "Kitchen alternate");
    click(&ctx, &mut app, "new.browse");
    assert!(!folder.join("Kitchen alternate.cabinet.json").exists());
    click(&ctx, &mut app, "new.create");
    activated(&ctx, &mut app, &source, &folder, "Kitchen alternate");
    saved_width(&source, 42);
    assert_ne!(app.editor().unwrap().session.instance_id(), identity);
    let saved = persistence::load_project(&source).unwrap();
    expected.rooms[0].runs[0].cabinets[0].width = Length::whole(42);
    // Revision is deliberately saturated in the existing fixture; compare the entire snapshot.
    assert_eq!(saved, expected);
    assert_eq!(paths().iter().filter(|p| *p == &source).count(), 1);
    // A clean editor must also keep its named binding until the next New succeeds.
    let first = folder.join("Kitchen alternate.cabinet.json");
    let first_bytes = std::fs::read(&first).unwrap();
    let first_identity = app.editor().unwrap().session.instance_id();
    request_new(&ctx, &mut app);
    form(&ctx, &mut app);
    assert_eq!(app.editor().unwrap().session.instance_id(), first_identity);
    fill(&ctx, &mut app, "Second alternate", &folder);
    click(&ctx, &mut app, "new.create");
    activated(&ctx, &mut app, &first, &folder, "Second alternate");
    assert_eq!(std::fs::read(&first).unwrap(), first_bytes);
    saved_width(&source, 42);
}

#[test]
fn new_cancel_validation_and_collisions_preserve_editor_history_and_preferences() {
    if isolated("new_cancel_validation_and_collisions_preserve_editor_history_and_preferences") {
        return;
    }
    for mode in ["cancel", "blank", "existing", "owned"] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        fixture(&source);
        persistence::remember_project_folder(&dir.0).unwrap();
        let prefs = std::fs::read(persistence::app_preferences_path()).unwrap();
        let ctx = egui::Context::default();
        let mut app = open(&ctx, &source);
        let editor = app.editor_mut().unwrap();
        editor.set_autosave_clock(Box::new(|| Duration::ZERO));
        pending::set_width(editor, 42);
        let identity = editor.session.instance_id();
        let accepted = editor.session.project().clone();
        let history = std::fs::read(history()).unwrap();
        let folder = dir.file("Candidate");
        std::fs::create_dir(&folder).unwrap();
        let target = folder.join("Kitchen alternate.cabinet.json");
        let owner = if mode == "owned" {
            Some(Session::create_owned("Other owner", &target).unwrap())
        } else {
            None
        };
        if mode == "existing" {
            std::fs::write(&target, b"existing target must survive\n").unwrap();
        }
        let target_bytes = std::fs::read(&target).ok();
        request_new(&ctx, &mut app);
        form(&ctx, &mut app);
        fill(
            &ctx,
            &mut app,
            if mode == "blank" {
                "   "
            } else {
                "Kitchen alternate"
            },
            &folder,
        );
        let calls = Arc::new(Mutex::new(Vec::new()));
        let seen = calls.clone();
        app.set_new_folder_picker(Box::new(move |initial| {
            seen.lock().unwrap().push(initial.to_path_buf());
            None
        }));
        click(&ctx, &mut app, "new.browse");
        assert_eq!(*calls.lock().unwrap(), vec![folder.clone()]);
        let text = settle(&ctx, &mut app);
        assert!(
            text.contains(folder.to_str().unwrap()),
            "chooser cancel lost folder"
        );
        if mode == "cancel" {
            click(&ctx, &mut app, "new.cancel");
            assert!(!app.widget_rects.contains_key("new.create"));
            assert!(app.editor().unwrap().pending_transition().is_none());
        } else {
            click(&ctx, &mut app, "new.create");
            let text = settle(&ctx, &mut app);
            assert!(
                app.widget_rects.contains_key("new.create"),
                "failure must retain form"
            );
            assert!(text.contains(folder.to_str().unwrap()));
            assert!(
                text.to_lowercase().contains(
                    if mode == "blank" {
                        "name"
                    } else {
                        "Kitchen alternate"
                    }
                    .to_lowercase()
                    .as_str()
                )
            );
            assert!(
                text.contains("Could not create") || text.contains("Enter a project name"),
                "actionable creation failure: {text}"
            );
        }
        let editor = app.editor().unwrap();
        assert_eq!(editor.session.instance_id(), identity);
        assert_eq!(editor.session.project(), &accepted);
        assert!(editor.session.can_undo());
        assert_eq!(editor.session.path.as_ref(), Some(&source));
        owned(&source);
        assert_eq!(std::fs::read(&target).ok(), target_bytes);
        assert_eq!(
            std::fs::read(persistence::app_preferences_path()).unwrap(),
            prefs
        );
        assert_eq!(std::fs::read(self::history()).unwrap(), history);
        if owner.is_some() {
            owned(&target);
        }
        if mode == "cancel" {
            assert!(app.editor_mut().unwrap().session.undo());
            assert_eq!(pending::width(app.editor().unwrap()), Length::whole(36));
            assert!(app.editor_mut().unwrap().session.redo());
            request_new(&ctx, &mut app);
            form(&ctx, &mut app);
            fill(&ctx, &mut app, "Retry", &folder);
        } else {
            edit(&ctx, &mut app, "new.name", "Retry");
        }
        click(&ctx, &mut app, "new.create");
        activated(&ctx, &mut app, &source, &folder, "Retry");
        saved_width(&source, 42);
        assert_eq!(std::fs::read(&target).ok(), target_bytes);
    }
}

#[test]
fn new_waits_for_latest_outgoing_save_and_retries_without_duplicate_transition() {
    if isolated("new_waits_for_latest_outgoing_save_and_retries_without_duplicate_transition") {
        return;
    }
    for fail in [false, true] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        fixture(&source);
        let ctx = egui::Context::default();
        let mut app = open(&ctx, &source);
        let ui = pending::Ui {
            ctx: ctx.clone(),
            size: size(),
        };
        let clock = Arc::new(AtomicU64::new(0));
        let now = clock.clone();
        let editor = app.editor_mut().unwrap();
        editor.set_autosave_clock(Box::new(move || {
            Duration::from_millis(now.load(Ordering::SeqCst))
        }));
        let gate = pending::StorageGate::install(editor);
        let mut renamed = editor.session.project().clone();
        renamed.name = "Held outgoing".into();
        editor
            .session
            .apply(editor.session.preview_project(renamed))
            .unwrap();
        let identity = editor.session.instance_id();
        clock.store(1000, Ordering::SeqCst);
        let held = gate.started(&ui, app.editor_mut().unwrap());
        assert_eq!(held.cabinet("base").unwrap().2.width, Length::whole(36));
        type_width(&ctx, &mut app, "42");
        request_new(&ctx, &mut app);
        let intent = app
            .editor()
            .unwrap()
            .pending_transition()
            .expect("New must retain a shared pending intent");
        let accepted = app.editor().unwrap().session.project().clone();
        assert_eq!(accepted.cabinet("base").unwrap().2.width, Length::whole(42));
        // Either form-before-flush or form-after-flush ordering is allowed.
        let mut submitted = false;
        if app.widget_rects.contains_key("new.create") {
            fill(&ctx, &mut app, "Kitchen alternate", &dir.0);
            click(&ctx, &mut app, "new.create");
            submitted = true;
        }
        for _ in 0..3 {
            if app.widget_rects.contains_key("new.create") {
                click(&ctx, &mut app, "new.create");
            } else {
                request_new(&ctx, &mut app);
            }
            assert_eq!(app.editor().unwrap().session.instance_id(), identity);
            assert_eq!(
                app.editor().unwrap().pending_transition(),
                Some(intent.clone())
            );
            assert_eq!(gate.count(), 1);
            assert!(!dir.file("Kitchen alternate.cabinet.json").exists());
            owned(&source);
        }
        gate.finish(Ok(()));
        assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), accepted);
        assert_eq!(persistence::load_project(&source).unwrap(), held);
        assert_eq!(app.editor().unwrap().session.instance_id(), identity);
        if fail {
            gate.finish(Err("injected outgoing publication failure".into()));
            until(
                &ctx,
                &mut app,
                "New must expose shared save retry",
                |a, text| {
                    text.contains("Couldn't save") && a.widget_rects.contains_key("autosave.retry")
                },
            );
            assert_eq!(app.editor().unwrap().session.project(), &accepted);
            assert!(!dir.file("Kitchen alternate.cabinet.json").exists());
            owned(&source);
            settle(&ctx, &mut app);
            assert_eq!(gate.count(), 2, "no implicit retry loop");
            click(&ctx, &mut app, "autosave.retry");
            assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), accepted);
        }
        gate.finish(Ok(()));
        if !submitted {
            form(&ctx, &mut app);
            fill(&ctx, &mut app, "Kitchen alternate", &dir.0);
            click(&ctx, &mut app, "new.create");
        }
        activated(&ctx, &mut app, &source, &dir.0, "Kitchen alternate");
        assert_eq!(persistence::load_project(&source).unwrap(), accepted);
        assert_eq!(gate.count(), if fail { 3 } else { 2 });
        assert_eq!(
            primary_files(&dir.0),
            vec![dir.file("Kitchen alternate.cabinet.json"), source]
        );
    }
}

#[test]
fn new_uses_shared_invalid_input_and_proposal_resolution() {
    if isolated("new_uses_shared_invalid_input_and_proposal_resolution") {
        return;
    }
    for mode in ["fix", "previous", "cancel", "apply", "reject"] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        fixture(&source);
        let ctx = egui::Context::default();
        let mut app = open(&ctx, &source);
        let editor = app.editor_mut().unwrap();
        editor.set_autosave_clock(Box::new(|| Duration::ZERO));
        let proposal = matches!(mode, "apply" | "reject");
        if proposal {
            let mut candidate = editor.session.project().clone();
            candidate.rooms[0].runs[0].cabinets[0].width = Length::whole(42);
            let preview = editor.session.preview_project(candidate);
            let part =
                editor
                    .session
                    .design()
                    .parts
                    .iter()
                    .find(|p| {
                        p.ready
                            && preview.design().parts.iter().any(|n| {
                                n.id == p.id && (n.width != p.width || n.length != p.length)
                            })
                    })
                    .unwrap()
                    .id
                    .clone();
            editor
                .session
                .mark_progress(&part, BuildState::Cut)
                .unwrap();
            editor.session.save().unwrap();
        }
        let identity = editor.session.instance_id();
        let before = editor.session.project().clone();
        let bytes = std::fs::read(&source).unwrap();
        type_width(&ctx, &mut app, if proposal { "42" } else { "1/" });
        let focus = ctx.memory(|m| m.focused()).unwrap();
        request_new(&ctx, &mut app);
        assert_eq!(
            app.editor().unwrap().transition_outcome(),
            if proposal {
                TransitionOutcome::ReviewRequired
            } else {
                TransitionOutcome::BlockedInput
            }
        );
        assert_eq!(app.editor().unwrap().session.project(), &before);
        assert_eq!(std::fs::read(&source).unwrap(), bytes);
        owned(&source);
        match mode {
            "fix" => {
                click(&ctx, &mut app, "transition.fix_input");
                assert_eq!(ctx.memory(|m| m.focused()), Some(focus));
                type_width(&ctx, &mut app, "42");
                enter(&ctx, &mut app);
            }
            "previous" => {
                click(&ctx, &mut app, "transition.keep_previous");
            }
            "apply" => {
                click(&ctx, &mut app, "preview.apply");
            }
            "cancel" | "reject" => {
                click(
                    &ctx,
                    &mut app,
                    if proposal {
                        "preview.cancel"
                    } else {
                        "transition.cancel"
                    },
                );
                assert!(app.editor().unwrap().pending_transition().is_none());
                assert_eq!(app.editor().unwrap().session.instance_id(), identity);
                assert_eq!(app.editor().unwrap().session.project(), &before);
                type_width(&ctx, &mut app, "36");
                enter(&ctx, &mut app);
                request_new(&ctx, &mut app);
            }
            _ => unreachable!(),
        }
        form(&ctx, &mut app);
        fill(&ctx, &mut app, "Kitchen alternate", &dir.0);
        click(&ctx, &mut app, "new.create");
        activated(&ctx, &mut app, &source, &dir.0, "Kitchen alternate");
        saved_width(
            &source,
            if matches!(mode, "fix" | "apply") {
                42
            } else {
                36
            },
        );
        if mode == "apply" {
            assert!(
                !persistence::load_project(&source)
                    .unwrap()
                    .build_history
                    .is_empty()
            );
        }
    }
}
