#!/usr/bin/env python3
"""Personal software factory: a ticket goes in, a reviewed PR with evidence comes out.

Project-agnostic and agent-agnostic. The repo describes itself in factory.toml
(gates, protected paths, risk rules, queue) and names its agents as profiles, so
Claude Code, Codex or any future CLI agent is configuration, not code.

The runner owns every arrow: worktrees, retries, gates, protected-path checks,
commits, the PR body and the session log. Agents only act inside a step and
report back by writing JSON files.

Usage (from the repo root):
  python3 tools/factory/factory.py list                 # ready tickets
  python3 tools/factory/factory.py run TICKET-076       # one ticket
  python3 tools/factory/factory.py next                 # oldest ready ticket
  python3 tools/factory/factory.py status               # every run so far
  python3 tools/factory/factory.py minutes TICKET-076 12 --accepted
  ... run TICKET-076 --test-writer claude --implementer codex --reviewer claude

Flow: test writer (approach + failing tests, proven to fail, then locked) ->
implementer (makes them pass, cannot edit them) -> gates -> reviewer -> CI check -> PR.
"""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import fnmatch
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
import tomllib
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = ".factory-out"  # per-worktree folder agents write results into (git-excluded)


# ---------------------------------------------------------------- utilities

def now() -> str:
    return dt.datetime.now().astimezone().isoformat(timespec="seconds")


def run_cmd(cmd: str | list[str], cwd: Path, env: dict | None = None,
            timeout: int | None = None, stdin: str | None = None) -> tuple[int, str, float]:
    """Run a command; return (exit code, combined output, seconds)."""
    start = time.monotonic()
    try:
        p = subprocess.run(cmd, cwd=cwd, shell=isinstance(cmd, str), env=env,
                           input=stdin, text=True, timeout=timeout,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        code, out = p.returncode, p.stdout or ""
    except subprocess.TimeoutExpired as e:
        out = e.stdout if isinstance(e.stdout, str) else (e.stdout or b"").decode(errors="replace")
        code, out = 124, out + f"\n[factory] timed out after {timeout}s"
    except FileNotFoundError as e:
        code, out = 127, f"[factory] command not found: {e}"
    return code, out, time.monotonic() - start


def git(args: list[str], cwd: Path) -> str:
    code, out, _ = run_cmd(["git", *args], cwd)
    if code:
        raise SystemExit(f"git {' '.join(args)} failed:\n{out}")
    return out.strip()


def tail(text: str, lines: int = 60) -> str:
    return "\n".join(text.rstrip().splitlines()[-lines:])


def fmt_secs(s: float) -> str:
    return f"{int(s // 60)}m{int(s % 60):02d}s" if s >= 60 else f"{s:.0f}s"


def matches(path: str, patterns: list[str]) -> bool:
    # fnmatch's * also crosses "/", so "docs/**" and "*.md" cover nested paths.
    return any(fnmatch.fnmatch(path, p) for p in patterns)


# ------------------------------------------------------------------- config

DEFAULTS = {
    "queue": {"type": "markdown", "file": "TICKETS.md",
              "heading": r"^## (?P<id>[A-Z]+-\d+): (?P<title>.+)$",
              "status": r"^\*\*Status:\*\*\s*(?P<v>.+)$",
              "dependencies": r"^\*\*Dependencies:\*\*\s*(?P<v>.+)$",
              "ready": "ready", "done": "done", "label": "agent-ready",
              "running_label": "factory-running", "review_label": "factory-review",
              "needs_human_label": "needs-human"},
    "run": {"max_attempts": 3, "base": "", "worktree_root": "../{repo}-factory",
            "branch": "factory/{id}", "agent_timeout_min": 60, "gate_timeout_min": 40,
            "setup": ""},
    "roles": {"test_writer": "claude", "implementer": "claude", "reviewer": "claude"},
    "tests": {"paths": ["tests/**", "test/**", "test_*", "*/test_*", "*_test.*", "*.test.*", "*.spec.*"],
              "max_attempts": 2},
    "protect": {"paths": ["factory.toml", "tools/factory/**", ".github/**"]},
    "risk": {"high": [], "low": ["docs/**", "*.md"]},
    "prompt": {"extra": ""},
    "pr": {"mode": "auto", "remote": "origin"},
    "env": {},
}


def deep_merge(base: dict, over: dict) -> dict:
    out = dict(base)
    for k, v in over.items():
        out[k] = deep_merge(base[k], v) if isinstance(v, dict) and isinstance(base.get(k), dict) else v
    return out


def load_config(repo: Path) -> dict:
    path = repo / "factory.toml"
    if not path.exists():
        raise SystemExit(f"No factory.toml in {repo}. See tools/factory/README.md to write one.")
    cfg = deep_merge(DEFAULTS, tomllib.loads(path.read_text()))
    if not cfg.get("gate") and not cfg.get("final"):
        raise SystemExit("factory.toml needs at least one [[gate]] or a [final] command.")
    if not cfg.get("agents"):
        raise SystemExit("factory.toml needs at least one [agents.<name>] profile.")
    return cfg


# ---------------------------------------------------------------- session log

class SessionLog:
    """Append-only JSONL log per ticket. Resume, audit and metrics all read it."""

    def __init__(self, run_dir: Path):
        run_dir.mkdir(parents=True, exist_ok=True)
        self.path = run_dir / "log.jsonl"

    def add(self, event: str, **data) -> None:
        with self.path.open("a") as f:
            f.write(json.dumps({"t": now(), "event": event, **data}) + "\n")
        print(f"[factory] {event} " + " ".join(f"{k}={v}" for k, v in data.items()
                                              if isinstance(v, (str, int, float, bool)) and len(str(v)) < 80))

    def events(self) -> list[dict]:
        if not self.path.exists():
            return []
        return [json.loads(line) for line in self.path.read_text().splitlines() if line.strip()]

    def last(self, event: str) -> dict | None:
        return next((e for e in reversed(self.events()) if e["event"] == event), None)

    def count(self, event: str) -> int:
        return sum(1 for e in self.events() if e["event"] == event)


# ------------------------------------------------------------------- tickets

@dataclass
class Ticket:
    id: str
    title: str
    body: str
    status: str = ""
    deps: tuple[str, ...] = ()


def markdown_tickets(repo: Path, q: dict) -> list[Ticket]:
    text = (repo / q["file"]).read_text()
    heads = list(re.finditer(q["heading"], text, re.M))
    tickets = []
    for i, m in enumerate(heads):
        body = text[m.start(): heads[i + 1].start() if i + 1 < len(heads) else len(text)]
        st = re.search(q["status"], body, re.M)
        dp = re.search(q["dependencies"], body, re.M)
        deps = tuple(re.findall(r"[A-Z]+-\d+", dp.group("v"))) if dp else ()
        tickets.append(Ticket(m.group("id"), m.group("title").strip(), body.strip(),
                              st.group("v").strip().lower() if st else "", deps))
    return tickets


DEP_LINE = re.compile(r"^\s*\**\s*(?:depends on|dependencies|blocked by)\s*\**\s*:?\s*(.*)$", re.I | re.M)


def gh_json(args: list[str], repo: Path):
    code, out, _ = run_cmd(["gh", *args], repo)
    if code:
        raise SystemExit(f"gh {' '.join(args)} failed:\n{out}")
    return json.loads(out)


def issue_deps(body: str) -> tuple[str, ...]:
    """'Depends on #12, #15' (or Dependencies:/Blocked by:) lines become dependencies."""
    return tuple(f"issue-{n}" for line in DEP_LINE.findall(body or "") for n in re.findall(r"#(\d+)", line))


def issue_number(ticket_id: str) -> str:
    return ticket_id.removeprefix("issue-").lstrip("#")


def github_tickets(repo: Path, q: dict) -> list[Ticket]:
    issues = gh_json(["issue", "list", "--label", q["label"], "--state", "open",
                      "--json", "number,title,body", "--limit", "100"], repo)
    return [Ticket(f"issue-{i['number']}", i["title"], i.get("body") or "", "ready",
                   issue_deps(i.get("body") or "")) for i in sorted(issues, key=lambda i: i["number"])]


def github_ticket(repo: Path, ticket_id: str) -> Ticket:
    """The full issue for a run: title, body and every comment, so answers given in
    the issue thread (an async grill-me) reach the agents."""
    i = gh_json(["issue", "view", issue_number(ticket_id), "--json", "number,title,body,comments,state"], repo)
    thread = "\n\n".join(f"**{c.get('author', {}).get('login', '?')}** ({c.get('createdAt', '')[:10]}):\n"
                          f"{c.get('body', '')}" for c in i.get("comments", []))
    body = (f"GitHub issue #{i['number']} ({i['state'].lower()})\n\n{i.get('body') or ''}"
            + (f"\n\n### Discussion on the issue\n\n{thread}" if thread else ""))
    return Ticket(f"issue-{i['number']}", i["title"], body, "ready", issue_deps(i.get("body") or ""))


def github_label(repo: Path, cfg: dict, ticket: Ticket, add: str, *remove: str) -> None:
    """Move an issue between factory labels. Best effort: a missing label never stops a run."""
    if cfg["queue"]["type"] != "github" or not ticket.id.startswith("issue-"):
        return
    args = ["gh", "issue", "edit", issue_number(ticket.id), "--add-label", add]
    for r in remove:
        args += ["--remove-label", r]
    code, out, _ = run_cmd(args, repo)
    if code:
        print(f"[factory] warning: could not relabel #{issue_number(ticket.id)}: {tail(out, 3)}")


def all_tickets(repo: Path, cfg: dict) -> list[Ticket]:
    q = cfg["queue"]
    return github_tickets(repo, q) if q["type"] == "github" else markdown_tickets(repo, q)


def ready_tickets(repo: Path, cfg: dict) -> list[Ticket]:
    q = cfg["queue"]
    tickets = all_tickets(repo, cfg)
    started = {p.name for p in (repo / ".factory" / "runs").glob("*") if (p / "log.jsonl").exists()}
    if q["type"] == "github":
        states: dict[str, str] = {}

        def done(dep: str) -> bool:
            if dep not in states:
                states[dep] = gh_json(["issue", "view", issue_number(dep), "--json", "state"], repo)["state"]
            return states[dep] == "CLOSED"
    else:
        finished = {t.id for t in tickets if t.status == q["done"].lower()}

        def done(dep: str) -> bool:
            return dep in finished
    return [t for t in tickets if t.status == q["ready"].lower()
            and all(done(d) for d in t.deps) and t.id not in started]


# -------------------------------------------------------------------- agents

def call_agent(cfg: dict, name: str, prompt: str, cwd: Path, run_dir: Path,
               step: str, log: SessionLog) -> int:
    """Run one agent profile. Profiles decide how the prompt is delivered:
    arg (appended as last argument), stdin, or file ({prompt_file} in cmd)."""
    prof = cfg["agents"].get(name)
    if not prof:
        raise SystemExit(f"No [agents.{name}] profile in factory.toml")
    prompt_file = run_dir / f"{step}.prompt.md"
    prompt_file.write_text(prompt)
    cmd = prof["cmd"].replace("{prompt_file}", str(prompt_file))
    argv = shlex.split(cmd)
    mode = prof.get("prompt", "arg")
    stdin = prompt if mode == "stdin" else None
    if mode == "arg":
        argv.append(prompt)
    env = {**os.environ, **{k: str(v) for k, v in prof.get("env", {}).items()}}
    log.add("agent_start", step=step, agent=name)
    code, out, secs = run_cmd(argv, cwd, env=env, stdin=stdin,
                              timeout=int(cfg["run"]["agent_timeout_min"]) * 60)
    (run_dir / f"{step}.agent.log").write_text(out)
    log.add("agent_end", step=step, agent=name, exit=code, secs=round(secs))
    return code


def read_json(path: Path) -> dict | None:
    try:
        return json.loads(path.read_text())
    except (OSError, json.JSONDecodeError):
        return None


def render(template: str, **values) -> str:
    for k, v in values.items():
        template = template.replace("{" + k + "}", str(v))
    return template


def load_prompt(repo: Path, cfg: dict, role: str) -> str:
    custom = cfg.get("prompt", {}).get(role)
    path = repo / custom if custom else HERE / "prompts" / f"{role}.md"
    return path.read_text()


# --------------------------------------------------------------------- gates

def summarize(output: str, pattern: str | None) -> str:
    if not pattern:
        return ""
    rx = re.compile(pattern, re.M)
    found = list(rx.finditer(output))
    if not found:
        return ""
    if rx.groupindex:  # named groups are summed across matches: passed/failed...
        totals = {g: sum(int(m.group(g) or 0) for m in found) for g in rx.groupindex}
        return ", ".join(f"{v} {k}" for k, v in totals.items())
    return found[-1].group(0)


def run_gates(gates: list[dict], wt: Path, cfg: dict, env: dict, log: SessionLog,
              run_dir: Path, label: str) -> tuple[bool, list[dict], str]:
    results = []
    for g in gates:
        code, out, secs = run_cmd(g["cmd"], wt, env=env,
                                  timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
        name = g.get("name", g["cmd"])
        (run_dir / f"{label}-{re.sub(r'[^a-z0-9]+', '-', name.lower())}.log").write_text(out)
        r = {"name": name, "cmd": g["cmd"], "exit": code, "secs": round(secs),
             "summary": summarize(out, g.get("summary")), "tail": tail(out, 40)}
        results.append(r)
        log.add("gate", label=label, name=name, exit=code, secs=round(secs), summary=r["summary"])
        if code:
            return False, results, f"Gate `{name}` (`{g['cmd']}`) failed with exit {code}:\n{tail(out)}"
    return True, results, ""


# ---------------------------------------------------------------- worktrees

def ensure_exclude(repo: Path) -> None:
    """Keep runner state out of git without touching tracked files."""
    common = Path(git(["rev-parse", "--git-common-dir"], repo))
    exclude = (common if common.is_absolute() else repo / common) / "info" / "exclude"
    exclude.parent.mkdir(parents=True, exist_ok=True)
    text = exclude.read_text() if exclude.exists() else ""
    add = [line for line in ("/.factory/", f"/{OUT}/") if line not in text.splitlines()]
    if add:
        exclude.write_text(text + ("" if text.endswith("\n") or not text else "\n") + "\n".join(add) + "\n")


def setup_worktree(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog) -> tuple[Path, str, str]:
    created = log.last("worktree")
    if created and Path(created["path"]).exists():
        return Path(created["path"]), created["branch"], created["base_sha"]
    run = cfg["run"]
    root = (repo / run["worktree_root"].replace("{repo}", repo.name)).resolve()
    wt = root / ticket.id
    branch = run["branch"].replace("{id}", ticket.id)
    base = run["base"] or git(["rev-parse", "--abbrev-ref", "HEAD"], repo)
    base_sha = git(["rev-parse", base], repo)
    root.mkdir(parents=True, exist_ok=True)
    git(["worktree", "add", "-B", branch, str(wt), base_sha], repo)
    log.add("worktree", path=str(wt), branch=branch, base=base, base_sha=base_sha)
    if run["setup"]:
        code, out, _ = run_cmd(run["setup"], wt, env=gate_env(cfg, repo))
        log.add("setup", exit=code)
        if code:
            raise SystemExit(f"Setup failed in {wt}:\n{tail(out)}")
    return wt, branch, base_sha


def gate_env(cfg: dict, repo: Path) -> dict:
    return {**os.environ, **{k: str(v).replace("{repo}", str(repo)) for k, v in cfg["env"].items()}}


def worktree_diff(wt: Path, base_sha: str, *args: str) -> str:
    """Diff of everything in the worktree (untracked files included) against base.
    The index is reset afterwards so agents can still use git checkout to undo edits."""
    git(["add", "-A"], wt)
    try:
        return git(["diff", "--cached", *args, base_sha], wt)
    finally:
        git(["reset", "-q"], wt)


def changed_files(wt: Path, base_sha: str) -> list[str]:
    return [f for f in worktree_diff(wt, base_sha, "--name-only").splitlines() if f]


def protected_violations(wt: Path, base_sha: str, cfg: dict) -> list[str]:
    """Protected paths may not change at all; frozen paths may be added but never
    edited or deleted (e.g. published schema versions)."""
    out = []
    for line in worktree_diff(wt, base_sha, "--name-status", "--no-renames").splitlines():
        status, _, path = line.partition("\t")
        if matches(path, cfg["protect"]["paths"]) or (
                status != "A" and matches(path, cfg["protect"].get("frozen", []))):
            out.append(path)
    return out


def snapshot_tree(wt: Path) -> str:
    """Stage everything and return the tree id; the index keeps this snapshot."""
    git(["add", "-A"], wt)
    return git(["write-tree"], wt)


def restore_tree(wt: Path, tree: str) -> None:
    """Put the worktree back exactly as it was at snapshot_tree()."""
    git(["read-tree", tree], wt)
    git(["checkout-index", "-a", "-f"], wt)
    git(["clean", "-fdq", "-e", OUT], wt)
    git(["reset", "-q"], wt)


def classify_risk(files: list[str], cfg: dict) -> str:
    risk = cfg["risk"]
    guarded = cfg["protect"]["paths"] + cfg["protect"].get("frozen", [])
    if any(matches(f, risk["high"]) or matches(f, guarded) for f in files):
        return "high"
    if files and all(matches(f, risk["low"]) for f in files):
        return "low"
    return "medium"


# ------------------------------------------------------------ test writing

class Stop(Exception):
    """Raised after needs_human() so callers can return its exit code."""

    def __init__(self, code: int):
        super().__init__(code)
        self.code = code


def protected_text(cfg: dict) -> str:
    text = ", ".join(cfg["protect"]["paths"])
    if cfg["protect"].get("frozen"):
        text += ("; existing files matching " + ", ".join(cfg["protect"]["frozen"]) +
                 " (new files there are allowed)")
    return text


def plan_md(plan: dict) -> str:
    if plan.get("mode") == "existing_coverage":
        return ("No new failing tests: the test writer judged existing coverage sufficient. "
                f"Justification: {plan.get('justification', '')}")
    return "\n".join(f"- `{t.get('name', '')}` in `{t.get('file', '')}`: `{t.get('cmd', '')}` "
                     f"(expected failure before implementation: {t.get('expected_failure') or 'any'})"
                     for t in plan.get("tests", []))


def sha(path: Path) -> str | None:
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def lock_files(wt: Path, run_dir: Path, files: list[str]) -> dict:
    """Keep a copy of every file the test writer changed; returns {path: sha256 or None if deleted}."""
    store = run_dir / "locked"
    shutil.rmtree(store, ignore_errors=True)
    locked = {}
    for f in files:
        locked[f] = sha(wt / f)
        if locked[f]:
            (store / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(wt / f, store / f)
    return locked


def locked_violations(wt: Path, locked: dict) -> list[str]:
    return [f for f, digest in locked.items() if sha(wt / f) != digest]


def restore_locked(wt: Path, run_dir: Path, locked: dict) -> None:
    for f, digest in locked.items():
        target = wt / f
        if digest is None:
            if target.is_dir():
                shutil.rmtree(target)
            elif target.exists():
                target.unlink()
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(run_dir / "locked" / f, target)


def write_tests(repo: Path, cfg: dict, ticket: Ticket, roles: dict, wt: Path, base_sha: str,
                run_dir: Path, log: SessionLog, env: dict) -> tuple[dict, dict]:
    """Test-writer phase: decide the approach and write tests that fail for the right reason.
    The runner proves they fail, then locks them. Returns (plan, locked)."""
    done = log.last("tests_written")
    if done:
        return done["plan"], done["locked"]
    out_dir = wt / OUT
    allowed = cfg["tests"]["paths"]
    tries = int(cfg["tests"]["max_attempts"])
    feedback = ""
    for attempt in range(log.count("test_attempt") + 1, tries + 1):
        log.add("test_attempt", n=attempt)
        shutil.rmtree(out_dir, ignore_errors=True)
        out_dir.mkdir()
        prompt = render(load_prompt(repo, cfg, "tests"), ticket_id=ticket.id, ticket_title=ticket.title,
                        ticket_body=ticket.body, out_dir=OUT, test_paths=", ".join(allowed),
                        protected=protected_text(cfg), attempt=attempt, max_attempts=tries,
                        extra=cfg["prompt"].get("tests_extra", "").strip(),
                        feedback=feedback or "None. This is the first attempt.")
        call_agent(cfg, roles["test_writer"], prompt, wt, run_dir, f"tests-{attempt}", log)
        plan = read_json(out_dir / "test_plan.json")
        if plan:
            (run_dir / f"test_plan-{attempt}.json").write_text(json.dumps(plan, indent=2))
        mode = (plan or {}).get("mode")
        if mode == "blocked":
            log.add("test_writer_blocked")
            raise Stop(needs_human(repo, cfg, ticket, log, run_dir,
                                   f"Test writer reported **blocked**: {plan.get('approach', '')}\n\n"
                                   f"{plan.get('justification', '')}"))
        if mode not in ("failing_tests", "existing_coverage"):
            feedback = f"You did not write a valid {OUT}/test_plan.json. Write it exactly as specified."
            log.add("feedback", phase="tests", text=feedback)
            continue

        files = changed_files(wt, base_sha)
        outside = [f for f in files if not matches(f, allowed)]
        bad = sorted(set(outside + protected_violations(wt, base_sha, cfg)))
        if bad:
            feedback = (f"You may only change test files matching {', '.join(allowed)}, and never "
                        f"protected paths. Revert these: {', '.join(bad)}.")
        elif mode == "existing_coverage":
            if files or not plan.get("justification"):
                feedback = ("mode existing_coverage means you changed no files and gave a justification. "
                            "Either write failing tests or remove your changes and justify.")
            else:
                log.add("tests_written", plan=plan, locked={})
                return plan, {}
        elif not plan.get("tests") or not files:
            feedback = "mode failing_tests needs at least one test listed in tests[] and written to disk."
        else:
            problems, evidence = [], []
            for i, t in enumerate(plan["tests"], 1):
                code, out, secs = run_cmd(t.get("cmd", "false"), wt, env=env,
                                          timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
                (run_dir / f"failfirst-{attempt}-{i}.log").write_text(out)
                expected = (t.get("expected_failure") or "").strip()
                if code == 0:
                    problems.append(f"`{t.get('name')}` PASSED before any implementation, so it does not "
                                    "test the new behavior. Make it assert what the ticket asks for.")
                elif expected and expected.lower() not in out.lower():
                    problems.append(f"`{t.get('name')}` failed, but not with the expected failure "
                                    f"`{expected}`. Output:\n{tail(out, 30)}")
                evidence.append({"name": t.get("name"), "exit": code, "secs": round(secs)})
            log.add("fail_first", ok=not problems, tests=evidence)
            if not problems:
                locked = lock_files(wt, run_dir, files)
                plan["fail_first"] = evidence
                log.add("tests_written", plan=plan, locked=locked)
                return plan, locked
            feedback = "\n\n".join(problems)
        log.add("feedback", phase="tests", text=feedback)
    raise Stop(needs_human(repo, cfg, ticket, log, run_dir,
                           f"The test writer could not produce valid failing tests in {tries} attempts. "
                           f"Last feedback:\n\n{feedback}"))


# ----------------------------------------------------------------------- run

def run_ticket(repo: Path, cfg: dict, ticket: Ticket, roles: dict) -> int:
    run_dir = repo / ".factory" / "runs" / ticket.id
    log = SessionLog(run_dir)
    if log.last("pr") or log.last("needs_human"):
        print(f"[factory] {ticket.id} already finished ({run_dir}). Delete that folder to rerun.")
        return 0
    ensure_exclude(repo)
    if not log.last("start"):
        log.add("start", ticket=ticket.id, title=ticket.title, **roles)
        q = cfg["queue"]
        github_label(repo, cfg, ticket, q["running_label"], q["label"])
    else:
        log.add("resume", attempts_used=log.count("attempt"))

    wt, branch, base_sha = setup_worktree(repo, cfg, ticket, log)
    env = gate_env(cfg, repo)
    try:
        plan, locked = write_tests(repo, cfg, ticket, roles, wt, base_sha, run_dir, log, env)
    except Stop as stop:
        return stop.code

    out_dir = wt / OUT
    acceptance = [{"name": f"locked test: {t.get('name')}", "cmd": t["cmd"]}
                  for t in plan.get("tests", []) if t.get("cmd")]
    gates = acceptance + cfg.get("gate", [])
    final = [cfg["final"]] if cfg.get("final") else []
    max_attempts = int(cfg["run"]["max_attempts"])
    feedback = next((e["text"] for e in reversed(log.events())
                     if e["event"] == "feedback" and e.get("phase") != "tests"), "")
    result, review, gate_results = None, None, []

    while log.count("attempt") < max_attempts:
        attempt = log.count("attempt") + 1
        log.add("attempt", n=attempt)
        shutil.rmtree(out_dir, ignore_errors=True)
        out_dir.mkdir()

        prompt = render(load_prompt(repo, cfg, "implement"), ticket_id=ticket.id,
                        ticket_title=ticket.title, ticket_body=ticket.body, out_dir=OUT,
                        protected=protected_text(cfg), approach=plan.get("approach", ""),
                        test_plan=plan_md(plan), locked=", ".join(locked) or "none",
                        attempt=attempt, max_attempts=max_attempts,
                        extra=cfg["prompt"]["extra"].strip(),
                        feedback=feedback or "None. This is the first attempt.")
        call_agent(cfg, roles["implementer"], prompt, wt, run_dir, f"implement-{attempt}", log)
        result = read_json(out_dir / "result.json")
        if result:
            (run_dir / f"result-{attempt}.json").write_text(json.dumps(result, indent=2))
        status = (result or {}).get("status")
        if status in ("test_challenge", "blocked"):
            return needs_human(repo, cfg, ticket, log, run_dir,
                               f"Implementer reported **{status}**: {result.get('summary', '')}\n\n"
                               f"{result.get('notes', '')}")

        tampered = locked_violations(wt, locked)
        touched = protected_violations(wt, base_sha, cfg)
        if status != "done":
            feedback = f"You did not write a valid {OUT}/result.json with status done. Write it exactly as specified."
        elif tampered:
            restore_locked(wt, run_dir, locked)
            feedback = ("You changed locked tests written before implementation: " + ", ".join(tampered) +
                        ". The runner restored them. Make them pass without editing them; if one is wrong, "
                        "report status test_challenge with evidence.")
        elif touched:
            feedback = ("You changed protected paths, which the runner rejects: " + ", ".join(touched) +
                        ". Revert those files; if the change truly needs them, report status blocked.")
        elif changed_files(wt, base_sha) == sorted(locked) or not changed_files(wt, base_sha):
            feedback = "No implementation changes found. Implement the ticket."
        else:
            ok, gate_results, feedback = run_gates(gates, wt, cfg, env, log, run_dir, f"gates-{attempt}")
            if ok:
                (out_dir / "diff.patch").write_text(worktree_diff(wt, base_sha))
                (out_dir / "gates.md").write_text(gates_md(gate_results))
                (out_dir / "test_plan.json").write_text(json.dumps(plan, indent=2))
                before = snapshot_tree(wt)
                rprompt = render(load_prompt(repo, cfg, "review"), ticket_id=ticket.id,
                                 ticket_title=ticket.title, ticket_body=ticket.body, out_dir=OUT,
                                 base_sha=base_sha, test_plan=plan_md(plan),
                                 locked=", ".join(locked) or "none",
                                 extra=cfg["prompt"].get("review_extra", "").strip())
                call_agent(cfg, roles["reviewer"], rprompt, wt, run_dir, f"review-{attempt}", log)
                review = read_json(out_dir / "review.json")
                after = snapshot_tree(wt)
                git(["reset", "-q"], wt)
                if after != before:
                    restore_tree(wt, before)  # discard only the reviewer's edits
                    log.add("reviewer_modified_files")
                    return needs_human(repo, cfg, ticket, log, run_dir,
                                       "The reviewer changed files, which it must never do. Its edits were "
                                       "discarded; check the reviewer profile's permissions.")
                if review:
                    (run_dir / f"review-{attempt}.json").write_text(json.dumps(review, indent=2))
                if not review or review.get("verdict") not in ("pass", "changes"):
                    log.add("review_invalid")
                    return needs_human(repo, cfg, ticket, log, run_dir,
                                       "The reviewer did not write a valid review.json.")
                if review["verdict"] == "pass":
                    ok, final_results, feedback = run_gates(final, wt, cfg, env, log, run_dir, f"final-{attempt}")
                    if ok:
                        gate_results += final_results
                        return open_pr(repo, cfg, ticket, log, run_dir, wt, branch, base_sha,
                                       result, review, gate_results, roles, plan, locked)
                else:
                    feedback = "Reviewer requested changes:\n" + "\n".join(
                        f"- [{f.get('severity')}] {f.get('file', '')}:{f.get('line', '')} {f.get('issue', '')}"
                        f" Fix: {f.get('fix', '')}" for f in review.get("findings", [])
                        if f.get("severity") == "important")
        log.add("feedback", text=feedback)

    return needs_human(repo, cfg, ticket, log, run_dir,
                       f"{max_attempts} attempts failed. Last feedback:\n\n{feedback}")


def needs_human(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog, run_dir: Path, why: str) -> int:
    report = (f"# {ticket.id} needs you\n\n{why}\n\nSession log: `{log.path}`\n"
              f"Worktree and branch are kept for inspection.\n")
    (run_dir / "NEEDS_HUMAN.md").write_text(report)
    log.add("needs_human", reason=why.splitlines()[0][:200])
    if cfg["queue"]["type"] == "github" and ticket.id.startswith("issue-"):
        q = cfg["queue"]
        run_cmd(["gh", "issue", "comment", issue_number(ticket.id), "--body", report], repo)
        github_label(repo, cfg, ticket, q["needs_human_label"], q["running_label"], q["label"])
    print(f"\n[factory] {ticket.id} NEEDS HUMAN: {run_dir / 'NEEDS_HUMAN.md'}")
    return 2


# ------------------------------------------------------------------------ PR

def gates_md(results: list[dict]) -> str:
    return "\n".join(f"- {'✅' if r['exit'] == 0 else '❌'} {r['name']}: `{r['cmd']}` "
                     f"exit {r['exit']}, {fmt_secs(r['secs'])}"
                     + (f" ({r['summary']})" if r["summary"] else "") for r in results)


def pr_body(cfg: dict, ticket: Ticket, result: dict, review: dict, gate_results: list[dict],
            files: list[str], risk: str, attempts: int, roles: dict, sha: str,
            plan: dict, locked: dict) -> str:
    findings = review.get("findings", [])
    by = {s: [f for f in findings if f.get("severity") == s] for s in ("important", "nit", "pre-existing")}
    rows = "\n".join(f"| {c.get('criterion', '')} | {c.get('proof', '')} | {'✅' if c.get('met') else '❌'} |"
                     for c in result.get("criteria", [])) or "| (implementer listed no criteria) | | ❌ |"
    unmet = [c for c in result.get("criteria", []) if not c.get("met")]
    exceptions = []
    if unmet:
        exceptions.append(f"{len(unmet)} acceptance criteria reported unmet")
    if not review.get("scope_ok", True):
        exceptions.append("reviewer flagged scope beyond the ticket")
    if not review.get("spec_matches_request", True):
        exceptions.append("reviewer thinks the result may not match the request")
    if attempts > 1:
        exceptions.append(f"needed {attempts} attempts")
    if plan.get("mode") == "existing_coverage":
        exceptions.append("no new failing test written: test writer relied on existing coverage")
    if review.get("tests_strong") is False:
        exceptions.append("reviewer judged the locked tests weak")
    verdict = "Ready" if not exceptions else "Needs a look"
    if plan.get("mode") == "existing_coverage":
        first_tests = f"None. {plan.get('justification', '')}"
    else:
        passed = {r["name"].removeprefix("locked test: ") for r in gate_results
                  if r["name"].startswith("locked test: ") and r["exit"] == 0}
        first_tests = (f"{plan.get('approach', '')}\n\n| Test | Before implementation | After |\n|---|---|---|\n" +
                       "\n".join(f"| `{t.get('name')}` | ❌ failed (exit {t.get('exit')}) | "
                                 f"{'✅ passes' if t.get('name') in passed else '❌'} |"
                                 for t in plan.get("fail_first", [])) +
                       f"\n\nLocked files: {', '.join(f'`{f}`' for f in locked)}")
    nl = "\n"
    details = "\n\n".join(f"**{r['name']}** (`{r['cmd']}`)\n```\n{r['tail']}\n```" for r in gate_results)
    finding_lines = nl.join(f"- [{f.get('severity')}] `{f.get('file', '')}:{f.get('line', '')}` "
                            f"{f.get('issue', '')}" for f in findings) or "- none"
    closes = (f"Closes #{issue_number(ticket.id)}\n\n"
              if cfg["queue"]["type"] == "github" and ticket.id.startswith("issue-") else "")
    return f"""{closes}## {verdict} · risk: {risk} · revert: `git revert {sha[:10]}`

**{ticket.id}:** {ticket.title}
**Understood as:** {result.get('understood', '')}

### Tests written first ({roles['test_writer']})
{first_tests}

### Acceptance criteria → proof
| Criterion | Proof | |
|---|---|---|
{rows}

### Evidence (captured by the runner, not the agent)
{gates_md(gate_results)}

### Review ({roles['reviewer']})
{len(by['important'])} Important · {len(by['nit'])} Nit · {len(by['pre-existing'])} Pre-existing — {review.get('summary', '')}

**Exceptions:** {'; '.join(exceptions) if exceptions else 'none'}

<details><summary>Details: findings, changed files, gate output, implementer notes</summary>

#### Findings
{finding_lines}

#### Changed files ({len(files)})
{nl.join(f'- `{f}`' for f in files)}

#### Implementer summary ({roles['implementer']})
{result.get('summary', '')}

{result.get('notes', '')}

#### Gate output (tails)
{details}
</details>
"""


def open_pr(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog, run_dir: Path, wt: Path,
            branch: str, base_sha: str, result: dict, review: dict, gate_results: list[dict],
            roles: dict, plan: dict, locked: dict) -> int:
    files = changed_files(wt, base_sha)
    risk = classify_risk(files, cfg)
    names = sorted({cfg["agents"][roles[r]].get("name", roles[r]) for r in ("test_writer", "implementer", "reviewer")})
    subject = (f"{ticket.title} (#{issue_number(ticket.id)})" if ticket.id.startswith("issue-")
               else f"{ticket.id}: {ticket.title}")
    msg = (f"{subject}\n\n{result.get('summary', '')}\n\n"
           + "\n".join(f"Assisted-by: {n}" for n in names))
    git(["add", "-A"], wt)
    git(["-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", msg], wt)
    sha = git(["rev-parse", "HEAD"], wt)
    body = pr_body(cfg, ticket, result, review, gate_results, files, risk,
                   log.count("attempt"), roles, sha, plan, locked)
    (run_dir / "PR.md").write_text(body)

    mode, url = cfg["pr"]["mode"], ""
    has_remote = run_cmd(["git", "remote", "get-url", cfg["pr"]["remote"]], wt)[0] == 0
    if mode in ("auto", "github") and has_remote and shutil.which("gh"):
        code, out, _ = run_cmd(["git", "push", "-u", cfg["pr"]["remote"], branch], wt)
        if code == 0:
            base = git(["rev-parse", "--abbrev-ref", "HEAD"], repo) if not cfg["run"]["base"] else cfg["run"]["base"]
            code, out, _ = run_cmd(["gh", "pr", "create", "--head", branch, "--base", base,
                                    "--title", ticket.title if ticket.id.startswith("issue-")
                                    else f"{ticket.id}: {ticket.title}",
                                    "--body-file", str(run_dir / "PR.md")], wt)
            url = out.strip().splitlines()[-1] if code == 0 and out.strip() else ""
        if not url:
            log.add("pr_push_failed", output=tail(out, 20))
    log.add("pr", branch=branch, sha=sha, risk=risk, url=url or "local", files=len(files))
    github_label(repo, cfg, ticket, cfg["queue"]["review_label"], cfg["queue"]["running_label"])
    print(f"\n[factory] {ticket.id} done: {url or 'branch ' + branch + ' (local, PR body in ' + str(run_dir / 'PR.md') + ')'}")
    return 0


# ---------------------------------------------------------------- commands

def cmd_status(repo: Path) -> None:
    runs = sorted((repo / ".factory" / "runs").glob("*/log.jsonl"))
    if not runs:
        print("No runs yet.")
    for p in runs:
        log = SessionLog(p.parent)
        ev = log.events()
        state = ev[-1]["event"] if ev else "?"
        pr = log.last("pr")
        extra = f" {pr['url']} risk={pr['risk']}" if pr else ""
        print(f"{p.parent.name:14} {state:14} attempts={log.count('attempt')}{extra}")


def cmd_minutes(repo: Path, ticket_id: str, minutes: float, accepted: bool, note: str) -> None:
    path = repo / ".factory" / "metrics.csv"
    path.parent.mkdir(exist_ok=True)
    new = not path.exists()
    log = SessionLog(repo / ".factory" / "runs" / ticket_id)
    agent_secs = sum(e.get("secs", 0) for e in log.events() if e["event"] == "agent_end")
    with path.open("a", newline="") as f:
        w = csv.writer(f)
        if new:
            w.writerow(["date", "ticket", "your_minutes", "accepted", "attempts", "agent_minutes", "note"])
        w.writerow([dt.date.today().isoformat(), ticket_id, minutes, accepted,
                    log.count("attempt"), round(agent_secs / 60, 1), note])
    rows = list(csv.DictReader(path.open()))
    acc = [r for r in rows if r["accepted"] == "True"]
    total = sum(float(r["your_minutes"]) for r in rows)
    print(f"Logged. {len(acc)}/{len(rows)} accepted; "
          f"{total / max(len(acc), 1):.1f} of your minutes per accepted change.")


def main() -> int:
    ap = argparse.ArgumentParser(description="Personal software factory runner")
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("list")
    sub.add_parser("status")
    r = sub.add_parser("run")
    r.add_argument("ticket")
    n = sub.add_parser("next")
    for p in (r, n):
        p.add_argument("--test-writer")
        p.add_argument("--implementer")
        p.add_argument("--reviewer")
    m = sub.add_parser("minutes")
    m.add_argument("ticket")
    m.add_argument("minutes", type=float)
    m.add_argument("--accepted", action="store_true")
    m.add_argument("--note", default="")
    a = ap.parse_args()

    repo = Path(git(["rev-parse", "--show-toplevel"], Path.cwd()))
    if a.cmd == "status":
        cmd_status(repo)
        return 0
    if a.cmd == "minutes":
        cmd_minutes(repo, a.ticket, a.minutes, a.accepted, a.note)
        return 0
    cfg = load_config(repo)
    if a.cmd == "list":
        for t in ready_tickets(repo, cfg):
            print(f"{t.id:14} {t.title}")
        return 0
    roles = {"test_writer": a.test_writer or cfg["roles"]["test_writer"],
             "implementer": a.implementer or cfg["roles"]["implementer"],
             "reviewer": a.reviewer or cfg["roles"]["reviewer"]}
    if a.cmd == "next":
        ready = ready_tickets(repo, cfg)
        if not ready:
            print("No ready tickets.")
            return 0
        ticket = ready[0]
    elif cfg["queue"]["type"] == "github":
        ticket = None  # resolved below with the full thread
    else:
        ticket = next((t for t in all_tickets(repo, cfg) if t.id == a.ticket), None)
        if not ticket:
            raise SystemExit(f"{a.ticket} not found in the queue source.")
    if cfg["queue"]["type"] == "github":
        ticket = github_ticket(repo, ticket.id if ticket else a.ticket)
    return run_ticket(repo, cfg, ticket, roles)


if __name__ == "__main__":
    sys.exit(main())
