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
