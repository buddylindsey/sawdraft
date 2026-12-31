#![cfg(feature = "gui")]
#[path = "support/close_project.rs"]
mod support;
use eframe::egui;
use sawdraft::{measure::Length, persistence, ui::DesktopApp};
use std::time::Duration;
use support::*;

#[test]
fn direct_launch_repeated_close_recent_open_and_new_preserve_destinations() {
    if isolated("direct_launch_repeated_close_recent_open_and_new_preserve_destinations") {
        return;
    }
    let dir = Scratch::new();
    let a = dir.file("A.cabinet");
    let b = dir.file("B.cabinet");
    let original = fixture(&a);
    let mut incoming = original.clone();
    incoming.name = "Distinct B, same portable identity".into();
    incoming.rooms[0].runs[0].cabinets[0].width = Length::whole(30);
    persistence::save_project(&incoming, &b).unwrap();
    let b_bytes = std::fs::read(&b).unwrap();
    assert_eq!(
        (&original.id, original.revision),
        (&incoming.id, incoming.revision)
    );
    let ctx = egui::Context::default();
    let mut app = DesktopApp::with_startup_path(Some(a.clone()));
    settle(&ctx, &mut app);
    for cycle in 0..2 {
        let old = app.editor().unwrap().session.instance_id();
        app.editor_mut()
            .unwrap()
            .set_autosave_clock(Box::new(|| Duration::ZERO));
        type_width(&ctx, &mut app, "42");
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &a);
        saved_width(&a, 42);
        assert_eq!(paths()[0], a);
        click(&ctx, &mut app, "welcome.recent.0");
        let editor = app.editor_mut().unwrap();
        assert_ne!(editor.session.instance_id(), old);
        assert!(!editor.session.can_undo());
        assert!(!editor.session.can_redo());
        assert_eq!(
            editor.session.project().cabinet("base").unwrap().2.width,
            Length::whole(42)
        );
        let next = b.clone();
        editor.set_open_picker(Box::new(move || Some(next.clone())));
        click(&ctx, &mut app, "file.menu");
        click(&ctx, &mut app, "open");
        until(&ctx, &mut app, "B must activate", |a, _| {
            a.editor()
                .is_some_and(|e| e.session.path.as_ref() == Some(&b))
        });
        for _ in 0..12 {
            frame(&ctx, &mut app, vec![]);
        }
        let editor = app.editor_mut().unwrap();
        assert_eq!(editor.session.project(), &incoming);
        assert!(!editor.session.undo());
        assert!(!editor.session.redo());
        owned(&b);
        close(&ctx, &mut app);
        welcome(&ctx, &mut app, &b);
        saved_width(&a, 42);
        assert_eq!(std::fs::read(&b).unwrap(), b_bytes);
        // Repeat from Welcome, keeping the same desktop host and shared recents.
        let next = a.clone();
        app.set_open_picker(Box::new(move || Some(next.clone())));
        click(&ctx, &mut app, "welcome.open");
        assert_eq!(app.editor().unwrap().session.path.as_ref(), Some(&a));
        if cycle == 1 {
            // New in a hosted editor must keep the host through another Close.
            click(&ctx, &mut app, "file.menu");
            click(&ctx, &mut app, "new");
            until(&ctx, &mut app, "New form", |a, _| {
                a.widget_rects.contains_key("new.name")
            });
            welcome::fill(&ctx, &mut app, "Editor New", &dir.0);
            click(&ctx, &mut app, "new.create");
            let created = dir.file("Editor New.cabinet");
            until(&ctx, &mut app, "named creation", |a, _| {
                a.editor()
                    .is_some_and(|e| e.session.path.as_ref() == Some(&created))
            });
            assert!(!app.editor().unwrap().session.can_undo());
            close(&ctx, &mut app);
            welcome(&ctx, &mut app, &created);
        }
    }
    // Ordinary Welcome/New still works after all prior transitions.
    welcome::begin(&ctx, &mut app);
    welcome::fill(&ctx, &mut app, "Welcome New", &dir.0);
    click(&ctx, &mut app, "new.create");
    let created = dir.file("Welcome New.cabinet");
    welcome::created(&app, "Welcome New", &created);
    close(&ctx, &mut app);
    welcome(&ctx, &mut app, &created);
    saved_width(&a, 42);
    saved_width(&b, 30);
}
