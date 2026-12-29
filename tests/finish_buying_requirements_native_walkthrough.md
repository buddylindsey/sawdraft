# Issue 88 native and printed buying evidence

Status: pending implementation. The automated tests exercise actual egui input
and exported PDF text. They do **not** constitute native screenshots or rendered
PDF inspection. Complete this bounded walkthrough before claiming issue 88 done.

Use the accepted Session fixtures in `finish_buying_requirements.rs`; preserve
their independently specified geometry, prices, zero kerf/stock trim, and reserve.
Use the existing eframe/Glow audit pattern from
`examples/variant_buying_offers_audit.rs` and the coordinator's
`artifacts/finish-panels-spec/native-evidence.md`. Resolve the actual binary under
`$CARGO_TARGET_DIR`; do not assume the checkout's `target` directory.

At **1000x700** and **1600x1000**, inspect actual Shopping and save screenshots
under `output/ui/issue-88/<size>/`:

1. Enable the four-side fixture through Session preview/apply. Project and wall
   plans show two 48x96 sheets of quarter-inch finish stock at $100. An explicitly
   standalone cabinet plan shows one sheet; combined-project cabinet allocation
   is a $50 share of that same $100, with its allocation basis evident and no
   additional order. Switch project/wall/cabinet via the scope selector, inspect
   the full scope path, and verify changing drawing selection does not silently
   change buying scope. Inspect advanced allocation details and its export too.
2. Use the mixed base fixture: four cabinet skins, two backs, two kick fronts,
   and widened stiles. Finish/back/kick purposes share one two-sheet purchase row
   at $100. Wider stiles remain Poplar hardwood, with increased board-foot
   purchasing and existing cost, rather than a separate finish surcharge.
3. Use the measured-thickness exception fixture. Identically named products at
   actual 1/4 and 3/16 inch have separate one-sheet rows; unrelated back plywood
   has its own useful purpose. Inspect a long supplier/material name as well,
   including wrapping, aligned quantities/costs, scrolling and expanded details.
4. Repeat with positive price, explicit zero, unknown price, missing compatible
   offer and missing nominal variant. Zero is a known zero, unknown offers have
   Add price, and setup/stock problems remain distinct from a missing price.
   Inspect Buying checks/review, held requirements and repair entry points;
   required pieces must remain explicit. The valid cabinet exception and all
   other ready groups remain usable when the project finish choice is unresolved.
5. Repaint, scroll, expand/collapse and return to Design. Compare accepted project,
   revision, physical progress, quantities and the captured source before/after;
   inspection must not create extra coverings or purchases.

Export the buying summary from those captured sources. Render the workshop PDF
with Poppler (`pdftoppm -png`) and inspect the shopping pages and Buying checks at
readable resolution, including continuation pages. Verify purposes, actual stock
specifications, the two-sheet combined count, hardwood amount, currency, zero and
unknown cost, unresolved demand, page boundaries and long-name wrapping. Confirm
allocation exports identify shares, and do not contain independent buy lists or
cut maps. Exporting must leave the accepted source unchanged.

Record actual screenshot paths, PDF paths/page numbers, actions and observations
in the repository's required `docs/SIMPLE_DESIGN_QA.md` during implementation.
If display/socket permissions block execution, give the coordinator the exact
command and failure; leave this evidence pending. Retain relevant finish geometry,
material-resolution, report-source, procurement and mixed-material-export
regressions and the factory's unchanged full repository gates.
