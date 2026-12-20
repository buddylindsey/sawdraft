#![cfg(feature = "gui")]
//! Expected public shared preference seam (also used by DesignerApp):
//! ui::RecentProjects::load(PathBuf) -> Result<Self, String>;
//! entries() -> &[RecentProject], whose public fields are path: PathBuf,
//! name: String, opened: u64; record_activation(&Path, &str), remove(&Path),
//! refresh() -> Result<(), String>. Loading/refreshing does not activate a file.
//! Mutations serialize read/modify/publish across processes, then update the
//! cache only on success. Errors preserve the last valid in-memory snapshot.
#[path = "support/file_ownership.rs"]
#[allow(dead_code)]
mod support;

use sawdraft::ui::RecentProjects;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
use support::{Scratch, seed};

fn paths(store: &RecentProjects) -> Vec<PathBuf> {
    store.entries().iter().map(|e| e.path.clone()).collect()
}
fn snapshot(store: &RecentProjects) -> Vec<(PathBuf, String, u64)> {
    store
        .entries()
        .iter()
        .map(|e| (e.path.clone(), e.name.clone(), e.opened))
        .collect()
}
fn read_paths(path: &Path) -> Vec<PathBuf> {
    paths(&RecentProjects::load(path.to_path_buf()).unwrap())
}

struct Peer {
    child: Child,
    input: ChildStdin,
    replies: Receiver<Value>,
}
impl Peer {
    fn new(history: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "recent_history_worker",
                "--ignored",
                "--nocapture",
            ])
            .env("SAWDRAFT_RECENT_HISTORY", history)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let (tx, replies) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if let Some(reply) = line.strip_prefix("RECENT ")
                    && tx.send(serde_json::from_str(reply).unwrap()).is_err()
                {
                    break;
                }
            }
        });
        let peer = Self {
            child,
            input,
            replies,
        };
        assert_eq!(peer.receive()["ready"], true);
        peer
    }
    fn send(&mut self, value: Value) {
        writeln!(self.input, "{value}").unwrap();
        self.input.flush().unwrap();
    }
    fn receive(&self) -> Value {
        self.replies
            .recv_timeout(Duration::from_secs(15))
            .expect("recent worker must finish without deadlock")
    }
    fn call(&mut self, value: Value) {
        self.send(value);
        let reply = self.receive();
        assert_eq!(reply["ok"], true, "preference operation failed: {reply}");
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn reply(value: Value) {
    println!("RECENT {value}");
    std::io::stdout().flush().unwrap();
}
#[test]
#[ignore = "process protocol helper, launched by acceptance test"]
fn recent_history_worker() {
    let path = PathBuf::from(std::env::var_os("SAWDRAFT_RECENT_HISTORY").unwrap());
    let mut store = RecentProjects::load(path).unwrap();
    reply(json!({"ready": true}));
    for line in std::io::stdin().lock().lines() {
        let args: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if let Some(gate) = args["gate"].as_str() {
            reply(json!({"waiting": true}));
            let deadline = Instant::now() + Duration::from_secs(10);
            while !Path::new(gate).exists() {
                assert!(
                    Instant::now() < deadline,
                    "parent did not release process barrier"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let result = match args["op"].as_str().unwrap() {
            "activate" => store.record_activation(
                Path::new(args["path"].as_str().unwrap()),
                args["name"].as_str().unwrap(),
            ),
            "remove" => store.remove(Path::new(args["path"].as_str().unwrap())),
            "refresh" => store.refresh(),
            other => panic!("unknown preference operation {other}"),
        };
        reply(match result {
            Ok(()) => json!({"ok": true}),
            Err(error) => json!({"ok": false, "error": error}),
        });
    }
}

#[test]
fn independent_process_removal_survives_stale_refresh_and_contending_activations() {
    let dir = Scratch::new();
    let history = dir.file("history.json");
    let kitchen = dir.file("Kitchen.cabinet.json");
    let bath = dir.file("Bath.cabinet.json");
    let library = dir.file("Library.cabinet.json");
    let race: Vec<_> = (0..8)
        .map(|i| dir.file(&format!("Race{i}.cabinet.json")))
        .collect();
    let files: Vec<_> = [&kitchen, &bath, &library]
        .into_iter()
        .chain(race.iter())
        .map(|p| {
            seed(p);
            (p.clone(), std::fs::read(p).unwrap())
        })
        .collect();
    let mut initial = RecentProjects::load(history.clone()).unwrap();
    initial.record_activation(&kitchen, "Kitchen").unwrap();
    initial.record_activation(&bath, "Bath").unwrap();
    // Include an instance whose active entry is subsequently removed elsewhere.
    let mut a = Peer::new(&history);
    let mut stale = Peer::new(&history);
    let mut peers: Vec<_> = (0..8).map(|_| Peer::new(&history)).collect();
    a.call(json!({"op":"remove", "path":kitchen}));
    stale.call(json!({"op":"activate", "path":library, "name":"Library"}));
    peers[0].call(json!({"op":"refresh"}));
    assert_eq!(
        read_paths(&history),
        vec![library.clone(), bath.clone()],
        "unrelated activation resurrected removed Kitchen"
    );
    // Repeated simultaneous releases exercise the serialized transaction, not
    // merely merging stale lists in one process. All ten entries fit the cap.
    for round in 0..12 {
        for path in &race {
            a.call(json!({"op":"remove", "path":path}));
        }
        let gate = dir.file(&format!("go-{round}"));
        for (i, peer) in peers.iter_mut().enumerate() {
            peer.send(
                json!({"op":"activate", "path":race[i], "name":format!("Race{i}"), "gate":gate}),
            );
        }
        for peer in &peers {
            assert_eq!(peer.receive()["waiting"], true);
        }
        std::fs::write(&gate, b"go").unwrap();
        for peer in &peers {
            assert_eq!(peer.receive()["ok"], true);
        }
        let actual = read_paths(&history);
        assert_eq!(
            actual.len(),
            10,
            "contending process lost a committed activation in round {round}: {actual:?}"
        );
        for path in race.iter().chain([&bath, &library]) {
            assert_eq!(
                actual.iter().filter(|p| *p == path).count(),
                1,
                "lost or duplicated {path:?}"
            );
        }
        assert!(!actual.contains(&kitchen));
        assert_eq!(&actual[8..], &[library.clone(), bath.clone()]);
    }
    stale.call(json!({"op":"activate", "path":kitchen, "name":"Kitchen reopened"}));
    let restored = read_paths(&history);
    assert_eq!(restored[0], kitchen);
    assert_eq!(restored.len(), 11);
    assert_eq!(restored.iter().filter(|p| **p == kitchen).count(), 1);
    a.call(json!({"op":"remove", "path":dir.file("already-absent.json")}));
    assert_eq!(
        read_paths(&history),
        restored,
        "idempotent removal changed history"
    );
    for (path, bytes) in files {
        assert_eq!(
            std::fs::read(path).unwrap(),
            bytes,
            "history operations changed project bytes"
        );
    }
}

#[test]
fn legacy_aliases_deduplicate_and_failed_operations_keep_last_valid_snapshot() {
    let dir = Scratch::new();
    let history = dir.file("history.json");
    let kitchen = dir.file("Kitchen.cabinet.json");
    let bath = dir.file("Bath.cabinet.json");
    seed(&kitchen);
    seed(&bath);
    let kitchen_bytes = std::fs::read(&kitchen).unwrap();
    let bath_bytes = std::fs::read(&bath).unwrap();
    std::fs::create_dir(dir.file("sub")).unwrap();
    let alias = dir.file("sub/../Kitchen.cabinet.json");
    let mut legacy = vec![
        json!({"path":alias,"name":"Kitchen","opened":300}),
        json!({"path":bath,"name":"Bath","opened":200}),
        json!({"path":kitchen,"name":"Old Kitchen","opened":100}),
    ];
    #[cfg(unix)]
    {
        let link = dir.file("Kitchen-link.cabinet.json");
        std::os::unix::fs::symlink(&kitchen, &link).unwrap();
        legacy.push(json!({"path":link,"name":"Older Kitchen alias","opened":50}));
    }
    let bytes = serde_json::to_vec_pretty(&legacy).unwrap();
    std::fs::write(&history, &bytes).unwrap();
    let mut store = RecentProjects::load(history.clone()).unwrap();
    assert_eq!(paths(&store), vec![kitchen.clone(), bath.clone()]);
    assert_eq!(store.entries()[0].name, "Kitchen");
    assert_eq!(
        store.entries()[0].opened,
        300,
        "loading history is not an activation"
    );
    store.refresh().unwrap();
    assert_eq!(
        std::fs::read(&history).unwrap(),
        bytes,
        "idle refresh rewrote history"
    );
    store.record_activation(&alias, "Kitchen current").unwrap();
    assert_eq!(paths(&store), vec![kitchen.clone(), bath.clone()]);
    assert_eq!(store.entries()[0].name, "Kitchen current");
    let valid = std::fs::read(&history).unwrap();
    let last_good = snapshot(&store);
    let saved = dir.file("last-valid.json");
    std::fs::rename(&history, &saved).unwrap();
    for failure in ["malformed", "unreadable"] {
        if failure == "malformed" {
            std::fs::write(&history, b"{broken preference input").unwrap();
        } else {
            std::fs::create_dir(&history).unwrap();
        }
        assert!(
            RecentProjects::load(history.clone()).is_err(),
            "invalid preferences must not silently load as empty history"
        );
        assert!(store.refresh().is_err(), "read failure must be reported");
        assert!(store.record_activation(&bath, "Bath changed").is_err());
        assert!(store.remove(&kitchen).is_err());
        assert_eq!(
            snapshot(&store),
            last_good,
            "failure discarded last valid cached history"
        );
        assert_eq!(std::fs::read(&saved).unwrap(), valid);
        if history.is_dir() {
            std::fs::remove_dir(&history).unwrap();
        } else {
            assert_eq!(
                std::fs::read(&history).unwrap(),
                b"{broken preference input"
            );
            std::fs::remove_file(&history).unwrap();
        }
    }
    // A regular file blocks creation of a previously absent preference folder.
    // This works under root too, without assuming lock or temporary file names.
    let mut blocked = RecentProjects::load(dir.file("new-parent/history.json")).unwrap();
    std::fs::write(dir.file("new-parent"), b"block folder creation").unwrap();
    assert!(blocked.record_activation(&bath, "Bath").is_err());
    assert!(
        blocked.entries().is_empty(),
        "failed update appeared committed in cache"
    );
    assert_eq!(
        std::fs::read(dir.file("new-parent")).unwrap(),
        b"block folder creation"
    );
    assert_eq!(std::fs::read(&saved).unwrap(), valid);
    std::fs::rename(&saved, &history).unwrap();
    store.refresh().unwrap();
    assert_eq!(snapshot(&store), last_good);
    store.remove(&alias).unwrap();
    assert_eq!(read_paths(&history), vec![bath]);
    assert_eq!(std::fs::read(&kitchen).unwrap(), kitchen_bytes);
    assert_eq!(
        std::fs::read(dir.file("Bath.cabinet.json")).unwrap(),
        bath_bytes
    );
}
