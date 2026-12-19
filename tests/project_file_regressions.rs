use sawdraft::{application::Session, defaults, persistence};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("sawdraft-write-boundary-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn demo(path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sawdraft"))
        .arg("--generate-demo")
        .arg(path)
        .output()
        .unwrap()
}
fn assert_protected(path: &Path, bytes: &[u8]) {
    let output = demo(path);
    assert!(
        !output.status.success(),
        "second process acquired protected file"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("already open"));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn ownership_sidecars_cannot_be_replaced_by_document_operations() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let sidecar = dir.file("project.json.sawdraft-lock");
    let mut owner = Session::new(defaults::empty_project());
    owner.save_as(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let lock_bytes = std::fs::read(&sidecar).unwrap();
    let other_path = dir.file("other.json");
    let mut other = Session::new(defaults::demo_project());
    other.save_as(&other_path).unwrap();
    for destination in [
        sidecar.clone(),
        dir.file("./project.json.sawdraft-lock"),
        dir.file("reserved.SAWDRAFT-LOCK"),
    ] {
        assert!(
            other
                .save_as(&destination)
                .unwrap_err()
                .contains("reserved")
        );
        assert!(
            other
                .open_copy(&path, &destination, true)
                .unwrap_err()
                .contains("reserved")
        );
        assert!(
            persistence::save_project(other.project(), &destination)
                .unwrap_err()
                .contains("reserved")
        );
        assert!(
            persistence::atomic_write(&destination, b"replacement", false)
                .unwrap_err()
                .contains("reserved")
        );
    }
    assert_eq!(std::fs::read(&sidecar).unwrap(), lock_bytes);
    assert_eq!(other.path.as_ref(), Some(&other_path));
    assert_protected(&other_path, &std::fs::read(&other_path).unwrap());
    for _ in 0..3 {
        owner.save().unwrap();
        assert_protected(&path, &bytes);
    }
    drop(owner);
    other.open(&path).unwrap();
}

#[cfg(unix)]
#[test]
fn symlink_alias_to_sidecar_is_also_reserved() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let sidecar = dir.file("project.json.sawdraft-lock");
    let alias = dir.file("innocent.json");
    let mut owner = Session::new(defaults::empty_project());
    owner.save_as(&path).unwrap();
    std::os::unix::fs::symlink(&sidecar, &alias).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let lock_bytes = std::fs::read(&sidecar).unwrap();
    let mut other = Session::new(defaults::demo_project());
    assert!(other.save_as(&alias).unwrap_err().contains("reserved"));
    assert!(
        other
            .open_copy(&path, &alias, true)
            .unwrap_err()
            .contains("reserved")
    );
    assert!(
        persistence::save_project(other.project(), &alias)
            .unwrap_err()
            .contains("reserved")
    );
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read(&sidecar).unwrap(), lock_bytes);
    assert_protected(&path, &bytes);
    owner.save().unwrap();
    assert_protected(&path, &bytes);
}

#[test]
fn generate_demo_rejects_owned_destination_and_succeeds_after_release() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let mut owner = Session::new(defaults::empty_project());
    owner.save_as(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_protected(&path, &bytes);
    assert!(!dir.file("project.json.bak1").exists());
    drop(owner);
    let output = demo(&path);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::fs::read(dir.file("project.json.bak1")).unwrap(), bytes);
    let saved = persistence::load_project(&path).unwrap();
    assert_eq!(saved.name, defaults::demo_project().name);
    assert!(!saved.rooms.is_empty());
    let mut reopened = Session::new(defaults::empty_project());
    reopened.open(&path).unwrap();
    assert_eq!(*reopened.project(), saved);
}

#[test]
fn generate_demo_creates_unlocked_destination_and_releases_ownership() {
    let dir = Scratch::new();
    let path = dir.file("new.json");
    let output = demo(&path);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let saved = persistence::load_project(&path).unwrap();
    assert_eq!(saved.name, defaults::demo_project().name);
    let mut owner = Session::new(defaults::empty_project());
    owner.open(&path).unwrap();
    assert_eq!(*owner.project(), saved);
    assert_protected(&path, &std::fs::read(&path).unwrap());
}

fn rename(session: &mut Session, name: &str) {
    let mut project = session.project().clone();
    project.name = name.into();
    let preview = session.preview_project(project);
    session.apply(preview).unwrap();
}

#[test]
fn every_owned_backup_slot_blocks_rotation_without_changing_saved_files() {
    for slot in 1..=5 {
        let dir = Scratch::new();
        let path = dir.file("project.json");
        let mut owner = Session::new(defaults::empty_project());
        owner.save_as(&path).unwrap();
        for revision in 1..=5 {
            rename(&mut owner, &format!("Saved {revision}"));
            owner.save().unwrap();
        }
        let backups: Vec<_> = (1..=5)
            .map(|i| dir.file(&format!("project.json.bak{i}")))
            .collect();
        let before: Vec<_> = backups.iter().map(|p| std::fs::read(p).unwrap()).collect();
        let saved = std::fs::read(&path).unwrap();
        let mut backup_editor = Session::new(defaults::empty_project());
        backup_editor.open(&backups[slot - 1]).unwrap();
        rename(&mut owner, "Unsaved change");
        assert!(owner.save().unwrap_err().contains("already open"));
        assert!(owner.dirty);
        assert_eq!(owner.path.as_ref(), Some(&path));
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        for (backup, expected) in backups.iter().zip(&before) {
            assert_eq!(std::fs::read(backup).unwrap(), *expected);
        }
        assert_protected(&path, &saved);
        assert_protected(&backups[slot - 1], &before[slot - 1]);
        drop(backup_editor);
        owner.save().unwrap();
        assert_eq!(persistence::load_project(&path).unwrap(), *owner.project());
        assert_eq!(std::fs::read(&backups[0]).unwrap(), saved);
        for i in 1..5 {
            assert_eq!(std::fs::read(&backups[i]).unwrap(), before[i - 1]);
        }
    }
}

#[test]
fn owned_recovery_blocks_checkpoint_replacement_and_cleanup_until_release() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let mut owner = Session::new(defaults::empty_project());
    owner.save_as(&path).unwrap();
    rename(&mut owner, "Checkpoint one");
    let recovery = owner.save_recovery().unwrap().unwrap();
    let checkpoint = std::fs::read(&recovery).unwrap();
    let mut recovery_editor = Session::new(defaults::empty_project());
    recovery_editor.open(&recovery).unwrap();
    rename(&mut owner, "Checkpoint two");
    assert!(owner.save_recovery().unwrap_err().contains("already open"));
    assert!(
        owner
            .discard_recovery()
            .unwrap_err()
            .contains("already open")
    );
    assert_eq!(std::fs::read(&recovery).unwrap(), checkpoint);
    // A deliberate save remains usable; failed checkpoint cleanup is a warning.
    owner.save().unwrap();
    assert!(owner.save_warning().unwrap().contains("already open"));
    assert_eq!(std::fs::read(&recovery).unwrap(), checkpoint);
    assert_eq!(persistence::load_project(&path).unwrap(), *owner.project());
    assert_protected(&recovery, &checkpoint);
    drop(recovery_editor);
    rename(&mut owner, "Checkpoint three");
    owner.save_recovery().unwrap();
    assert_eq!(
        persistence::load_project(&recovery).unwrap(),
        *owner.project()
    );
    owner.discard_recovery().unwrap();
    assert!(!recovery.exists());
}

#[test]
fn owned_identical_recovery_is_kept_by_destination_cleanup() {
    let dir = Scratch::new();
    let path = dir.file("project.json");
    let recovery = persistence::recovery_path(&path);
    let project = defaults::empty_project();
    persistence::save_project(&project, &recovery).unwrap();
    let checkpoint = std::fs::read(&recovery).unwrap();
    let mut recovery_editor = Session::new(defaults::empty_project());
    recovery_editor.open(&recovery).unwrap();
    let mut owner = Session::new(project);
    owner.save_as(&path).unwrap();
    assert!(owner.save_warning().unwrap().contains("already open"));
    assert_eq!(std::fs::read(&recovery).unwrap(), checkpoint);
    assert_protected(&recovery, &checkpoint);
    drop(recovery_editor);
    owner.save().unwrap();
    assert!(!recovery.exists());
}

#[cfg(unix)]
#[test]
fn auxiliary_file_links_honor_physical_target_ownership() {
    for recovery_case in [false, true] {
        let dir = Scratch::new();
        let path = dir.file("project.json");
        let target = dir.file("independent.json");
        let mut owner = Session::new(defaults::empty_project());
        owner.save_as(&path).unwrap();
        // Use the same portable ID so recovery's content checks permit replacement.
        let mut independent = Session::new(owner.project().clone());
        independent.save_as(&target).unwrap();
        let bytes = std::fs::read(&target).unwrap();
        let alias = if recovery_case {
            persistence::recovery_path(&path)
        } else {
            dir.file("project.json.bak1")
        };
        std::os::unix::fs::symlink(&target, &alias).unwrap();
        owner.discover_recovery().unwrap();
        rename(&mut owner, "Changed");
        let error = if recovery_case {
            owner.save_recovery().unwrap_err()
        } else {
            owner.save().unwrap_err()
        };
        assert!(error.contains("already open"));
        if recovery_case {
            assert!(
                owner
                    .discard_recovery()
                    .unwrap_err()
                    .contains("already open")
            );
        }
        assert_eq!(std::fs::read(&target).unwrap(), bytes);
        assert!(
            std::fs::symlink_metadata(&alias)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_protected(&target, &bytes);
        drop(independent);
        if recovery_case {
            owner.save_recovery().unwrap();
        } else {
            owner.save().unwrap();
        }
        assert!(
            std::fs::symlink_metadata(&alias)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }
}

fn cabinet_id(project: &sawdraft::model::Project) -> String {
    project
        .rooms
        .iter()
        .flat_map(|r| &r.runs)
        .flat_map(|r| &r.cabinets)
        .next()
        .unwrap()
        .id
        .clone()
}
fn cabinet_cli(source: &Path, id: &str, destination: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sawdraft"))
        .arg("--export-cabinet")
        .arg(source)
        .arg(id)
        .arg(destination)
        .output()
        .unwrap()
}

#[test]
fn cabinet_exports_share_gui_operation_and_cli_destination_protection() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let target = dir.file("target.json");
    let mut owner = Session::new(defaults::demo_project());
    owner.save_as(&source).unwrap();
    let id = cabinet_id(owner.project());
    let mut target_owner = Session::new(defaults::empty_project());
    target_owner.save_as(&target).unwrap();
    for destination in [&source, &target] {
        let bytes = std::fs::read(destination).unwrap();
        // This is the exact operation called by the GUI, including own-project refusal.
        assert!(
            persistence::export_cabinet(owner.project(), &id, destination)
                .unwrap_err()
                .contains("already open")
        );
        let result = cabinet_cli(&source, &id, destination);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("already open"));
        assert_protected(destination, &bytes);
        assert!(
            Session::new(defaults::empty_project())
                .open(destination)
                .is_err()
        );
    }
    let sidecar = dir.file("target.json.sawdraft-lock");
    let bytes = std::fs::read(&sidecar).unwrap();
    assert!(
        persistence::export_cabinet(owner.project(), &id, &sidecar)
            .unwrap_err()
            .contains("reserved")
    );
    assert!(!cabinet_cli(&source, &id, &sidecar).status.success());
    assert_eq!(std::fs::read(sidecar).unwrap(), bytes);
    for cli in [false, true] {
        let destination = dir.file(if cli { "cli.json" } else { "gui.json" });
        if cli {
            let result = cabinet_cli(&source, &id, &destination);
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        } else {
            persistence::export_cabinet(owner.project(), &id, &destination).unwrap();
        }
        let expected =
            serde_json::to_value(persistence::cabinet_document(owner.project(), &id).unwrap())
                .unwrap();
        let actual: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&destination).unwrap()).unwrap();
        assert_eq!(actual, expected);
        // Temporary ownership is released on success.
        let replacement = b"another independent output";
        persistence::write_output(&destination, replacement).unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), replacement);
    }
    // A publication failure must release temporary ownership too.
    let folder = dir.file("folder");
    std::fs::create_dir(&folder).unwrap();
    assert!(persistence::export_cabinet(owner.project(), &id, &folder).is_err());
    std::fs::remove_dir(&folder).unwrap();
    persistence::export_cabinet(owner.project(), &id, &folder).unwrap();
}

#[cfg(unix)]
#[test]
fn cabinet_export_aliases_preserve_original_owner_bytes_and_links() {
    let dir = Scratch::new();
    let source = dir.file("source.json");
    let alias = dir.file("alias.json");
    let mut owner = Session::new(defaults::demo_project());
    owner.save_as(&source).unwrap();
    let bytes = std::fs::read(&source).unwrap();
    let id = cabinet_id(owner.project());
    std::os::unix::fs::symlink(&source, &alias).unwrap();
    assert!(
        persistence::export_cabinet(owner.project(), &id, &alias)
            .unwrap_err()
            .contains("already open")
    );
    let result = cabinet_cli(&source, &id, &alias);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("already open"));
    assert_protected(&source, &bytes);
    assert!(
        Session::new(defaults::empty_project())
            .open(&alias)
            .is_err()
    );
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    // The alias becomes a valid output after closing; publication retains the link.
    let project = owner.project().clone();
    drop(owner);
    persistence::export_cabinet(&project, &id, &alias).unwrap();
    assert!(
        std::fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::read(&source).unwrap(),
        std::fs::read(&alias).unwrap()
    );
}

#[test]
fn report_outputs_and_cleanup_cannot_replace_open_projects() {
    use sawdraft::export;
    for name in [
        "parts-all.csv",
        "purchases.csv",
        "workshop-revision-1.pdf",
        "cut-sequence.csv",
    ] {
        let dir = Scratch::new();
        let project = defaults::empty_project();
        let output = dir.file(name);
        let mut owner = Session::new(project.clone());
        owner.save_as(&output).unwrap();
        let bytes = std::fs::read(&output).unwrap();
        // Complete packets publish in fresh subdirectories, so an existing
        // root-level report name is never an export or cleanup destination.
        let outputs = export::export_all(&owner.report_source(), &dir.0).unwrap();
        assert!(!outputs.is_empty());
        assert!(
            outputs
                .iter()
                .all(|file| file.parent() != Some(dir.0.as_path()))
        );
        assert!(outputs.iter().all(|file| file != &output && file.is_file()));
        assert_protected(&output, &bytes);
    }
}

#[cfg(unix)]
#[test]
fn report_output_links_to_project_or_sidecar_are_protected() {
    use sawdraft::export;
    for sidecar in [false, true] {
        let dir = Scratch::new();
        let path = dir.file("project.json");
        let mut owner = Session::new(defaults::empty_project());
        owner.save_as(&path).unwrap();
        let target = if sidecar {
            dir.file("project.json.sawdraft-lock")
        } else {
            path.clone()
        };
        let bytes = std::fs::read(&target).unwrap();
        std::os::unix::fs::symlink(&target, dir.file("parts-all.csv")).unwrap();
        let outputs = export::export_all(&owner.report_source(), &dir.0).unwrap();
        assert!(!outputs.is_empty());
        assert!(
            outputs
                .iter()
                .all(|file| file.parent() != Some(dir.0.as_path()))
        );
        assert!(outputs.iter().all(|file| file != &target && file.is_file()));
        assert!(
            std::fs::symlink_metadata(dir.file("parts-all.csv"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).unwrap(), bytes);
        assert_protected(&path, &std::fs::read(&path).unwrap());
    }
}

#[cfg(feature = "gui")]
#[path = "support/bookcase_ui_harness.rs"]
#[allow(dead_code)]
mod ui_harness;

#[cfg(feature = "gui")]
#[test]
fn completed_gui_cabinet_export_reports_refusal_and_success_at_both_sizes() {
    use eframe::egui::{Context, Vec2};
    use sawdraft::ui::DesignerApp;
    for size in [Vec2::new(1000., 700.), Vec2::new(1600., 1000.)] {
        let dir = Scratch::new();
        let path = dir.file("active.json");
        let mut app = DesignerApp::new(defaults::demo_project(), None);
        app.session.save_as(&path).unwrap();
        let id = cabinet_id(app.session.project());
        let before = app.session.project().clone();
        let bytes = std::fs::read(&path).unwrap();
        let ctx = Context::default();
        app.export_cabinet(&id, &path);
        let text = ui_harness::frame(&ctx, &mut app, vec![], size);
        assert!(text.contains("already open"), "{text}");
        assert_eq!(app.session.project(), &before);
        assert_protected(&path, &bytes);
        let destination = dir.file("reusable.json");
        app.export_cabinet(&id, &destination);
        let text = ui_harness::frame(&ctx, &mut app, vec![], size);
        assert!(text.contains("Reusable cabinet exported."), "{text}");
        assert_eq!(app.session.project(), &before);
        let actual: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&destination).unwrap()).unwrap();
        assert_eq!(
            actual,
            serde_json::to_value(persistence::cabinet_document(&before, &id).unwrap()).unwrap()
        );
        assert_protected(&path, &bytes);
    }
}
