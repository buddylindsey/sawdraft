#![cfg(feature = "gui")]
//! Direct-launch regression for issue #117; shared harness runs both documented window sizes.
#[path = "support/quit.rs"]
mod support;
use sawdraft::{application::Session, measure::Length, persistence};
use std::{path::Path, time::Duration};
use support::*;

fn direct_launch(path: &Path) -> Ui {
    let mut ui = Ui {
        ctx: eframe::egui::Context::default(),
        host: Host::Desktop(Box::new(sawdraft::ui::DesktopApp::with_startup_path(Some(
            path.to_owned(),
        )))),
        exits: 0,
        frames: 0,
    };
    ui.editor().set_autosave_clock(Box::new(|| Duration::ZERO));
    ui.settle();
    ui
}

#[test]
fn direct_launch_failure_preserves_42_until_retry_or_rescue_for_open_close_quit() {
    if isolated("direct_launch_failure_preserves_42_until_retry_or_rescue_for_open_close_quit") {
        return;
    }
    for command in ["open", "close", "quit"] {
        for rescue in [false, true] {
            let dir = Scratch::new();
            let source = dir.file("source.cabinet");
            let copy = dir.file("rescued.cabinet");
            let incoming = dir.file("incoming.cabinet");
            let original = fixture(&source);
            let mut incoming_project = original.clone();
            incoming_project.name = "Distinct incoming".into();
            incoming_project.rooms[0].runs[0].cabinets[0].width = Length::whole(30);
            persistence::save_project(&incoming_project, &incoming).unwrap();
            let incoming_bytes = std::fs::read(&incoming).unwrap();
            let source_bytes = std::fs::read(&source).unwrap();
            let mut ui = direct_launch(&source);
            let identity = ui.editor().session.instance_id();
            let gate = Gate::install(&mut ui);
            ui.type_width("42");
            match command {
                "open" => {
                    let target = incoming.clone();
                    ui.editor()
                        .set_open_picker(Box::new(move || Some(target.clone())));
                    ui.click("file.menu");
                    ui.click("open");
                }
                "close" => {
                    ui.click("file.menu");
                    ui.click("close");
                }
                "quit" => ui.close(),
                _ => unreachable!(),
            }
            let accepted = gate.started(&mut ui);
            assert_eq!(accepted.cabinet("base").unwrap().2.width, Length::whole(42));
            gate.finish(Err("controlled publication failure".into()));
            ui.until("failure must retain actionable editor", |s, text| {
                text.contains("Couldn't save")
                    && s.editor().widget_rects.contains_key("autosave.retry")
                    && s.editor().widget_rects.contains_key("autosave.save_copy")
            });
            ui.stays();
            ui.settle();
            assert_eq!(gate.count(), 1);
            assert_eq!(ui.editor().session.instance_id(), identity);
            assert_eq!(ui.editor().session.path.as_ref(), Some(&source));
            assert_eq!(ui.editor().session.project(), &accepted);
            assert!(ui.editor().session.dirty);
            assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
            saved_width(&source, 36);
            owned(&source);
            for key in ["autosave.retry", "autosave.save_copy"] {
                assert!(
                    eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, size())
                        .contains_rect(ui.editor().widget_rects[key])
                );
            }
            if rescue {
                let target = copy.clone();
                ui.editor()
                    .set_save_picker(Box::new(move || Some(target.clone())));
                ui.click("autosave.save_copy");
                ui.settle();
                ui.stays();
                assert_eq!(ui.editor().session.path.as_ref(), Some(&copy));
                assert_eq!(ui.editor().session.project(), &accepted);
                assert!(ui.editor().pending_transition().is_none());
                assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
                saved_width(&copy, 42);
                owned(&copy);
                assert!(Session::open_owned(&source).is_ok());
                assert!(ui.editor().session.undo());
                assert_eq!(pending::width(ui.editor()), Length::whole(36));
                assert!(ui.editor().session.redo());
                assert_eq!(ui.editor().session.project(), &accepted);
            } else {
                ui.click("autosave.retry");
                assert_eq!(gate.started(&mut ui), accepted);
                assert_eq!(std::fs::read(&source).unwrap(), source_bytes);
                gate.finish(Ok(()));
                match command {
                    "open" => {
                        ui.until("retry must activate incoming", |s, _| {
                            s.editor().session.path.as_ref() == Some(&incoming)
                        });
                        assert_eq!(ui.editor().session.project(), &incoming_project);
                        owned(&incoming);
                    }
                    "close" => {
                        let Host::Desktop(app) = &mut ui.host else {
                            unreachable!()
                        };
                        close::welcome(&ui.ctx, app, &source);
                        assert!(app.editor().is_none());
                    }
                    "quit" => ui.exited_once(),
                    _ => unreachable!(),
                }
                assert_eq!(persistence::load_project(&source).unwrap(), accepted);
                saved_width(&source, 42);
            }
            assert_eq!(std::fs::read(&incoming).unwrap(), incoming_bytes);
        }
    }
}
