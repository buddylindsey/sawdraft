# Debian packaging verification

Verified 2026-11-27 for the Debian release-workflow addition.

- Built the actual default-feature GUI executable with Rust 1.95.0 and the
  locked Cargo dependencies inside the workflow's pinned Debian 12 amd64 image.
- Produced `sawdraft_0.1.0~build.local_amd64.deb` (about 9.6 MiB). Debian derived
  `libc6 (>= 2.35)` and `libgcc-s1 (>= 4.2)` from the ELF; explicit dependencies
  also cover dynamically loaded desktop/graphics libraries.
- In a fresh container of the same image, APT installed the package and its
  dependencies. Checked the executable, desktop entry/icon, example and license.
  Debian slim's documentation exclusion was overridden only for SawDraft so
  these payload files could be checked as on a normal desktop installation.
- Exercised help, generated a saved demo, emitted the schema, and exported a
  nonempty `workshop-revision-1.pdf`. Captured and visually inspected the native
  1600×1000 elevation with Xvfb and Mesa software rendering.
- Removed the package with APT. The executable, launcher and icon were removed;
  the saved project remained intact.
- Four packaging integration tests pass using real ELF fixtures and Debian
  tooling: installer metadata/layout/permissions/checksums, manual-build version
  ordering, wrong-tag/architecture rejection, and existing tarball/ZIP contents.
  The layout test also uses a restrictive umask to check readable install paths.
- GitHub workflow validation with actionlint 1.7.7, desktop entry validation,
  shell syntax checks and `git diff --check` pass.

These are Debian 12 container checks, not manual validation of every Linux
desktop or interactive portal dialogs. The release workflow repeats the native
install test and retains its screenshot as an Actions artifact. No application
geometry, calculations or saved-project formats changed.
