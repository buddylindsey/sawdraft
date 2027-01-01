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
  python3 tools/factory/factory.py resume 3 --note "approved: fixture must select the cabinet"
  python3 tools/factory/factory.py revise 3 --note "CI fails on the save test; find the cause"
  ... run issue-2 --test-writer codex --implementer codex --reviewer codex-review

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
    return "\n".join(text.rstrip().splitlines()[-lines:])[-12000:]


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
    "roles": {"test_writer": "codex", "implementer": "codex", "reviewer": "codex-review"},
    "tests": {"paths": ["tests/**", "test/**", "test_*", "*/test_*", "*_test.*", "*.test.*", "*.spec.*"],
              "max_attempts": 2, "max_revisions": 1, "check": [], "reproof_env": {},
              # Lines that name a failing test, for cargo, pytest and go. Any (?P<name>...) group works.
              "failure_patterns": [r"test (?P<name>\S+) \.\.\. FAILED",
                                   r"FAILED (?P<name>\S+::\S+)",
                                   r"--- FAIL: (?P<name>\S+)"],
              # Re-run one test by name, for the intermittent-failure check ("" disables reruns).
              "rerun": "", "rerun_count": 10},
    "protect": {"paths": ["factory.toml", "tools/factory/**", ".github/**"]},
    "risk": {"high": [], "low": ["docs/**", "*.md"]},
    "prompt": {"extra": ""},
    "pr": {"mode": "auto", "remote": "origin", "wait_for_ci": True, "ci_timeout_min": 60,
           "ci_start_wait_s": 30, "ci_poll_s": 30, "max_ci_rounds": 2, "revise_attempts": 2},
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
    required = cfg["pr"].get("required_checks", [])
    if not isinstance(required, list) or any(not isinstance(n, str) or not n.strip() for n in required):
        raise SystemExit("pr.required_checks must be a list of nonempty check names")
    if required and not cfg["pr"].get("wait_for_ci"):
        raise SystemExit("Configured required checks need pr.wait_for_ci = true")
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
        text = self.path.read_text()
        lines = text.splitlines()
        events = []
        for index, line in enumerate(lines):
            if not line.strip():
                continue
            try:
                events.append(json.loads(line))
            except json.JSONDecodeError:
                # status --wait can read while the writer is appending its last event.
                if index != len(lines) - 1 or text.endswith("\n"):
                    raise
        return events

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
    description: str | None = None  # Original GitHub description, without discussion.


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


def gh_json(args: list[str], repo: Path, expected: type):
    data, error = json_command(["gh", *args], repo)
    if error or not isinstance(data, expected):
        raise SystemExit(f"gh {shlex.join(args)}: {error or 'unexpected JSON response shape'}")
    return data


def valid_issue(i: object, comments: bool = False) -> bool:
    return (isinstance(i, dict) and type(i.get("number")) is int
            and isinstance(i.get("title"), str) and isinstance(i.get("body"), (str, type(None)))
            and (not comments or (i.get("state") in ("OPEN", "CLOSED")
                 and isinstance(i.get("comments"), list)
                 and all(isinstance(c, dict) and isinstance(c.get("body"), str)
                         and isinstance(c.get("createdAt"), str)
                         and isinstance(c.get("author"), (dict, type(None))) for c in i["comments"]))))


def issue_deps(body: str) -> tuple[str, ...]:
    """'Depends on #12, #15' (or Dependencies:/Blocked by:) lines become dependencies.
    Full issue URLs (https://github.com/o/r/issues/12) count too."""
    nums = [n for line in DEP_LINE.findall(body or "") for n in re.findall(r"(?:#|/issues/)(\d+)", line)]
    return tuple(dict.fromkeys(f"issue-{n}" for n in nums))


def issue_number(ticket_id: str) -> str:
    return ticket_id.removeprefix("issue-").lstrip("#")


def github_tickets(repo: Path, q: dict) -> list[Ticket]:
    issues = gh_json(["issue", "list", "--label", q["label"], "--state", "open",
                      "--json", "number,title,body", "--limit", "100"], repo, list)
    if not all(valid_issue(i) for i in issues):
        raise SystemExit("GitHub returned invalid issue-list metadata")
    return [Ticket(f"issue-{i['number']}", i["title"], i.get("body") or "", "ready",
                   issue_deps(i.get("body") or "")) for i in sorted(issues, key=lambda i: i["number"])]


def github_ticket(repo: Path, ticket_id: str) -> Ticket:
    """The full issue for a run: title, body and every comment, so answers given in
    the issue thread (an async grill-me) reach the agents."""
    i = gh_json(["issue", "view", issue_number(ticket_id), "--json", "number,title,body,comments,state"], repo, dict)
    if not valid_issue(i, comments=True):
        raise SystemExit("GitHub returned invalid issue metadata")
    thread = "\n\n".join(f"**{(c.get('author') or {}).get('login', '?')}** ({c.get('createdAt', '')[:10]}):\n"
                          f"{c.get('body', '')}" for c in i.get("comments", []))
    description = i.get("body") or ""
    body = (f"GitHub issue #{i['number']} ({i['state'].lower()})\n\n{description}"
            + (f"\n\n### Discussion on the issue\n\n{thread}" if thread else ""))
    return Ticket(f"issue-{i['number']}", i["title"], body, "ready", issue_deps(description), description)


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


# ------------------------------------------------------------ issue messages
# Everything the factory posts on an issue is written for a person reading it on
# GitHub: a plain headline, what it needs from you, short bullets, the next
# command, and the agents' full text folded away.

def is_issue(cfg: dict, ticket: Ticket) -> bool:
    return cfg["queue"]["type"] == "github" and ticket.id.startswith("issue-")


def cli_ref(ticket: Ticket) -> str:
    """How you name this ticket on the factory command line."""
    return issue_number(ticket.id) if ticket.id.startswith("issue-") else ticket.id


def first_sentence(text: str, limit: int = 220) -> str:
    flat = " ".join((text or "").split())
    m = re.match(r"(.+?[.!?])(\s|$)", flat)
    out = m.group(1) if m else flat
    return out if len(out) <= limit else out[:limit - 1].rstrip() + "…"


def folded(summary: str, text: str) -> str:
    text = (text or "").strip()
    return f"<details>\n<summary>{summary}</summary>\n\n{text}\n\n</details>" if text else ""


def post_comment(repo: Path, cfg: dict, ticket: Ticket, body: str) -> None:
    if not is_issue(cfg, ticket):
        return
    code, out, _ = run_cmd(["gh", "issue", "comment", issue_number(ticket.id), "--body", body], repo)
    if code:
        print(f"[factory] warning: could not comment on #{issue_number(ticket.id)}: {tail(out, 3)}")


def factory_cmd(*args: str) -> str:
    return "python3 tools/factory/factory.py " + " ".join(args)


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
            # Closed as "not planned" or "duplicate" is not a finished dependency.
            if dep not in states:
                info = gh_json(["issue", "view", issue_number(dep), "--json", "state,stateReason"], repo, dict)
                if info.get("state") not in ("OPEN", "CLOSED") or "stateReason" not in info:
                    raise SystemExit("GitHub returned invalid dependency metadata")
                states[dep] = (f"{info.get('state')}:{info.get('stateReason') or 'UNKNOWN'}").upper()
            return states[dep] == "CLOSED:COMPLETED"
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
    # Run artifacts live at <control repo>/.factory/runs/<ticket>.
    env = {**gate_env(cfg, run_dir.parents[2]),
           **{k: str(v) for k, v in prof.get("env", {}).items()}}
    log.add("agent_start", step=step, agent=name)
    code, out, secs = run_cmd(argv, cwd, env=env, stdin=stdin,
                              timeout=int(cfg["run"]["agent_timeout_min"]) * 60)
    (run_dir / f"{step}.agent.log").write_text(out)
    metadata = agent_metadata(out, prof)
    role = {"tests": "test_writer", "implement": "implementer", "review": "reviewer"}.get(step.split("-")[0], step)
    log.add("agent_end", step=step, agent=name, role=role, exit=code, secs=round(secs, 3), **metadata)
    return code


USAGE_FIELDS = ("input_tokens", "cached_input_tokens", "uncached_input_tokens", "output_tokens", "total_tokens")


def agent_metadata(output: str, profile: dict) -> dict:
    """Prefer Codex turn usage once; human footer and cumulative events are alternatives."""
    metadata, turns, seen = {}, [], set()
    epoch = 0
    for line in output.splitlines():
        try:
            event = json.loads(line)
        except (ValueError, TypeError):
            continue
        if not isinstance(event, dict):
            continue
        kind = event.get("type")
        if kind == "thread.started" and isinstance(event.get("thread_id"), str):
            metadata["session_id"] = event["thread_id"]
        if kind in ("thread.started", "turn.started") and isinstance(event.get("model"), str):
            metadata["model"] = event["model"]
        if kind == "turn.started":
            epoch += 1
        if kind == "turn.completed" and isinstance(event.get("usage"), dict):
            identity = event.get("turn_id") or event.get("id") or (f"epoch:{epoch}" if epoch else None)
            if identity is not None and str(identity) in seen:
                continue
            if identity is not None:
                seen.add(str(identity))
            turns.append(event["usage"])
    if turns:
        usage = {}
        for key in ("input_tokens", "cached_input_tokens", "output_tokens"):
            values = [turn.get(key) for turn in turns]
            usage[key] = sum(values) if all(type(v) is int and v >= 0 for v in values) else None
        inp, cached, out = (usage[k] for k in ("input_tokens", "cached_input_tokens", "output_tokens"))
        if inp is not None and cached is not None and cached > inp:
            usage["cached_input_tokens"] = cached = None
        usage["uncached_input_tokens"] = inp - cached if inp is not None and cached is not None else None
        usage["total_tokens"] = inp + out if inp is not None and out is not None else None
        metadata.update(usage=usage, usage_source="codex.turn.completed")
        if usage["total_tokens"] is not None:
            metadata["reported_tokens"] = usage["total_tokens"]
    else:
        found = re.search(r"^tokens used\s*\n([\d,]+)", output, re.M)
        if found:
            metadata["reported_tokens"] = int(found[1].replace(",", ""))
            metadata["usage_source"] = "cli.footer"
    for key, pattern in (("model", r"^model: (\S+)"), ("session_id", r"^session id: (\S+)")):
        found = re.search(pattern, output, re.M)
        if found:
            metadata.setdefault(key, found[1])
    argv = shlex.split(profile.get("cmd", ""))
    for i, arg in enumerate(argv[:-1]):
        if arg == "--model" or (arg == "-m" and Path(argv[0]).name == "codex"):
            metadata.setdefault("model", argv[i + 1])
    return metadata


def aggregate_usage(agents: list[dict]) -> tuple[dict, dict]:
    """Known subtotals plus coverage counts; unknown is never zero or a full-run total."""
    totals, coverage = {}, {}
    for key in USAGE_FIELDS:
        values = [(a.get("usage") or {}).get(key) for a in agents]
        known = [v for v in values if type(v) is int and v >= 0]
        totals[key] = sum(known) if known else None
        coverage[key] = len(known)
    return totals, coverage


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
    return path.read_text() + "\n\n" + cfg.get("prompt", {}).get("common_extra", "").strip()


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


def failed_tests(output: str, cfg: dict) -> list[str]:
    """Names of failing tests found in command output (cargo, pytest, go by default)."""
    names: list[str] = []
    for pattern in cfg["tests"].get("failure_patterns", []):
        for m in re.finditer(pattern, output):
            name = m.group("name") if "name" in m.re.groupindex else m.group(0)
            if name not in names:
                names.append(name)
    return names


def pending_checks_md(cfg: dict) -> str:
    lines = ["## Checks the coordinator will run after a passing review",
             "These are pending, not failed or waived. Do not request another implementation "
             "round solely because their results are not available yet. Flag concrete defects "
             "or missing ticket-specific evidence as usual."]
    if cfg.get("final"):
        lines.append(f"- Local: `{cfg['final']['cmd']}`")
    if cfg["pr"].get("wait_for_ci") and cfg["pr"].get("mode") != "local":
        required = cfg["pr"].get("required_checks", [])
        lines.append("- PR CI on the published commit: " + (", ".join(required) or "all reported checks"))
    return "\n".join(lines)


def verification_problem(cmd: str, output: str) -> str:
    """Cargo can exit zero for a typoed filter. Require executed tests as evidence.
    Also recognize libtest output from wrapper scripts; other commands need no test count.
    """
    plain = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "", output)
    counts = re.findall(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed", plain)
    if counts:
        if any(int(failed) for _, failed in counts):
            return "verification reported failing tests"
        return "" if sum(int(passed) for passed, _ in counts) else "no passing tests executed; check the test filter"
    try:
        words = shlex.split(cmd)
    except ValueError:
        words = []
    for i, word in enumerate(words):
        if Path(word).name not in ("cargo", "cargo.exe"):
            continue
        rest = words[i + 1:]
        if rest and rest[0].startswith("+"):
            rest = rest[1:]
        while rest and rest[0].startswith("-") and rest[0] != "--":
            option, rest = rest[0], rest[1:]
            if option in ("--color", "--config", "-C", "-Z") and rest:
                rest = rest[1:]
        if rest and rest[0] in ("test", "t"):
            return "Cargo verification produced no test-result summary; run tests and retain their output"
    return ""


def run_gates(gates: list[dict], wt: Path, cfg: dict, env: dict, log: SessionLog,
              run_dir: Path, label: str) -> tuple[bool, list[dict], str]:
    """Run gates in order; stop at the first failure. Every failing test name is logged,
    so a test that fails now and passes later in the same run is never forgotten."""
    results = []
    for g in gates:
        code, out, secs = run_cmd(g["cmd"], wt, env=env,
                                  timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
        if code == 0 and g.get("verification"):
            problem = verification_problem(g["cmd"], out)
            if problem:
                code, out = 1, out + f"\n[factory] {problem}\n"
        name = g.get("name", g["cmd"])
        log_path = run_dir / f"{label}-{re.sub(r'[^a-z0-9]+', '-', name.lower())}.log"
        log_path.write_text(out)
        r = {"name": name, "cmd": g["cmd"], "exit": code, "secs": round(secs),
             "summary": summarize(out, g.get("summary")), "tail": tail(out, 40)}
        results.append(r)
        log.add("gate", label=label, name=name, exit=code, secs=round(secs), summary=r["summary"])
        if code:
            r["failed_tests"] = failed_tests(out, cfg)
            if r["failed_tests"]:
                log.add("test_failures", label=label, gate=name, names=r["failed_tests"])
            return False, results, f"Gate `{name}` (`{g['cmd']}`) failed with exit {code}. Full log: {log_path}\n{tail(out)}"
    return True, results, ""


# ---------------------------------------------------- intermittent failures

def earlier_failures(log: SessionLog, plan: dict) -> list[str]:
    """Tests that failed at some point in this run, other than the locked tests (which
    are supposed to fail until the implementation exists)."""
    locked_names = {t.get("name") for t in plan.get("tests", [])}
    names: list[str] = []
    for e in log.events():
        if e["event"] == "test_failures":
            for n in e.get("names", []):
                short = n.rsplit("::", 1)[-1]
                if n not in names and n not in locked_names and short not in locked_names:
                    names.append(n)
    return names


def rerun(cfg: dict, where: Path, env: dict, name: str, times: int, run_dir: Path, label: str) -> tuple[int, int]:
    """Run one test `times` times; returns (failures, runs that actually ran it)."""
    template = cfg["tests"].get("rerun", "")
    failures = ran = 0
    out_all = []
    for _ in range(times):
        code, out, _ = run_cmd(template.replace("{name}", shlex.quote(name)), where, env=env,
                               timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
        out_all.append(out)
        if name.rsplit("::", 1)[-1] in out:
            ran += 1
            failures += code != 0
    (run_dir / f"{label}-{re.sub(r'[^A-Za-z0-9]+', '-', name)[:80]}.log").write_text("\n\n".join(out_all))
    return failures, ran


def check_intermittent(repo: Path, cfg: dict, wt: Path, base_sha: str, env: dict, log: SessionLog,
                       run_dir: Path, plan: dict, attempt: int) -> tuple[str, list[str], str]:
    """Green after red is never green. Every test that failed earlier in this run and
    passes now is re-run many times on the branch; if it still fails sometimes, it is
    re-run on the base commit to learn whether this change caused it.
    Returns (verdict, bullets, feedback): verdict is "clean", "branch" (this change made it
    intermittent), "base" (already intermittent before this change) or "unchecked"."""
    events = log.events()
    # A test you were told was already flaky on base, and resumed past, is noted, not re-litigated.
    acknowledged = set()
    for i, e in enumerate(events):
        if e["event"] == "flake_check" and e.get("verdict") == "base" and any(
                later["event"] == "human_resume" for later in events[i + 1:]):
            acknowledged.add(e.get("name"))
    names = [n for n in earlier_failures(log, plan)
             if n not in acknowledged
             and not any(e["event"] == "flake_check" and e.get("name") == n and e.get("verdict") == "clean"
                         and e.get("attempt") == attempt for e in events)]
    known = [f"`{n}` is intermittent on the base commit too (you resumed past it; track it separately)"
             for n in sorted(acknowledged)]
    if not names:
        return "clean", known, ""
    times = int(cfg["tests"].get("rerun_count", 10))
    if not cfg["tests"].get("rerun"):
        log.add("flake_check", names=names, verdict="unchecked", attempt=attempt)
        return "unchecked", [f"`{n}` failed earlier in this run and passed later (not re-run: "
                             "no [tests] rerun command configured)" for n in names], ""
    bullets, branch_bad, base_bad = [], [], []
    for n in names:
        fails, ran = rerun(cfg, wt, env, n, times, run_dir, f"rerun-{attempt}")
        if ran == 0:
            log.add("flake_check", name=n, verdict="unrunnable", attempt=attempt)
            bullets.append(f"`{n}` failed earlier in this run; the re-run command could not find it")
            continue
        if fails == 0:
            log.add("flake_check", name=n, verdict="clean", runs=ran, attempt=attempt)
            bullets.append(f"`{n}` failed earlier in this run, then passed {ran} of {ran} re-runs")
            continue
        branch_bad.append((n, fails, ran))
    bullets += known
    if not branch_bad:
        return "clean", bullets, ""
    probe = run_dir / f"flake-base-{attempt}"
    shutil.rmtree(probe, ignore_errors=True)
    git(["worktree", "add", "--detach", str(probe), base_sha], repo)
    try:
        probe_env = proof_env(cfg, repo, wt, env)
        for n, fails, ran in branch_bad:
            bfails, bran = rerun(cfg, probe, probe_env, n, times, run_dir, f"rerun-base-{attempt}")
            verdict = "base" if bfails else "branch"
            log.add("flake_check", name=n, verdict=verdict, branch_failures=fails, runs=ran,
                    base_failures=bfails, base_runs=bran, attempt=attempt)
            line = f"`{n}` failed {fails} of {ran} re-runs on this branch and {bfails} of {bran} on the base commit"
            bullets.append(line)
            if bfails:
                base_bad.append(line)
    finally:
        run_cmd(["git", "worktree", "remove", "--force", str(probe)], repo)
    if base_bad:
        return "base", bullets, ""
    feedback = ("Intermittent test failure caused by this change. These tests fail some of the time on "
                "your branch but never on the base commit:\n" + "\n".join(f"- {b}" for b in bullets) +
                "\nFind the cause (timing, background work, shared state, temp files, ordering). Do not "
                "retry until it is green, and do not weaken the test; explain the cause in notes.")
    return "branch", bullets, feedback


def run_history_md(log: SessionLog) -> str:
    """What happened earlier in this run, for the reviewer and the PR: failures that later
    went green are findings until explained."""
    lines = []
    for e in log.events():
        if e["event"] == "test_failures":
            lines.append(f"- {e.get('label')}: `{e.get('gate')}` failed; failing tests: "
                         + ", ".join(f"`{n}`" for n in e.get("names", [])))
        elif e["event"] == "flake_check" and e.get("verdict") != "unchecked":
            lines.append(f"- re-run check of `{e.get('name')}`: {e.get('verdict')}"
                         + (f" ({e.get('branch_failures', 0)}/{e.get('runs', 0)} failed on the branch, "
                            f"{e.get('base_failures', 0)}/{e.get('base_runs', 0)} on base)"
                            if e.get("verdict") in ("branch", "base") else
                            f" ({e.get('runs', 0)} clean re-runs)" if e.get("runs") else ""))
        elif e["event"] == "ci_failed":
            lines.append(f"- GitHub CI failed on the PR; failing tests: "
                         + (", ".join(f"`{n}`" for n in e.get("names", [])) or "see the CI log"))
        elif e["event"] in ("human_resume", "reopened"):
            lines.append(f"- {'the human' if e['event'] == 'human_resume' else 'sent back'}: {e.get('note', '')}")
    return "\n".join(lines)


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


def proof_env(cfg: dict, repo: Path, wt: Path, env: dict) -> dict:
    """One baseline cache, separate from candidate artifacts, including initial proof."""
    return {**env, **{k: str(v).replace("{worktree}", str(wt)).replace("{repo}", str(repo))
                     for k, v in cfg["tests"].get("reproof_env", {}).items()}}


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


def verification_ticket(ticket: Ticket) -> bool:
    """Explicit ticket opt-in; a worker cannot waive fail-first for a feature or bug."""
    description = ticket.description if ticket.description is not None else ticket.body
    fence = None
    for line in description.splitlines():
        boundary = re.match(r"^ {0,3}(`{3,}|~{3,})(.*)$", line)
        if fence:
            if (boundary and boundary[1][0] == fence[0]
                    and len(boundary[1]) >= len(fence) and not boundary[2].strip()):
                fence = None
            continue
        if boundary:
            fence = boundary[1]
        elif re.fullmatch(r" {0,3}(?:\*\*)?Work type:(?:\*\*)?[ \t]*verification[ \t]*", line, re.I):
            return True
    return False


def plan_md(plan: dict) -> str:
    if plan.get("mode") == "verification":
        return ("Verification of existing behavior (no fail-first claim). "
                f"{plan.get('justification', '')}\n" + "\n".join(
                    f"- `{t.get('name')}`: `{t.get('cmd')}` (must pass)"
                    for t in plan.get("tests", [])))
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


def budget(cfg: dict, log: SessionLog, phase: str) -> int:
    """Attempts allowed for a phase: the config value plus extras granted by `resume`."""
    base = int(cfg["tests"]["max_attempts"] if phase == "tests" else cfg["run"]["max_attempts"])
    return base + sum(int(e.get("extra", 0)) for e in log.events()
                      if e["event"] == "budget" and e.get("phase") == phase)


def run_state(log: SessionLog) -> str | None:
    """Publication is not completion: a pushed PR can still be waiting on CI."""
    events = log.events()
    for e in reversed(events):
        if e["event"] == "completed":
            return "pr"
        if e["event"] in ("ready_to_publish", "publication_pending", "ci_pending"):
            return "publishing"
        if e["event"] == "pr" and any(x["event"] == "ready_to_publish" for x in events):
            return "publishing"
        if e["event"] in ("pr", "needs_human", "human_resume", "reopened"):
            return e["event"]
    return None


def prove_fail_first(plan: dict, where: Path, cfg: dict, env: dict, run_dir: Path,
                     label: str) -> tuple[list[str], list[dict]]:
    """Run each planned test in `where`; each must fail, with the expected text if given."""
    problems, evidence = [], []
    for i, t in enumerate(plan.get("tests", []), 1):
        code, out, secs = run_cmd(t.get("cmd", "false"), where, env=env,
                                  timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
        (run_dir / f"{label}-{i}.log").write_text(out)
        expected = (t.get("expected_failure") or "").strip()
        if code == 0:
            problems.append(f"`{t.get('name')}` PASSED without the implementation, so it does not "
                            "test the new behavior. Make it assert what the ticket asks for.")
        elif expected and expected.lower() not in out.lower():
            problems.append(f"`{t.get('name')}` failed, but not with the expected failure "
                            f"`{expected}`. Output:\n{tail(out, 30)}")
        evidence.append({"name": t.get("name"), "exit": code, "secs": round(secs)})
    return problems, evidence


def lock_time_checks(cfg: dict, wt: Path, env: dict, run_dir: Path, label: str) -> str:
    """[tests] check: commands the new tests must pass before they are locked (e.g. a
    format check), so the implementer never inherits a locked file it cannot fix."""
    for i, cmd in enumerate(cfg["tests"].get("check", []), 1):
        code, out, _ = run_cmd(cmd, wt, env=env, timeout=int(cfg["run"]["gate_timeout_min"]) * 60)
        (run_dir / f"{label}-check-{i}.log").write_text(out)
        if code:
            return f"Your test files fail the repository check `{cmd}` (exit {code}). Fix them:\n{tail(out, 30)}"
    return ""


def write_tests(repo: Path, cfg: dict, ticket: Ticket, roles: dict, wt: Path, base_sha: str,
                run_dir: Path, log: SessionLog, env: dict) -> tuple[dict, dict]:
    """Test-writer phase: decide the approach and write tests that fail for the right reason.
    The runner proves they fail, then locks them. Returns (plan, locked)."""
    done = log.last("tests_written")
    if done:
        if done["plan"].get("mode") == "verification" and not verification_ticket(ticket):
            raise Stop(needs_human(repo, cfg, ticket, log, run_dir,
                headline="the saved verification plan lacks an explicit ticket opt-in",
                ask="Confirm verification in the original issue description, or restart this ticket with fail-first tests.",
                what="Discussion and code examples cannot authorize a verification plan, including on resume."))
        return done["plan"], done["locked"]
    out_dir = wt / OUT
    allowed = cfg["tests"]["paths"]
    tries = budget(cfg, log, "tests")
    feedback = next((e["text"] for e in reversed(log.events())
                     if e["event"] == "feedback" and e.get("phase") == "tests"), "")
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
            raise Stop(needs_human(
                repo, cfg, ticket, log, run_dir,
                headline="the test writer has a question about the ticket",
                ask=plan.get("human_question") or first_sentence(plan.get("justification", ""))
                or "Clarify what the ticket should do.",
                what="Before writing any tests, it found the ticket ambiguous or contradictory. "
                     "Answer in the issue (comments reach every agent) or in your resume note.",
                detail=f"{plan.get('justification', '')}\n\n{plan.get('approach', '')}"))
        if mode not in ("failing_tests", "existing_coverage", "verification"):
            feedback = f"You did not write a valid {OUT}/test_plan.json. Write it exactly as specified."
            log.add("feedback", phase="tests", text=feedback)
            continue

        files = changed_files(wt, base_sha)
        outside = [f for f in files if not matches(f, allowed)]
        bad = sorted(set(outside + protected_violations(wt, base_sha, cfg)))
        if bad:
            feedback = (f"You may only change test files matching {', '.join(allowed)}, and never "
                        f"protected paths. Revert these: {', '.join(bad)}.")
        elif mode == "verification":
            tests = plan.get("tests")
            if not verification_ticket(ticket):
                feedback = "Verification mode requires an explicit `Work type: verification` line in the ticket."
            elif not plan.get("justification") or not isinstance(tests, list) or not tests or any(
                    not isinstance(t, dict) or not isinstance(t.get("cmd"), str) or not t["cmd"].strip()
                    for t in tests):
                feedback = "Verification needs a justification and at least one focused check command in tests[]."
            else:
                checks = [{"name": f"verification-{i}", "cmd": t["cmd"], "verification": True}
                          for i, t in enumerate(tests, 1)]
                ok, evidence, feedback = run_gates(checks, wt, cfg, env, log, run_dir, f"verification-{attempt}")
                if ok:
                    feedback = lock_time_checks(cfg, wt, env, run_dir, f"tests-{attempt}")
                    if not feedback:
                        locked = lock_files(wt, run_dir, files)
                        plan["verification"] = evidence
                        log.add("tests_written", plan=plan, locked=locked)
                        return plan, locked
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
            problems, evidence = prove_fail_first(plan, wt, cfg, proof_env(cfg, repo, wt, env), run_dir, f"failfirst-{attempt}")
            log.add("fail_first", ok=not problems, tests=evidence)
            if not problems:
                problems = [p for p in [lock_time_checks(cfg, wt, env, run_dir, f"tests-{attempt}")] if p]
            if not problems:
                locked = lock_files(wt, run_dir, files)
                plan["fail_first"] = evidence
                log.add("tests_written", plan=plan, locked=locked)
                return plan, locked
            feedback = "\n\n".join(problems)
        log.add("feedback", phase="tests", text=feedback)
    raise Stop(needs_human(
        repo, cfg, ticket, log, run_dir,
        headline="the test writer couldn't write tests that prove the change",
        ask="Is the ticket clear and small enough to test? Clarify or split it, then resume.",
        what=f"It tried {tries} times. Last problem: {first_sentence(feedback)}",
        detail=feedback))


def tree_changes(wt: Path, before: str, after: str) -> list[str]:
    return [f for f in git(["diff", "--name-only", before, after], wt).splitlines() if f]


def revise_tests(repo: Path, cfg: dict, ticket: Ticket, roles: dict, wt: Path, base_sha: str,
                 run_dir: Path, log: SessionLog, env: dict, plan: dict, locked: dict,
                 result: dict) -> tuple[dict, dict, str]:
    """The implementer challenged a locked test. The test writer either revises its tests
    (re-proven to fail against the base commit, then re-locked) or keeps them and explains
    why. Returns (plan, locked, feedback for the implementer)."""
    n = log.count("auto_test_revision") + 1
    challenge = f"{result.get('summary', '')}\n\n{result.get('notes', '')}".strip()
    log.add("auto_test_revision", n=n, challenge=challenge[:500])
    out_dir = wt / OUT
    shutil.rmtree(out_dir, ignore_errors=True)
    out_dir.mkdir()
    allowed = cfg["tests"]["paths"]
    before = snapshot_tree(wt)
    git(["reset", "-q"], wt)
    prompt = render(load_prompt(repo, cfg, "tests_revise"), ticket_id=ticket.id, ticket_title=ticket.title,
                    ticket_body=ticket.body, out_dir=OUT, test_paths=", ".join(allowed),
                    protected=protected_text(cfg), test_plan=plan_md(plan),
                    locked=", ".join(locked), challenge=challenge,
                    extra=cfg["prompt"].get("tests_extra", "").strip())
    call_agent(cfg, roles["test_writer"], prompt, wt, run_dir, f"tests-revise-{n}", log)
    new_plan = read_json(out_dir / "test_plan.json") or {}
    (run_dir / f"test_plan-revise-{n}.json").write_text(json.dumps(new_plan, indent=2))
    after = snapshot_tree(wt)
    git(["reset", "-q"], wt)
    changed = tree_changes(wt, before, after)
    bad = [f for f in changed if not matches(f, allowed) or matches(f, cfg["protect"]["paths"])]
    if bad:
        restore_tree(wt, before)
        raise Stop(needs_human(
            repo, cfg, ticket, log, run_dir,
            headline="a challenged test needs your call",
            ask="Is the challenged test wrong? Fix it in the worktree and accept it, or say it stands.",
            what="The implementer says a locked test is wrong: " + first_sentence(result.get("summary", ""))
                 + " The test writer's fix also changed non-test files, so the runner discarded it.",
            bullets=[f"Discarded changes to: {', '.join(bad)}"],
            detail=challenge, options=[factory_cmd("resume", cli_ref(ticket), '--note "the challenged test is correct; make it pass"'),
                         factory_cmd("resume", cli_ref(ticket), '--note "<what you fixed>" --accept-test-revision')]))

    if new_plan.get("decision") == "kept":
        if changed:
            restore_tree(wt, before)
        note = new_plan.get("revision_note", "")
        log.add("test_revision_declined", note=note[:500])
        return plan, locked, ("The test writer reviewed your test_challenge and kept the locked tests: "
                              f"{note}\nMake them pass. If you still believe a test is wrong, report "
                              "test_challenge again with new evidence; it will go to the human.")

    if new_plan.get("mode") != "failing_tests" or not new_plan.get("tests") or not changed:
        restore_tree(wt, before)
        raise Stop(needs_human(
            repo, cfg, ticket, log, run_dir,
            headline="a challenged test needs your call",
            ask="Is the challenged test wrong? Fix it in the worktree and accept it, or say it stands.",
            what="The implementer says a locked test is wrong: " + first_sentence(result.get("summary", ""))
                 + " The test writer did not produce a usable answer.",
            detail=challenge, options=[factory_cmd("resume", cli_ref(ticket), '--note "the challenged test is correct; make it pass"'),
                         factory_cmd("resume", cli_ref(ticket), '--note "<what you fixed>" --accept-test-revision')]))

    # Re-prove fail-first against the base commit: the revised tests, without the implementation.
    probe = run_dir / f"reproof-{n}"
    shutil.rmtree(probe, ignore_errors=True)
    git(["worktree", "add", "--detach", str(probe), base_sha], repo)
    try:
        test_files = [f for f in worktree_diff(wt, base_sha, "--name-only").splitlines()
                      if f and matches(f, allowed)]
        for f in test_files:
            (probe / f).parent.mkdir(parents=True, exist_ok=True)
            if (wt / f).is_file():
                shutil.copy2(wt / f, probe / f)
        probe_env = proof_env(cfg, repo, wt, env)
        problems, evidence = prove_fail_first(new_plan, probe, cfg, probe_env, run_dir, f"refailfirst-{n}")
    finally:
        run_cmd(["git", "worktree", "remove", "--force", str(probe)], repo)
    problems = problems or [p for p in [lock_time_checks(cfg, wt, env, run_dir, f"revise-{n}")] if p]
    log.add("fail_first", ok=not problems, tests=evidence, revision=n)
    if problems:
        restore_tree(wt, before)
        raise Stop(needs_human(
            repo, cfg, ticket, log, run_dir,
            headline="a challenged test needs your call",
            ask="Is the challenged test wrong? Fix it in the worktree and accept it, or say it stands.",
            what="The implementer says a locked test is wrong: " + first_sentence(result.get("summary", ""))
                 + " The test writer revised it, but the revision passes even without the change, "
                   "so it no longer proves anything and was discarded.",
            bullets=[first_sentence(p) for p in problems],
            detail=challenge + "\n\n" + "\n\n".join(problems), options=[factory_cmd("resume", cli_ref(ticket), '--note "the challenged test is correct; make it pass"'),
                         factory_cmd("resume", cli_ref(ticket), '--note "<what you fixed>" --accept-test-revision')]))
    new_locked = lock_files(wt, run_dir, sorted(set(locked) | set(changed)))
    new_plan["fail_first"] = evidence
    new_plan.setdefault("approach", plan.get("approach", ""))
    log.add("test_revision", files=changed, by="test_writer", note=new_plan.get("revision_note", "")[:500])
    log.add("tests_written", plan=new_plan, locked=new_locked)
    return new_plan, new_locked, ("The locked tests were revised after your test_challenge: "
                                  f"{new_plan.get('revision_note', '')}\nThey are locked again. Continue "
                                  "from your existing implementation; do not start over.")


def resume_ticket(repo: Path, cfg: dict, ticket: Ticket, roles: dict, note: str, extra: int,
                  accept_test_revision: bool) -> int:
    """Continue a run that stopped for you, after you decided what to do."""
    run_dir = repo / ".factory" / "runs" / ticket.id
    log = SessionLog(run_dir)
    if run_state(log) != "needs_human":
        raise SystemExit(f"{ticket.id} is not waiting on you (state: {run_state(log) or 'not started'}).")
    stamp = dt.datetime.now().strftime("%Y%m%dT%H%M%S")
    stop = run_dir / "NEEDS_HUMAN.md"
    if stop.exists():
        stop.rename(run_dir / f"RESOLVED_NEEDS_HUMAN-{stamp}.md")
    phase = "implement" if log.last("tests_written") else "tests"
    if accept_test_revision:
        written = log.last("tests_written")
        if not written:
            raise SystemExit("There are no locked tests yet; nothing to accept.")
        wt = Path(log.last("worktree")["path"])
        changed = locked_violations(wt, written["locked"])
        if not changed:
            print("[factory] warning: --accept-test-revision, but no locked file differs from its lock.")
        new_locked = lock_files(wt, run_dir, list(written["locked"]))
        log.add("test_revision", files=changed, by="human", note=note[:500])
        log.add("tests_written", plan=written["plan"], locked=new_locked)
    log.add("budget", phase=phase, extra=extra)
    log.add("human_resume", note=note, phase=phase)
    log.add("feedback", phase="tests" if phase == "tests" else "implement",
            text=f"The run stopped and the human decided: {note}\nContinue from the existing work; "
                 "do not start over.")
    q = cfg["queue"]
    github_label(repo, cfg, ticket, q["running_label"], q["needs_human_label"])
    post_comment(repo, cfg, ticket,
                 f"### Continuing after your decision\n\n> {note}\n\n"
                 f"The factory resumed with {extra} more attempt{'s' if extra != 1 else ''}"
                 + (" and your edits to the locked tests accepted" if accept_test_revision else "")
                 + ". It will comment again when the PR is ready or if it needs you.")
    return run_ticket(repo, cfg, ticket, roles)


def revise_ticket(repo: Path, cfg: dict, ticket: Ticket, roles: dict, note: str, extra: int) -> int:
    """Send a ticket whose PR is open back to work: same branch, same PR."""
    run_dir = repo / ".factory" / "runs" / ticket.id
    log = SessionLog(run_dir)
    state = run_state(log)
    has_pr = any(e["event"] == "pr" for e in log.events())
    if not has_pr or state not in ("pr", "needs_human"):
        raise SystemExit(f"{ticket.id} has no open PR to revise (state: {state or 'not started'}). "
                         "Use resume for a run that stopped before its PR.")
    worktree = log.last("worktree")
    wt, branch = Path(worktree["path"]), worktree["branch"]
    if not wt.exists():
        raise SystemExit(f"The worktree {wt} is gone; recreate it from branch {branch} first.")
    remote = cfg["pr"]["remote"]
    # Someone (you, or an agent) may have pushed to the PR since: build on top of that.
    if run_cmd(["git", "fetch", remote, branch], wt)[0] == 0:
        code, out, _ = run_cmd(["git", "merge", "--ff-only", f"{remote}/{branch}"], wt)
        if code:
            raise SystemExit(f"The PR branch on {remote} has diverged from the local worktree; "
                             f"reconcile {wt} by hand first:\n{tail(out, 5)}")
    log.add("reopened", reason="human", note=note)
    log.add("budget", phase="implement", extra=extra)
    log.add("feedback", text=f"The human sent the open PR back with this request: {note}\n"
                             "Continue on the same branch and PR. Change only what the request needs.")
    q = cfg["queue"]
    github_label(repo, cfg, ticket, q["running_label"], q["review_label"])
    github_label(repo, cfg, ticket, q["running_label"], q["needs_human_label"])
    post_comment(repo, cfg, ticket, f"### Back to work on the PR\n\n> {note}\n\n"
                                    "The factory will update the same PR and comment when it is ready again.")
    return run_ticket(repo, cfg, ticket, roles)


# ----------------------------------------------------------------------- run

def run_ticket(repo: Path, cfg: dict, ticket: Ticket, roles: dict) -> int:
    run_dir = repo / ".factory" / "runs" / ticket.id
    log = SessionLog(run_dir)
    state = run_state(log)
    if state == "publishing":
        outcome = resume_publication(repo, cfg, ticket, log, run_dir)
        if outcome is not None:
            return outcome
        # Only a confirmed failure of this head's CI reaches implementation again.
        state = run_state(log)
    if state == "pr":
        hint = factory_cmd("revise", cli_ref(ticket), '--note "what needs to change"')
        print(f"[factory] {ticket.id} already has its PR. To send it back to work:\n  {hint}")
        return 0
    if state == "needs_human":
        print(f"[factory] {ticket.id} is waiting on you: {run_dir / 'NEEDS_HUMAN.md'}\n"
              f"  When decided: factory.py resume {ticket.id} --note \"what you decided\"")
        return 2
    ensure_exclude(repo)
    if not log.last("start"):
        log.add("start", ticket=ticket.id, title=ticket.title, **roles)
        q = cfg["queue"]
        github_label(repo, cfg, ticket, q["running_label"], q["label"])
        names = {r: cfg["agents"][roles[r]].get("name", roles[r]) for r in roles}
        post_comment(repo, cfg, ticket,
                     "### The factory picked this up\n\n"
                     f"1. **Test plan:** {names['test_writer']} proves new behavior fails first, or verifies existing behavior for a verification ticket.\n"
                     f"2. **Build:** {names['implementer']} makes them pass without changing them.\n"
                     f"3. **Checks and review:** formatting, lint and the full test suite, then an independent "
                     f"review by {names['reviewer']}.\n\n"
                     "It will comment here when the PR is ready for you, or if it needs a decision.")
    else:
        log.add("resume", attempts_used=log.count("attempt"))

    wt, branch, base_sha = setup_worktree(repo, cfg, ticket, log)
    env = gate_env(cfg, repo)
    if cfg["run"].get("preflight"):
        code, out, _ = run_cmd(cfg["run"]["preflight"], wt, env=env, timeout=60)
        (run_dir / "preflight.log").write_text(out)
        log.add("preflight", exit=code)
        if code:
            print(f"[factory] Environment preflight failed before workers started.\n{tail(out)}\n"
                  f"Full log: {run_dir / 'preflight.log'}\nFix the environment and rerun the same command.")
            return 2
    try:
        plan, locked = write_tests(repo, cfg, ticket, roles, wt, base_sha, run_dir, log, env)
    except Stop as stop:
        return stop.code

    out_dir = wt / OUT
    acceptance = [{"name": f"locked test: {t.get('name')}", "cmd": t["cmd"],
                   "verification": plan.get("mode") == "verification"}
                  for t in plan.get("tests", []) if t.get("cmd")]
    gates = acceptance + cfg.get("gate", [])
    final = [cfg["final"]] if cfg.get("final") else []
    max_attempts = budget(cfg, log, "implement")
    feedback = next((e["text"] for e in reversed(log.events())
                     if e["event"] == "feedback" and e.get("phase") != "tests"), "")
    result, review, gate_results = None, None, []
    last_problem, last_items, flake_notes = "", [], []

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
        if (status == "test_challenge" and plan.get("mode") == "failing_tests"
                and log.count("auto_test_revision") < int(cfg["tests"].get("max_revisions", 1))):
            try:
                plan, locked, feedback = revise_tests(repo, cfg, ticket, roles, wt, base_sha, run_dir,
                                                      log, env, plan, locked, result)
            except Stop as stop:
                return stop.code
            acceptance = [{"name": f"locked test: {t.get('name')}", "cmd": t["cmd"],
                           "verification": plan.get("mode") == "verification"}
                          for t in plan.get("tests", []) if t.get("cmd")]
            gates = acceptance + cfg.get("gate", [])
            log.add("feedback", text=feedback)
            continue
        if status == "test_challenge":
            return needs_human(
                repo, cfg, ticket, log, run_dir,
                headline="the implementer believes a locked test is wrong",
                ask=result.get("human_question")
                or "Is the challenged test wrong? Fix it in the worktree and accept it, or say it stands.",
                what=first_sentence(result.get("summary", "")),
                detail=f"{result.get('summary', '')}\n\n{result.get('notes', '')}", options=[factory_cmd("resume", cli_ref(ticket), '--note "the challenged test is correct; make it pass"'),
                         factory_cmd("resume", cli_ref(ticket), '--note "<what you fixed>" --accept-test-revision')])
        if status == "blocked":
            return needs_human(
                repo, cfg, ticket, log, run_dir,
                headline="the implementer is blocked",
                ask=result.get("human_question") or first_sentence(result.get("summary", ""))
                or "See the details below.",
                what=first_sentence(result.get("summary", "")),
                detail=f"{result.get('summary', '')}\n\n{result.get('notes', '')}")

        tampered = locked_violations(wt, locked)
        touched = protected_violations(wt, base_sha, cfg)
        last_items = []
        if status != "done":
            feedback = f"You did not write a valid {OUT}/result.json with status done. Write it exactly as specified."
            last_problem = "the implementer didn't report a result"
        elif tampered:
            restore_locked(wt, run_dir, locked)
            feedback = ("You changed locked tests written before implementation: " + ", ".join(tampered) +
                        ". The runner restored them. Make them pass without editing them; if one is wrong, "
                        "report status test_challenge with evidence.")
            last_problem = "it edited locked tests (the runner restored them)"
        elif touched:
            feedback = ("You changed protected paths, which the runner rejects: " + ", ".join(touched) +
                        ". Revert those files; if the change truly needs them, report status blocked.")
            last_problem = "it changed protected files"
            last_items = [f"`{f}`" for f in touched]
        elif not changed_files(wt, base_sha) or (
                plan.get("mode") != "verification" and changed_files(wt, base_sha) == sorted(locked)):
            feedback = ("No deliverable found beyond the locked tests. Complete the ticket's change. "
                        "For verification or documentation work, add concise checked evidence or documentation; "
                        "do not invent a production refactor to create a diff.")
            last_problem = "there was no ticket deliverable"
        else:
            ok, gate_results, feedback = run_gates(gates, wt, cfg, env, log, run_dir, f"gates-{attempt}")
            if not ok:
                failed = gate_results[-1]
                last_problem = f"the `{failed['name']}` check"
                last_items = [f"failing test: `{n}`" for n in failed.get("failed_tests", [])[:8]]
            if ok:
                verdict, flake_notes, flake_feedback = check_intermittent(
                    repo, cfg, wt, base_sha, env, log, run_dir, plan, attempt)
                if verdict == "base":
                    return needs_human(
                        repo, cfg, ticket, log, run_dir,
                        headline="a test was already failing intermittently before this change",
                        ask="File the intermittent test as its own bug (it may hide a real problem), then "
                            "decide whether this ticket should wait for that fix or continue.",
                        what="It failed earlier in this run, so the runner re-ran it many times on this branch "
                             "and on the base commit. It fails on both, so this change did not cause it, but "
                             "a green result can't be trusted while it flickers.",
                        bullets=flake_notes,
                        options=[factory_cmd("resume", cli_ref(ticket),
                                             '--note "continue; the flaky test is tracked in #<bug>"')])
                if verdict == "branch":
                    feedback = flake_feedback
                    last_problem = "an intermittent test failure this change introduced"
                    last_items = flake_notes
                    log.add("feedback", text=feedback)
                    continue
                (out_dir / "diff.patch").write_text(worktree_diff(wt, base_sha))
                last_pr = log.last("pr")
                if last_pr:
                    (out_dir / "delta.patch").write_text(worktree_diff(wt, last_pr["sha"]))
                history = run_history_md(log)
                (out_dir / "gates.md").write_text(
                    gates_md(gate_results) + "\n\n" + pending_checks_md(cfg)
                    + (f"\n\n## Earlier in this run\n\n{history}\n" if history else ""))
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
                    return needs_human(
                        repo, cfg, ticket, log, run_dir,
                        headline="the reviewer edited files",
                        ask="Make the reviewer's agent profile read-only (it may only write its report), "
                            "then resume.",
                        what="Reviewers must never change code. The runner discarded its edits; the "
                             "implementation is intact.")
                if review:
                    (run_dir / f"review-{attempt}.json").write_text(json.dumps(review, indent=2))
                if not review or review.get("verdict") not in ("pass", "changes"):
                    log.add("review_invalid")
                    return needs_human(
                        repo, cfg, ticket, log, run_dir,
                        headline="the review didn't produce a result",
                        ask="Check why the reviewer failed (its log is in the run folder), then resume to retry.",
                        what="The reviewer finished without writing its verdict, so nothing was approved.")
                if review["verdict"] == "pass":
                    ok, final_results, feedback = run_gates(final, wt, cfg, env, log, run_dir, f"final-{attempt}")
                    if ok:
                        gate_results += final_results
                        outcome = open_pr(repo, cfg, ticket, log, run_dir, wt, branch, base_sha,
                                          result, review, gate_results, roles, plan, locked, flake_notes)
                        if outcome is not None:
                            return outcome
                        # CI failed on the PR: the feedback is logged; keep working on the same branch.
                        max_attempts = budget(cfg, log, "implement")
                        feedback = log.last("feedback")["text"]
                        last_problem = "GitHub CI on the PR"
                        last_items = [f"failing test: `{n}`" for n in (log.last("ci_failed") or {}).get("names", [])]
                        continue
                    failed = final_results[-1]
                    last_problem = f"the final `{failed['name']}` check"
                    last_items = [f"failing test: `{n}`" for n in failed.get("failed_tests", [])[:8]]
                else:
                    last_problem = "the reviewer's findings"
                    last_items = [f"`{f.get('file', '')}:{f.get('line', '')}` {first_sentence(f.get('issue', ''), 160)}"
                                  for f in review.get("findings", []) if f.get("severity") == "important"]
                    feedback = "Reviewer requested changes:\n" + "\n".join(
                        f"- [{f.get('severity')}] {f.get('file', '')}:{f.get('line', '')} {f.get('issue', '')}"
                        f" Fix: {f.get('fix', '')}" for f in review.get("findings", [])
                        if f.get("severity") == "important")
        log.add("feedback", text=feedback)

    return needs_human(
        repo, cfg, ticket, log, run_dir,
        headline=f"{max_attempts} attempts didn't get it through",
        ask="Give the implementer direction, or clarify or split the ticket, then resume.",
        what=f"The last attempt failed on: {last_problem or first_sentence(feedback)}",
        bullets=last_items, detail=feedback)


def needs_human(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog, run_dir: Path, *,
                headline: str, ask: str, what: str = "", bullets: list[str] | tuple = (),
                detail: str = "", options: list[str] | None = None) -> int:
    """Stop and hand the decision to the human, in words they can act on."""
    options = options or [factory_cmd("resume", cli_ref(ticket), '--note "<your decision>"')]
    worktree = log.last("worktree") or {}
    lines = [f"### The factory stopped: {headline}", "", f"**What it needs from you:** {ask}", ""]
    if what:
        lines += [what, ""]
    if bullets:
        lines += [f"- {b}" for b in bullets if b] + [""]
    lines += ["**When you've decided, run one of:**", "", "```sh", *options, "```", ""]
    if detail.strip():
        lines += [folded("Full details from the agents", detail), ""]
    attempts = log.count("attempt")
    lines.append(f"<sub>Attempts so far: {attempts}"
                 + (f" · branch `{worktree['branch']}`" if worktree.get("branch") else "") + "</sub>")
    body = "\n".join(lines)
    local = body + (f"\n\nLocal: session log `{log.path}`"
                    + (f", worktree `{worktree['path']}`" if worktree.get("path") else "") + ".\n")
    (run_dir / "NEEDS_HUMAN.md").write_text(local)
    log.add("needs_human", reason=headline, ask=ask[:300])
    if is_issue(cfg, ticket):
        q = cfg["queue"]
        post_comment(repo, cfg, ticket, body)
        github_label(repo, cfg, ticket, q["needs_human_label"], q["running_label"], q["label"])
    print(f"\n[factory] {ticket.id} stopped: {headline}\n  {ask}\n  Details: {run_dir / 'NEEDS_HUMAN.md'}")
    return 2


# ------------------------------------------------------------------------ PR

def gates_md(results: list[dict]) -> str:
    return "\n".join(f"- {'✅' if r['exit'] == 0 else '❌'} {r['name']}: `{r['cmd']}` "
                     f"exit {r['exit']}, {fmt_secs(r['secs'])}"
                     + (f" ({r['summary']})" if r["summary"] else "") for r in results)


def pr_body(cfg: dict, ticket: Ticket, result: dict, review: dict, gate_results: list[dict],
            files: list[str], risk: str, attempts: int, roles: dict, sha: str,
            plan: dict, locked: dict, flake_notes: list[str] | None = None) -> str:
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
    for note in flake_notes or []:
        exceptions.append(note.replace("`", ""))
    verdict = "Ready" if not exceptions else "Needs a look"
    if plan.get("mode") == "verification":
        first_tests = plan_md(plan) + "\n\nPassing checks were recorded before implementation and rerun before review."
    elif plan.get("mode") == "existing_coverage":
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


def json_command(cmd: list[str], repo: Path) -> tuple[object | None, str]:
    """GitHub JSON is stdout only; stderr remains a separate diagnostic stream."""
    try:
        result = subprocess.run(cmd, cwd=repo, text=True, errors="replace", capture_output=True, timeout=60)
    except subprocess.TimeoutExpired as exc:
        diagnostic = exc.stderr or b""
        if isinstance(diagnostic, bytes):
            diagnostic = diagnostic.decode(errors="replace")
        return None, "GitHub command timed out: " + tail(diagnostic, 20)[-4000:]
    except OSError as exc:
        return None, f"GitHub command unavailable: {exc}"
    if result.stderr:
        print(tail(result.stderr, 20)[-4000:], file=sys.stderr)
    diagnostic = f"stdout: {tail(result.stdout, 10)[-2000:]}\nstderr: {tail(result.stderr, 10)[-2000:]}"
    if result.returncode:
        return None, f"GitHub command failed (exit {result.returncode}): {diagnostic}"
    if not result.stdout.strip():
        return None, "GitHub returned empty JSON: " + diagnostic
    try:
        return json.loads(result.stdout), ""
    except (json.JSONDecodeError, TypeError):
        return None, "GitHub returned invalid JSON: " + diagnostic


def wait_for_ci(repo: Path, cfg: dict, branch: str, sha: str, log: SessionLog) -> tuple[str, str]:
    """Poll the exact PR head in plain code. Only confirmed red checks mean failed."""
    p = cfg["pr"]
    deadline = time.monotonic() + int(p["ci_timeout_min"]) * 60
    time.sleep(int(p["ci_start_wait_s"]))
    last = "No checks have appeared yet."
    verdict = "timeout"
    while time.monotonic() < deadline:
        data, error = json_command(
            ["gh", "pr", "view", branch, "--json", "headRefOid,statusCheckRollup"], repo)
        if (not isinstance(data, dict) or not isinstance(data.get("statusCheckRollup"), list)
                or not isinstance(data.get("headRefOid"), str)):
            verdict, last = "unavailable", error or "GitHub returned incomplete check metadata."
        elif data.get("headRefOid") != sha:
            return "stale", "The PR head changed. Refusing to use checks for another commit."
        else:
            verdict = "timeout"
            checks = data["statusCheckRollup"]
            required = p.get("required_checks", [])
            named = {name: [c for c in checks if isinstance(c, dict)
                           and c.get("name", c.get("context")) == name] for name in required}
            selected = [c for group in named.values() for c in group] if required else checks
            missing = [name for name, group in named.items() if not group]
            states = []
            for check in selected:
                if not isinstance(check, dict):
                    states.append("UNKNOWN")
                elif check.get("__typename") == "CheckRun":
                    states.append(check.get("conclusion") if check.get("status") == "COMPLETED" else "PENDING")
                elif check.get("__typename") == "StatusContext":
                    states.append(check.get("state"))
                else:
                    states.append("UNKNOWN")
            # Timeouts/action-required/cancellations are incomplete verification,
            # not an instruction for an implementation worker to repair infrastructure.
            failing = [c for c, state in zip(selected, states) if state in ("FAILURE", "ERROR")]
            if failing:
                text = "Failing required checks for " + sha + ": " + json.dumps(failing)
                runs, error = json_command(["gh", "run", "list", "--branch", branch, "--commit", sha,
                                       "--limit", "20", "--json", "databaseId,conclusion,headSha,url"], repo)
                urls = [c.get("detailsUrl") or c.get("targetUrl") for c in failing]
                run_ids = {int(m[1]) for url in urls if isinstance(url, str)
                           for m in [re.search(r"/actions/runs/(\d+)", url)] if m}
                found = False
                if isinstance(runs, list):
                    for run in runs:
                        if (isinstance(run, dict) and run.get("headSha") == sha
                                and run.get("conclusion") == "failure"
                                and type(run.get("databaseId")) is int
                                and (not run_ids or run["databaseId"] in run_ids)):
                            code, out, _ = run_cmd(["gh", "run", "view", str(run["databaseId"]),
                                                   "--log-failed"], repo, timeout=60)
                            if code == 0 and out.strip():
                                text += f"\nCI run: {run.get('url', '')}\n{out}"
                                found = True
                if not found:
                    text += "\nExact-head failure logs unavailable; retain the check metadata above. " + error
                return "failed", text
            if not missing and states and all(state == "SUCCESS" for state in states):
                return "passed", "Required checks succeeded for " + sha
            last = ("Verification incomplete for " + sha + ": "
                    + json.dumps({"missing": missing, "states": states}))
        time.sleep(min(max(1, int(p["ci_poll_s"])), max(0, deadline - time.monotonic())))
    return verdict, last


def publish_pr(wt: Path, remote: str, branch: str, base: str, title: str,
               body_file: Path) -> tuple[str, str]:
    """Idempotent publication: an uncertain lookup never creates a second PR."""
    code, out, _ = run_cmd(["git", "push", "-u", remote, branch], wt, timeout=120)
    if code:
        return "", "Push failed: " + tail(out, 10)
    prs, error = json_command(["gh", "pr", "list", "--head", branch, "--base", base,
                               "--state", "open", "--json", "url"], wt)
    if not isinstance(prs, list) or len(prs) > 1:
        return "", error or "Could not identify exactly one existing PR or confirm none exists."
    if prs:
        url = prs[0].get("url") if isinstance(prs[0], dict) else None
        if not isinstance(url, str) or not re.fullmatch(r"https://[^\s]+/pull/\d+", url):
            return "", "GitHub returned an invalid PR URL."
        code, out, _ = run_cmd(["gh", "pr", "edit", url, "--body-file", str(body_file)], wt, timeout=60)
        return (url, "") if code == 0 else ("", "PR update failed: " + tail(out, 10))
    code, out, _ = run_cmd(["gh", "pr", "create", "--head", branch, "--base", base,
                           "--title", title, "--body-file", str(body_file)], wt, timeout=60)
    found = re.search(r"https://[^\s]+/pull/\d+", out) if code == 0 else None
    return (found.group(0), "") if found else ("", "PR creation unconfirmed: " + tail(out, 10))


def publication_config(cfg: dict) -> str:
    return hashlib.sha256(json.dumps(cfg, sort_keys=True).encode()).hexdigest()


def resume_publication(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog,
                       run_dir: Path) -> int | None:
    ready = log.last("ready_to_publish") or {}
    saved = read_json(run_dir / "publication.json")
    worktree = log.last("worktree") or {}
    wt = Path(worktree.get("path", ""))
    required = {"sha", "branch", "base_sha", "config", "result", "review", "gate_results",
                "roles", "plan", "locked", "flake_notes"}
    valid = (isinstance(saved, dict) and required <= saved.keys() and worktree.get("path")
             and saved.get("sha") == ready.get("sha") and wt.is_dir()
             and saved.get("config") == publication_config(cfg)
             and git(["rev-parse", "HEAD"], wt) == saved["sha"]
             and git(["branch", "--show-current"], wt) == saved["branch"]
             and snapshot_tree(wt) == git(["rev-parse", "HEAD^{tree}"], wt))
    if not valid:
        return needs_human(
            repo, cfg, ticket, log, run_dir,
            headline="the reviewed publication checkpoint changed",
            ask="Restore the reviewed commit/configuration, or resume with direction to review the changes.",
            what="Publication cannot reuse checks after the worktree, commit or factory configuration changed.")
    log.add("publication_resume", sha=saved["sha"])
    return open_pr(repo, cfg, ticket, log, run_dir, wt, saved["branch"], saved["base_sha"],
                   saved["result"], saved["review"], saved["gate_results"], saved["roles"],
                   saved["plan"], saved["locked"], saved["flake_notes"])


def open_pr(repo: Path, cfg: dict, ticket: Ticket, log: SessionLog, run_dir: Path, wt: Path,
            branch: str, base_sha: str, result: dict, review: dict, gate_results: list[dict],
            roles: dict, plan: dict, locked: dict, flake_notes: list[str] | None = None) -> int | None:
    """Commit, push and open (or update) the PR, then wait for GitHub CI. Returns an exit
    code when the run is finished, or None when CI failed and the work goes back to the
    implementer on the same branch."""
    files = changed_files(wt, base_sha)
    risk = classify_risk(files, cfg)
    names = sorted({cfg["agents"][roles[r]].get("name", roles[r]) for r in ("test_writer", "implementer", "reviewer")})
    follow_up = log.last("pr") is not None
    subject = (f"{ticket.title} (#{issue_number(ticket.id)})" if ticket.id.startswith("issue-")
               else f"{ticket.id}: {ticket.title}")
    if follow_up:
        reason = (log.last("reopened") or {}).get("note", "review feedback")
        subject = f"Follow-up: {first_sentence(reason, 60)}" + (
            f" (#{issue_number(ticket.id)})" if ticket.id.startswith("issue-") else "")
    msg = (f"{subject}\n\n{result.get('summary', '')}\n\n"
           + "\n".join(f"Assisted-by: {n}" for n in names))
    git(["add", "-A"], wt)
    if git(["status", "--porcelain"], wt):
        git(["-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", msg], wt)
    sha = git(["rev-parse", "HEAD"], wt)
    body = pr_body(cfg, ticket, result, review, gate_results, files, risk,
                   log.count("attempt"), roles, sha, plan, locked, flake_notes)
    (run_dir / "PR.md").write_text(body)

    # Durable checkpoint is written before any network side effect. Restarting run
    # retries publication/CI only, provided the reviewed commit and config still match.
    saved = dict(sha=sha, branch=branch, base_sha=base_sha, config=publication_config(cfg),
                 result=result, review=review, gate_results=gate_results, roles=roles,
                 plan=plan, locked=locked, flake_notes=flake_notes or [])
    temporary = run_dir / "publication.json.tmp"
    temporary.write_text(json.dumps(saved, indent=2))
    temporary.replace(run_dir / "publication.json")
    log.add("ready_to_publish", sha=sha)
    p, url = cfg["pr"], ""
    if p["mode"] in ("auto", "github"):
        base = cfg["run"]["base"] or git(["branch", "--show-current"], repo)
        title = ticket.title if ticket.id.startswith("issue-") else f"{ticket.id}: {ticket.title}"
        url, error = publish_pr(wt, p["remote"], branch, base, title, run_dir / "PR.md")
        if error:
            log.add("publication_pending", sha=sha, detail=error)
            print(f"[factory] Publication is pending. Retry without agents: factory.py run {cli_ref(ticket)}")
            return 2
    log.add("pr", branch=branch, sha=sha, risk=risk, url=url or "local", files=len(files),
            round=log.count("pr") + 1)
    q = cfg["queue"]

    if url and p.get("wait_for_ci"):
        print(f"[factory] {ticket.id}: PR {url} — waiting for GitHub CI")
        verdict, ci_log = wait_for_ci(repo, cfg, branch, sha, log)
        log.add("ci", verdict=verdict)
        if verdict == "failed":
            names_failed = failed_tests(ci_log, cfg)
            (run_dir / f"ci-{log.count('ci')}.log").write_text(ci_log)
            log.add("ci_failed", names=names_failed)
            if names_failed:
                log.add("test_failures", label="ci", gate="GitHub CI", names=names_failed)
            if log.count("ci_failed") > int(p["max_ci_rounds"]):
                return needs_human(
                    repo, cfg, ticket, log, run_dir,
                    headline="GitHub CI keeps failing on the PR",
                    ask="Look at the CI failure on the PR and give direction, or take over the PR yourself.",
                    what=f"CI failed {log.count('ci_failed')} times on {url}; local checks passed each time, "
                         "so the difference is likely the environment (timing, files, machine).",
                    bullets=[f"failing test: `{n}`" for n in names_failed[:8]],
                    detail=tail(ci_log, 80),
                    options=[factory_cmd("revise", cli_ref(ticket), '--note "<direction>"')])
            note = "GitHub CI failed on the PR" + (": " + ", ".join(names_failed[:5]) if names_failed else "")
            log.add("reopened", reason="ci", note=note)
            log.add("budget", phase="implement", extra=int(p["revise_attempts"]))
            log.add("feedback", text=(
                f"Your change passed local checks but GitHub CI failed on the PR ({url}). CI runs on a clean "
                "machine, so timing, temporary files and environment matter. Reproduce the failure locally "
                "(run the failing tests repeatedly), fix the cause, and do not rely on a rerun. Continue "
                f"on the same branch.\n\nFailing tests: {', '.join(names_failed) or 'see log'}\n\n"
                f"Full CI log: {run_dir / ('ci-' + str(log.count('ci')) + '.log')}\n"
                f"CI log (tail):\n{tail(ci_log, 60)}"))
            post_comment(repo, cfg, ticket,
                         f"### CI failed on the PR, so it went back to work\n\n{url}\n\n"
                         + "".join(f"- failing test: `{n}`\n" for n in names_failed[:8])
                         + "\nThe implementer will reproduce and fix it on the same PR. No action needed "
                           "from you yet.\n\n" + folded("CI log (end)", f"```\n{tail(ci_log, 40)}\n```"))
            github_label(repo, cfg, ticket, q["running_label"], q["review_label"])
            return None
        if verdict != "passed":
            (run_dir / f"ci-{log.count('ci')}.log").write_text(ci_log)
            log.add("ci_pending", verdict=verdict, sha=sha, detail=ci_log)
            print(f"[factory] CI is not verified. Retry without agents: factory.py run {cli_ref(ticket)}")
            return 2
        ci_line = "CI passed."
    else:
        ci_line = "" if url else "The PR was not opened on GitHub; the branch and PR text are local."

    github_label(repo, cfg, ticket, q["review_label"], q["running_label"])
    exceptions = re.search(r"^## (Ready|Needs a look)", body, re.M)
    verdict_word = exceptions.group(1) if exceptions else "Ready"
    tested = plan.get("fail_first") or []
    important = sum(1 for f in review.get("findings", []) if f.get("severity") == "important")
    post_comment(repo, cfg, ticket, "\n".join(line for line in [
        f"### {'PR updated' if follow_up else 'PR ready'} for your review: {url or '(local branch ' + branch + ')'}",
        "",
        f"**Verdict:** {verdict_word} · **Risk:** {risk}" + (f" · {ci_line}" if ci_line else ""),
        "",
        f"- **What it understood:** {first_sentence(result.get('understood', ''), 240)}",
        f"- **Tests written first:** {len(tested)}, each failing before the change and passing after"
        if tested else (f"- **Verification checks:** {len(plan.get('tests', []))}, passing before and after"
                        if plan.get("mode") == "verification" else
                        "- **Tests written first:** none (the test writer relied on existing coverage)"),
        f"- **Review:** {important} important findings",
        *(f"- **Look at:** {n}" for n in (flake_notes or [])),
        "",
        "Merging the PR closes this issue. To send it back with changes: `"
        + factory_cmd("revise", cli_ref(ticket), '--note "what to change"') + "`",
    ] if line is not None))
    log.add("completed", sha=sha, url=url or "local")
    print(f"\n[factory] {ticket.id} done: {url or 'branch ' + branch + ' (local, PR body in ' + str(run_dir / 'PR.md') + ')'}")
    return 0


# ---------------------------------------------------------------- commands

def status_snapshot(repo: Path, ticket_id: str) -> dict:
    if not re.fullmatch(r"[A-Za-z0-9_-]+", ticket_id):
        raise SystemExit("Invalid ticket ID")
    ticket_id = f"issue-{ticket_id}" if ticket_id.isdigit() else ticket_id
    log = SessionLog(repo / ".factory" / "runs" / ticket_id)
    events = log.events()
    last = events[-1] if events else {}
    state = run_state(log) or ("running" if events else "not_started")
    if last.get("event") == "preflight" and last.get("exit"):
        state = "preflight_failed"
    terminal = state in ("pr", "needs_human", "preflight_failed") or last.get("event") in ("publication_pending", "ci_pending")
    agents = [e for e in events if e["event"] == "agent_end"]
    pr = log.last("pr") or {}
    usage, coverage = aggregate_usage(agents)
    reported = [e["reported_tokens"] for e in agents if "reported_tokens" in e]
    return dict(ticket=ticket_id, state=state, phase=last.get("event", "not_started"),
                step=last.get("step") or last.get("name"), terminal=terminal,
                attempts=log.count("attempt"), agent_runs=len(agents),
                agent_seconds=sum(e.get("secs", 0) for e in agents),
                reported_tokens=sum(reported) if reported else None,
                usage=usage, usage_coverage=coverage,
                usage_records=sum("reported_tokens" in e for e in agents),
                pr=pr.get("url"), sha=pr.get("sha"))


def cmd_status(repo: Path, ticket_id: str | None = None, as_json: bool = False,
               wait: bool = False, timeout: float = 3600, interval: float = 5) -> int:
    if wait and not ticket_id:
        raise SystemExit("status --wait requires a ticket")
    ids = [ticket_id] if ticket_id else sorted(p.parent.name for p in (repo / ".factory" / "runs").glob("*/log.jsonl"))
    deadline = time.monotonic() + max(0, timeout)
    previous = None
    while True:
        rows = [status_snapshot(repo, tid) for tid in ids]
        if rows != previous:
            if as_json:
                print(json.dumps(rows[0] if ticket_id else rows), flush=True)
            else:
                for row in rows:
                    print(f"{row['ticket']:14} {row['state']:14} {row['phase']:20} "
                          f"attempts={row['attempts']} {row['pr'] or ''}", flush=True)
                if not rows:
                    print("No runs yet.", flush=True)
            previous = rows
        if not wait:
            return 0
        if rows[0]["terminal"]:
            return 0 if rows[0]["state"] == "pr" else 2
        if time.monotonic() >= deadline:
            return 124
        time.sleep(min(max(1, interval), max(0, deadline - time.monotonic())))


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
    st = sub.add_parser("status", help="compact status; optionally wait without an agent")
    st.add_argument("ticket", nargs="?")
    st.add_argument("--json", action="store_true")
    st.add_argument("--wait", action="store_true")
    st.add_argument("--timeout", type=float, default=3600)
    st.add_argument("--interval", type=float, default=5)
    r = sub.add_parser("run")
    r.add_argument("ticket")
    n = sub.add_parser("next")
    rs = sub.add_parser("resume", help="continue a run that stopped for you")
    rs.add_argument("ticket")
    rs.add_argument("--note", required=True, help="what you decided; passed to the agents")
    rs.add_argument("--extra-attempts", type=int, default=1)
    rs.add_argument("--accept-test-revision", action="store_true",
                    help="you edited locked tests in the worktree; lock your versions")
    rv = sub.add_parser("revise", help="send a ticket whose PR is open back to work")
    rv.add_argument("ticket")
    rv.add_argument("--note", required=True, help="what needs to change; passed to the agents")
    rv.add_argument("--extra-attempts", type=int, default=2)
    for p in (r, n, rs, rv):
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
        return cmd_status(repo, a.ticket, a.json, a.wait, a.timeout, a.interval)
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
    if a.cmd == "resume":
        return resume_ticket(repo, cfg, ticket, roles, a.note, a.extra_attempts, a.accept_test_revision)
    if a.cmd == "revise":
        return revise_ticket(repo, cfg, ticket, roles, a.note, a.extra_attempts)
    return run_ticket(repo, cfg, ticket, roles)


if __name__ == "__main__":
    sys.exit(main())
