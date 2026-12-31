# Issue 113 fail-first native evidence

Observed on Linux 7.2.6-76070206-generic x86_64, at production revision
`a3af9550d5e88753fd0c10a8a9220eb8bc449b73`, with the new integration test.
All sources were generated temporary projects. Child HOME, XDG, application-data
and runtime directories were isolated. No real house or user preferences were read.

## Actual executable checks

`cargo test --locked --all-features --test command_capture_dispatch validation_and_export_dispatch_without_a_display_and_preserve_inputs`
passed. The same test passed with `--no-default-features` instead of
`--all-features`. Both execute validation/export of valid and malformed temporary
inputs, checking JSON report contents, nonempty CSV/PDF outputs, meaningful
nonzero failures, unchanged source/backup/recovery/history bytes and released
ownership. An empty project independently implies zero parts; no dimensional or
quantity calculations are introduced by this ticket.

`SAWDRAFT_CAPTURE_TEST_EVIDENCE=/tmp/issue-113-native-evidence cargo test --locked --all-features --test command_capture_dispatch repeated_native_capture_reads_saved_source_without_taking_editor_ownership`
failed for the intended behavior. Private Xvfb was used, with native Glow
rendering at 1600×1000. The test was run with local display-socket access after
the sandbox prevented Xvfb from allocating a display. It reached the application
failure, rather than treating a missing display as evidence of a product bug.

The actual image files were inspected:

- [Explicit demo capture](evidence/issue113/explicit-demo.png) shows the sample
  three-drawer cabinet editor, Design/Plans/Shopping, and no Welcome screen.
- [Unowned source capture](evidence/issue113/source-unowned.png) shows the same
  saved design from `Copied sample house with spaces.cabinet`, with no Welcome.
- [Owned source capture](evidence/issue113/source-owned-0.png) incorrectly shows
  an empty project with a **Project already open** modal. Capture should read the
  saved snapshot without becoming an editing owner. The observed comparison
  failure reported mean RGB delta `22.61558181818182` against the saved design.

A fourth, empty-project capture also exited with a decodable nonempty PNG and
visibly showed the empty editor, distinct from the sample design. This guards
against satisfying the image comparisons with a constant demo or Welcome image.
Comparisons use images produced during the same test, not these evidence PNGs.
The central canvas comparison excludes status/decorations and permits mean RGB
delta up to 2 on the 0–255 scale for rasterization variation.

Before the intended failure, every capture exited successfully, source and all
five backups/recovery/history remained byte-identical, the existing owner's
ownership survived capture, and ownership was available after that owner closed.
The second owned-source iteration is asserted by the test but was **not reached**
on this baseline. Both iterations must complete after implementation.

## Remaining verification

These images document a baseline failure, not completed native acceptance.
After fixing capture startup, rerun and inspect the corrected owned-source image
and the repeated run; also exercise interactive `sawdraft --demo` without capture.
No 1000×700 interactive inspection or package checks were performed by this test
writer. Preserve the existing `project_file_regressions`, `project_file_startup`
and `tools/tests/test_release_packages.py` checks. The coordinator owns repository
formatting, strict lint, all-feature/headless suites, release build and packaging
verification; this test writer ran only focused tests and the formatting check.
Run GUI/headless build checks sequentially: Cargo's production binary pathname
is shared across feature sets, so a concurrent build can replace the executable
while a process test is running.
