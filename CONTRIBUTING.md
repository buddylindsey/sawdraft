# Contributing to SawDraft

Start with the elevation → building plans → shopping workflow. Keep changes focused on making it easier for a DIYer to plan and build the cabinets in their house.

The [release guide](docs/RELEASING.md) describes Linux/Windows archives and the
Debian installer, including clean-container installation and native GUI checks.
Linux remains the manually exercised development platform; Windows packaging
does not establish tested Windows application support.

## 🚀 Set up your checkout

The supported development target is Linux with an X11 or Wayland desktop. The current Rust baseline is **1.95.0**, declared in `Cargo.toml` under `package.rust-version`; CI reads that value too. Install Rust through [rustup](https://rustup.rs/) and include rustfmt and Clippy:

```sh
rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy
rustup override set 1.95.0
```

Run these commands from this repository's root. The override is local to this checkout. Keep `Cargo.lock` committed and use the locked dependency set when reproducing a build.

On Ubuntu 24.04 / compatible Debian-based systems, install the build dependencies:

```sh
sudo apt-get update
sudo apt-get install --no-install-recommends \
  build-essential pkg-config libssl-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libwayland-dev
```

These cover the native eframe dependencies and the enabled Wayland backend. The [eframe Linux notes](https://github.com/emilk/egui/tree/0.33.3/crates/eframe) and [rfd backend documentation](https://docs.rs/rfd/0.15.4/rfd/#linux--bsd-backends) explain their respective dependencies. File dialogs use the desktop's XDG portal service/backend. Other Linux distributions need equivalent packages.

Start the sample house:

```sh
make demo
```

Or start an empty project with `make run`. See [the examples](examples/README.md) and [user guide](docs/USER_GUIDE.md) for features to try. Example dimensions and prices are illustrative.

## ✅ Verify a change

```sh
make verify
```

This is also the CI entry point. It stops at the first failed stage and runs:

1. Formatting check.
2. Strict Clippy for all targets and features.
3. All-feature tests, including egui input tests.
4. Headless tests without the GUI feature.
5. An optimized release build.

Individual targets are available during development: `make fmt`, `make lint`, `make test`, `make test-headless` and `make build`. GUI event tests use egui input directly and do not require a display. A native screenshot does require a real or virtual display. CI compiles/tests the GUI code; a green CI result does not replace inspection of changed native screens or printed documents.

For UI changes, follow [the visual style guide](docs/VISUAL_STYLE.md) and inspect 1600×1000 and 1000×700. The developer-operated native audit can be run with:

```sh
cargo run --locked --example layout_visual_audit -- \
  1600 1000 output/ui/architecture/1600 architecture
```

On a machine without a desktop, install `xvfb`, `xauth` and Mesa's software OpenGL runtime, then use a virtual X display:

```sh
env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 \
  xvfb-run -a -s '-screen 0 1920x1200x24' \
  cargo run --locked --example layout_visual_audit -- \
  1600 1000 output/ui/architecture/1600 architecture
```

Repeat with `1000 700` for the smaller window. Keep generated packets, captures and temporary project files under ignored `output/`. Record which checks actually ran in the relevant QA document; preserve historical evidence as historical evidence. [The documentation index](docs/README.md) lists the feature-specific QA records.

## 🧭 Find the right code

| Area | Start here | Responsibility |
| --- | --- | --- |
| Accepted edits and history | `src/application.rs` | Session previews, validation, apply, undo/redo, physical-work operations |
| Candidate preparation | `src/application/preparation.rs` | Ordered cross-feature geometry synchronization |
| Sink checks | `src/application/sink_verification.rs` | Input-basis invalidation and explicit confirmation requests |
| Exact inputs | `src/model.rs`, `src/measure.rs` | Portable project records and rational dimensions |
| Cabinet construction | `src/engine.rs` | Calculated parts, machining, hardware and readiness |
| Layout and planning | `src/layout.rs`, `src/placement.rs`, `src/planning.rs` | Placement, fit and planning operations |
| Linked assemblies | `src/bookcase.rs`, `src/crown.rs`, `src/upper_layout.rs` | Existing cabinet modules and their relationships |
| Cutting and buying | `src/cutting.rs`, `src/estimate.rs`, `src/purchasing.rs`, `src/project_work.rs` | Allocation, costs, scope and project supply/work facts |
| Drawings and packets | `src/drawing.rs`, `src/build_packet.rs`, `src/export.rs` | Derived elevations, cabinet guides, PDF/CSV output |
| Report sources | `src/application/reports.rs`, `docs/REPORTS.md` | Immutable accepted inputs, lazy purchase calculations and atomic packet publication |
| Native interface | `src/ui.rs`, `src/ui/` | Contextual controls, navigation and drawing adapters |
| File workflow | `src/ui/files.rs`, `src/application.rs` | File choices, draft protection and observed recovery lifecycle |
| Saving and compatibility | `src/persistence.rs`, `schema/` | Strict versioned documents, references and migrations |
| Tests | `tests/`, inline Rust tests | Domain, Session, persistence, output and UI contracts |

Read [ADR 0001](docs/adr/0001-project-work-facts.md) before changing physical work/supply history and [ADR 0002](docs/adr/0002-accepted-candidates.md) before changing preparation or verification. The [construction contract](docs/CONSTRUCTION.md) defines measurement reference planes and supported recipes.

## 🧪 Choose a meaningful test

### Project file ownership

`Session` owns the editable document and its OS lock. Open prepares an owned,
validated replacement before switching; Save As holds both source and destination
ownership through the synchronous save. Failed operations retain the current
Session, dirty state and recovery checkpoint. Closing/dropping the Session releases
ownership after its outstanding synchronous operation finishes. GUI commands and
direct-file startup use this boundary. Primary editable documents must use Session
operations. Independent outputs use `persistence::write_output`, which acquires a
fresh physical destination lock even if the calling Session owns that file;
`persistence::export_cabinet` is the shared GUI/CLI cabinet export operation.
Low-level `save_project`/`atomic_write` require the caller to hold destination
ownership (or to be creating isolated test fixtures); they do not reacquire a
Session's existing lock. Persistence acquires the same physical-file locks
for all five backup slots before rotating any history, and for recovery writes
and removal. Recovery ownership covers the observed-checkpoint check as well as
replacement. An independently opened backup blocks the save without changing
history or the deliberate file. An independently opened checkpoint blocks further
checkpoint writes/removal; a successful deliberate save keeps that checkpoint and
reports the cleanup failure as a warning. Auxiliary locks last through their
operation, leaving those files independently editable between operations.

`src/application/ownership.rs` resolves existing paths with `canonicalize`, including
file and parent-directory symlinks. New files use a canonical parent and filename.
It locks a sibling `<physical filename>.sawdraft-lock` with Rust's native
`File::try_lock` (flock on Linux; LockFileEx on Windows). The open handle, rather
than marker contents, owns the lock; the OS releases it after process termination.
The final owner explicitly unlocks before closing, so a concurrent Unix child
between fork and exec cannot briefly extend ownership after the Session closes.
The empty sidecar deliberately stays on disk. Never remove or replace a sidecar
while applications can own or acquire it: a second sidecar inode would permit a
second writer. Atomic replacement of the project leaves the sidecar lock intact.
The destination directory must permit creating/opening this sidecar.
Names ending in `.sawdraft-lock` (case-insensitive) are reserved: ownership
acquisition and shared atomic writes reject them, including symlinks resolving to
such files. Windows also trims its ordinary trailing dots/spaces for this check.
This prevents a document save from replacing a live sidecar inode. CLI
`--generate-demo` creates its project through Session and cannot overwrite an
owned destination. Regression coverage is in `tests/project_file_regressions.rs`.

#### Application write-path inventory (issue #2 export correction)

| Application route | Ownership before modifying the destination |
| --- | --- |
| New first save, ordinary Save, Save As, direct launch | Session lifecycle acquires/retains ownership; atomic replacement uses the owned physical target. |
| Separate copy | Session prepares an independently owned destination, checks source identity and overwrite approval, then publishes the saved snapshot before switching. |
| CLI `--generate-demo` | Session Save As. |
| GUI reusable-cabinet export and CLI `--export-cabinet` | Shared `export_cabinet` → `write_output`; fresh temporary ownership rejects another window's and the exporting window's active project. |
| GUI Plans/Shopping packets, allocations, CLI `--export` | CSV/PDF writers and purchases CSV publication use `write_output`. Fixed report names are also user-accessible project destinations; supported file links can point to projects or sidecars. |
| Scoped CSV contextualization | `with_output_destination` holds ownership across read, transformation and atomic publication. |
| Retired cut-sequence CSV cleanup | `with_output_destination` protects the physical destination before removal (an existing link itself is removed, preserving prior cleanup behavior). |
| CLI native `--snapshot` | Encode PNG in memory, then `write_output`; image-library file creation cannot truncate a protected destination. |
| Backup rotation / recovery replacement and removal | All backup slots are owned before rotation; recovery ownership encloses validation and replacement/removal. |
| Atomic-save temporary files | Unique sibling UUID name, create-new, sync, rename; failed-save cleanup removes only that operation's temporary file. |
| Ownership sidecars | Reserved suffix rejected before destination ownership/publication, including supported aliases; sidecars are opened without truncation and never removed. |

The audit searched all production `src/` filesystem writers, copies, renames,
deletions and image writers. Output locks last through each publication, including
failure cleanup, and are released afterward. Report packets remain a sequence of
individually protected outputs, not a new all-or-nothing directory transaction.
Destination chooser cancellation/overwrite confirmation remains the existing native
UI safeguard. The shared output helper does not grant permission to overwrite an
owned file even when its bytes would match. No portable schema or lock state changed.

This protects cooperating SawDraft instances on local filesystems with working
native locks and atomic rename. Linux is exercised by the real-process tests;
Windows native lock and replacement behavior still requires Windows execution,
and compilation alone does not establish support. Arbitrary network/cloud mounts,
hard-link aliases, external renaming/retargeting of an active document, and editors
that ignore SawDraft locks are outside this guarantee. Supported symlink saves
write the physical target while retaining the link. Lock/process state never
enters portable JSON; copied documents may share the same project ID.

`Session::open_copy` reads the last complete saved snapshot and independently
owns the destination before writing. It rejects the source itself and requires
explicit overwrite approval for existing files. The GUI supplies that approval
through the native save chooser. No copy claims to contain another window's
unsaved edits. Process ownership, alias/atomic-save, delayed-write and transactional
copy tests live in `tests/project_file_{ownership,copy,choices}.rs`.

- Test accepted edits through the same Session operations used by the GUI. Keep accepted project/design read-only; prepare an editable clone and preview/apply it.
- Check measurements and quantities against independently worked examples or applicable manufacturer evidence. Use exact values rather than a rounded drawing as the oracle.
- Use pure calculation tests for arithmetic, persistence tests for public formats and focused actual-input tests for UI wiring.
- Keep synthetic parts/financial fixtures when they isolate a numerical contract. The privileged families under `tests/internal/` run inside the application unit-test boundary; they do not provide a production mutation API. Use public operations when lifecycle behavior is what the test claims to prove.
- Preserve stable physical identities, original cut/assembled quantities and supply facts. Verify rejection/Cancel atomicity where an operation could change them.
- Compare prepared results directly. Avoid assertion helpers that repair or normalize the result being checked.

The [joint TDD/architecture review](docs/TEST_ARCHITECTURE_REVIEW.md) records three hardening recommendations. Raw changed-candidate preparation assertions and complete apron/support confirmation coverage now have regression tests; source-demand reconciliation for cutting remains open. These findings concern test coverage and are not evidence of incorrect current production cuts.

## 🤝 Work with developers and agents

Read [AGENTS.md](AGENTS.md), the relevant GitHub issue, and the applicable contracts before making changes. New work is tracked in GitHub Issues; [TICKETS.md](TICKETS.md) is the requirement/history record for TICKET-001 to TICKET-075 and stays authoritative for the requirements it defines. Later explicit product decisions supersede earlier overlapping text. Start at the [documentation index](docs/README.md) for the current workflow and known follow-ups.

[Project agent roles](.codex/agents/README.md) cover construction research, GUI work, workshop calculations, practical QA, independent review, architecture and TDD. Use the role needed for the task, with a bounded brief and explicit ownership. Consult the architect for shared-model/schema or cross-layer changes; small isolated fixes can follow existing decisions.

Keep PRs focused. Explain the concrete behavior change, the tests/checks run and any remaining limits. Save-format changes need strict compatibility/migration evidence. A construction change needs its applicable source and calculation; a competitor UI is not evidence for a physical dimension. Describe unfinished work honestly and mark tickets complete only after required checks/review pass.


Catalog cleanup lives in `src/application/catalog.rs` as guarded Session previews.
`src/ui/catalog.rs` owns search, expandable product/stock editors and queued UI
requests. The shared `project_work::stock_basis` remains the supply-shape rule;
avoid duplicating it or deleting physical records from a catalog editor.


Whole-cabinet batch previews live in `src/application/selection.rs`; transient
Ctrl/⌘+click state and queued UI actions live in `src/ui/multi_selection.rs`.
Identity renewal belongs to the application operation, and independent-base
copying is shared by layout/bookcase operations in `src/layout.rs`. Selection IDs
are not saved or treated as cabinet data.
