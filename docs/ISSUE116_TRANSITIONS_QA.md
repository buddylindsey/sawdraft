# Repeated project transitions — issue #116

Verified 2026-12-31 at `472525d006b3270edf1d6f7c63aaeb96f20c31e3`,
with only the retained regression and QA evidence added. Platform: Pop!_OS
24.04 LTS, Linux `7.2.6-76070206-generic`, x86_64; native eframe/Glow on
private Xvfb with isolated HOME/XDG preferences and a GTK desktop portal.
The production binary's SHA-256 was
`3b76bfa16fa6da9394250e5ad57901d5ddc252637e038f1e3cfd94b9bce9f3cc`;
the explicit build below left that hash unchanged.

No application failure was demonstrated. Following the issue's delivery
clarification, this is a verification-only change. It retains the writer's
passing combined diagnostic as `tests/issue116_transition_probe.rs`, maps
existing coverage, and supplies the missing production-executable native
walkthrough. No controller, persistence contract or UI behavior changed.

## Acceptance mapping

| Focused scenario | Evidence and observed outcome |
| --- | --- |
| Direct launch, repeated Close/Recent/Open and New | `issue116_transition_probe::direct_launch_repeated_close_recent_open_and_new_preserve_destinations` uses `DesktopApp::with_startup_path`, real widget input and the existing isolated 1000×700 / 1600×1000 harness. Twice, it edits A, closes, reopens through Recent with a fresh session and empty Undo/Redo, opens B through the editor, and closes B. It then uses editor New and Welcome New and closes both. Assertions cover paths, saved widths, full B snapshot, unchanged B bytes, ownership release and fresh history. A starts at 36 inches; the independent requested increment is 6 inches, giving 42. B is explicitly 30 inches. `desktop_launch::launched_editor_keeps_identity_edits_and_owned_close_reopen` retains all three file suffix cases. |
| Valid/invalid input, proposals and cancellation | `automatic_open_transitions::chooser_and_recent_flush_focused_42_before_tick_and_activate_once` submits focused valid input through Open/Recent; `open_invalid_input_requires_explicit_resolution_before_replacement` requires explicit resolution; `failed_or_cancelled_target_keeps_accepted_work_undo_ownership_and_history` preserves accepted work on cancellation. `close_project_gate::close_resolves_invalid_proposed_and_unnamed_work_without_discard`, `editor_named_creation::new_uses_shared_invalid_input_and_proposal_resolution`, and `quit_safe_saving::quit_invalid_input_and_proposals_require_explicit_resolution` cover actual Fix/Keep previous/Cancel and proposal Apply/Cancel controls. `quit_safe_saving::native_quit_submits_active_width_before_timer_and_exits_once` covers pending valid input through production update and close events. All passed. These are egui input checks; native Quit evidence is separate below. |
| Matching portable identity; stale frame/save/report rejection | The retained regression assigns different A/B contents the same serialized ID/revision and asserts B's whole project, destination and fresh history after replacement and subsequent frames. `automatic_open_transitions::repeated_equal_identity_opens_wait_for_latest_save_and_reject_stale_frames` repeats replacement five times with controlled saves and an actual export request. `pending_project_transitions::one_session_bound_intent_waits_for_latest_state_and_ignores_obsolete_completions` checks obsolete successes and failures. `report_sources::reopened_same_id_and_revision_gets_a_distinct_report_owner` and `ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation` verify report ownership and reject old calculations. All passed. |
| Existing recents matrix retained | `recent_project_picker` (4 passed), `recent_project_removal` (4), `recent_history_gui` (2), `recent_history_store` (2) cover successful activation only, failed/cancelled opens, removal without deletion or Undo loss, missing entries, empty/twelve-long lists, keyboard/scroll access, independent GUI instances and contending real-process updates. Two protocol helpers are intentionally ignored at the top level and invoked by their harnesses. |
| Native controls, both sizes and Quit | The production `debug/sawdraft A.cabinet`, rather than an audit host, completed the native walkthrough below. Inspected screenshots show accessible navigation and width controls, disabled Undo/Redo on reopen/creation, distinct B contents, and unsubmitted input before native Quit. Final A=42 inches, B=30 inches, B bytes unchanged; all four named New destinations contained their expected project names. |

## Commands actually run by the implementer

All passed. Comprehensive gates, packaging checks and independent review remain
with the factory runner; they are not claimed here.

```sh
cargo test --locked --all-features --test issue116_transition_probe
cargo test --locked --all-features --test desktop_launch --test automatic_open_transitions --test pending_project_transitions --test close_project_gate --test editor_named_creation --test quit_safe_saving --test report_sources --test recent_project_picker --test recent_project_removal --test recent_history_gui --test recent_history_store
cargo test --locked --all-features --lib ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation
cargo check --locked --all-features
cargo build --locked --all-features --bin sawdraft
cargo clippy --locked --all-features --test issue116_transition_probe -- -D warnings
cargo fmt --all -- --check
git diff --check
```

Results: combined regression 1 passed (both sizes); existing integration suites
40 passed / 2 protocol helpers ignored; library report-job filter 1 passed.
Compilation, focused strict lint and formatting passed. Logs: `combined.log`,
`focused.log`, `report.log`, `check.log`, `build.log`, `clippy.log`, `fmt.log`
in the external directory below. No locked tests were supplied or changed.

## Native execution and inspected evidence

Display/portal/driver commands actually used:

```sh
Xvfb -displayfd 1 -screen 0 1920x1200x24 -nolisten tcp
dbus-run-session -- sh /tmp/issue116-implementer/start.sh
```

`start.sh` reads the allocated DISPLAY, unsets Wayland, starts the GTK and desktop
portals with private GTK configuration, waits for
`org.freedesktop.portal.Desktop`, then runs `native.py`. That diagnostic launches
`$CARGO_TARGET_DIR/debug/sawdraft /tmp/issue116-implementer/A.cabinet` and accepts
JSON actions recorded in `actions-initial.jsonl` / `actions.jsonl`. XTest supplies
native pointer/keyboard input; XResizeWindow establishes client sizes, and
ImageMagick `import -window WINDOW OUTPUT.png` captures actual windows. The real
GTK Open chooser uses Ctrl+L and the absolute `b.cabinet` path; no chooser is
injected. The chooser was resized to 900×650 at both application sizes.

At each size the same desktop host performed A → focused 42 without Enter →
Project/Close → Welcome/Recent A → Project/Open B → Close, twice, then Welcome
New (`welcome1000` / `welcome1600`), editor New (`editor1000` / `editor1600`),
and another Close. The first A width was 36; the second compact cycle reused
saved 42, while the large cycle explicitly accepted 36 again before entering 42.
The combined regression also repeats from saved 42. Named files were verified
under each isolated `HOME/SawDraft Projects`; A and B retained their own original
destinations. The native fixtures share ID/revision (the reused fixture revision
is `u64::MAX`, remaining saturated through edits); the combined regression also uses this existing
saturated-revision fixture. B stayed byte-identical to its initial fixture.

After these transitions, native Quit was checked at both sizes from a directly
launched A editor: accept 36, type 42 without Enter, capture pending input, send
WM_DELETE_WINDOW, observe the application window disappear and verify saved
A=42 / B=30. The screenshots retain the accepted 36-inch drawing beside the
unsubmitted 42 field. The compact initial host also quit normally from Welcome.
`quit.py` is the existing `tools/run_quit_audit.py` WM_DELETE_WINDOW sender
adapted only to the production title `SawDraft`; invocation:

```sh
env DISPLAY=":$(cat /tmp/issue116-implementer/display)" python3 /tmp/issue116-implementer/quit.py
```

Native report export was not repeated; bound reports and obsolete workers are
verified by the controlled tests above. All 16 retained PNGs were inspected;
[`screenshots.sha256.json`](qa/issue116/screenshots.sha256.json) records hashes.

| Inspected state | 1000×700 | 1600×1000 |
| --- | --- | --- |
| Direct launch, saved 36 | [Launch](qa/issue116/launch-1000.png) | [Launch](qa/issue116/launch-1600.png) |
| Project menu, edited 42 and Close available | [Menu](qa/issue116/menu-1000.png) | [Menu](qa/issue116/menu-1600.png) |
| Recent reopen, 42 with disabled Undo/Redo | [Reopen](qa/issue116/reopened-1000.png) | [Reopen](qa/issue116/reopened-1600.png) |
| Distinct B, 30 with fresh history | [B](qa/issue116/b-1000.png) | [B](qa/issue116/b-1600.png) |
| Welcome New completed | [Created](qa/issue116/welcome-created-1000.png) | [Created](qa/issue116/welcome-created-1600.png) |
| Editor New completed | [Created](qa/issue116/editor-created-1000.png) | [Created](qa/issue116/editor-created-1600.png) |
| Close returns to Welcome with recents | [Welcome](qa/issue116/final-welcome-1000.png) | [Welcome](qa/issue116/final-welcome-1600.png) |
| Unsubmitted 42 before native Quit | [Pending](qa/issue116/quit-typed-1000.png) | [Pending](qa/issue116/quit-typed-1600.png) |

The compact final recent list scrolls; New/Open remain visible above it. Existing
long-list tests cover keyboard and scrolling behavior instead of requiring every
row to fit simultaneously.

## Diagnostics and scope

Preserved implementer source, actions, fixtures, logs and all captures:
`/home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-proof-cache/issue116-implementer-472525d`.
`native-assertions.txt` records final file checks. The writer's `HANDOFF.md`,
`commands.json`, source, logs and supplemental native Close/Quit evidence remain
alongside in `issue116-test-writer-472525d`. The tracked regression, mapping and
screenshots are the durable PR evidence.

The sandbox-only Xvfb start could not allocate display sockets; native execution
used authorized local display access. One exploratory large run lost its display
(Xvfb exited 0, followed by X connection errors); it was restarted on a fresh
display and the whole large sequence completed. These environment events did not
justify application changes. Exploratory input mistakes were corrected:
uppercase XTest typing selected a nonexistent lowercase filename, focus needed
restoring after chooser closure, and the compact Project popup relocated to fit
its growing recent list. The final interactions selected the actual fixture,
restored native focus and used inspected control positions. No Cargo test failed;
no failing test was rerun to obtain a passing result.

Saving failures and copy rescue remain in their existing suites and separate
slice. Only the missing combined regression and durable evidence were added;
the established transition, recents and report matrices were reused.
