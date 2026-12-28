# Issue #82 native acceptance handoff

Status: not executed by the test-writing agent. The Rust tests use actual egui
pointer/key events at 1000×700 and 1600×1000 and assert Session state. They do
not constitute native window or screenshot evidence.

After implementing the controls, follow docs/VISUAL_STYLE.md and the batch's
artifacts/finish-panels-spec/native-evidence.md. Reuse the real eframe/Glow input
and screenshot patterns in examples/project_material_settings_audit.rs,
examples/cabinet_material_details_audit.rs and
examples/variant_buying_offers_audit.rs. Use the shared CARGO_TARGET_DIR for the
binary; tools/run_native_audit.py assumes a different target directory.

At both native sizes, capture and inspect these states in
output/ui/issue-82/{1000x700,1600x1000}; record actual results and screenshot paths
in docs/SIMPLE_DESIGN_QA.md:

1. Open Project settings → Materials. Select configured walnut finish plywood
   while birch remains the box material and hardwood remains independent.
   Inspect the long family/product names, effective finish value and source.
   Apply through the existing footer, close, save and reopen. The finish choice
   must persist without activating coverage, creating stock or changing prices.
2. Select one cabinet in the drawing, open its existing Details materials
   controls and choose a different nominal quarter-inch family with actual
   6 mm sheet thickness. Inspect its Custom source and the other cabinet's
   Project source. Use default, cancel it, then repeat and Apply. Inspect the
   inherited value/source; preserve explicit face choices. Reopen repeatedly.
3. Browse dropdowns, use keyboard navigation and scroll long entries. Cancel
   project and cabinet changes; close Project settings with an outstanding
   draft. Check reachable Apply/Cancel/Done and fixed cabinet actions, readable
   labels, full-name hover, focus, clipped popups and deliberate scrolling.
   No separate Save flow or competing material catalog should appear.
4. Remove walnut's nominal 1/4 variant, keeping its physical sheet in the
   catalog. From project Materials and cabinet Details, use the finish repair
   link to the existing family editor. Verify the prefilled nominal quarter-inch
   requirement, choose the actual 7/32-inch product, Apply and return. The link
   must not open the Case 3/4-inch editor or create records merely by opening.
5. With no finish sheet offer, open the existing scoped stock editor through
   its repair link; add a 48×96 offer using pointer and keyboard and Apply.
   Price remains unknown. Reopen the exact offer's price repair, explicitly
   accept known zero and inspect that the price warning clears. Cancel edits
   too; verify unrelated offers, box materials and hardwood remain unchanged.
6. Warm the existing setup reports, then repeatedly browse, open and cancel the
   controls without accepting edits. Check the report-job submission counter
   remains fixed, and inspect/profile native repaint for synchronous optimizer
   work. The counter test covers scheduled jobs; it cannot detect a direct
   optimizer call bypassing the scheduler. Do not use timing as proof.

Run the four focused commands in .factory-out/test_plan.json. Retain relevant
regressions: project_material_settings, cabinet_material_details,
variant_buying_offers, finish_material_resolution and finish_material_edges.
The unchanged factory gates own formatting, lint and full-suite verification.
These tests do not change printed output; inspect rendered PDFs if the eventual
implementation changes document layout. Do not claim native/PDF checks that
were not run.
