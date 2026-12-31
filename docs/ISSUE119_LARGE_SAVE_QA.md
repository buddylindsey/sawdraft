# Large-project saving — issue #119

Verified 2026-12-31 against `e40d142d41b4a266efbb60a0d0734b753e2fed9e`,
with the regression, native audit and evidence added in this change. No production
failure was demonstrated. The issue author's delivery clarification permits this
verification-only change; the one-second periodic needs-save policy, asynchronous
writer, session/report bindings and calculation architecture are unchanged.

Platform: Pop!_OS 24.04 LTS, Linux `7.2.6-76070206-generic`, x86_64;
Intel Core i9-12900K, 24 logical CPUs, 65,589,364 kB physical RAM;
Rust/Cargo 1.95.0, debug/test profile. Native rendering used eframe/Glow on a
private 1920×1200 Xvfb display. These measurements are local observations,
not a universal responsiveness threshold or a benchmark of a physical GPU.

## Acceptance mapping

| Requirement | Actual evidence and outcome |
| --- | --- |
| Directly open 96 cabinets, hold a write, accept later edits and keep controls usable | Retained `tests/issue119_scale_probe.rs`: `direct_scale_open`, `direct_scale_close`, `direct_scale_quit`, each in isolated processes at 1000×700 and 1600×1000. `DesktopApp::with_startup_path` opens `finish_scale::fixture()`. Actual egui pointer/key input accepts 29, starts the writer at 1000 ms, then accepts 28 1/2 and navigates Plans → Design. Dirty state remains true, original disk facts remain unchanged, and later ticks do not dispatch another outstanding write. All three passed. Native audit repeats these interactions in actual rendered windows. |
| Retain burst/continuous/idle scheduler behavior | `automatic_project_save`: 11 passed, 1 existing protocol helper ignored. Includes fifty-edit bursts, continuous periodic saving, idle/clean checks, delayed snapshots, equal revisions, destination serialization and replacement-session results. The explicit 999/1000 ms boundary is also retained in the new scale regression. |
| Release old work and settle latest accepted Open/Close/Quit | All three retained scale cases assert exactly two serialized publications. After the first release, disk equals the old snapshot and pending work remains dirty; the second captured snapshot equals the complete latest accepted project. Final reopen equals that entire model. Native baseline/held matrix also completed all three transitions and reopened the latest dimensions. |
| Old-session save/report results cannot affect a replacement | Scale Open replaces with deliberately different contents sharing serialized ID/revision and checks the entire replacement project, new session instance and clean state. `automatic_open_transitions` (5 passed), `close_project_gate` (2), `quit_safe_saving` (4) retain settlement/isolation and failure paths. `automatic_project_save` retains stale-save completion rejection. `ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation` passed using its controlled report worker. |
| Repeated unchanged viewing does not repeatedly schedule cutting | `finish_scale_responsiveness`: all 4 passed, including `browsing_96_cabinets_reuses_warm_project_reports_without_mutating_state`, cancellation, accepted-edit invalidation and same-identity replacement. Existing report submission counters and immutable report sources are used. No new cache or optimizer was needed. |
| Native interaction, timings, baseline, hardware, independent reopened quantities and environmental limits | Eight successful native runs and timings below; both held Close screenshots inspected. All final reopen checks passed. The baseline uses the same fixture, dimensions and exact action sequence. Native audit input is injected at the eframe input hook; Open's picker is controlled and Quit uses the native-close viewport event seam. This is native rendering/input processing, not a new production-executable, OS chooser or physical-device-input claim. |

## Commands actually run

The implementer ran these focused checks successfully. The new test was rerun
after removing non-comparable diagnostic timing printouts; its assertions were
unchanged. The runner previously reported passing formatting, lint and all-feature
tests. The review follow-up below completes the two missing repository targets;
independent review still belongs to the runner.

```sh
cargo test --locked --all-features --test issue119_scale_probe --test automatic_project_save --test finish_scale_responsiveness
cargo test --locked --all-features --test automatic_open_transitions --test close_project_gate --test quit_safe_saving --test automatic_project_save_ui
cargo test --locked --all-features --lib ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation
cargo check --locked --all-features
cargo build --locked --all-features --example issue119_native_audit
cargo clippy --locked --all-features --test issue119_scale_probe --example issue119_native_audit -- -D warnings
cargo test --locked --all-features --test issue119_scale_probe
cargo fmt --all -- --check
git diff --check
```

Results: scale regression 3 passed (both sizes per case); scheduler 11 passed /
1 intentionally ignored helper; scale report suite 4 passed; transition/UI suites
14 passed; stale-report filter 1 passed. Check/build, final strict focused lint,
formatting and whitespace checks passed. An intermediate audit-only cleanup left
one removed field initializer and failed compilation; removing that initializer
resolved it before the final lint/test checks. No Cargo test failed intermittently
or was rerun without a source change to obtain green.

The example is GUI-gated in Cargo.toml, matching the other native audit examples,
so headless builds do not try to compile GUI-only dependencies.

## Native method and observations

`examples/issue119_native_audit.rs` reuses the deterministic scale fixture,
`DesktopApp`, the existing injected autosave clock and `StorageGate`. Each run
uses a new source and a deliberately different target, isolated HOME/XDG paths,
and an actual eframe/Glow window with the requested client dimensions. No private
house data or real recent-project preferences are used.

Commands used to start the display and native matrix:

```sh
Xvfb -displayfd 1 -screen 0 1920x1200x24 -nolisten tcp
python3 /tmp/issue119-implementer/run-native.py
```

The matrix script ran the built `debug/examples/issue119_native_audit` with
`WIDTH HEIGHT OUTPUT MODE CONDITION`, `DISPLAY=:2`, Wayland unset, and separate
HOME/XDG configuration/data/state directories. Modes were Close baseline and
Close/Open/Quit held, at each size. Exact arguments and exit codes are retained in
[native-commands.json](qa/issue119/native-commands.json); all eight exited 0.
For reproduction, build the example above and use a fresh output/preferences
directory for each invocation, for example:

```sh
# Under an available native display, with HOME/XDG pointing at scratch directories:
cargo run --locked --all-features --example issue119_native_audit -- 1000 700 /tmp/issue119-native-fresh close held
```

Both conditions start by accepting width 29. The baseline releases that first
writer and waits until clean; the held condition leaves it blocked. The clock
then stays fixed during the measured sequence: click the same width field,
replace with 28 1/2 and Enter, click Plans, then Design. The harness measures the
same 15 application updates, advancing actions every three frames. Wall time
includes this pacing and native event/render scheduling. Update time wraps only
`DesktopApp::update`, excluding GPU presentation. Screenshot capture and transition
settlement occur after the measurement. Each is a single observation, not a
statistically controlled benchmark.

| Client size | Condition / final transition | Sequence wall ms | Sum of 15 updates ms | Largest update ms |
| --- | --- | ---: | ---: | ---: |
| 1000×700 | idle baseline / Close | 874.450 | 818.053 | 599.523 |
| 1000×700 | held / Close | 861.659 | 807.122 | 593.146 |
| 1000×700 | held / Open | 864.944 | 810.098 | 592.863 |
| 1000×700 | held / Quit | 865.675 | 813.130 | 595.542 |
| 1600×1000 | idle baseline / Close | 881.656 | 806.971 | 592.202 |
| 1600×1000 | held / Close | 887.398 | 809.307 | 590.797 |
| 1600×1000 | held / Open | 886.236 | 809.553 | 594.498 |
| 1600×1000 | held / Quit | 881.236 | 803.315 | 579.744 |

The held Close sequence differed from its same-size baseline by -12.791 ms
(compact) and +5.742 ms (large). All controls accepted the later edit while the
writer remained blocked. There was no demonstrated saving-specific increase.
There remains a roughly 580–600 ms application update in both conditions; these
runs do not establish its cause or promise that every frame is fast. A general
performance rewrite is outside this ticket.

Saving is measured separately: five direct calls to the real
`persistence::save_project` on the same unedited 96-cabinet fixture and a separate
temporary destination, before native launch. This measures serialization and
atomic publication, excluding the artificial gate and one-second scheduler wait;
it is not the elapsed held-save time or an end-to-end autosave latency measure.
At 1000, baseline samples were 23.903, 13.714, 13.620, 13.720, 13.594 ms;
held-run setup samples were 23.260, 14.083, 14.037, 14.150, 14.045 ms.
At 1600, baseline samples were 24.243, 13.753, 13.682, 13.705, 13.696 ms;
held-run setup samples were 24.861, 13.783, 13.658, 13.686, 13.759 ms.
The first call creates the destination; subsequent calls save to the existing
file. They should not be treated as interchangeable cold/warm storage samples.
All raw observations, additional modes' samples and reopen results are preserved
in [native-results.json](qa/issue119/native-results.json).

Inspected native framebuffers show the selected cabinet, width 28 1/2, active
Design and available Plans/Shopping navigation while the top bar says Saving…:
[1000×700](qa/issue119/held-1000.png),
[1600×1000](qa/issue119/held-1600.png).
The audit asserts interacted controls are within the viewport. Inspector content
scrolls at compact size; width and footer actions remain visible. Screenshot
hashes are recorded in [screenshots.sha256.json](qa/issue119/screenshots.sha256.json).

## Independent persisted facts and limits

The fixture starts with 12 runs × 8 cabinets = 96 physical cabinets; bookcase
modules are balanced by removing the same number of remote cabinets. Width edits
reduce 30 → 29 → 28 1/2 inches (exact 57/2), leaving a positive layout gap.
Cabinet `scale-0-0` has height 34, depth 24 3/4, a 4-inch independent platform and
3/4-inch frame. Independently expected sides: two separate parts, each quantity
one, height 34 − 4 = 30 and depth 24 3/4 − 3/4 = 24 inches. Reopened native files
and retained tests verify these quantities/dimensions, 96 cabinets and unchanged
cut/assembled progress. The regression additionally compares the entire final
saved project with the accepted in-memory snapshot after releasing ownership.

The sandbox could not create display sockets; private Xvfb/native execution used
authorized local display access. The first audit capture checked screenshot events
only every third frame and missed its response. The harness was fixed to receive
screenshots on every frame while one is pending; final runs used the corrected
capture. This was audit scaffolding, not an application failure. No native chooser,
production executable launch routing, real hardware input, Windows runtime or
network filesystem performance is claimed by this slice. Existing launch/chooser
coverage and dated native evidence remain in their own tickets.

Source, fixtures, intermediate diagnostics, script and logs are preserved outside
the worktree at
`/home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-proof-cache/issue119-implementer-e40d142`.
The writer's original handoff/source remain in sibling `issue119-testwriter`.
Tracked tests, audit, screenshots, raw native observations and this mapping are the
durable PR evidence.

## Review follow-up: missing repository configurations

On 2026-12-31, against the same base revision
`e40d142d41b4a266efbb60a0d0734b753e2fed9e` and retained issue #119 changes,
the implementer ran the two missing `make verify` targets requested by review:

| Actual command | Result |
| --- | --- |
| `make test-headless` (`cargo test --locked --no-default-features`) | Exit 0; 615 passed, 0 failed, 8 ignored across 164 test binaries/doc suites, including GUI-disabled suites with zero tests. |
| `make build` (`cargo build --locked --release`) | Exit 0; optimized release executable built successfully in 1m 02s. |

These configurations supplement the runner's previously passing `make check-format`,
`make lint` and `make test` reported in the review feedback. Those three targets
were not repeated during this follow-up. No production or test source changed.
Full headless and release logs are retained outside the worktree at
`/home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-proof-cache/issue119-review-followup/`
as `test-headless.log` and `build-release.log`; the factory handoff also records
these outcomes in `.factory-out/gates.md` and `.factory-out/result.json`.

