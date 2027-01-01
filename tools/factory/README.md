# Personal software factory

A ticket goes in; a reviewed branch or PR with evidence comes out. You write tickets and review PRs; plain code runs everything in between.

```
1 ticket (status: ready)
2-3 test writer: decides the approach, writes tests that fail now
      runner proves they fail for the expected reason, then LOCKS them
4 implementer: makes the locked tests pass (+ any extra tests); may not edit them
5-6 gates: locked tests, format, lint, tests          ← feedback, up to max_attempts
7 independent reviewer: request, criteria, test strength, scope, correctness
  final CI check
8 commit (Assisted-by trailers) + one-screen PR body → you      └→ NEEDS_HUMAN.md
```

Three agent roles: **test writer** (strong model), **implementer** (cheaper model is fine), **reviewer** (strong; ideally a different provider). For changes that cannot be expressed as a failing test (pure refactors, docs), the test writer reports `existing_coverage` with a justification instead; the PR flags it.

SawDraft defaults to **Codex for all three roles**, with a separate reviewer invocation.
The profiles use the model configured in your Codex CLI. Claude profiles are optional
alternatives and are used only when explicitly selected.

- **Project-agnostic.** The runner knows nothing about the language. The repo's `factory.toml` names its gates, protected paths, risk rules and ticket source.
- **Agent-agnostic.** Agents are profiles in `factory.toml` (Claude Code, Codex, or anything with a non-interactive mode). Each role picks one, and you can override per run, e.g. Codex implements and Claude reviews.
- **Code owns the arrows.** Agents only act inside a step and report by writing JSON. Retries, gates, protected paths, commits, the `Assisted-by:` trailers, risk tier and PR body are all deterministic.

## Use

From the repo root:

```sh
python3 tools/factory/factory.py list                    # tickets marked ready whose dependencies are done
python3 tools/factory/factory.py run TICKET-076          # run one ticket
python3 tools/factory/factory.py next                    # run the oldest ready ticket
python3 tools/factory/factory.py run issue-2 --test-writer codex --implementer codex --reviewer codex-review
python3 tools/factory/factory.py status                  # every run, its state and PR
python3 tools/factory/factory.py minutes TICKET-076 12 --accepted   # your time on it
python3 tools/factory/factory.py resume 3 --note "what you decided"  # continue a stopped run
python3 tools/factory/factory.py revise 3 --note "what to change"     # send an open PR back to work
```

### Verification and documentation tickets

Add `Work type: verification` on its own line in the ticket (or
`**Work type:** verification`) when the deliverable is proving existing behavior.
Only the original issue description counts; discussion, fenced examples, and
indented code examples cannot opt a ticket into verification.
The test writer can report `verification` with a justification and focused passing
checks, adding regression tests where useful. The runner runs those checks, locks
any changed test files, and reruns the checks before independent review. A PR
containing only those tests is valid; production code need not change. If using
only existing tests, the implementer adds a concise evidence document recording
commands, actual outcomes, and limitations. This is not a way to waive fail-first
for new features or bugs. A newly discovered out-of-scope bug is reported for a
separate decision.

Documentation tickets can continue using `existing_coverage`; a documentation-only
diff is sufficient. No worker should invent a refactor just to produce code changes.
All modes retain protected paths, locked tests, independent review, final checks,
and required CI. Focused Cargo verification must retain the test-result output and
show at least one passing test; zero-test filters, ignored-only results, and
compilation-only commands are not passing verification evidence. This is checked
before locking and again before review. Non-test commands such as native
walkthroughs still use their exit status. The review's `gates.md` separates checks already passed from the
configured checks that run afterward; pending checks alone are not a review defect.

### Environment preflight

SawDraft's `[run] preflight` runs a read-only command before workers start, including
on an ordinary retry. A failure writes `preflight.log` and returns without consuming
worker attempts. Fix the environment and rerun the same `run` command; no `resume`
decision is required. Publication-only retries do not repeat preflight or workers.

The default `python3 tools/factory/preflight.py` checks basic build tools, active-toolchain
`cargo fmt --version` and `cargo clippy --version`, workspace and configured Cargo-cache free space, and reports selected build settings. It
stops below 2 GiB free and warns below 10 GiB; these are early warnings, not a promise
that a fresh build will fit. It neither installs tools nor removes files. `[env]`
is passed to workers as well as gates, with agent-profile environment overrides
winning for that worker.

For Linux native walkthroughs, run `python3 tools/factory/preflight.py --native`, or
append `--native` to the configured command for that run. This additionally checks
Xvfb tools and X11 libraries. It does not prove a desktop walkthrough works or grant
container access. Use existing walkthrough scripts and approved tools; report exact
permission failures to the coordinator rather than bypassing them. Ordinary docs
and code work does not require the native dependencies.

### What it says on the issue

Every comment is written for someone who hasn't read the code or the logs: what happened, what it needs from you (if anything), and the exact command to run next. Agent output and logs go in a collapsed **Full details** block; local file paths stay in `NEEDS_HUMAN.md`. You will see:

- **The factory picked this up**: the three steps it is about to take.
- **The factory stopped: ...**: a question in one sentence (agents write it as `human_question`, answerable without reading code), then `resume`/`revise` commands to choose from.
- **Continuing after your decision** / **Back to work on the PR**: your note, quoted.
- **CI failed on the PR, so it went back to work**: no action needed yet.
- **PR ready (or updated) for your review**: verdict, risk, CI result, what it understood, and anything to look at.

### Sending an open PR back (`revise`)

Use `revise` when the PR exists but needs more: a review comment you agree with, or a CI failure the runner gave up on. It pulls anything pushed to the PR branch since (your or another agent's fixes, fast-forward only), gives the implementer your note and `--extra-attempts` (default 2), reruns the gates and review, adds a `Follow-up: ...` commit to the same PR and updates its description. The reviewer gets `delta.patch` (what changed since the last push) next to the full diff.

### GitHub CI is a gate

Local gates can pass while CI fails (timing, temp files, a slower machine). After pushing, the runner waits for the PR's checks (`[pr] wait_for_ci`). A failure goes back to the implementer with the failing tests and the CI log tail, on the same branch and PR, with `revise_attempts` more attempts. After `max_ci_rounds` failures it stops and asks you. The issue only moves to `factory-review` once CI is green.

### Green after red is not green

When a test fails during a run and passes later, the runner doesn't take the pass on trust. Before review, it re-runs that test (`[tests] rerun`, `rerun_count` times) on the branch:

- **Always passes**: it was fixed. It still appears under "Earlier in this run" for the reviewer, who must find an explanation for it.
- **Still flickers on the branch, never on base**: the change caused it. It goes back to the implementer as a bug to find, not to retry.
- **Flickers on the base commit too**: it was already broken. The run stops and asks you to file it separately; after you `resume`, the PR lists it as a known exception.

Tests failing in CI count as earlier failures too.

### When a run stops for you

A stop writes `NEEDS_HUMAN.md` and (for issues) comments and labels `needs-human`. Decide, then:

```sh
python3 tools/factory/factory.py resume 3 --note "Fixture bug confirmed; use the selected cabinet."
python3 tools/factory/factory.py resume 3 --note "..." --extra-attempts 2
python3 tools/factory/factory.py resume 3 --note "I fixed the fixture" --accept-test-revision
```

`resume` archives the stop as `RESOLVED_NEEDS_HUMAN-<time>.md`, records your note in the log, passes it to the agents, grants extra attempts (default 1) and continues from the existing work. `--accept-test-revision` locks your edits to locked test files in the worktree. Never edit `log.jsonl` by hand.

### When the implementer challenges a locked test

Before it reaches you, the test writer gets one chance (`[tests] max_revisions`) to answer the challenge: either it **keeps** the test and explains why (the implementer gets that explanation), or it **revises** the test files only. A revision is re-proven to fail against the base commit in a temporary worktree, checked with `[tests] check`, and re-locked; a revision that touches non-test files or no longer fails is discarded and the run stops for you.

To hand a ticket to the factory, set its `**Status:**` to `ready`. One ticket at a time; run `next` in a loop or from cron when you trust it.

## What a run produces

Everything lands in `.factory/runs/<ticket>/` (git-excluded through `.git/info/exclude`; no tracked files change):

| File | What it is |
|---|---|
| `log.jsonl` | Append-only session log. Resume, audit and `status` read it. |
| `PR.md` | The one-screen PR body: verdict, risk, criteria → proof, evidence, findings, details collapsed. |
| `NEEDS_HUMAN.md` | Why the run stopped and what it needs from you. |
| `*.prompt.md`, `*.agent.log` | Exactly what each agent was told and said. |
| `test_plan-N.json`, `failfirst-N-*.log` | The test writer's plan and proof its tests failed first. |
| `locked/` | Copies of the locked test files; used to restore them if the implementer edits them. |
| `test_plan-revise-N.json`, `refailfirst-N-*.log` | A test revision after a challenge and its proof against the base commit. |
| `RESOLVED_NEEDS_HUMAN-*.md` | Earlier stops you resumed. |
| `gates-N-*.log`, `result-N.json`, `review-N.json` | Raw evidence per attempt. |

The work itself is on branch `factory/<ticket>` in a worktree under `../<repo>-factory/<ticket>`. With a remote and an authenticated `gh`, the runner pushes and opens the PR; otherwise the branch stays local with `PR.md` beside it.

A run that was interrupted resumes from its log: rerun the same command. A finished run is not repeated; delete its run folder to start over. Remove a finished worktree with `git worktree remove ../<repo>-factory/<ticket>`.

## Agent profiles

```toml
[agents.codex]
name = "Codex"                  # used in Assisted-by trailers
cmd = "codex exec --sandbox workspace-write" # the non-interactive command
prompt = "stdin"                # "arg" | "stdin" | "file" (put {prompt_file} in cmd)
```

An agent must be able to edit files in the worktree and write its report: `.factory-out/test_plan.json` (test writer), `result.json` (implementer) or `review.json` (reviewer). The prompts in `prompts/` describe both formats. Override them per repo with `[prompt] tests = "path"`, `implement = "path"` or `review = "path"`; add repo notes with `tests_extra`, `extra` and `review_extra`.

The reviewer must never edit files: the runner snapshots the worktree before the review, and if anything changed it restores the implementer's work and stops the run.

## Trust boundary

- `[tests] paths`: the only files the test writer may change. What it writes is locked; the implementer changing a locked file fails the attempt and the runner restores it. Keep these to test-only files.
- `[protect] paths`: any change rejected. Include the gate definitions themselves (Makefile, CI, `factory.toml`, this folder) so an agent cannot weaken what judges it.
- `[protect] frozen`: existing files may not be edited or deleted; new files may be added (e.g. published schema versions).
- Touching a high-risk or guarded path makes the PR `risk: high`.

Agent permissions come from the agent CLI itself (allowed tools, sandbox). Keep agent tokens unable to merge or change branch protection.

## Add it to another repo

Copy `tools/factory/` and write a `factory.toml` with at least one `[[gate]]` or `[final]`, one `[agents.*]` profile and `[roles]`. Use `queue.type = "github"` with a label instead of a tickets file if the repo uses issues.

## Deliberately not here yet

Add each when a real failure shows you need it: a triage agent (when writing tickets is your bottleneck), a QA agent on the running app (when bugs pass tests), a scope judge before the gates (when reviews keep flagging scope), auto-merge of low risk (when spot checks keep finding nothing), parallel runs, and the architecture loop.

The number to watch is `minutes`: your minutes per accepted change, including writing the ticket, reviewing and fixing.

## Reliable publication and lower-overhead operation

The rationale and acceptance cases for this change are in
[Factory efficiency proposal](../../docs/FACTORY_EFFICIENCY.md).

After review and local checks pass, the runner commits the candidate and records
`publication.json` before pushing. A lost connection, malformed GitHub response,
unconfirmed PR creation, missing/pending checks or CI timeout leaves publication
pending (exit 2). It does **not** grant another implementation attempt, relabel the
issue ready, or turn unknown CI into success. Run the same `run <ticket>` command
again to retry only publication and CI. The commit, tracked/untracked source tree,
branch and factory configuration must still match; otherwise it stops for review.
The earlier gates and independent review remain the evidence for that exact commit.

Only a confirmed FAILURE/ERROR from a required check on the expected PR head enters
the existing implementation-retry flow. Failure logs from another commit are never substituted.
No checks appearing before the deadline is pending, not proof that CI is disabled.
Repositories intentionally without CI can explicitly clear `pr.required_checks`
and set `pr.wait_for_ci = false`; a required-check configuration cannot disable waiting.
Use `pr.mode = "local"` for an intentionally local result; `auto` now leaves an
unconfirmed remote publication pending instead of declaring the local fallback done.

A restart reconciles existing PRs by branch and base before creating one. If a
create request succeeded remotely but its response was lost, the next run finds
and updates that PR. Failed PR-body updates also stay pending. Existing pre-change
completed runs retain their historical status; their logs do not retroactively gain
a resumable publication checkpoint.

For a long-running ticket, launch `run` once in a background process or job, then
let ordinary code wait rather than repeatedly asking a model to inspect logs:

```sh
python3 tools/factory/factory.py status 93 --json
python3 tools/factory/factory.py status 93 --json --wait --timeout 7200
```

The wait command emits compact JSON only when status changes. It launches no agent,
runs no checks and makes no GitHub calls. Exit 0 means completed, 2 means pending
publication/CI or human attention, and 124 means the watcher timed out; it does not
kill the running factory. It does not restart a stopped publisher on its own.
`status` with no arguments still lists all runs. A run can also be interrupted
before it has a terminal event; the watcher timeout keeps that from waiting forever.

Agent-end events retain role, profile, duration, model/session ID when reported,
and optional token usage. The Codex profiles request JSONL (`--json`), supported by
the installed CLI; result.json/review.json remain the worker result contract.
Only `turn.completed` usage is counted, once per identifiable turn; cumulative
snapshots and the text footer are not added to it. A footer remains a fallback for
older CLI output. Providers without usage or JSONL remain usable.

`status <ticket> --json` includes `usage` known subtotals and `usage_coverage`
(the number of invocations contributing each field). `input_tokens` includes
`cached_input_tokens`; `uncached_input_tokens` is their difference and
`total_tokens` is input + output. Cached/reasoning tokens are not added again.
Missing fields are null, not zero. Partial coverage is not a complete run total.
The legacy `reported_tokens`/`usage_records` fields remain for older logs, with
unknown totals now null. No prices, spending limits or coordinator/subagent usage
are inferred. A model is recorded only when emitted or explicit in the command.
See [Codex JSONL events](https://learn.chatgpt.com/docs/non-interactive-mode#make-output-machine-readable).

For SawDraft, local `[[gate]]` checks still run format, lint and all-feature tests.
After read-only review, `[final]` completes headless tests, release build and Python
tests. GitHub still runs full `make verify` and Python tests. PR verification runs
once per PR update, with master pushes and manual runs retained. Feature-branch
pushes without a PR no longer trigger Verify. The release workflow is unchanged.

The factory reviewer handles both specification and standards in one independent
invocation; the prompt explicitly forbids nested review agents. This changes the
factory prompt, not the separately invoked `code-review` skill. Worked numerical
expectations and literal observed failure substrings are required in test-writer
prompts. Initial fail-first builds, revised-test reproof and intermittent base
comparisons use `{worktree}/target/failfirst`, underneath the existing ignored
`target/`. Candidate builds keep their normal target/cache. Proof runs reuse only
the proof cache; no general cache or new build wrapper is introduced. Generated
objects therefore cannot be staged by the runner's `git add -A` or review snapshot.
Do not override the candidate target to the proof target. Old untracked
`target-failfirst/` directories require inspection/removal before resuming an old
worktree; this update does not delete old artifacts or alter committed history.


## Required verification and GitHub diagnostics

SawDraft configures `pr.required_checks = ["Linux / full verification"]`, confirmed
against PR #111's actual check result as well as the Verify workflow. Every named
check must exist and finish SUCCESS on the reviewed head. Optional checks neither
satisfy that requirement nor send workers to fix unrelated failures. Skipped,
neutral, cancelled, timed-out, action-required, unknown and missing required checks
remain pending; use the same publication-only retry after resolving their cause.
If names are omitted in another repository, all reported checks must succeed; an
empty check set still does not pass. Renaming a job requires updating configuration.

A confirmed required failure retains exact-head diagnostics. When a check supplies
an Actions run URL, logs are restricted to those runs, excluding other workflows
on the same commit. Missing logs retain the failing check metadata and an explicit
unavailable-log note; no older revision is substituted. A required job FAILURE can
still originate in its environment: the runner cannot infer every root cause from
GitHub's conclusion alone. Its diagnostics and unchanged retry budget remain the
operator's evidence. Infrastructure-only conclusions above never grant a code retry.

All structured GitHub commands parse stdout only, with stderr preserved as bounded
diagnostics. Nonzero exit, timeout, empty/invalid JSON and malformed metadata cannot
establish successful publication or verification. Other development commands retain
combined stdout/stderr. Gate and CI feedback includes a bounded excerpt and the path
to a durable full log in the execution directory, not a deleted temporary file.

## Worker efficiency

The shared `prompt.common_extra` is appended to every effective prompt, including
revisions and custom templates. Workers read relevant source and instructions once,
use focused Cargo checks/test filters and formatting, and inspect concise excerpts
from temporary logs outside the worktree. Comprehensive gates belong to the
coordinator. A broader worker command needs a specific diagnostic reason, reported
with its actual outcome. The independent reviewer still checks the complete change,
standards, specification, test strength and prior failures; no nested reviewers.
Model/provider defaults and development tool access are unchanged.

FarmReads #65 reported fewer workers/tokens after similar guidance. That observation
is not a SawDraft savings estimate; measure the next real batch. Deterministic
maintenance tests use controlled workers and GitHub executables, never paid model
calls. Normal focused tests, one ordinary gate sequence per applicable attempt,
remaining final checks after review and full GitHub CI are retained.

For the next approved batch, after this PR is merged and the first child is marked
agent-ready:

```sh
python3 tools/factory/factory.py list
python3 tools/factory/factory.py run 112
python3 tools/factory/factory.py status 112 --json --wait --timeout 7200
```

Run/wait in separate terminals or jobs. If publication stops pending, repeat `run
112`; it reuses the reviewed checkpoint only when commit, tree and configuration
still match. This configuration update intentionally invalidates checkpoints made
with older configuration; do not edit their fingerprints to bypass review. Merge
remains a human decision. After #112 merges, select eligible wave-2 tickets normally.
