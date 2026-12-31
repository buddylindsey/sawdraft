//! Production dispatch regressions. Native cases require Linux and Xvfb.
//! No parent-process preferences are changed; every child has private HOME/XDG.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{application::Session, defaults, persistence};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Output},
    time::{Duration, Instant},
};
use support::Scratch;

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn command(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sawdraft"));
    command.current_dir(dir);
    for key in [
        "HOME",
        "USERPROFILE",
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
        "XDG_DATA_HOME",
        "XDG_CACHE_HOME",
        "XDG_RUNTIME_DIR",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        let folder = dir.join(key);
        std::fs::create_dir_all(&folder).unwrap();
        command.env(key, folder);
    }
    command.env_remove("WAYLAND_DISPLAY");
    command
}

fn run(command: &mut Command, dir: &Path) -> Output {
    // Files avoid pipe-buffer deadlocks when an export prints many artifact paths.
    let stdout = dir.join("stdout.log");
    let stderr = dir.join("stderr.log");
    command
        .stdout(std::fs::File::create(&stdout).unwrap())
        .stderr(std::fs::File::create(&stderr).unwrap());
    let mut child = Process(command.spawn().unwrap());
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "script/capture must exit, not remain on Welcome: {}",
            std::fs::read_to_string(&stderr).unwrap()
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    Output {
        status,
        stdout: std::fs::read(stdout).unwrap(),
        stderr: std::fs::read(stderr).unwrap(),
    }
}

fn protected_files(dir: &Path, source: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut paths = vec![source.to_owned(), persistence::recovery_path(source)];
    for index in 1..=5 {
        paths.push(PathBuf::from(format!("{}.bak{index}", source.display())));
    }
    let history = dir.join("XDG_STATE_HOME/cabinet-designer/recent-projects.json");
    std::fs::create_dir_all(history.parent().unwrap()).unwrap();
    std::fs::write(
        &history,
        serde_json::to_vec(&serde_json::json!([{
            "path": dir.join("Earlier unrelated project.cabinet"),
            "name": "Existing recent must survive",
            "opened": 123
        }]))
        .unwrap(),
    )
    .unwrap();
    for path in paths.iter().skip(1) {
        std::fs::write(path, format!("protected artifact {}", path.display())).unwrap();
    }
    paths.push(history);
    paths
        .into_iter()
        .map(|path| {
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect()
}

fn unchanged(files: &[(PathBuf, Vec<u8>)]) {
    for (path, bytes) in files {
        assert_eq!(
            &std::fs::read(path).unwrap(),
            bytes,
            "script/capture altered protected {}",
            path.display()
        );
    }
}

#[test]
fn validation_and_export_dispatch_without_a_display_and_preserve_inputs() {
    let dir = Scratch::new();
    let source = dir.file("Temporary house with spaces.cabinet");
    let mut project = defaults::empty_project();
    project.name = "Script dispatch sentinel".into();
    Session::new(project).save_as(&source).unwrap();
    let files = protected_files(&dir.0, &source);
    let malformed = dir.file("Malformed temporary input.cabinet");
    std::fs::write(&malformed, b"{broken JSON").unwrap();
    for flag in ["--validate", "--export"] {
        for valid in [true, false] {
            let destination = dir.file(&format!("packet-{flag}-{valid}"));
            let mut cmd = command(&dir.0);
            // A GUI fallback cannot accidentally pass on a developer's desktop.
            cmd.env_remove("DISPLAY")
                .arg(flag)
                .arg(if valid { &source } else { &malformed });
            if flag == "--export" {
                cmd.arg(&destination);
            }
            let output = run(&mut cmd, &dir.0);
            assert_eq!(
                output.status.success(),
                valid,
                "{flag}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            if !valid {
                let error = String::from_utf8_lossy(&output.stderr);
                assert!(
                    error.contains("SawDraft:") && error.contains("line 1"),
                    "{error}"
                );
                assert!(!error.contains("Open native window"), "{error}");
                assert!(!destination.exists());
                assert_eq!(std::fs::read(&malformed).unwrap(), b"{broken JSON");
            } else if flag == "--validate" {
                let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(report["project"], "Script dispatch sentinel");
                assert_eq!(report["parts"], 0);
            } else {
                let listed = String::from_utf8(output.stdout).unwrap();
                let paths: Vec<_> = listed.lines().map(PathBuf::from).collect();
                assert!(
                    paths
                        .iter()
                        .any(|p| p.file_name().unwrap() == "parts-all.csv")
                );
                assert!(
                    paths
                        .iter()
                        .any(|p| p.extension().is_some_and(|e| e == "pdf"))
                );
                for path in paths {
                    assert!(path.starts_with(&destination));
                    assert!(std::fs::metadata(path).unwrap().len() > 0);
                }
            }
            unchanged(&files);
            assert!(
                Session::open_owned(&source).is_ok(),
                "script leaked ownership"
            );
        }
    }
}

#[cfg(all(feature = "gui", target_os = "linux"))]
mod native {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
    };

    fn display() -> (Process, String) {
        let mut server = Process(
            Command::new("Xvfb")
                .args([
                    "-displayfd",
                    "1",
                    "-screen",
                    "0",
                    "1600x1000x24",
                    "-nolisten",
                    "tcp",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("native dispatch acceptance requires Xvfb"),
        );
        let mut number = String::new();
        BufReader::new(server.0.stdout.take().unwrap())
            .read_line(&mut number)
            .unwrap();
        assert!(!number.trim().is_empty(), "Xvfb did not allocate a display");
        (server, format!(":{}", number.trim()))
    }

    fn capture(dir: &Path, display: &str, source: Option<&Path>, label: &str) -> image::RgbImage {
        let path = dir.join(format!("{label}.png"));
        let mut cmd = command(dir);
        cmd.env("DISPLAY", display);
        if let Some(source) = source {
            cmd.arg("--project").arg(source);
        } else {
            cmd.arg("--demo");
        }
        cmd.arg("--snapshot").arg(&path).args(["--view", "front"]);
        let output = run(&mut cmd, dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("Native GUI screenshot:"));
        let image = image::open(&path)
            .expect("capture must produce a decodable PNG")
            .to_rgb8();
        assert_eq!(image.dimensions(), (1600, 1000));
        assert!(
            image.pixels().any(|p| p.0 != image.get_pixel(0, 0).0),
            "capture is blank"
        );
        // Optional local evidence destination; never used to decide test success.
        if let Some(evidence) = std::env::var_os("SAWDRAFT_CAPTURE_TEST_EVIDENCE") {
            let evidence = PathBuf::from(evidence);
            std::fs::create_dir_all(&evidence).unwrap();
            std::fs::copy(&path, evidence.join(format!("{label}.png"))).unwrap();
        }
        image
    }

    #[test]
    fn repeated_native_capture_reads_saved_source_without_taking_editor_ownership() {
        let dir = Scratch::new();
        let source = dir.file("Copied sample house with spaces.cabinet");
        Session::new(defaults::demo_project())
            .save_as(&source)
            .unwrap();
        let files = protected_files(&dir.0, &source);
        let (_server, display) = display();
        // The source is exactly the demo's saved snapshot. These two actual
        // dispatch routes must show the same editor rather than Welcome.
        let demo = capture(&dir.0, &display, None, "explicit-demo");
        let reference = capture(&dir.0, &display, Some(&source), "source-unowned");
        assert_same_editor(&demo, &reference, "demo and source capture");
        // A constant Welcome/demo image must not satisfy the comparisons: the
        // executable must actually render the requested source's contents.
        let empty_source = dir.file("Different empty project.cabinet");
        Session::new(defaults::empty_project())
            .save_as(&empty_source)
            .unwrap();
        let empty = capture(&dir.0, &display, Some(&empty_source), "source-empty");
        assert!(
            canvas_delta(&reference, &empty) > 2.,
            "capture ignored distinct source contents (possibly showing Welcome)"
        );
        unchanged(&files);
        // Capture is a saved-snapshot reader, not a second editing window. An
        // existing owner must neither prevent it nor replace its source with an
        // empty editor/ownership dialog. Repeat with the SAME isolated config.
        for iteration in 0..2 {
            let owner = Session::open_owned(&source).expect("prior capture leaked ownership");
            let captured = capture(
                &dir.0,
                &display,
                Some(&source),
                &format!("source-owned-{iteration}"),
            );
            unchanged(&files);
            assert!(
                Session::open_owned(&source).is_err(),
                "capture released somebody else's ownership"
            );
            drop(owner);
            assert!(
                Session::open_owned(&source).is_ok(),
                "capture left cross-run ownership"
            );
            assert_same_editor(&reference, &captured, "capture of an already-owned source");
        }
    }

    fn assert_same_editor(reference: &image::RgbImage, actual: &image::RgbImage, context: &str) {
        let delta = canvas_delta(reference, actual);
        assert!(
            delta <= 2.,
            "{context}: capture must render the saved source editor without an ownership dialog or Welcome (mean RGB delta {delta})"
        );
    }

    fn canvas_delta(reference: &image::RgbImage, actual: &image::RgbImage) -> f64 {
        assert_eq!(reference.dimensions(), actual.dimensions());
        // Compare the central design canvas, excluding window decorations and
        // status text. Permit small rasterization differences (mean RGB delta
        // <= 2 on a 0..255 scale); a missing design or modal is a real mismatch.
        let mut delta = 0_u64;
        let mut channels = 0_u64;
        for y in 250..800 {
            for x in 400..1100 {
                for (a, b) in reference
                    .get_pixel(x, y)
                    .0
                    .iter()
                    .zip(actual.get_pixel(x, y).0)
                {
                    delta += u64::from(a.abs_diff(b));
                    channels += 1;
                }
            }
        }
        delta as f64 / channels as f64
    }
}
