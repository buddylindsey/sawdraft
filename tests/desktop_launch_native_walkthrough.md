# Issue 112 native launch verification

The new desktop input tests run at 1000×700 and 1600×1000 through
`tests/support/close_project.rs`. Those frames are automated interaction checks,
not native screenshot evidence. The executable test requires Linux, Xvfb and
xwininfo; it runs the production binary with isolated HOME/XDG directories and
checks window survival, file protection, ownership and recents for both argument
forms. A directory used as the unreadable input is deterministic even under root;
also exercise permission-denied regular files during the native check below.

Baseline actually observed at `efd159b78aa4ecb610fd7d5da9a17089d47d19a2`:

- `cargo test --locked --all-features --test desktop_launch_executable production_launch_keeps_errors_in_a_native_window_for_both_argument_forms`
  failed because production positional launch of the isolated missing
  `My House.cabinet` exited with `No such file or directory (os error 2)`.
- The initial sandboxed Xvfb attempt could not create display sockets. Repeating
  this focused test with local display socket access reached the application
  failure above. Native success/error layouts have **not** been inspected yet.

After implementation, inspect the production executable at **both** documented
window sizes, with an isolated preference directory and copied fixtures:

1. Launch without a filename: Welcome, usable New/Open, no placeholder document.
2. Launch `sawdraft 'My House.cabinet'` and
   `sawdraft --project 'My House.cabinet'`. Confirm the requested project, edit a
   36-inch cabinet to 42 inches, Close to Welcome, reopen and confirm 42 inches.
   Repeat with supported `.cabinet.json` and `.json` fixtures. Check Project menu
   navigation remains available after another Open/New/Close cycle.
3. Repeat both argument forms with missing, malformed, unsupported-version and
   permission-denied files. Confirm readable errors, visible usable New/Open,
   no editor, no failed recent, and unchanged primary/backup/recovery bytes.
4. Hold a source open in another process. Launch it, inspect Cancel and Open
   separate copy, cancel, then repeat and choose a distinct copy destination.
   Confirm the copy has the last saved snapshot and the source stays protected.
   Reuse the destination-protection cases in `desktop_document_open` and
   `project_file_ownership`; do not change ownership rules to make this work.
5. Leave windows repainting, inspect retained edits, then Close and native Quit.
   Check no launch replay, no duplicate recent entries and released ownership.
   Confirm demo, snapshot capture, validate/export and invalid scripted exits
   still work; reuse `project_file_regressions` and existing startup coverage.

Record platform, revision, exact commands, screenshots at each size, file results
and any limitations. A process/window assertion alone does not establish readable
native errors or usable layout. Comprehensive repository gates remain the factory
coordinator's responsibility.
