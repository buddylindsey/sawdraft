# Active project preservation after save failure — issue #117

Verified 2026-12-31 on revision `a5ec305e97b987625b4b040acf7f0cb49c021203`,
with only the verification artifacts described here added. Platform: Pop!_OS
24.04 LTS, Linux `7.2.6-76070206-generic`, x86_64. Native inspection used
eframe/Glow on an isolated Xvfb X11 display, with isolated HOME/XDG preferences.

No production defect was demonstrated. Following issue #117 comment 8249339711,
this verification-only change preserves the working implementation. It retains
one useful direct-startup regression from the test writer's external diagnostic,
a replayable native audit example and inspected captures. The example is gated
on the existing GUI feature. No saving policy, recovery controls or public
contracts changed.

## Acceptance mapping

The independent requested widths are 36 + 6 = 42 inches and then 42 + 2 = 44
inches; the incoming Open fixture is deliberately different at 30 inches.

| Criterion | Executed evidence and observed outcome |
| --- | --- |
| Directly opened saved 36-inch project; accept 42; failed publication during Open/Close/Quit retains original bytes and usable 42-inch editor; retry publishes before transition | Retained `issue117_direct_failure_probe::direct_launch_failure_preserves_42_until_retry_or_rescue_for_open_close_quit` constructs `DesktopApp::with_startup_path`, then runs Open/Close/Quit × retry/rescue at both documented sizes in isolated subprocesses (12 combinations). It checks the accepted snapshot, same session identity/path, dirty state, byte-identical 36-inch source, real ownership, no implicit retry, full recovery-control rectangles and unchanged incoming bytes. Successful retry uses the shared controlled writer, which calls real `persistence::save_project` after release; the source must contain the accepted 42-inch snapshot before incoming Open, Welcome after Close, or one Quit exit settles. Existing `automatic_open_transitions::original_save_failure_blocks_open_until_retry_or_rescue`, `close_project_gate::close_waits_for_latest_save_and_failure_retry_or_rescue`, and `quit_safe_saving::quit_failure_retry_copy_rescue_and_untitled_naming_preserve_work` also passed. |
| Cancelled Save As and failed contention/unavailable-storage attempts preserve active source and destination bytes; successful Save As makes later 44-inch saves target the copy | All five `save_as_destination_feedback` tests passed, including `cancelled_or_failed_destination_never_announces_a_switch_and_retry_does` and `save_as_announces_destination_and_keeps_history_and_future_writes_in_copy`. These exercise menu/keyboard operations, active-path announcements, source/copy bytes and subsequent 44-inch writes. `project_file_ownership::save_as_is_transactional_for_contention_io_failure_and_success` passed with real subprocess contention, preserved source/destination bytes, unavailable storage and backup failure. `transition_destination_failure::failed_copy_waits_for_explicit_choice_and_can_use_another_destination` passed, preserving explicit retry/destination choice. |
| Rescue keeps latest accepted design open at its newly owned path and abandons old transition; delayed old-binding results cannot clean later edits; Undo/Redo and physical work survive | The retained matrix checks owned 42-inch rescue, released source ownership, unchanged source bytes, cleared pending transition, continued editor and Undo to 36 / Redo to the accepted snapshot for all three transition intents. Existing `save_as_destination_feedback::rescue_announces_latest_copy_and_clears_close_or_quit_after_failed_attempts` and `::late_original_write_cannot_redirect_or_clean_copy_after_announced_switch` passed; the latter verifies delayed old completion cannot clean later 44-inch copy work or redirect its destination. `immediate_autosave_flush::immediate_flush_persists_42_before_tick_and_preserves_undo_and_physical_work` passed with independent one-cut / one-assembled quantities, retained history and reopen assertions. The successful-switch feedback test also retains physical history through Undo/Redo. |
| Inspect retry/rescue controls at both native sizes | The native audit below passed at 1000×700 and 1600×1000. All eight linked PNGs were visually inspected. Failure and retry retain the 42-inch drawing/editor, visible “Couldn't save”, and fully visible “Try again” / “Save a copy…” buttons. Rescue retains the editor, displays Saved and “Now editing” with the copy filename and folder, and exposes the active copy in Project. |
| Real publication and unavailable-storage safety supplement controlled failures | `automatic_save_preservation::failed_atomic_rename_keeps_destination_and_removes_complete_temporary_file` and `automatic_project_save::missing_destination_can_be_rescued_by_save_as_without_late_completion_redirect` both passed. Thus injected failures are supplemented by actual file replacement/storage failure coverage. |

## Commands and results

[commands.json](qa/issue117/commands.json) records exact Cargo commands, exit
codes and relative logs. Every listed check passed: 13 existing focused tests
plus the retained matrix (one top-level test containing 12 combinations).
`cargo check --locked --all-features`, focused strict Clippy for the new test and
audit, the native example build, `cargo fmt --all -- --check`, and
`git diff --check` passed. No locked tests were supplied or modified. The initial
`cargo fmt --all` formatted only the new Rust sources.

Full factory gates, packaging and independent review belong to the runner;
this record does not claim they ran in this implementer invocation. The retained
matrix uses egui test frames and is distinct from the native evidence below.

## Native replay and inspected evidence

The retained source is [issue117_native_audit.rs](../examples/issue117_native_audit.rs).
It calls production `DesktopApp::with_startup_path` and `eframe::App::update`
in an actual native window. It injects egui pointer/key events, a per-editor
zero clock, a publication writer that returns a controlled failure, and a copy
picker returning a synthetic fixture path. This verifies rendered controls and
the real application operations; it does not exercise the OS chooser. The
previous native OS-chooser evidence remains separate from this ticket.

The sequence is: save 36, direct launch, focus and type 42 without Enter, open
Project, Close, capture failure, Try again, capture repeated failure, Save a
copy, capture rescued editor, open Project, capture active destination. The audit
asserts fully contained action rectangles, dirty state after failure/retry,
owned copy, released source, cleared transition, clean rescued session, unchanged
original file bytes and final source=36 / copy=42. Both runs exited zero and
printed `PASS direct launch, failed Close, failed retry, owned rescue, cleared
transition` with the exact client size. Native evidence covers Close/retry/rescue;
the application matrix supplies Open/Quit and successful-retry coverage.

Commands actually used (after obtaining display access):

```sh
Xvfb -displayfd 1 -screen 0 1920x1200x24 -nolisten tcp \
  > /tmp/issue117-implementer/display 2> /tmp/issue117-implementer/xvfb.log
cargo build --locked --all-features --example issue117_native_audit
python3 /tmp/issue117-implementer/run-native.py
```

The exact [launcher](qa/issue117/run-native.py) reads that display, unsets
Wayland, creates isolated HOME/XDG directories and runs the built example at
1000×700 and 1600×1000 with separate output directories. Replaying it requires
`CARGO_TARGET_DIR` to point at the build output and this script copied to the
shown temporary path. Native PNGs are actual eframe framebuffer screenshots
from the X11/Glow windows, not headless shape renders. Initial sandbox-only
Xvfb startup could not bind its socket, and the initial sandbox-only native
launch returned `XOpenDisplayFailed`; approved execution with display access
resolved those environment restrictions. No application assertion failed and
no test was rerun to mask intermittent behavior.

| Inspected native state | 1000×700 | 1600×1000 |
| --- | --- | --- |
| Failed Close, accepted 42 and actionable recovery | [Failure](qa/issue117/failure-1000.png) | [Failure](qa/issue117/failure-1600.png) |
| Try again fails, editor and rescue remain available | [Retry](qa/issue117/retry-failure-1000.png) | [Retry](qa/issue117/retry-failure-1600.png) |
| Rescue stays open, Saved / Now editing identifies copy | [Rescued](qa/issue117/rescued-1000.png) | [Rescued](qa/issue117/rescued-1600.png) |
| Project menu identifies active copy; long names remain usable | [Active file](qa/issue117/active-file-1000.png) | [Active file](qa/issue117/active-file-1600.png) |

Hashes: [screenshots.sha256.json](qa/issue117/screenshots.sha256.json).
Native pass logs: [1000×700](qa/issue117/native-1000.log) and
[1600×1000](qa/issue117/native-1600.log).

## Handoff provenance

The test writer's full diagnostic, commands and logs remain outside the worktree
at `/home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-proof-cache/issue117-test-writer-a5ec305/`.
Only its combined direct-launch matrix/helper were retained; the five duplicated
Save As cases remain covered by the existing suite. Implementer logs, synthetic
fixtures and launcher are preserved under the sibling proof-cache directory
`issue117-implementer-a5ec305/`; tracked acceptance evidence lives beside this
record in `qa/issue117/`.
