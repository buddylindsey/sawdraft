//! Real-process harness. No assumptions about lock names or lock implementation.
use sawdraft::{application::Session, defaults};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("sawdraft-ownership-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir.canonicalize().unwrap())
    }
    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub fn seed(path: &Path) {
    Session::new(defaults::empty_project())
        .save_as(path)
        .unwrap();
}
pub fn rename(session: &mut Session, name: &str) {
    let mut project = session.project().clone();
    project.name = name.into();
    session.apply(session.preview_project(project)).unwrap();
}
pub fn result(value: Result<(), String>) -> Value {
    match value {
        Ok(()) => json!({"ok":true}),
        Err(error) => json!({"ok":false,"error":error}),
    }
}
pub fn worker() {
    if std::env::var_os("SAWDRAFT_OWNERSHIP_WORKER").is_none() {
        return;
    }
    let mut session = Session::new(defaults::empty_project());
    for line in std::io::stdin().lock().lines() {
        let args: Vec<String> = serde_json::from_str(&line.unwrap()).unwrap();
        let reply = match args[0].as_str() {
            "open" => result(session.open(Path::new(&args[1]))),
            "save_as" => result(session.save_as(Path::new(&args[1]))),
            "save" => result(session.save()),
            "rename" => {
                rename(&mut session, &args[1]);
                json!({"ok":true})
            }
            "quit" => {
                drop(session);
                println!("OWNERSHIP {}", json!({"ok":true}));
                std::io::stdout().flush().unwrap();
                return;
            }
            other => panic!("unknown worker command {other}"),
        };
        println!("OWNERSHIP {reply}");
        std::io::stdout().flush().unwrap();
    }
}
pub struct Peer {
    child: Child,
    input: ChildStdin,
    replies: Receiver<Value>,
}
impl Peer {
    pub fn new(dir: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "ownership_worker", "--ignored", "--nocapture"])
            .env("SAWDRAFT_OWNERSHIP_WORKER", "1")
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let (sender, replies) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else {
                    break;
                };
                if let Some(data) = line.strip_prefix("OWNERSHIP ")
                    && sender.send(serde_json::from_str(data).unwrap()).is_err()
                {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            replies,
        }
    }
    pub fn send(&mut self, args: &[&str]) {
        writeln!(self.input, "{}", serde_json::to_string(args).unwrap()).unwrap();
        self.input.flush().unwrap();
    }
    pub fn receive(&self) -> Value {
        self.replies
            .recv_timeout(Duration::from_secs(15))
            .expect("worker must reply without hanging")
    }
    pub fn call(&mut self, args: &[&str]) -> Value {
        self.send(args);
        self.receive()
    }
    pub fn open(&mut self, path: &Path) -> Value {
        self.call(&["open", path.to_str().unwrap()])
    }
    pub fn save_as(&mut self, path: &Path) -> Value {
        self.call(&["save_as", path.to_str().unwrap()])
    }
    pub fn quit(&mut self) {
        ok(self.call(&["quit"]));
        assert!(self.child.wait().unwrap().success());
    }
    pub fn kill(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
pub fn ok(reply: Value) {
    assert_eq!(reply["ok"], true, "operation failed: {reply}");
}
pub fn blocked(reply: Value, context: &str) -> String {
    assert_eq!(
        reply["ok"], false,
        "exclusive ownership missing: {context}: {reply}"
    );
    reply["error"]
        .as_str()
        .expect("conflict must explain itself")
        .to_owned()
}
