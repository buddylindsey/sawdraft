# Cabinet Designer

An offline Linux Rust desktop application for planning straight cabinet runs and islands, inspecting construction, and preparing shop and purchasing documents.

## Run

A Rust toolchain and normal Linux graphics libraries are required to build from source.

- Open the sample house: `cargo run -- --demo`
- Start a new project: `cargo run`
- Try appliance gaps, separate kick plates and a refrigerator upper: `cargo run -- --project examples/layout-refinements.cabinet.json`
- Try drawers, square-door stacked uppers, glass, counters and sinks: `cargo run -- --project examples/planning-additions.cabinet.json`
- Try cooktops, hoods, freezers, ovens and other appliances: `cargo run -- --project examples/appliance-planning.cabinet.json`
- Open a project: `cargo run -- --project examples/house.cabinet.json`
- Build a portable executable: `cargo build --release`, then run `target/release/cabinet-designer`.

The sample dimensions and prices are demonstrations, not supplier quotes or the user's measured house. Sink installation details start provisional.

## Command-line tools

- `cargo run --no-default-features -- --generate-demo /tmp/house.cabinet.json`
- `cargo run --no-default-features -- --validate /tmp/house.cabinet.json`
- `cargo run --no-default-features -- --export /tmp/house.cabinet.json /tmp/cabinet-shop`
- `cargo run --no-default-features -- --export-cabinet PROJECT CABINET_ID OUTPUT`
- `cargo run --no-default-features -- --schema`
- `cargo run --no-default-features -- --schema cabinet`

Run `cargo test` for domain, persistence, workshop and GUI event tests. Run `cargo test --no-default-features` for headless tests.

Native rendering can be captured with `cargo run -- --demo --snapshot /tmp/cabinet.png --view front`. Views include elevation, front, back, left, right, top, bottom, section, part, cutting and costs. The legacy plan capture name maps to elevation. The everyday interface has three tabs: Design, Plans and Shopping. Design uses a walnut Shaker elevation with direct selection, drag/rearrange and click-to-fill spaces. Recorded supply and production tools remain secondary advanced tools. On a headless Linux machine use a virtual X display.

## Design and data

- [User guide](docs/USER_GUIDE.md)
- [Visual style and UI conventions](docs/VISUAL_STYLE.md)
- [AI/specification format](docs/FORMAT.md)
- [Construction and hardware evidence](docs/CONSTRUCTION.md)
- [Cutting and purchasing conventions](docs/CUTTING.md)
- [Engineering ticket](TICKETS.md)

The editable project is readable JSON, not an exported drawing. Whole-house projects embed their construction/hardware/material settings so another session can reproduce them. Standalone cabinets can be shared and imported with a preview. Schema-valid documents also undergo cabinet-specific calculations and validation.

Cabinets use the reference face-frame approach and self-built rectangular drawer boxes. Countertop fabrication, corner cabinets, interactive 3D, CNC and custom drawer shapes are outside this release's scope.

## Verification

The same project operations drive the GUI, CLI and tests. Dimensions remain exact rational values in inches, including exact manufacturer metric conversions. The initial Blum TANDEM profile uses the 2025 manufacturer's specifications; the original cabinet PDF's conflicting drawer-width values are not treated as authoritative slide dimensions.

Read readiness and issues in the application and reports: incomplete sink/hardware data do not become ready-to-cut dimensions or complete cost estimates. Site-specific mounting and supported construction details are explained in the construction notes.
