# Releasing SawDraft

The [release workflow](../.github/workflows/release.yml) builds native x86_64
downloads when a GitHub Release is **published**, including a prerelease. Saving
a draft release or pushing a tag alone does not trigger this workflow.

## Publish a version

1. Start from reviewed code on `master` with passing Verify CI.
2. Set the version in `Cargo.toml` and update the root package entry in
   `Cargo.lock` in the same commit. Keep the source and documentation ready to
   ship before tagging it.
3. In GitHub, open **Releases → Draft a new release**. Create a tag matching
   the Cargo version, such as `v0.1.0`, targeting the reviewed commit on `master`.
4. Write the release notes, select prerelease if appropriate, then publish.
5. Watch **Actions → Build release downloads**. Downloads are attached only
   after both platform jobs succeed. A published release can be visible before
   the packages finish building.

The first release must target a commit containing this workflow and its scripts.
The packager rejects a release tag that does not match the checked-out Cargo
version. Both `v0.1.0` and `0.1.0` are accepted for version `0.1.0`.

## Outputs and testing status

For tag `v0.1.0`, the workflow attaches:

- `SawDraft-v0.1.0-windows-x86_64.zip`
- `SawDraft-v0.1.0-linux-x86_64.tar.gz`
- `SHA256SUMS.txt`

Each archive contains the native executable, launch instructions, illustrative
example projects, source commit/build information, the MIT license and bundled
font license. Artwork and fonts are embedded in the executable. Linux archives
preserve executable permissions. Windows uses the MSVC target with a statically
linked C runtime. These builds are unsigned and are not installers.

Linux builds use Ubuntu 24.04, run the all-feature automated tests and require
compatible desktop/runtime system libraries on the user's machine. The separate
Verify workflow continues to cover formatting, Clippy, headless tests and the
ordinary Linux release build.

**Windows builds are compile-only.** This workflow does not run Windows tests,
launch the app or verify dialogs, saving/recovery, graphics or installation on
Windows. The maintainer has no Windows computer for manual validation. The
[Windows notice](releases/WINDOWS_NOTICE.md) is included in the ZIP, shown in the
Windows job summary and appended to the published release notes. Existing
release notes are preserved, and reruns update the notice rather than duplicating it.

## Test packaging without publishing a release

Open **Actions → Build release downloads → Run workflow**, and choose `master`.
This builds the same packages and uploads them as workflow artifacts, retained
for 14 days. It does **not** create a tag, publish a GitHub Release or edit
existing release notes. Manual packages include a source-commit suffix, for
example `SawDraft-v0.1.0-build-abcdef0-windows-x86_64.zip`.

For local packaging of an existing Linux executable, use Python 3.11 or newer:

```sh
python3 tools/package_release.py --platform linux \
  --binary target/release/sawdraft --tag v0.1.0
```

Outputs are written under ignored `dist/`. Windows packaging uses the same
script with `--platform windows` and a Windows executable built on Windows.
Producing a ZIP alone is not evidence that the application works on Windows.

## Failed builds and reruns

If either platform fails, no upload job runs. Fix the problem and publish a new
version/tag when source changes are needed; do not move an existing release tag
to different code. A transient failure can be retried from the failed Actions run.
Rerunning the upload job replaces assets of the same names on that release and
verifies their SHA-256 checksums first. Publishing uses the built-in repository
token; no personal access token or signing secret is required.
