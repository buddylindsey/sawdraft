#![cfg(feature = "gui")]
//! GUI activation must use the same operation-based preferences as removal.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};
use sawdraft::{application::Session, defaults, ui::DesignerApp};
use std::path::{Path, PathBuf};
use support::Scratch;

fn fixture(dir: &Scratch, name: &str) -> (PathBuf, Vec<u8>) {
    let path = dir.file(&format!("{name}.cabinet.json"));
    let mut project = defaults::empty_project();
    project.name = name.into();
    Session::new(project).save_as(&path).unwrap();
    // Whitespace makes an accidental project rewrite observable too.
    let bytes = std::fs::read(&path).unwrap();
    let mut original = b" \n".to_vec();
    original.extend(bytes);
    original.extend(b"\n\n");
    std::fs::write(&path, &original).unwrap();
    (path, original)
}

fn frame(ctx: &egui::Context, app: &mut DesignerApp) -> String {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
            ..Default::default()
        },
        |ctx| app.show(ctx),
    );
    fn collect(shape: &egui::Shape, text: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                text.push_str(t.galley.text());
                text.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for s in shapes {
                    collect(s, text);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}

fn activate(ctx: &egui::Context, app: &mut DesignerApp, path: &Path) -> String {
    app.queue_open_project(path.into());
    let mut text = String::new();
    for _ in 0..3 {
        text = frame(ctx, app);
    }
    assert_eq!(app.session.path.as_deref(), Some(path));
    assert!(!app.session.dirty);
    text
}

fn paths(history: &Path) -> Vec<PathBuf> {
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(history).unwrap()).unwrap();
    // Retain the legacy array, or allow an envelope for concurrency metadata.
    let entries = json
        .as_array()
        .or_else(|| json["entries"].as_array())
        .unwrap();
    entries
        .iter()
        .map(|entry| PathBuf::from(entry["path"].as_str().unwrap()))
        .collect()
}

#[test]
fn gui_independent_activations_merge_in_actual_order_and_remain_bounded() {
    let dir = Scratch::new();
    let history = dir.file("preferences/history.json");
    let fixtures: Vec<_> = ["Kitchen".into(), "Bath".into()]
        .into_iter()
        .chain((0..12).map(|n| format!("Other{n}")))
        .map(|name: String| fixture(&dir, &name))
        .collect();
    let mut a = DesignerApp::new(defaults::empty_project(), None);
    let mut b = DesignerApp::new(defaults::empty_project(), None);
    a.enable_recent_projects(history.clone());
    b.enable_recent_projects(history.clone()); // both loaded before either activation
    let ctx_a = egui::Context::default();
    let ctx_b = egui::Context::default();
    activate(&ctx_a, &mut a, &fixtures[0].0);
    activate(&ctx_b, &mut b, &fixtures[1].0);
    assert_eq!(
        paths(&history),
        vec![fixtures[1].0.clone(), fixtures[0].0.clone()],
        "stale GUI activation erased an independent instance's recent project"
    );
    for (i, (path, _)) in fixtures.iter().enumerate().skip(2) {
        if i % 2 == 0 {
            activate(&ctx_a, &mut a, path);
        } else {
            activate(&ctx_b, &mut b, path);
        }
    }
    assert_eq!(
        paths(&history),
        fixtures
            .iter()
            .rev()
            .take(12)
            .map(|f| f.0.clone())
            .collect::<Vec<_>>(),
        "the latest twelve actual activations must survive, newest first"
    );
    // No timestamp-based sleeps: rapid activations still have a definite order.
    activate(&ctx_a, &mut a, &fixtures[0].0);
    let mut expected = vec![fixtures[0].0.clone()];
    expected.extend(fixtures.iter().rev().take(11).map(|f| f.0.clone()));
    assert_eq!(paths(&history), expected);
    let before = std::fs::read(&history).unwrap();
    a.queue_open_project(dir.file("missing.cabinet.json"));
    for _ in 0..5 {
        frame(&ctx_a, &mut a);
        frame(&ctx_b, &mut b);
    }
    assert_eq!(std::fs::read(&history).unwrap(), before);
    let mut reloaded = DesignerApp::new(defaults::empty_project(), None);
    reloaded.enable_recent_projects(history.clone());
    frame(&egui::Context::default(), &mut reloaded);
    assert_eq!(paths(&history), expected);
    for (path, bytes) in fixtures {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn gui_preference_read_and_publish_errors_are_nonfatal_and_preserve_bytes() {
    for failure in ["read", "publish"] {
        let dir = Scratch::new();
        let history = dir.file("history.json");
        let kitchen = fixture(&dir, "Kitchen");
        let bath = fixture(&dir, "Bath");
        let ctx = egui::Context::default();
        let mut app = DesignerApp::new(defaults::empty_project(), None);
        app.enable_recent_projects(history.clone());
        activate(&ctx, &mut app, &kitchen.0);
        let last_valid = std::fs::read(&history).unwrap();
        let saved = dir.file("last-valid-history.json");
        std::fs::rename(&history, &saved).unwrap();
        if failure == "read" {
            std::fs::write(&history, b"{unreadable history").unwrap();
        } else {
            std::fs::create_dir(&history).unwrap();
            std::fs::write(history.join("keep"), b"blocked destination").unwrap();
        }
        let text = activate(&ctx, &mut app, &bath.0).to_lowercase();
        assert_eq!(app.session.project().name, "Bath");
        assert_eq!(std::fs::read(&saved).unwrap(), last_valid);
        if failure == "read" {
            assert_eq!(
                std::fs::read(&history).unwrap(),
                b"{unreadable history",
                "unreadable history must not be replaced by a stale GUI snapshot"
            );
        } else {
            assert_eq!(
                std::fs::read(history.join("keep")).unwrap(),
                b"blocked destination"
            );
        }
        assert!(
            (text.contains("recent") || text.contains("preference"))
                && ["could not", "couldn't", "failed", "error", "unable"]
                    .iter()
                    .any(|word| text.contains(word)),
            "preference failure needs a non-fatal visible explanation: {text}"
        );
        for (path, bytes) in [&kitchen, &bath] {
            assert_eq!(std::fs::read(path).unwrap(), *bytes);
        }
    }
}
