#![cfg(all(feature = "gui", target_os = "linux"))]
//! Real production binary on a private X server. Requires Xvfb and xwininfo.
//! Window existence/ownership are automated evidence, not visual layout approval.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::{application::Session, persistence, ui::RecentProjects};
use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use support::{Scratch, seed};

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn isolated(command: &mut Command, dir: &Path) {
    for key in [
        "HOME",
        "USERPROFILE",
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
        "XDG_DATA_HOME",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        let folder = dir.join(key);
        std::fs::create_dir_all(&folder).unwrap();
        command.env(key, folder);
    }
    command.current_dir(dir);
}

fn history(dir: &Path) -> std::path::PathBuf {
    dir.join("XDG_STATE_HOME/cabinet-designer/recent-projects.json")
}

#[test]
fn production_launch_keeps_errors_in_a_native_window_for_both_argument_forms() {
    let root = Scratch::new();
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
            .expect("native acceptance requires Xvfb"),
    );
    let mut display_number = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut display_number)
        .unwrap();
    assert!(
        !display_number.trim().is_empty(),
        "Xvfb did not allocate a display"
    );
    let display = format!(":{}", display_number.trim());
    for explicit in [false, true] {
        for kind in [
            "missing",
            "malformed",
            "unsupported",
            "unreadable",
            "owned",
            "valid",
            "welcome",
        ] {
            let dir = root.file(&format!("{explicit}-{kind}"));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("My House.cabinet");
            let owner = match kind {
                "missing" | "welcome" => None,
                "malformed" => {
                    std::fs::write(&path, b"{broken JSON").unwrap();
                    None
                }
                "unsupported" => {
                    seed(&path);
                    let mut project = persistence::load_project(&path).unwrap();
                    project.format_version = 999;
                    std::fs::write(&path, serde_json::to_vec(&project).unwrap()).unwrap();
                    None
                }
                "unreadable" => {
                    std::fs::create_dir(&path).unwrap();
                    None
                }
                "owned" => {
                    seed(&path);
                    Some(Session::open_owned(&path).unwrap())
                }
                "valid" => {
                    seed(&path);
                    None
                }
                _ => unreachable!(),
            };
            let original = std::fs::read(&path).ok();
            let log = dir.join("stderr.log");
            let mut command = Command::new(env!("CARGO_BIN_EXE_sawdraft"));
            isolated(&mut command, &dir);
            command
                .env("DISPLAY", &display)
                .env_remove("WAYLAND_DISPLAY")
                .stdout(Stdio::null())
                .stderr(std::fs::File::create(&log).unwrap());
            if kind != "welcome" {
                if explicit {
                    command.arg("--project");
                }
                command.arg(&path);
            }
            let mut child = Process(command.spawn().unwrap());
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                assert!(
                    child.0.try_wait().unwrap().is_none(),
                    "production GUI launch exited instead of keeping a usable native window ({kind}, --project={explicit}): {}",
                    std::fs::read_to_string(&log).unwrap()
                );
                let windows = Command::new("xwininfo")
                    .env("DISPLAY", &display)
                    .args(["-root", "-tree"])
                    .output()
                    .expect("native acceptance requires xwininfo");
                assert!(windows.status.success());
                if String::from_utf8_lossy(&windows.stdout).contains("\"SawDraft\"") {
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "production GUI did not create its native window"
                );
                std::thread::sleep(Duration::from_millis(30));
            }
            // Continue pumping native frames rather than observing just process startup.
            std::thread::sleep(Duration::from_millis(300));
            assert!(
                child.0.try_wait().unwrap().is_none(),
                "native launch closed after its first frames"
            );
            let recents = RecentProjects::load(history(&dir)).unwrap();
            if kind == "valid" {
                assert!(
                    Session::open_owned(&path).is_err(),
                    "production editor must own the requested file"
                );
                assert_eq!(
                    recents
                        .entries()
                        .iter()
                        .filter(|entry| entry.path == path)
                        .count(),
                    1
                );
            } else {
                assert!(
                    recents.entries().is_empty(),
                    "failed/no-file launch must not add a recent"
                );
            }
            assert_eq!(
                std::fs::read(&path).ok(),
                original,
                "launch altered protected primary"
            );
            assert_eq!(path.exists(), !matches!(kind, "missing" | "welcome"));
            drop(child);
            drop(owner);
            if kind == "valid" {
                assert!(
                    Session::open_owned(&path).is_ok(),
                    "process exit must release ownership"
                );
            }
        }
    }
}
