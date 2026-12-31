# Factory efficiency and recovery proposal

The finish-panel batch completed all 17 tickets, but needed 45 implementation
attempts and 32 main review invocations. Some retries fixed real defects; others
were caused by GitHub transport errors, malformed metadata, missing environment
requirements, and repeated work. The coordinator also spent too many turns polling
long-running jobs. This change targets avoidable overhead while retaining the
checks that caught correctness problems.

## Changes and reasons

| Change | Reason | Acceptance evidence |
| --- | --- | --- |
| Persist the reviewed publication checkpoint before networking | A failed push/PR response should not restart implementation | Disposable Git repository: restart publishes the same commit without calling agents or gates |
| Separate unavailable CI from confirmed failure | A connection reset is not a failed test | Transport/malformed replies retry; timeout, cancelled, missing and unknown checks never report success |
| Bind CI and failure logs to the expected PR head | Old failures must not cause unrelated repairs; another head's green checks cannot approve this one | Stale-head rejection and exact-head log selection tests |
| Reconcile PR creation and check body updates | Lost responses should not create duplicate PRs or silently leave stale evidence | Lost-create-response/retry and edit-failure tests |
| Complete only the remaining local CI checks after review | Format/lint/all-feature tests already passed immediately before the read-only review | Existing gate commands retained; final runs headless, release and Python checks; GitHub retains full verification |
| Verify PR updates and master pushes, rather than both PR and feature-branch push | The same branch previously spawned two nearly identical CI runs | Workflow keeps pull_request, master push and workflow_dispatch; release workflow untouched |
| Add compact status/wait and optional CLI usage metadata | A model need not poll logs or reread a large conversation to wait | Quiet unchanged status, terminal exit codes, partial-log read and optional metadata tests |
| Use one independent factory reviewer | Nested standards/spec agents duplicated setup and context | Reviewer prompt retains both responsibilities but prohibits delegation |
| Isolate fail-first build artifacts and clarify numerical test evidence | Stale artifacts and incorrect expected measurements caused avoidable intervention | Separate configured reproof target; prompts require independent arithmetic and literal failure text |

## Boundaries retained

- Locked tests, fail-first proof, protected/frozen files and test-challenge approval
  are unchanged. Tests cannot be weakened to buy a green run.
- Failed-then-passing tests still use the existing repeated branch/base investigation.
- The reviewer remains separate from the implementer and is checked for file edits.
- Confirmed CI failures still return to implementation with the existing retry budget.
- Unknown CI never marks a new checkpointed run ready. No automatic merge is added.
- Recovery checks the exact commit, branch, source tree and configuration. It does
  not reuse results after source/config changes or provide a general test cache.
- No model prices, model defaults or provider-specific savings are assumed.

## Deliberately deferred

A general cross-attempt test-result cache needs a stronger definition of toolchain,
environment, external inputs and generated files. This PR removes the known
within-attempt duplicate suite instead. It also does not add autonomous multi-ticket
merge scheduling, change model routing, or approve geometry fixtures automatically.
Those can be considered independently with their own acceptance tests.

## Operational expectations

A pending publication exits 2 and can be retried with the same `run` command without
another agent invocation. A watcher only observes; an outer job runner or operator
must restart a stopped publisher. Feature branches receive CI when a PR exists;
master and manual verification remain available. Existing logs without checkpoints
keep their old status behavior. Provider-reported token metadata is incomplete and
must not be presented as an invoice or total account usage.

## Verification

`python3 -m unittest discover -s tools/tests -v` exercises the recovery paths using
real temporary Git repositories and scripted GitHub responses, alongside the existing
release-package tests. It creates no real issues or PRs. PR CI runs the normal full
Rust and packaging verification. Native application visuals and cabinet calculation
code are unchanged by this proposal.


## FarmReads maintenance integration

The authoritative baseline is SawDraft PR #111 at
`25f61f1563cc023943e694d783d3d5f1bbbba8f6`. FarmReads v2 was inspected read-only at
`3c785932f457cf7b77940df818a0d23fa9e02048`, including maintenance PRs
[#61](https://github.com/buddylindsey/farm-reads/pull/61),
[#62](https://github.com/buddylindsey/farm-reads/pull/62),
[#63](https://github.com/buddylindsey/farm-reads/pull/63) and
[#65](https://github.com/buddylindsey/farm-reads/pull/65).

Adopted small capabilities: stdout-only GitHub JSON parsing with separate diagnostics;
explicit successful required CI names; focused worker guidance; structured optional
Codex turn usage. SawDraft's proof cache also moves under ignored `target/failfirst`
and now applies to initial proof as well as revised/base comparisons. Durable gate/CI
log paths supplement bounded failure excerpts.

Retained: pre-network publication checkpoints, exact reviewed-commit recovery without
workers, idempotent PR reconciliation, lost-response recovery, pending-versus-failed
CI, exact-head diagnostics, locks/challenges/revisions, independent review, unchanged
retry budgets, deterministic waiting and human merge authority.

Unnecessary ports: FarmReads' aggregate HTTP suite adapter and temporary dependency
log wrapper. SawDraft already runs focused integration commands plus one ordinary
format/lint/test sequence; only remaining checks run after review. Full failure logs
already survive in its execution directory. Exact-head CI diagnostics already existed;
selection is now additionally scoped to required workflow run URLs when available.
No application, acceptance contract, model routing, provider, CI trigger or release
workflow changes are part of this maintenance update.

Regression coverage includes real separated subprocess streams and post-CI issue
bookkeeping, lost-response publication recovery without workers, required-check state
matrices, actual Cargo cache paths and ignored artifacts in Git snapshots/commits,
complete controlled runs with test challenge/reproof/relocking, intermittent baseline
checks, optional usage accounting, all prompt delivery modes and effective guidance.
Application verification is run from a clean committed checkout; final commit/check
results and diff sizes are recorded in PR #111. No live factory workers are used to
simulate these behaviors. This maintenance coordinator's inspection is not a new
independent agent review or a guarantee of measured token savings.
