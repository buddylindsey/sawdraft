# Installed file-browser opening — issue #118

**Passed installed native verification on 2026-12-31.** Source revision:
`85c7c5b7a665c35f393e98d55d3b07ea949bd6ef`. This completes the previously
pending native evidence in this record. No production defect or missing
application regression was demonstrated; no production code or existing test
was changed. This verification-only delivery follows
[issue #118's clarification](https://github.com/buddylindsey/sawdraft/issues/118#issuecomment-8249339995)
and parent #6, implementation decision 4 / acceptance row 12.

## Platform and isolation

The actual installed runtime was **Debian GNU/Linux 13.8 (trixie), amd64**, in a
private Docker container named `sawdraft-118`, with PCManFM 1.4.0-1,
xdg-desktop-portal-gtk 1.15.3-1, Xvfb, Mesa software rendering and a private
D-Bus session. Image: `debian:trixie-slim`, digest
`sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979`.
Docker server: 29.9.2. The container ran as root, without a window manager;
XTest input used `xdotool`, and ImageMagick captured actual native windows.
These are native GUI interactions, not egui test frames or mocked choosers.
Window dimensions below are client dimensions on a 1700×1100 private display.

The current all-feature debug executable was built with Rust 1.95.0 on the
Pop!_OS 24.04 LTS host and packaged by `tools/package_deb.py` as
`sawdraft_0.1.0~build.85c7c5b_amd64.deb`. Binary and package hashes are in
[build-sha256.txt](../qa/issue118/native/build-sha256.txt). This is not a newly
built Debian 12 release-baseline artifact: [DEBIAN_QA.md](DEBIAN_QA.md) remains
separate historical Debian 12 evidence. The release workflow and Windows
runtime were not run here. Native Wayland and other desktop environments are
not claimed.

Only copied fixtures and container-local HOME/XDG state were used. No SawDraft
package was installed on the host, no host MIME association was changed, and
no original user project was opened. Container package installation/removal
used the explicitly authorized elevated Docker access. The prior sandbox
socket denial and disabled native computer tool did not prevent shell-driven
native testing.

## Acceptance mapping

| Criterion | Actual result and durable evidence |
| --- | --- |
| Install and open `My House.cabinet` through the actual file browser/Open With route | APT installed the package successfully ([install log](../qa/issue118/native/install.log)). PCManFM's right-click menu offered **SawDraft** for the file ([menu](../qa/issue118/native/open-with.png)); clicking it opened the hosted editor. `/proc` recorded `sawdraft --project /projects/My House.cabinet` ([argv](../qa/issue118/native/dispatched-command.txt)), and its open descriptors included the project's ownership lock ([fds](../qa/issue118/native/owned-fds.txt)). |
| Intended owned design and Close → Welcome | The fixture identifies **Installed House**, Kitchen / Library, a 180-inch wall, 108-inch ceiling and a 42-inch drawer cabinet. Native editor captures show those values at [1000×700](../qa/issue118/native/success-1000.png) and [1600×1000](../qa/issue118/native/success-1600.png). The [Project menu](../qa/issue118/native/project-menu.png) identifies `My House.cabinet`. Clicking Close project returned to Welcome: [1000](../qa/issue118/native/closed-1000.png), [1600](../qa/issue118/native/closed-1600.png). No edit was needed to prove dispatch. |
| Both project-extension MIME globs; explicit `.json` route preserved | Installed `gio info` identifies both `.cabinet` and `.cabinet.json` as `application/x-sawdraft-project` ([phase record](../qa/issue118/native/phase-installed.txt)). Double-clicking `Second House.cabinet.json` in PCManFM also opened the editor ([screen](../qa/issue118/native/second-glob.png), [argv](../qa/issue118/native/second-command.txt)). Welcome → Open project invoked the real GTK portal chooser; typing `/projects/explicit.json` and accepting opened the design. Chooser: [1000](../qa/issue118/native/chooser-1000.png), [1600](../qa/issue118/native/chooser-1600.png). Result: [1000](../qa/issue118/native/json-open-1000.png), [1600](../qa/issue118/native/json-open-1600.png). |
| Missing/invalid installed-launcher inputs produce usable errors without replacement files | `gio launch` used the **installed desktop entry** for both paths ([executed script](../qa/issue118/native/errors.sh)). Missing: [1000](../qa/issue118/native/missing-1000.png), [1600](../qa/issue118/native/missing-1600.png). Malformed: [1000](../qa/issue118/native/invalid-1000.png), [1600](../qa/issue118/native/invalid-1600.png). Each shows a readable reason with New/Open available. New was clicked and opened its [form](../qa/issue118/native/error-new-action.png); Cancel returned without creating a file. Open subsequently invoked the real chooser and reached the owned-project conflict flow. The missing file remained absent and malformed bytes stayed unchanged. |
| Parent matrix ownership Cancel/copy and long-path checks | A second installed instance owned the original when Open was accepted: conflict [1000](../qa/issue118/native/lock-1000.png), [1600](../qa/issue118/native/lock-1600.png). Cancel returned to [Welcome](../qa/issue118/native/lock-cancel-1000.png). A further installed-launcher dispatch produced the [same conflict](../qa/issue118/native/launcher-lock-1600.png); Open separate copy invoked GTK Save: [1000](../qa/issue118/native/copy-chooser-1000.png), [1600](../qa/issue118/native/copy-chooser-1600.png). Saving `/projects/separate.cabinet` opened the expected design: [1000](../qa/issue118/native/copy-success-1000.png), [1600](../qa/issue118/native/copy-success-1600.png). JSON comparison verified identical room/design content and the source stayed byte-identical. A 310-character project path opened via the installed launcher with readable, bounded menu identity and accessible actions: [1000](../qa/issue118/native/long-menu-1000.png), [1600](../qa/issue118/native/long-menu-1600.png), [assertion](../qa/issue118/native/long-result.txt). |
| Preserve generic JSON associations and project bytes through install/remove | Four snapshots: [before](../qa/issue118/native/phase-before.txt), [installed](../qa/issue118/native/phase-installed.txt), [after native use](../qa/issue118/native/phase-after-native.txt), [removed](../qa/issue118/native/phase-removed.txt). In all four, generic JSON defaults to the seeded `org.xfce.mousepad.desktop`, the association file SHA-256 is unchanged, and all five original fixtures have identical SHA-256 values. APT removed SawDraft's executable, desktop entry and MIME definition while retaining projects. [Verification script](../qa/issue118/native/verify.py) passed, recorded in the [removal log](../qa/issue118/native/removal.log). Opening creates normal lock sidecars; those are not replacement projects or changes to original project bytes. |
| Portable Windows guidance and untested-runtime notice retained | [DOWNLOAD_README.md](DOWNLOAD_README.md) still documents manual Windows Open With and portable use; [WINDOWS_NOTICE.md](WINDOWS_NOTICE.md) still explicitly states that Windows is not manually runtime tested. Both are unchanged. Existing archive coverage verifies notice inclusion. |

The screenshots were visually inspected. Success screens show the expected
cabinet and navigation; errors retain legible messages and usable actions;
lock/copy controls fit; long identity text truncates/wraps within its menu.
The independent native fixture expectation is 180 − 42 = 138 inches of open
wall, which the narrow elevation shows. The reused application regression
separately tests 36 + 6 = 42 inches across editing, persistence and reopen.
No construction rule is introduced here.

## Commands and interaction record

The retained [native evidence directory](../qa/issue118/native/) contains the
fixture, shell setup/phase scripts, error and long-path drivers, final
assertions, package/build logs and native screenshots. These are one-off QA
drivers for the isolated environment, not additions to the normal test suite.
The full temporary workspace remains `/tmp/issue118-native/`. After evidence
collection, `docker rm -f sawdraft-118` removed the task container; the package
had already been removed and its preservation assertions had passed.

Core commands actually executed (container-only paths shown where appropriate):

```sh
cargo build --locked --all-features --bin sawdraft
GITHUB_SHA=$(git rev-parse HEAD) python3 tools/package_deb.py \
  --binary "$CARGO_TARGET_DIR/debug/sawdraft" --output /tmp/issue118-native/packages
docker --host=unix:///var/run/docker.sock info --format '{{.ServerVersion}}'
docker --host=unix:///var/run/docker.sock run -d --name sawdraft-118 debian:trixie-slim sleep infinity
# Inside the fresh container:
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y xvfb xauth dbus-x11 pcmanfm \
  xdg-desktop-portal-gtk xdg-utils imagemagick x11-utils xdotool python3 \
  libgl1-mesa-dri mousepad
DEBIAN_FRONTEND=noninteractive apt-get install -y libglib2.0-bin
# Setup and fixtures were copied with docker cp; the private session used:
/evidence/start.sh
/evidence/install.sh
/evidence/ui.sh pcmanfm /projects
/evidence/ui.sh /evidence/errors.sh
/evidence/ui.sh python3 /evidence/long.py
/evidence/phase.sh after-native
apt-get remove -y sawdraft
/evidence/phase.sh removed
python3 /evidence/verify.py
```

Native input used `docker exec sawdraft-118 /evidence/ui.sh ...`. In PCManFM,
right-click at `(391,100)` selected My House, then clicking `(450,142)` selected
SawDraft. After returning to `/projects`, double-click `(294,205)` opened Second
House. The Project menu and Close were clicked at `(215,30)` and `(240,325)` on
the wide editor. Welcome Open was `(500,255)` at 1000 width. Chooser input used
`xdotool windowfocus "$c" key ctrl+l key ctrl+a`, `xdotool type --clearmodifiers
/path/to/project`, and `xdotool key Return`. Windows were resized with
`xdotool windowsize "$w" 1000 700` / `1600 1000` and captured with
`import -window "$w" /evidence/name.png`. Later interaction was inspected
between steps; coordinates/window IDs are session-specific, not a portable
automation contract.

Resolved setup/driver diagnostics: the shared Cargo cache initially needed
escalated write access; rerunning the build with authorized access succeeded.
`gio` was initially absent, so `libglib2.0-bin` was installed before collecting
the complete baseline/install snapshots. PCManFM's directory bar rejected a
file path as a directory; the file was then opened by double-click in its
folder. A screenshot command with an absent target entered interactive
selection and was stopped; subsequent captures required an existing window
and a timeout. A reused chooser location field needed Ctrl+A before typing;
the corrected selection reached the expected conflict. These were diagnosed
harness/input issues, not failing application tests retried until green.

## Existing checks and final checks

The earlier invocation's passing focused results are preserved, not claimed
as rerun in this continuation:

```sh
cargo test --locked --all-features --test desktop_launch launched_editor_keeps_identity_edits_and_owned_close_reopen
cargo test --locked --all-features --test desktop_launch rejected_launch_preserves_protected_files_and_welcome_actions
python3 -m unittest tools.tests.test_release_packages.ReleasePackages.test_installer_layout_metadata_and_checksums tools.tests.test_release_packages.ReleasePackages.test_existing_archives_keep_notices_and_executable
cargo check --locked --all-features
```

One success test, one error test and two packaging tests passed without skips;
Cargo check passed. Logs remain in [../qa/issue118/](../qa/issue118/).
The test writer's original handoff remains at
`/tmp/sawdraft-issue118-test-writer/`; previous worker logs remain at
`/tmp/sawdraft-issue118-implementer/`.

This continuation ran the current binary build, package build, actual native
scenarios, four-phase preservation assertions, `cargo fmt --all -- --check`
and `git diff --check`, all successfully after the documented setup fixes.
No new failing regression was invented. `desktop_launch_executable` and
`tools/test_debian_install.sh` were not rerun; the latter is distinct from this
interactive container verification. Comprehensive factory gates and
independent review remain the runner's responsibility.
