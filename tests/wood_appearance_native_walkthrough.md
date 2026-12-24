# Issue #57 native acceptance handoff

These are required implementation checks, **not checks passed by the test-writing stage**.
The automated `wood_appearance` tests use actual egui input and painter output, but
cannot establish native text readability, texture quality, or visual coordination.

Run the application at **1000×700** and **1600×1000**. Use the existing
`examples/plywood_catalog_audit.rs` workflow as the starting point. Keep screenshots
under `output/ui/wood-appearance/` (outside `.factory-out`, which the factory resets).

At each size:

1. Show a Shaker cabinet with a drawer and a door beside open shelving. Choose
   walnut plywood and independently choose walnut hardwood. Inspect coordinated
   warm tones, visible grain, rails/stiles, recessed centers, pulls, and dimension
   contrast. Switch plywood to a different wood; hardwood must remain unchanged.
2. Independently change case/shelf, back, door-center and drawer-center materials.
   Check visible case faces and shelves, including stacked bookcase modules. Check
   an explicit applied-panel material wherever that surface is visible; it must
   override case appearance. Inspect an island's opposing elevation as applicable.
3. Select cabinets and shelves through actual pointer input. Green outlines, names,
   measurements, Shaker seams and hardware remain visible against light and dark
   swatches. Confirm the same geometry and physical part quantities before/after.
4. Open Project settings → Materials. Exercise family and physical-material color
   fields with long custom names, blank metadata and a missing thickness variant.
   Labels must say the color is illustrative. Fields/actions fit or scroll; changing
   a draft and Cancel do not save, Apply does, and Undo/Redo refresh the controls.
5. Reopen a previous-version custom catalog with arbitrary legacy family color text.
   It must open safely, with a wood fallback rather than a species-name guess or an
   error. Missing variants remain visibly unresolved despite a usable swatch.
6. Confirm the shared texture is reused across cabinets/repaints. Exercise the
   no-texture renderer path in the implementation's renderer test/audit: configured
   colors must survive without the asset. No regenerated per-cabinet images.
7. Export the fabrication elevation and inspect its monochrome outlines/dimensions;
   material swatches and wood textures belong to the screen presentation.

Retain `plywood_family_catalog`, `plywood_catalog_editor`,
`plywood_catalog_accepted_edits`, `elevation_interaction`, and relevant existing
PDF/schema/history regressions. After implementation, run `make verify` (format,
strict all-target Clippy, all-feature tests, headless tests, release build). Record
actual native evidence and any access limitation; do not equate headless egui
assertions with native screenshot inspection.
