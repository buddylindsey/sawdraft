# Issue 113 implementation evidence

Capture startup now supplies the already-loaded project to an unnamed editor
session. It does not bind the source path, acquire editing ownership, or enable
recent history. Ordinary editor startup and early script dispatch are unchanged.
The locked baseline evidence remains unchanged.

## Checks actually run

- `SAWDRAFT_CAPTURE_TEST_EVIDENCE=/tmp/issue-113-native-evidence cargo test --locked --all-features --test command_capture_dispatch`: 2 passed. The first sandboxed invocation passed script dispatch but could not allocate an Xvfb display; the invocation with approved local display access passed both cases. This was an environment access failure, not an intermittent application failure.
- `cargo test --locked --no-default-features --test command_capture_dispatch`: 1 passed. This ran after GUI checks, avoiding replacement of the executable during another process test.
- `cargo test --locked --all-features --test project_file_regressions --test project_file_startup`: 15 passed.
- `cargo fmt --all -- --check`: passed.
- `python3 -m unittest tools.tests.test_release_packages`: 4 passed.
- `git diff --check`: passed.

The process tests compiled the production executable in both GUI and headless
configurations. They verified valid JSON validation, nonempty CSV/PDF exports,
meaningful nonzero malformed-input errors without GUI fallback, protected source,
five backups, recovery and isolated recent-history bytes, and ownership probes.
Native capture completed both already-owned-source iterations, with nonempty
1600×1000 PNGs and the same saved editor as the unowned source. The distinct
empty-project capture also passed, rejecting constant demo/Welcome output.

## Native inspection

Linux Xvfb with native Glow rendering; every child used private HOME, XDG and
application preference directories. Only temporary generated sources were used.
The existing real user history and house files were never used or modified.

Inspected the corrected [first owned-source capture](evidence/issue113-fixed/source-owned-0.png)
and [repeated owned-source capture](evidence/issue113-fixed/source-owned-1.png).
They show the selected three-drawer cabinet and editor controls without Welcome
or an ownership dialog. Explicit demo capture likewise showed that editor.

Also launched the production executable with `--demo` and no snapshot argument
on a private display, confirmed it remained open, then captured its native window
at [1600×1000](evidence/issue113-fixed/interactive-demo-1600.png) and
[1000×700](evidence/issue113-fixed/interactive-demo-1000.png) using X11 window
resize and ImageMagick. Both inspected images show the sample kitchen elevation,
Design/Plans/Shopping, and no Welcome or modal. The audit process was terminated
after inspection; this was startup verification, not a graceful-quit test.

Comprehensive repository suites, strict lint and release builds remain with the
coordinator as requested by the worker contract.
