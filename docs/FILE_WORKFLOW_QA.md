# Save, Open and recovery investigation · 1 December 2026

The reported House-Main file was readable. **Open loaded it, then the current UI
frame reapplied the previous design to the newly opened document.** This made Open
appear to do nothing; a subsequent Save could write the wrong design to the newly
selected path. New project had the same stale-frame failure.

## Evidence and fix

The user's primary and five backups were copied before testing. The preserved
primary is project v13, revision 132: 2 rooms, 3 walls, 30 cabinets and 801 calculated
parts, with no calculation errors. Both the CLI and a real native startup opened
it. Its bookcase-root count is zero; bookcase normalization did not cause this
reported behavior.

A real GTK Open-dialog test used an outgoing one-cabinet design and the preserved
incoming 30-cabinet design. They deliberately shared the project ID and revision.

| Before fix | After fix |
| --- | --- |
| Open returned to the old one-cabinet design, marked dirty at revision 133. | Incoming 30-cabinet design remained loaded, clean at revision 132. |
| The new file path could now receive the outgoing design on Save. | Save wrote the loaded 30-cabinet design; the original user file was never the test destination. |
| Clean New could bring back the previous project. | Clean New remains empty after subsequent frames, without a proposal. |

`DesignerApp::show` now records the existing Session instance identity before
cloning an editing draft. Immediately after toolbar/file-choice processing it
abandons that frame if the Session changed. Project ID and edit revision are
insufficient: different saved snapshots can share both. Native Open choices use
`queue_open_project`; the same production completion path is exercised by input
tests without requiring an OS chooser in the automated test process. The real OS
picker was tested separately, before and after the fix.

Earlier native Open checks reopened identical snapshots. They could not detect
this content reversion. The new tests intentionally use conflicting content.

## Other corrections

- Byte-identical Save/recovery writes do not rotate backups. Ten unchanged Saves
  now retain the previous distinct state rather than filling all five slots with
  duplicates. A later real change still advances the history.
- Saving through an existing file symlink updates its physical target and retains
  the link. Session then uses the physical saved-file path; an observed checkpoint
  is still cleaned up using its original base. A dangling link fails safely.
- Failed/rejected Save and failed Open retain the deliberate file, active work
  and observed recovery copy. A backup-creation failure leaves the primary file
  untouched and removes the temporary write.

No project schema, construction recipe or user design was changed by this fix.
The local debug executable and optimized release executable were rebuilt. An
already-running old process needs to be restarted to use the correction.

## Verification

- Three new actual-input cases at 1000×700 and 1600×1000: clean New; repeated Open
  between differing snapshots sharing ID/revision followed by Save; dirty Open
  cancel/retry/Discard with checkpoint retention/removal assertions.
- Four `tests/file_preservation.rs` cases: distinct backup history, rejected Save
  and truncated Open, backup-write failure, and Unix symlink Save.
- All 21 existing Session workflow cases passed, including Save As, changed or
  unrelated checkpoints, exact restoration and revision-only recovery handling.
- Complete `make verify`: **511 all-feature / 313 headless tests**, formatting,
  strict all-target/all-feature Clippy and optimized release build. Debug build
  and the native audit example also rebuilt successfully.
- Native `open-replace` repeats incoming Open → Save → original Open three times,
  then clean New, with accepted-content/clean-state assertions. The `files` mode
  also reruns recovery, cancellation, corrupt-sidecar and unsaved-work scenarios.
  Both modes run at both supported sizes; final counts are recorded in TICKET-050.

```sh
cargo test --locked --test file_preservation --test project_workflow
cargo test --locked --test usability_cleanup_ui
make verify
cargo build --locked --all-features --example layout_visual_audit
python3 tools/run_native_audit.py --output output/file-audit/native-final --modes open-replace files
```

Ignored evidence is under `output/file-audit`: original/backup bytes and hash
manifest, before/after real-dialog captures and snapshots, and final native runs.
Display authentication is excluded. No customer file contents are embedded in
committed test fixtures. The user's file/backups were not modified by testing.

## Remaining follow-ups

These were identified during source review; they are separate from the reproduced
Open reversion and are not claimed fixed:

- An actually unreadable primary still lacks a GUI browser for independently
  validated recovery/backups. Failed Open preserves the current project. Startup
  with an unreadable `--project` still reports an error before opening the GUI.
- Primary replacement is atomic, but rotating multiple older backups is not one
  atomic transaction. A failed attempt can alter older backup slots while retaining
  the deliberate primary; a stronger multi-file retention plan needs fault tests.
- Parsing normalizes linked bookcases. Noncanonical geometry needs a separate
  compatibility/fidelity review so stored content cannot be silently reinterpreted.

Linux native tests do not imply Windows/macOS or every filesystem failure was
tested. The underlying readable house file does not require a fabricated repair.

## Current behavior · issue #32 (23 December 2026)

The investigation and verification above are historical evidence. Issues #30 and
#32 supersede their routine checkpoint discovery, restore prompts and automatic
cleanup expectations. Normal welcome/editor Open and recent Open load only the
selected primary through the existing owned Session operations. No sidecar or
unsaved slot is discovered or offered. Existing recovery files and backups stay
intact. Missing, corrupt and unreadable primaries leave Welcome or the current
project, Undo and ownership intact. Legacy unsaved-work guards remain for commands
not yet migrated; this slice does not claim automatic transitions throughout.

Validation run for this slice:

- `routine_recovery_open`: all three
  parameterized actual-input cases passed, including both sizes, 36-inch primary
  versus 42-inch recovery, repeated opens, matching/corrupt/unrelated sidecars,
  unsaved slots, passive backups, failed-open retries and ownership conflicts.
- Combined command: `cargo test --locked --all-features --test routine_recovery_open --test automatic_save_review --test ui_workflow --test usability_cleanup_ui --test recent_project_removal --test recovery_retirement --test project_workflow --test file_preservation --lib`
  passed (340 tests; three existing subprocess helper entry points are ignored
  by the harness and invoked by their parent tests). Obsolete recovery UI assertions now exercise explicit legacy helpers or
  assert primary-only opening; exact restoration and preservation coverage remains.
- The native `routine_recovery_audit` example captured Welcome and the editor after
  pointer-driven Open at 1000×700 and 1600×1000, with a differing sidecar present.
  All four screenshots were inspected: actions and labels fit, the editor displays
  36 inches and Saved, and no recovery dialog obscures either screen. Primary and
  sidecar bytes are asserted unchanged. Evidence: `.factory-out/native-1000/` and
  `.factory-out/native-1600/`. The injected picker replaces only the OS chooser;
  this does not claim a fresh native file-picker interaction test.

The resumed implementation run rebuilt the native example and captured these four
images again because the interrupted-run archive was not present in this worktree.
The initial sandboxed launch could not connect to X; the authorized launch with
display access passed. This was an environment access failure, not a test retry.

Repeat native inspection with isolated preferences and an X display:

```sh
cargo build --locked --all-features --example routine_recovery_audit
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME="$PWD/.factory-out/native-1000/state" XDG_CONFIG_HOME="$PWD/.factory-out/native-1000/config" xvfb-run -a -s '-screen 0 1280x900x24' target/debug/examples/routine_recovery_audit 1000 700 .factory-out/native-1000
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME="$PWD/.factory-out/native-1600/state" XDG_CONFIG_HOME="$PWD/.factory-out/native-1600/config" xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/routine_recovery_audit 1600 1000 .factory-out/native-1600
```

The older `layout_visual_audit` files mode now expects a primary editor with
retained differing/corrupt sidecars, rather than retired recovery buttons. That
full historical mode was not rerun for this slice. No backup browser was added.

## Opening preserves contents · issue #114 (31 December 2026)

This is a verification-only change. The factory test writer found the requested
behavior already implemented; coordinator direction explicitly retains production
code. `tests/opening_preservation.rs` makes the missing combined fidelity evidence
durable through `DesktopApp::with_startup_path` → `Session::open_owned`, the same
accepted-state and autosave operations used by the desktop. It reuses the existing
isolated-input harness at 1000×700 and 1600×1000. These are automated egui frames
and filesystem checks, not native desktop captures.

| Criterion | Reproducible evidence |
| --- | --- |
| Current files open faithfully under `.cabinet`, `.cabinet.json`, and `.json`; browsing does not save or prompt. | `opening_preservation::direct_open_browse_and_accepted_edit_preserve_exact_facts_and_filename` opens deliberately noncanonical primary bytes, browses Plans/Shopping/Design, advances the injected clock through one-second idle checks, and asserts Saved, clean state, zero writer calls, and no recovery prompt. The shared frame harness also rejects Save/Discard prompts. |
| Supported older files migrate only in memory while viewing. | `opening_preservation::direct_legacy_open_migrates_only_in_memory_at_idle_ticks` uses the real v1 `examples/house.cabinet.json` fixture under all three extensions, independently sets width to `30 1/16 in`, checks its migrated accepted state, and verifies unchanged files after browsing and Close. This samples supported migration; it does not claim an exhaustive run of every historical format. |
| Primary, distinct backups, and a differing recovery stay unchanged at idle. | Both new cases snapshot the primary, five separately named valid backup projects, and a valid differing recovery with the same revision; every idle check compares all seven files byte for byte. The current-format case also retains the recovery after accepted saving. |
| Exact geometry, embedded profiles, material inheritance/overrides, finish choices, and physical facts survive accepted editing and reopen at the original filename. | The current-format case independently specifies `30 + 1/16 = 481/16 in`, embedded profile revision 37, a measured `23/32 in` inherited case material, a cabinet override to `3/4 in`, project finish family/trim, cabinet direct finish material and Cover/LeaveUncovered faces, and one cut plus one assembled case side. It compares the entire accepted project on opening; checks the two resolved side materials/thicknesses and explicit progress quantities; accepts a rename; verifies autosave reaches the original primary before Close; then checks owned reopen against the whole expected project. Only name and accepted-operation revisions may change. |
| Design Undo retains physical work. | The new case checks unchanged progress through Undo/Redo and whole-project equality after the two expected revision increments. Existing `project_workflow::changes_to_cut_parts_show_physical_dimensions_and_survive_undo` additionally exercises an actual geometry change and preserves the original recorded dimensions. |
| Invalid/unsupported opening leaves source and neighboring backup/recovery unchanged. | Existing `desktop_launch::rejected_launch_preserves_protected_files_and_welcome_actions` covers malformed, future-version, missing, and unreadable primaries through the Desktop host, preserved neighboring bytes, and usable Welcome actions. `file_preservation::rejected_save_and_failed_open_preserve_deliberate_file_recovery_and_active_work` also protects active accepted work on failure. |
| Supported physical targets and atomic saves remain intact, including symlinks. | Existing Unix `project_file_ownership::symlink_aliases_share_ownership_and_saving_preserves_the_link` opens an alias, checks shared physical ownership, and verifies three subsequent atomic saves retain the link and update its target. `file_preservation` also checks symlink saves, distinct-history rotation, and backup-creation failure safety. No target, schema, migration, or recovery-restoration code changed. |

Focused commands run successfully for this implementation:

```sh
cargo test --locked --all-features --test opening_preservation
cargo test --locked --all-features --test desktop_launch rejected_launch_preserves_protected_files_and_welcome_actions
cargo test --locked --all-features --test project_file_ownership symlink_aliases_share_ownership_and_saving_preserves_the_link
cargo test --locked --all-features --test project_workflow changes_to_cut_parts_show_physical_dimensions_and_survive_undo
cargo test --locked --all-features --test file_preservation
cargo check --locked --all-features
cargo fmt --all -- --check
```

The first development runs of the carried-over test failed deterministically:
its fixture placed a cabinet at an invalid run boundary and lacked general-family
variants required for ready machining. After fixing those inputs, its final
comparison also needed to account for Undo/Redo advancing the accepted revision.
These fixture/assertion corrections required no production change; no intermittent
failure was observed and no locked test was changed.

Additional evidence supplied by the test writer, not rerun here:
`desktop_launch::launched_editor_keeps_identity_edits_and_owned_close_reopen`,
`automatic_project_save_ui::editor_drafts_and_selection_do_not_write_but_other_accepted_changes_still_save`,
`finish_panel_persistence::owned_roundtrip_retains_modes_exact_lengths_override_and_physical_facts`,
`routine_recovery_open::differing_recovery_never_intercepts_welcome_or_editor_open`,
and `refinement_persistence::version_two_layout_intent_survives_save_reopen_and_rejects_bad_links`
all passed in that earlier invocation. Their retained coverage includes accepted
autosaves versus drafts, current finish intent, routine sidecar handling, and v2
layout intent. Removed temporary diagnostics are background evidence only; the
retained regression cases above are the reproducible combined check.

The native evidence recorded in the issue #32 section above remains historical.
No fresh native audit or OS picker inspection was run for #114, and no controls,
layout, or artwork changed. Full repository gates, independent review, and any
required fresh native evidence remain the runner/coordinator's verification work.
