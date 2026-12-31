# Direct-launch ownership verification — issue #115

Verified 2026-12-31 against production revision
`b46ef7fcfdf8d4fa0e8d730e5df7a33a8d35efce`, with only the regression tests and
this evidence added. Platform: Pop!_OS 24.04 LTS, Linux
`7.2.6-76070206-generic`, x86_64. Native rendering used the production
`$CARGO_TARGET_DIR/debug/sawdraft` executable, Xvfb and the real GTK desktop portal.
No production behavior changed: ordinary startup already acquires Session ownership
through `DesktopApp::with_startup_path` before accepting an editor. This
verification-only delivery follows the [issue clarification](https://github.com/buddylindsey/sawdraft/issues/115#issuecomment-8249339132)
and parent #6 decisions 1–2 / acceptance matrix 5.

## Acceptance mapping

| Scenario | Evidence and observed outcome |
| --- | --- |
| Real separate processes and aliases | `desktop_launch_ownership::hosted_launch_real_process_aliases_and_release` opens distinct files simultaneously through the production desktop constructor, even with identical serialized project IDs. Same-file, equivalent-path and symlink launch requests are rejected while the original owner lives. Existing `project_file_ownership` tests additionally exercise atomic replacement and symlink-preserving saves. |
| Conflict / Cancel | `desktop_launch::launch_lock_conflict_uses_existing_copy_cancel_flow_once` exercises actual desktop input at both sizes. Native screenshots below show readable conflict text, Cancel and Open separate copy. Native Cancel returned to Welcome; New project opened and was cancelled without creating a file. |
| Saved snapshot / destination protection | `desktop_launch_ownership::hosted_owner_pending_42_copy_is_saved_36_and_failed_publication_preserves_bytes` holds 42 inches accepted but unsaved in a separate hosted owner process, with literal 36 inches on disk. The exact `Session::open_copy_owned` operation used by the desktop creates and owns a distinct 36-inch copy. Same-source, occupied, missing-parent and backup-publication failures preserve bytes; failed publication releases tentative ownership. Native copy completion at both sizes displayed 36 inches. Chooser cancellation retained the conflict; occupied destination and publication failure left Welcome without an active replacement. |
| Close / termination / pending write | Existing `project_file_ownership::close_waits_for_delayed_atomic_write_before_releasing_document` uses FIFO backpressure and a real challenger process: exclusion holds until settlement and the reopened content is the last accepted content. `close_project_gate::close_waits_for_latest_save_and_failure_retry_or_rescue` additionally exercises the GUI Close gate with 36 then 42 inches at both sizes. The hosted launch regression checks release after orderly owner exit and forced termination, reopening only after the original owner is gone. |

The two new regressions retain the passing diagnostics supplied by the test writer;
they close the hosted-constructor/process boundary and literal 36/42 snapshot gap
without duplicating or relaxing ownership implementation. Both scenarios reuse the
existing isolated HOME/XDG harness (at both configured sizes) so hosted workers
do not modify the real recent-project list. Subprocess protocol
entries are intentionally ignored as top-level tests and invoked explicitly by
the real-process harness.

## Commands actually run by the implementer

All commands below passed on this revision plus the added tests. Full repository
gates and independent review belong to the factory runner and are not claimed here.

| Command | Result |
| --- | --- |
| `cargo test --locked --all-features --test desktop_launch --test project_file_ownership --test project_file_copy --test desktop_document_open` | 19 passed; 2 ignored subprocess protocol entries. |
| `cargo test --locked --all-features --test desktop_launch_ownership` | 2 passed; 1 ignored subprocess protocol entry. Rerun after adjusting shared-helper imports and adding HOME/XDG subprocess isolation; passed. |
| `cargo test --locked --all-features --test close_project_gate close_waits_for_latest_save_and_failure_retry_or_rescue` | 1 passed; includes isolated input runs at 1000×700 and 1600×1000. |
| `cargo test --locked --all-features --test desktop_launch_executable production_launch_keeps_errors_in_a_native_window_for_both_argument_forms` | 1 passed with local display socket access; both positional and `--project` forms. |
| `cargo check --locked --all-features` | Passed. |
| `cargo clippy --locked --all-features --test desktop_launch_ownership -- -D warnings` | Passed after reusing `ui::welcome::ownership` instead of loading the shared module twice. Initial duplicate-module lint was fixed in the new test only. |
| `cargo fmt --all -- --check` | Passed. |
| `git diff --check` | Passed. |

Logs remain outside the worktree at `/tmp/issue-115-implementer-focused.log`,
`/tmp/issue-115-implementer-hosted-final.log`, `/tmp/issue-115-implementer-close.log`,
`/tmp/issue-115-implementer-executable.log`, `/tmp/issue-115-implementer-check.log`,
`/tmp/issue-115-implementer-clippy-final.log` and
`/tmp/issue-115-implementer-fmt.log`. The original writer's source, commands,
acceptance mapping and logs remain at `/tmp/issue-115-diagnostics/HANDOFF.md` and
adjacent files. These temporary files are supplemental; the tracked mapping,
regressions and native images are the durable evidence.

## Native execution and inspection

The native diagnostic used copied fixtures and isolated HOME/XDG preferences under
`/tmp/issue-115-native`, never a user's design. A separate process running the
production desktop constructor held `Source.cabinet`, accepted width 42 through
the existing application operation, and did not save it or pump an autosave timer.
Its saved fixture remained 36 inches. The rejected window was the real ordinary
production executable, launched positionally with that source path.

Display setup command:

```sh
Xvfb -displayfd 1 -screen 0 1600x1000x24 -nolisten tcp
```

The shell sandbox could not allocate X display sockets, so the private display
and native tests ran with authorized local socket access. An isolated D-Bus
session used `/usr/libexec/xdg-desktop-portal-gtk` and
`/usr/libexec/xdg-desktop-portal`, with `XDG_DESKTOP_PORTAL_DIR` restricted to a
copy of `gtk.portal`; readiness was checked with
`gdbus wait --session --timeout 20 org.freedesktop.portal.Desktop`.
This avoids sending a chooser to the host desktop. Native harness source and
commands are preserved at `/tmp/issue-115-native/native.py`, `start.sh`,
`fixture.rs` and `actions.jsonl`; the actions log includes exploratory setup
attempts as well as the final checks. These are diagnostic scripts, not a new
product process manager or file chooser implementation.

For each application size, native XTest input and screenshots were used to:

1. Inspect Project already open, including both buttons and the explicit warning
   that the last saved snapshot excludes unsaved changes in the other window.
2. Cancel to Welcome, open New project, and cancel creation.
3. Reopen the owned source, choose Open separate copy, inspect the GTK save
   chooser, cancel it and observe the retained conflict. Then select a distinct
   destination and inspect the native editor showing a 36-inch cabinet.
4. Keep the successful compact copy editable in its own process. In another
   source-launch window, select that occupied copy as the destination and confirm
   GTK Replace. Observe Welcome with a destination-ownership error, not an editor.
5. Select a different valid destination containing 30 inches with a directory at
   `failure.cabinet.bak1`, confirm Replace, and observe Welcome with the backup
   publication error. Compare source and failed destination bytes with their
   pre-operation snapshots.

The application client windows were 1000×700 and 1600×1000. The compact GTK chooser
was manually resized to 900×650; its default 1096×822 chooser is shown in the large
capture. The occupied/failure chooser interactions used 900×650 at both application
sizes. This establishes the inspected application controls and real chooser flow,
not a claim about every desktop environment's default dialog sizing.

| Native state inspected | 1000×700 application | 1600×1000 application |
| --- | --- | --- |
| Conflict, readable message and both actions | [Conflict](images/issue115/conflict-1000.png) | [Conflict](images/issue115/conflict-1600.png) |
| Cancel returns to Welcome | [Welcome](images/issue115/welcome-1000.png) | [Welcome](images/issue115/welcome-1600.png) |
| Welcome New action works | [New dialog](images/issue115/new-1000.png) | [New dialog](images/issue115/new-1600.png) |
| Actual GTK separate-copy chooser | [Chooser, 900×650](images/issue115/chooser-1000.png) | [Chooser on display](images/issue115/chooser-1600.png) |
| Cancelling chooser retains conflict | [Copy cancelled](images/issue115/copy-cancel-1000.png) | [Copy cancelled](images/issue115/copy-cancel-1600.png) |
| Successful copy editor, 36-inch label | [Copy editor](images/issue115/copy-open-1000.png) | [Copy editor](images/issue115/copy-open-1600.png) |
| Occupied destination rejected, no editor | [Occupied](images/issue115/occupied-1000.png) | [Occupied](images/issue115/occupied-1600.png) |
| Failed publication, no editor | [Publication error](images/issue115/publication-1000.png) | [Publication error](images/issue115/publication-1600.png) |

All linked images were opened and visually inspected. The conflict buttons and
snapshot explanation fit at both sizes; Cancel/New and chooser interactions
worked. The error states retain visible New/Open controls. File checks after the
native runs found:

- Source before/after and both successful copies: 16,215 bytes, width `36 in`,
  SHA-256 `ea8990f0a2a167ccd5e33f3d5d9175f324586724757945137bc0af06acdeb1ce`.
- Failed destination before/after: 11,677 bytes, width `30 in`, SHA-256
  `bc2fffe6aa52dace3daf1cb65d8bc1e24d202770c9da08dcdb3631616f6233d6`.

Setup corrections were confined to diagnostics: stale window IDs, focus after
chooser dismissal, and portal readiness were corrected before completing the
recorded flows. Initially the failure target was byte-identical to the source;
that correctly produced a no-op success instead of a backup attempt. The final
30-inch target forces publication and its failure is shown above. No intermittent
product-test failure was observed. No native Close-with-delayed-write capture,
network-lock behavior, Windows runtime or installed file-browser dispatch is
claimed; Close/write settlement is covered by the focused operation/input tests,
and those other platform/packaging concerns are outside #115.
