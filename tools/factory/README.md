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
```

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
