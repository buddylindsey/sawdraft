#![cfg(feature = "gui")]
//! Required injection seam: DesktopApp::editor_mut() -> Option<&mut DesignerApp>.
//! It must expose the active editor, retaining the real shell and its normal show()
//! lifecycle. Existing DesignerApp clock/writer/chooser hooks do all injection.
#[path = "support/close_project.rs"]
mod support;
use eframe::egui;
use sawdraft::{
    application::transitions::TransitionOutcome, measure::Length, model::BuildState, persistence,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use support::{pending, *};

#[test]
fn close_waits_for_latest_save_and_failure_retry_or_rescue() {
    if isolated("close_waits_for_latest_save_and_failure_retry_or_rescue") {
        return;
    }
    for outcome in ["success", "retry", "rescue"] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        let copy = dir.file("rescued.json");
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
        // Hold an actual accepted 36-inch publication, then submit 42 via Close.
        let mut renamed = editor.session.project().clone();
        renamed.name = "Held 36-inch snapshot".into();
        editor
            .session
            .apply(editor.session.preview_project(renamed))
            .unwrap();
        clock.store(1000, Ordering::SeqCst);
        let held = gate.started(&ui, app.editor_mut().unwrap());
        assert_eq!(held.cabinet("base").unwrap().2.width, Length::whole(36));
        let bytes = std::fs::read(&source).unwrap();
        let identity = app.editor().unwrap().session.instance_id();
        type_width(&ctx, &mut app, "42");
        close(&ctx, &mut app);
        let intent = app
            .editor()
            .unwrap()
            .pending_transition()
            .expect("Close must use shared gate");
        let accepted = app.editor().unwrap().session.project().clone();
        assert_eq!(accepted.cabinet("base").unwrap().2.width, Length::whole(42));
        for _ in 0..3 {
            let start = Instant::now();
            close(&ctx, &mut app);
            assert!(
                start.elapsed() < Duration::from_secs(3),
                "UI blocked on held storage"
            );
            let editor = app.editor().expect("held storage must not show Welcome");
            assert_eq!(editor.pending_transition(), Some(intent.clone()));
            assert_eq!(editor.session.instance_id(), identity);
            assert_eq!(
                gate.count(),
                1,
                "repeated Close must not duplicate publications"
            );
            assert_eq!(std::fs::read(&source).unwrap(), bytes);
            owned(&source);
        }
        gate.finish(Ok(()));
        assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), accepted);
        assert_eq!(persistence::load_project(&source).unwrap(), held);
        settle(&ctx, &mut app);
        assert_eq!(
            app.editor().unwrap().session.instance_id(),
            identity,
            "old 36-inch completion cannot close the 42-inch editor"
        );
        owned(&source);
        if outcome == "success" {
            gate.finish(Ok(()));
            welcome(&ctx, &mut app, &source);
            assert_eq!(persistence::load_project(&source).unwrap(), accepted);
            assert_eq!(gate.count(), 2);
        } else {
            gate.finish(Err("injected destination unavailable".into()));
            until(
                &ctx,
                &mut app,
                "failed Close must offer retry and save-copy rescue",
                |a, text| {
                    text.contains("Couldn't save")
                        && a.widget_rects.contains_key("autosave.retry")
                        && a.widget_rects.contains_key("autosave.save_copy")
                },
            );
            for _ in 0..8 {
                frame(&ctx, &mut app, vec![]);
            }
            assert_eq!(gate.count(), 2, "failure must not spin implicit retries");
            assert_eq!(app.editor().unwrap().session.project(), &accepted);
            assert_eq!(app.editor().unwrap().session.instance_id(), identity);
            assert_eq!(persistence::load_project(&source).unwrap(), held);
            owned(&source);
            if outcome == "retry" {
                click(&ctx, &mut app, "autosave.retry");
                assert_eq!(gate.started(&ui, app.editor_mut().unwrap()), accepted);
                assert_eq!(app.editor().unwrap().pending_transition(), Some(intent));
                gate.finish(Ok(()));
                welcome(&ctx, &mut app, &source);
                assert_eq!(persistence::load_project(&source).unwrap(), accepted);
                assert_eq!(gate.count(), 3);
            } else {
                let destination = copy.clone();
                app.editor_mut()
                    .unwrap()
                    .set_save_picker(Box::new(move || Some(destination.clone())));
                click(&ctx, &mut app, "autosave.save_copy");
                until(
                    &ctx,
                    &mut app,
                    "rescue must switch editing to the new copy",
                    |a, _| {
                        a.editor()
                            .is_some_and(|e| e.session.path.as_ref() == Some(&copy))
                    },
                );
                for _ in 0..12 {
                    frame(&ctx, &mut app, vec![]);
                }
                let editor = app
                    .editor()
                    .expect("rescue cancels old Close, not the editor");
                assert_eq!(editor.session.instance_id(), identity);
                assert!(editor.pending_transition().is_none());
                assert!(editor.session.can_undo());
                assert_eq!(editor.session.project(), &accepted);
                assert_eq!(persistence::load_project(&copy).unwrap(), accepted);
                assert_eq!(persistence::load_project(&source).unwrap(), held);
                assert_eq!(gate.count(), 2);
                owned(&copy);
                assert!(sawdraft::application::Session::open_owned(&source).is_ok());
                assert_eq!(paths()[0], copy);
                // The cancelled old intent cannot consume a later real Close.
                type_width(&ctx, &mut app, "44");
                close(&ctx, &mut app);
                let newer = gate.started(&ui, app.editor_mut().unwrap());
                assert_eq!(newer.cabinet("base").unwrap().2.width, Length::whole(44));
                gate.finish(Ok(()));
                welcome(&ctx, &mut app, &copy);
                saved_width(&copy, 44);
                assert_eq!(persistence::load_project(&source).unwrap(), held);
            }
        }
    }
}

#[test]
fn close_resolves_invalid_proposed_and_unnamed_work_without_discard() {
    if isolated("close_resolves_invalid_proposed_and_unnamed_work_without_discard") {
        return;
    }
    for mode in ["fix", "previous", "cancel", "apply", "reject", "untitled"] {
        let dir = Scratch::new();
        let source = dir.file("source.json");
        let named = dir.file("named.json");
        fixture(&source);
        let ctx = egui::Context::default();
        let mut app = open(&ctx, &source);
        let editor = app.editor_mut().unwrap();
        editor.set_autosave_clock(Box::new(|| Duration::ZERO));
        if mode == "untitled" {
            // Inject an ordinary edited demo/untitled editor; no synthetic leave state.
            *editor = pending::fixture();
            editor.enable_recent_projects(history());
        }
        if matches!(mode, "apply" | "reject") {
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
        if mode == "untitled" {
            let calls = Arc::new(AtomicUsize::new(0));
            let count = calls.clone();
            let path = named.clone();
            editor.set_save_picker(Box::new(move || {
                if count.fetch_add(1, Ordering::SeqCst) == 0 {
                    None
                } else {
                    Some(path.clone())
                }
            }));
            type_width(&ctx, &mut app, "42");
            close(&ctx, &mut app);
            until(
                &ctx,
                &mut app,
                "Close must ask for an untitled filename",
                |_, _| calls.load(Ordering::SeqCst) == 1,
            );
            settle(&ctx, &mut app);
            let editor = app
                .editor()
                .expect("cancelled naming keeps untitled work open");
            assert_eq!(editor.session.instance_id(), identity);
            assert!(editor.session.path.is_none());
            assert_eq!(
                editor.session.project().cabinet("base").unwrap().2.width,
                Length::whole(42)
            );
            assert!(editor.session.can_undo());
            assert!(editor.pending_transition().is_none());
            assert!(!named.exists());
            assert_eq!(primary_files(&dir.0), vec![source.clone()]);
            assert!(!persistence::unsaved_project_path().exists());
            close(&ctx, &mut app);
            welcome(&ctx, &mut app, &named);
            assert_eq!(calls.load(Ordering::SeqCst), 2);
            saved_width(&named, 42);
            assert_eq!(primary_files(&dir.0), vec![named.clone(), source.clone()]);
            assert_eq!(std::fs::read(&source).unwrap(), bytes);
            assert_eq!(paths()[0], named);
            continue;
        }
        let proposal = matches!(mode, "apply" | "reject");
        type_width(&ctx, &mut app, if proposal { "42" } else { "1/" });
        let focus = ctx.memory(|m| m.focused()).unwrap();
        close(&ctx, &mut app);
        let editor = app
            .editor()
            .expect("unresolved input must keep editor open");
        assert_eq!(editor.session.project(), &before);
        assert_eq!(editor.session.instance_id(), identity);
        assert_eq!(std::fs::read(&source).unwrap(), bytes);
        owned(&source);
        assert_eq!(
            editor.transition_outcome(),
            if proposal {
                TransitionOutcome::ReviewRequired
            } else {
                TransitionOutcome::BlockedInput
            }
        );
        match mode {
            "fix" => {
                click(&ctx, &mut app, "transition.fix_input");
                assert_eq!(ctx.memory(|m| m.focused()), Some(focus));
                type_width(&ctx, &mut app, "42");
                enter(&ctx, &mut app);
            }
            "previous" => click(&ctx, &mut app, "transition.keep_previous"),
            "apply" => click(&ctx, &mut app, "preview.apply"),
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
                assert_eq!(app.editor().unwrap().session.instance_id(), identity);
                assert!(app.editor().unwrap().pending_transition().is_none());
                assert_eq!(app.editor().unwrap().session.project(), &before);
                owned(&source);
                // Explicitly resolve the lingering text, then issue a fresh Close.
                type_width(&ctx, &mut app, "36");
                enter(&ctx, &mut app);
                close(&ctx, &mut app);
            }
            _ => unreachable!(),
        }
        welcome(&ctx, &mut app, &source);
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
