#![cfg(feature = "gui")]
//! Required new native dependency hook, analogous to DesktopApp::set_open_picker:
//! set_new_folder_picker(Box<dyn FnMut(&Path) -> Option<PathBuf>>).
//! The production Browse button passes the currently displayed folder, then consumes
//! the selection in the real creation form. Replace ONLY the OS chooser, never
//! Session::create_owned, validation, ownership, publication or preferences.
#[path = "support/welcome_creation.rs"]
mod support;
use eframe::egui;
use sawdraft::ui::DesktopApp;
use std::{
    collections::VecDeque,
    path::Path,
    sync::{Arc, Mutex},
};
use support::*;

#[test]
fn cancelling_folder_choice_and_form_keeps_welcome_and_last_successful_folder() {
    if isolated("cancelling_folder_choice_and_form_keeps_welcome_and_last_successful_folder") {
        return;
    }
    let dir = Scratch::new();
    let previous = dir.file("Successful");
    let candidate = dir.file("Uncommitted choice");
    std::fs::create_dir(&previous).unwrap();
    std::fs::create_dir(&candidate).unwrap();
    let mut app = DesktopApp::new();
    let kitchen = create(
        &egui::Context::default(),
        &mut app,
        "Kitchen",
        &previous,
        "Kitchen.cabinet.json",
    );
    drop(app);
    let kitchen_bytes = std::fs::read(&kitchen).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let seen = calls.clone();
    let mut choices = VecDeque::from([Some(candidate.clone()), None]);
    let mut app = DesktopApp::new();
    app.set_new_folder_picker(Box::new(move |initial: &Path| {
        seen.lock().unwrap().push(initial.to_path_buf());
        choices
            .pop_front()
            .expect("one choice per actual Browse click")
    }));
    let ctx = egui::Context::default();
    begin(&ctx, &mut app);
    edit(&ctx, &mut app, "new.name", "Bath");
    assert!(
        calls.lock().unwrap().is_empty(),
        "opening the form must not launch the chooser"
    );
    let text = click(&ctx, &mut app, "new.browse");
    assert!(text.contains(candidate.to_str().unwrap()));
    assert!(
        app.editor().is_none(),
        "choosing a folder alone must not create a Session"
    );
    suggestion_after_restart(&previous);
    let text = click(&ctx, &mut app, "new.browse");
    assert!(
        text.contains("Bath") && text.contains(candidate.to_str().unwrap()),
        "chooser cancellation lost entered values: {text}"
    );
    assert_eq!(
        *calls.lock().unwrap(),
        vec![previous.clone(), candidate.clone()],
        "seed each chooser with the currently entered folder"
    );
    assert!(app.editor().is_none());
    suggestion_after_restart(&previous);
    click(&ctx, &mut app, "new.cancel");
    welcome(&ctx, &mut app);
    assert_eq!(
        std::fs::read_dir(&candidate).unwrap().count(),
        0,
        "cancellation published project or recovery files"
    );
    assert_eq!(std::fs::read(&kitchen).unwrap(), kitchen_bytes);
    drop(app);
    suggestion_after_restart(&previous);

    // The same actual Browse route must also be usable for successful creation.
    let mut app = DesktopApp::new();
    let choice = candidate.clone();
    app.set_new_folder_picker(Box::new(move |_: &Path| Some(choice.clone())));
    let ctx = egui::Context::default();
    begin(&ctx, &mut app);
    edit(&ctx, &mut app, "new.name", "Bath");
    click(&ctx, &mut app, "new.browse");
    click(&ctx, &mut app, "new.create");
    let bath = candidate.join("Bath.cabinet.json");
    created(&app, "Bath", &bath);
    drop(app);
    reload(&bath, "Bath");
    suggestion_after_restart(&candidate);
}

#[test]
#[ignore = "fresh-process preference reader, invoked only by acceptance tests"]
fn folder_suggestion_worker() {
    suggestion_worker();
}
