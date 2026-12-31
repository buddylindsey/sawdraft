<div align="center">

# SawDraft 🪵🛠️

**Design your space. Build it yourself.**

An offline Rust desktop app for DIYers designing cabinets for their own homes.

![Rust](https://img.shields.io/badge/Rust-1.95.0-000?logo=rust)
![egui](https://img.shields.io/badge/GUI-egui-25633D)
![Linux](https://img.shields.io/badge/Linux-desktop-FCC624?logo=linux&logoColor=black)
![JSON](https://img.shields.io/badge/Projects-portable_JSON-64748B)
[![CI](https://github.com/buddylindsey/sawdraft/actions/workflows/verify.yml/badge.svg)](https://github.com/buddylindsey/sawdraft/actions/workflows/verify.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

</div>

SawDraft takes room measurements and cabinet choices through three steps: **Design → Plans → Shopping**. Arrange walnut Shaker cabinets in an elevation, inspect their dimensions, then prepare building guides, grain-aware cut layouts and a material list.

<p align="center">
  <img src="docs/images/design.png" width="1080" alt="Actual SawDraft desktop app showing walnut Shaker cabinets, uppers and open bookcases" />
</p>

*The native app with illustrative project data. The walnut preview is a visual finish; actual materials and prices come from the project.*

## 📌 Table of Contents

- [Why I Built This](#-why-i-built-this)
- [What Works Today](#-what-works-today)
- [Downloads](#-downloads)
- [Quickstart](#-quickstart)
- [Useful Commands](#-useful-commands)
- [Architecture](#-architecture)
- [Project Structure](#-project-structure)
- [Scope](#-scope)
- [Docs](#-docs)
- [Contributing / Next Steps](#-contributing--next-steps)
- [License](#-license)

## 💡 Why I Built This

I wanted to plan the cabinets for my house without drawing every cabinet by hand in SketchUp. I needed to see how a run would look, work out widths and drawer layouts, and leave with something useful at the lumber store and in the shop.

That is the goal here: a visual design surface, understandable plans and a shopping list. Straight runs, kitchen sinks, bathroom vanities, islands, uppers and built-ins all need to fit into that workflow without turning the app into a complicated CAD package.

## ✅ What Works Today

- **Visual design:** elevation-based cabinet selection, dragging/reordering, neighbor snapping and click-to-fill spaces.
- **Rooms and openings:** local ceiling heights, doors, windows, pass-throughs and appliance openings, including refrigerator uppers.
- **Configurable cabinets:** drawer/door layouts, multiple measured sinks, square-door top uppers, open bookcases and crown choices.
- **Building plans:** pictured cut pieces and labeled assembly views, plus separate PDFs for cut maps, paper part labels and exact machining details. CSV lists keep the underlying dimensions.
- **Cutting:** grain-aware sheet and measured-board layouts, labeled parts, cut sizes and explicit exclusions for unresolved work.
- **Shopping:** sheet totals, hardwood board feet, hardware, price entry and scoped costs with clear missing information.
- **Portable projects:** readable, versioned JSON; save/reopen, undo/redo and reusable cabinet import/export with a review step.

The app is actively developed for DIY cabinet planning. Missing manufacturer, hardware or installation facts remain visible in the plans; a sizing preview does not approve construction. Sample dimensions and prices are examples to replace with your own measurements and quotes.

Projects open directly into the editor from Welcome, the Project menu, Recent
projects or a supported desktop file association. Accepted changes to a named
project save automatically; Close project returns to Welcome, and Save As
switches to the new destination only after it succeeds. New projects and Save
As suggest `.cabinet`; existing `.cabinet.json` and `.json` projects remain
openable without being renamed. See the [file-workflow evidence index](docs/FILE_WORKFLOW_EVIDENCE.md)
for the tested scenarios and remaining platform checks.

## 📦 Downloads

[GitHub Releases](https://github.com/buddylindsey/sawdraft/releases) provides
download packages after a release is published and its build workflow finishes:

- **Windows x86_64:** ZIP containing `sawdraft.exe`, examples and licenses.
- **Linux x86_64:** tarball containing `sawdraft`, examples and licenses; built
  on Ubuntu 24.04 for a compatible Linux desktop.
- **Debian amd64:** `.deb` installer built on Debian 12, with APT dependencies,
  an application-menu launcher, examples and licenses. Install the downloaded
  file with `sudo apt install ./sawdraft_0.1.0_amd64.deb` (use its actual filename).

**Windows downloads are automated, experimental builds without manual Windows
testing.** The maintainer does not have a Windows computer. The release workflow
compiles Windows code but does not run Windows tests or validate its GUI and
save/recovery behavior. Read the [Windows build notice](docs/releases/WINDOWS_NOTICE.md).

Archives include launch instructions; releases include `SHA256SUMS.txt`. Linux
packages require compatible system libraries. If no packaged release is listed,
use the source quickstart below. See [Releasing SawDraft](docs/RELEASING.md) for
the maintainer workflow and manual build-only runs.

## 🚀 Quickstart

Prerequisites: Linux, Rust **1.95.0** with rustfmt/Clippy, Make and the native graphics build dependencies. Follow [the contributor setup](CONTRIBUTING.md#-set-up-your-checkout) for Ubuntu-compatible package commands.

Clone the repository:

```sh
git clone https://github.com/buddylindsey/sawdraft.git
cd sawdraft
```

From the repository root:

```sh
make demo
```

Start a new project:

```sh
make run
```

Try a feature-focused example:

```sh
cargo run --locked -- --project examples/planning-additions.cabinet.json
cargo run --locked -- --project examples/bookcases.cabinet.json
cargo run --locked -- --project examples/crown-styles.cabinet.json
```

Build the executable:

```sh
make build
./target/release/sawdraft
```

There is no account, API key or server to configure. Projects are local files. See [the user guide](docs/USER_GUIDE.md) for the design and building workflow.

## 🛠 Useful Commands

Verify the checkout with the same command CI runs:

```sh
make verify
```

Focused development checks:

```sh
make fmt
make lint
make test
make test-headless
```

Generate a sample project or export an existing one without GUI dependencies:

```sh
cargo run --locked --no-default-features -- --generate-demo /tmp/house.cabinet.json
cargo run --locked --no-default-features -- --validate /tmp/house.cabinet.json
cargo run --locked --no-default-features -- --export /tmp/house.cabinet.json /tmp/cabinet-shop
cargo run --locked --no-default-features -- --export-cabinet PROJECT CABINET_ID OUTPUT
cargo run --locked --no-default-features -- --schema
cargo run --locked --no-default-features -- --schema cabinet
```

Capture the actual native app on a desktop or virtual X display:

```sh
cargo run --locked -- --demo --view elevation --snapshot /tmp/cabinet.png
```

All-feature tests include egui input workflows. Native screenshot inspection and printed-plan review remain additional checks when those outputs change. See [Contributing](CONTRIBUTING.md) for the full verification contract.

## 🧭 Architecture

One accepted project supplies the drawings, cabinet parts, cut layouts and purchase requirements.

```mermaid
flowchart LR
  input["GUI / imported JSON"] --> review["Session: prepare, validate, review"]
  review --> project["Accepted project"]
  project --> engine["Construction calculations"]
  engine --> drawing["Elevations and cabinet guides"]
  engine --> cutting["Cut layouts"]
  cutting --> buying["Materials and costs"]
  engine --> buying
  drawing --> output["Native views / PDF / CSV"]
  cutting --> output
  buying --> output
```

- **Session owns accepted edits.** Previews bind to the current project state; an outdated review must be regenerated.
- **Dimensions stay exact.** Rational measurements drive construction; rounded display values do not feed back into calculations.
- **Preparation has one owner.** Linked uppers, bookcases, crown and independent bases synchronize through the shared application boundary.
- **Reports share the calculations.** Named scopes retain original physical parts, and buying totals distinguish known costs from missing requirements.
- **Physical work remains recorded.** Design undo preserves project supply and original cut/assembled history.

Read the [architecture decisions](docs/README.md#-architecture-and-contracts) before changing these boundaries. AI-authored cabinet JSON is supported through the documented format and normal import review; AI is not an embedded service in the app.

## 🗂 Project Structure

```text
src/application.rs      Accepted edits, previews, history and physical-work operations
src/application/        Candidate preparation and sink-verification rules
src/model.rs            Portable project records
src/measure.rs          Exact dimensions
src/engine.rs           Construction, parts, machining and readiness
src/layout*             Placement and fitting operations
src/planning*           Drawer/upper/sink planning helpers
src/ui*                 Native egui interface and shared visual style
src/drawing*            Calculated drawings and schematic artwork
src/export*             PDF/CSV and packet output
src/cutting.rs          Stock allocation and cut layouts
src/estimate.rs          Material/hardware costs
src/persistence.rs      Saving, strict validation and migrations
tests/                  Domain, Session, persistence, output and UI tests
schema/                 Current and frozen older JSON contracts
examples/               Runnable sample projects
assets/                 Bundled fonts, textures and illustrations
docs/                   Guides, contracts, architecture decisions and QA evidence
.codex/agents/          Project development/review roles
Makefile                Local commands and the CI verification entry point
```

The [contributor source map](CONTRIBUTING.md#-find-the-right-code) covers the remaining feature modules and test boundaries.

## 🎯 Scope

The focus is straight cabinet runs and islands, 2D elevations, ordinary self-built drawers, usable build guides and understandable material purchases. Countertop thickness/color provide a visual and height reference; fabrication stays with the countertop supplier.

3D, CNC, corner-cabinet design, arbitrary drawer shapes and inventory management are outside the current scope. Construction profiles describe supported recipes and evidence; they do not certify structural loads or replace product-specific installation instructions.

## 📚 Docs

- [Documentation index](docs/README.md) — choose a guide, contract or QA record by task.
- [File-workflow evidence index](docs/FILE_WORKFLOW_EVIDENCE.md) — parent #6 acceptance rows, existing evidence and outstanding checks.
- [User guide](docs/USER_GUIDE.md) — Design, Plans and Shopping.
- [Contributing](CONTRIBUTING.md) — setup, verification, source map and test conventions.
- [Visual style](docs/VISUAL_STYLE.md) — the shared interface and drawing direction.
- [Project / cabinet format](docs/FORMAT.md) — portable JSON and AI handoff.
- [Construction](docs/CONSTRUCTION.md) and [cutting](docs/CUTTING.md) — physical rules, sources and purchase semantics.
- [Agent guidance](AGENTS.md) and [role catalog](.codex/agents/README.md) — working with project agents.
- [Tickets](TICKETS.md) — detailed requirements and implementation history.

## 🤝 Contributing / Next Steps

Keep changes focused on the design → plans → shopping journey, include meaningful checks and document consequential tradeoffs. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and run `make verify` before handing work over.

The [joint TDD/architecture review](docs/TEST_ARCHITECTURE_REVIEW.md) identifies the next test-hardening work: reconciling cuts with original part demand, comparing raw prepared results, and covering explicit apron/support confirmation lifecycles. Those are open recommendations, separate from the implemented architecture cleanup.

## 📄 License

SawDraft is licensed under the [MIT License](LICENSE). Bundled Liberation Sans
fonts retain their [SIL Open Font License and attribution](assets/fonts/LICENSE.txt).
The [asset notes](assets/README.md) document the bundled artwork and fonts.
