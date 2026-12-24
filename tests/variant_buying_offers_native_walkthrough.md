# Issue #61 native acceptance

Status: pending implementation; not performed by the test-writing agent.
The four tests in `variant_buying_offers.rs` send actual egui pointer and keyboard
input at 1000×700 and 1600×1000. They do not replace native or PDF inspection.
Their observation keys are documented at the top of the Rust file; reuse the
existing stock field rendering, rather than adding a test-only editor.

At both native window sizes:

1. Start with a standard project. Use #59's family/physical-sheet creation inputs
   to create a new wood with nominal 3/4 (actual 23/32) and nominal 1/4 (actual
   7/32) variants. Set inherited project choices and one cabinet/back exception
   with #60's controls. Keep hardwood controls independently usable.
2. Open offers from each selected variant, even when it has no diagnostic.
   Configure 48×96 and 60×120 sheets, selling units and quantities. Exercise
   blank/unknown, explicit zero and positive prices with the currency visible.
   Confirm exact physical IDs in saved JSON, including when display names match.
3. Follow missing-offer and missing-price repair links while a plywood-selection
   draft is open. Navigation creates nothing. Apply an offer repair, then Apply
   or Cancel the original selection draft: neither loses the accepted repair nor
   applies abandoned choices. Reopen each variant repeatedly and inspect its
   retained dimensions, prices and unrelated variants.
4. Cancel edits, added offers and unused-offer removal. Repeat with Done and the
   window's title-bar close button. Reopen and ensure no abandoned draft returns.
   Open another project while a draft exists and verify it cannot leak across
   sessions. Confirm referenced offers and owned sheets/offcuts retain their
   removal explanations and physical-history protections.
5. Inspect the whole form, its selling-unit popup, currency, dimensions, price
   states, scrolling and keyboard focus. Apply/Cancel must stay reachable and the
   footer must truthfully explain buffering, not say edits apply immediately.
   Inspect Shopping grouping and known/unknown totals for both thicknesses.
   Accepted material choices must agree with exported labels and material rows.
   Check repeated repaint/browsing uses the existing report cache and does not
   start cutting calculations directly from rendering.
6. Retain the same mixed project's saved JSON, native screenshots and exported
   PDFs together outside `.factory-out`. Render and inspect the PDFs. Record
   exact commands, artifact paths, actual results and genuine limitations in the
   project's QA record; these artifacts support the combined #7–#9 acceptance.

After implementation, run the four commands from the test plan. Retain relevant
coverage in `project_material_settings`, `cabinet_material_details`,
`cabinet_material_details_edges`, `plywood_catalog_editor`,
`plywood_buying_diagnostics`, `plywood_buying_scopes`, `catalog_cleanup`,
`physical_stock_history`, and `automatic_project_save_ui`. Earlier #59/#60
immediate-editor expectations may follow the approved Add/Apply flow without
losing their navigation, target-ID, pricing and unrelated-state assertions.
Run `make test-headless` and `make build` on final source, sequentially; factory
format/lint/all-feature/final-CI gates remain required. No test-writing-stage
failure report is evidence that these post-implementation checks passed.
