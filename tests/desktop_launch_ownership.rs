#![cfg(all(feature = "gui", target_os = "linux"))]
//! Hosted direct-launch ownership across real processes; saved-copy publication safety.
#[allow(unused_imports)]
#[path = "support/close_project.rs"]
mod ui;
use sawdraft::{application::Session, measure::Length, persistence, ui::DesktopApp};
use std::io::{BufRead, Write};
use ui::welcome::ownership::{Peer, Scratch, blocked, ok};

#[test]
#[ignore = "subprocess protocol"]
fn ownership_worker() {
    let mut app = DesktopApp::new();
    for line in std::io::stdin().lock().lines() {
        let args: Vec<String> = serde_json::from_str(&line.unwrap()).unwrap();
        let reply = match args[0].as_str() {
            "open" => {
                app = DesktopApp::with_startup_path(Some(args[1].clone().into()));
                serde_json::json!({"ok":app.editor().is_some(),"error":"owned launch rejected"})
            }
            "width" => {
                ui::pending::set_width(app.editor_mut().unwrap(), args[1].parse().unwrap());
                serde_json::json!({"ok":true})
            }
            "save" => match app.editor_mut().unwrap().session.save() {
                Ok(()) => serde_json::json!({"ok":true}),
                Err(e) => serde_json::json!({"ok":false,"error":e}),
            },
            "quit" => {
                drop(app);
                println!("OWNERSHIP {}", serde_json::json!({"ok":true}));
                std::io::stdout().flush().unwrap();
                return;
            }
            _ => panic!("unknown protocol command"),
        };
        println!("OWNERSHIP {reply}");
        std::io::stdout().flush().unwrap();
    }
}

#[test]
fn hosted_launch_real_process_aliases_and_release() {
    if ui::isolated("hosted_launch_real_process_aliases_and_release") {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("My House.cabinet");
    let other = dir.file("Different House.cabinet");
    ui::fixture(&source);
    std::fs::copy(&source, &other).unwrap();
    let alias = dir.file("Alias.cabinet");
    std::os::unix::fs::symlink(&source, &alias).unwrap();
    let mut owner = Peer::new(&dir.0);
    let mut challenger = Peer::new(&dir.0);
    ok(owner.open(&source));
    ok(challenger.open(&other));
    for path in [&source, &dir.file("./My House.cabinet"), &alias] {
        blocked(
            challenger.open(path),
            "hosted direct launch must exclude physical aliases",
        );
    }
    owner.quit();
    ok(challenger.open(&source));
    challenger.kill();
    let mut reopened = Peer::new(&dir.0);
    ok(reopened.open(&alias));
    reopened.quit();
}

#[test]
fn hosted_owner_pending_42_copy_is_saved_36_and_failed_publication_preserves_bytes() {
    if ui::isolated(
        "hosted_owner_pending_42_copy_is_saved_36_and_failed_publication_preserves_bytes",
    ) {
        return;
    }
    let dir = Scratch::new();
    let source = dir.file("Source.cabinet");
    ui::fixture(&source);
    let bytes = std::fs::read(&source).unwrap();
    let mut owner = Peer::new(&dir.0);
    ok(owner.open(&source));
    ok(owner.call(&["width", "42"]));
    assert_eq!(
        persistence::load_project(&source)
            .unwrap()
            .cabinet("base")
            .unwrap()
            .2
            .width,
        Length::whole(36)
    );
    let occupied = dir.file("Occupied.cabinet");
    ui::fixture(&occupied);
    let occupied_bytes = std::fs::read(&occupied).unwrap();
    let mut occupant = Peer::new(&dir.0);
    ok(occupant.open(&occupied));
    let failed = dir.file("Publication fails.cabinet");
    ui::fixture(&failed);
    let failed_bytes = std::fs::read(&failed).unwrap();
    std::fs::create_dir(dir.file("Publication fails.cabinet.bak1")).unwrap();
    for target in [
        &source,
        &occupied,
        &failed,
        &dir.file("missing/New.cabinet"),
    ] {
        assert!(Session::open_copy_owned(&source, target, true).is_err());
        assert_eq!(std::fs::read(&source).unwrap(), bytes);
        assert_eq!(std::fs::read(&occupied).unwrap(), occupied_bytes);
        assert_eq!(std::fs::read(&failed).unwrap(), failed_bytes);
    }
    // Failed publication releases tentative destination ownership.
    drop(Session::open_owned(&failed).unwrap());
    let destination = dir.file("Separate.cabinet");
    let copy = Session::open_copy_owned(&source, &destination, false).unwrap();
    assert_eq!(
        copy.project().cabinet("base").unwrap().2.width,
        Length::whole(36)
    );
    assert_eq!(
        persistence::load_project(&destination)
            .unwrap()
            .cabinet("base")
            .unwrap()
            .2
            .width,
        Length::whole(36)
    );
    assert_eq!(copy.path.as_deref(), Some(destination.as_path()));
    assert!(Session::open_owned(&destination).is_err());
    assert!(Session::open_owned(&source).is_err());
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    ok(owner.call(&["save"]));
    owner.quit();
    let reopened = Session::open_owned(&source).unwrap();
    assert_eq!(
        reopened.project().cabinet("base").unwrap().2.width,
        Length::whole(42)
    );
    assert_eq!(
        copy.project().cabinet("base").unwrap().2.width,
        Length::whole(36)
    );
    occupant.quit();
}
