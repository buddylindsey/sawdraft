use super::*;
use crate::application::{PurchaseBasis, ReportScopeSelection, ReportSource};

fn test_scope(project: &Project) -> ReportScopeSelection {
    ReportScopeSelection {
        kind: "project".into(),
        id: project.id.clone(),
        name: project.name.clone(),
    }
}

fn export_synthetic_all(
    project: &Project,
    design: &Design,
    cuts: &CutPlan,
    estimate: &Estimate,
    dir: &Path,
    detailed: bool,
) -> Result<Vec<PathBuf>, String> {
    let source = ReportSource::synthetic_for_export_tests(
        project.clone(),
        design.clone(),
        project.clone(),
        design.clone(),
        cuts.clone(),
        estimate.clone(),
        test_scope(project),
        PurchaseBasis::WholeProject,
    );
    let paths = export_all_with_options(&source, dir, detailed)?;
    mirror_published_files(&paths, dir)?;
    Ok(paths)
}

#[allow(clippy::too_many_arguments)]
fn export_synthetic_scope(
    source_project: &Project,
    source_design: &Design,
    project: &Project,
    design: &Design,
    cuts: &CutPlan,
    estimate: &Estimate,
    kind: &str,
    id: &str,
    name: &str,
    dir: &Path,
    detailed: bool,
) -> Result<Vec<PathBuf>, String> {
    let source = ReportSource::synthetic_for_export_tests(
        source_project.clone(),
        source_design.clone(),
        project.clone(),
        design.clone(),
        cuts.clone(),
        estimate.clone(),
        ReportScopeSelection {
            kind: kind.into(),
            id: id.into(),
            name: name.into(),
        },
        PurchaseBasis::IndependentScope,
    );
    let paths = export_scoped_plan(&source, dir, detailed)?;
    mirror_published_files(&paths, dir)?;
    Ok(paths)
}

fn export_synthetic_project_scope(
    project: &Project,
    design: &Design,
    kind: &str,
    id: &str,
    name: &str,
    dir: &Path,
    detailed: bool,
) -> Result<Vec<PathBuf>, String> {
    let (scoped, scoped_design) = crate::application::scoped_export(project, design, kind, id)?;
    let cuts = crate::cutting::optimize(&scoped, &scoped_design);
    let estimate = crate::estimate::estimate(&scoped, &scoped_design, &cuts);
    let source = ReportSource::synthetic_for_export_tests(
        project.clone(),
        design.clone(),
        scoped,
        scoped_design,
        cuts,
        estimate,
        ReportScopeSelection {
            kind: kind.into(),
            id: id.into(),
            name: name.into(),
        },
        PurchaseBasis::IndependentScope,
    );
    let paths = export_project_scope(&source, dir, detailed)?;
    mirror_published_files(&paths, dir)?;
    Ok(paths)
}

#[allow(clippy::too_many_arguments)]
fn export_synthetic_allocation(
    project: &Project,
    design: &Design,
    cuts: &CutPlan,
    estimate: &Estimate,
    kind: &str,
    id: &str,
    name: &str,
    dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let source = ReportSource::synthetic_for_export_tests(
        project.clone(),
        design.clone(),
        project.clone(),
        design.clone(),
        cuts.clone(),
        estimate.clone(),
        ReportScopeSelection {
            kind: kind.into(),
            id: id.into(),
            name: name.into(),
        },
        PurchaseBasis::CombinedAllocation,
    );
    let paths = export_allocation(&source, dir)?;
    mirror_published_files(&paths, dir)?;
    Ok(paths)
}

fn mirror_published_files(paths: &[PathBuf], dir: &Path) -> Result<(), String> {
    for path in paths {
        let name = path
            .file_name()
            .ok_or_else(|| "Published test report has no file name".to_string())?;
        fs::copy(path, dir.join(name)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

mod build_packet {
    use super::*;
    use crate as sawdraft;
    include!("test_build_packet.rs");
}

mod purchasing_scopes {
    use super::*;
    use crate as sawdraft;
    include!("test_purchasing_scopes.rs");
}

mod shop_reports {
    use super::*;
    use crate as sawdraft;
    include!("test_shop_reports.rs");
}

mod workshop {
    use super::*;
    use crate as sawdraft;
    include!("test_workshop.rs");
}

#[test]
fn failed_late_pdf_write_keeps_prior_packet_and_unrelated_files_and_retry_succeeds() {
    let session = crate::application::Session::new(crate::defaults::legacy_project());
    let source = session.report_source();
    let empty = std::env::temp_dir().join(format!("packet-empty-failure-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&empty).unwrap();
    FAIL_TEST_WRITE.with(|state| {
        *state.borrow_mut() = Some(("workshop-revision-".into(), 1));
    });
    assert!(export_all(&source, &empty).is_err());
    for entry in fs::read_dir(&empty).unwrap() {
        assert!(
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".sawdraft-staging-")
        );
    }
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
    fs::remove_dir_all(empty).unwrap();

    let destination =
        std::env::temp_dir().join(format!("packet-pdf-failure-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&destination).unwrap();
    fs::write(destination.join("notes.txt"), "user-owned").unwrap();
    let first = export_all(&source, &destination).unwrap();
    let original = first
        .iter()
        .map(|path| {
            (
                path.file_name().unwrap().to_owned(),
                fs::read(path).unwrap(),
            )
        })
        .collect::<Vec<_>>();

    FAIL_TEST_WRITE.with(|state| {
        *state.borrow_mut() = Some(("workshop-revision-".into(), 1));
    });
    assert!(export_all(&source, &destination).is_err());
    for path in &first {
        let name = path.file_name().unwrap();
        let expected = &original.iter().find(|(old, _)| old == name).unwrap().1;
        assert_eq!(&fs::read(path).unwrap(), expected);
    }
    assert_eq!(
        fs::read_to_string(destination.join("notes.txt")).unwrap(),
        "user-owned"
    );
    assert_eq!(
        fs::read_dir(&destination)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("report-revision-"))
            .count(),
        1
    );
    assert!(
        fs::read_dir(&destination)
            .unwrap()
            .filter_map(Result::ok)
            .all(|entry| {
                !entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".sawdraft-staging-")
            })
    );

    let retry = export_all(&source, &destination).unwrap();
    assert!(!retry.is_empty());
    assert_ne!(retry[0].parent(), first[0].parent());
    assert!(retry.iter().all(|path| path.is_file()));
    assert_eq!(
        retry
            .iter()
            .filter_map(|path| path.file_name())
            .collect::<std::collections::BTreeSet<_>>(),
        first
            .iter()
            .filter_map(|path| path.file_name())
            .collect::<std::collections::BTreeSet<_>>()
    );
    fs::remove_dir_all(destination).unwrap();
}

#[test]
fn failed_scoped_postprocessing_does_not_publish_or_change_an_earlier_packet() {
    let session = crate::application::Session::new(crate::defaults::legacy_project());
    let whole = session.report_source();
    let source = whole
        .with_scope(
            "project",
            &whole.project().id,
            &whole.project().name,
            PurchaseBasis::IndependentScope,
        )
        .unwrap();
    let destination =
        std::env::temp_dir().join(format!("packet-scope-failure-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&destination).unwrap();
    fs::write(destination.join("notes.txt"), "keep").unwrap();
    let first = export_scoped_plan(&source, &destination, false).unwrap();
    let original = first
        .iter()
        .map(|path| {
            (
                path.file_name().unwrap().to_owned(),
                fs::read(path).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    FAIL_TEST_WRITE.with(|state| {
        *state.borrow_mut() = Some(("contributors.csv".into(), 2));
    });
    assert!(export_scoped_plan(&source, &destination, false).is_err());
    for path in &first {
        let name = path.file_name().unwrap();
        let expected = &original.iter().find(|(old, _)| old == name).unwrap().1;
        assert_eq!(&fs::read(path).unwrap(), expected);
    }
    assert_eq!(
        fs::read_to_string(destination.join("notes.txt")).unwrap(),
        "keep"
    );
    assert_eq!(
        fs::read_dir(&destination)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("report-revision-"))
            .count(),
        1
    );
    assert!(
        fs::read_dir(&destination)
            .unwrap()
            .filter_map(Result::ok)
            .all(|entry| {
                !entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".sawdraft-staging-")
            })
    );
    let retry = export_scoped_plan(&source, &destination, false).unwrap();
    assert!(retry.iter().all(|path| path.is_file()));
    fs::remove_dir_all(destination).unwrap();
}

#[test]
fn staging_guard_removes_task_owned_directory_when_render_panics() {
    let destination = std::env::temp_dir().join(format!("packet-panic-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&destination).unwrap();
    let outcome = std::panic::catch_unwind(|| {
        let _ = publish_packet(
            &destination,
            1,
            &PublicationControl::default(),
            |_| -> Result<Vec<PathBuf>, String> { panic!("deliberate test panic") },
        );
    });
    assert!(outcome.is_err());
    assert!(fs::read_dir(&destination).unwrap().next().is_none());
    fs::remove_dir_all(destination).unwrap();
}

#[test]
fn real_directory_rename_collision_preserves_prior_packet_and_user_content() {
    let session = crate::application::Session::new(crate::defaults::legacy_project());
    let source = session.report_source();
    let destination =
        std::env::temp_dir().join(format!("packet-rename-failure-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&destination).unwrap();
    fs::write(destination.join("notes.txt"), "do not change").unwrap();
    let first = export_all(&source, &destination).unwrap();
    let original = first
        .iter()
        .map(|path| fs::read(path).unwrap())
        .collect::<Vec<_>>();

    let failed = publish_packet(
        &destination,
        source.key().revision,
        &PublicationControl::default(),
        |stage| {
            let stage_name = stage.file_name().unwrap().to_string_lossy();
            let id = stage_name.strip_prefix(".sawdraft-staging-").unwrap();
            let collision =
                destination.join(format!("report-revision-{}-{id}", source.key().revision));
            fs::create_dir(&collision).unwrap();
            fs::write(collision.join("user-file.txt"), "collision owner data").unwrap();
            let path = stage.join("report.txt");
            fs::write(&path, "staged complete output").unwrap();
            Ok(vec![path])
        },
    );
    assert!(failed.is_err());
    for (path, expected) in first.iter().zip(original) {
        assert_eq!(fs::read(path).unwrap(), expected);
    }
    assert_eq!(
        fs::read_to_string(destination.join("notes.txt")).unwrap(),
        "do not change"
    );
    let collision = fs::read_dir(&destination)
        .unwrap()
        .filter_map(Result::ok)
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("report-revision-")
                && entry.path().is_dir()
                && entry.path() != first[0].parent().unwrap()
        })
        .unwrap()
        .path();
    assert_eq!(
        fs::read_to_string(collision.join("user-file.txt")).unwrap(),
        "collision owner data"
    );
    assert!(
        fs::read_dir(&destination)
            .unwrap()
            .filter_map(Result::ok)
            .all(|entry| {
                !entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".sawdraft-staging-")
            })
    );

    let retry = publish_packet(
        &destination,
        source.key().revision,
        &PublicationControl::default(),
        |stage| {
            let path = stage.join("report.txt");
            fs::write(&path, "complete retry").unwrap();
            Ok(vec![path])
        },
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&retry[0]).unwrap(), "complete retry");
    assert_eq!(
        fs::read_to_string(destination.join("notes.txt")).unwrap(),
        "do not change"
    );
    fs::remove_dir_all(destination).unwrap();
}

#[test]
fn cancellation_and_packet_rename_share_a_strict_commit_gate() {
    let destination = std::env::temp_dir().join(format!("packet-cancel-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&destination).unwrap();
    let control = PublicationControl::default();
    let cancelled = publish_packet(&destination, 9, &control, |stage| {
        let file = stage.join("partial.txt");
        fs::write(&file, "rendered before cancellation").unwrap();
        assert!(control.cancel(), "cancellation wins before commit");
        Ok(vec![file])
    });
    assert!(cancelled.unwrap_err().contains("cancelled"));
    assert!(fs::read_dir(&destination).unwrap().next().is_none());

    let committed = PublicationControl::default();
    let paths = publish_packet(&destination, 10, &committed, |stage| {
        let file = stage.join("complete.txt");
        fs::write(&file, "complete").unwrap();
        Ok(vec![file])
    })
    .unwrap();
    assert!(
        !committed.cancel(),
        "a completed packet cannot be retroactively cancelled"
    );
    assert_eq!(fs::read_to_string(&paths[0]).unwrap(), "complete");
    let reused = publish_packet(&destination, 11, &committed, |_| Ok(Vec::new()));
    assert!(reused.unwrap_err().contains("already been used"));
    assert_eq!(fs::read_to_string(&paths[0]).unwrap(), "complete");
    fs::remove_dir_all(destination).unwrap();
}
