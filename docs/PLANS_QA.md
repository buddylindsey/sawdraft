# Responsive cabinet guides — TICKET-060

Date: 2026-12-14. Scope: native Plans cabinet guides, shared guide presentation and report snapshot ownership. Existing printed PDF composition, construction calculations and saved-file formats are unchanged.

## Reproduction and performance

An ignored timing audit in `tests/plans_ui.rs` opens Plans and sends 30 wheel-input frames at 1000×700, asserting the original project remains equal. It accepts `SAWDRAFT_PERF_PROJECT` for a read-only input, and always uses a temporary application path. No wall-clock limit is used as a CI assertion. Measurements use the same unoptimized test build/environment; they are UI frame timings, not a guarantee for every GPU/machine.

Before: the 30-cabinet / 1,440-part fixture took 564 ms cold, median 16.24 ms scrolling. The supplied House-Main file (2,971 calculated parts at this review) took 2,772 ms cold and median 735.01 ms scrolling (p95 741.35 ms). File contents were not edited or saved.

The guide previously optimized stock/prices merely to show instructions, deep-cloned whole reports on every frame, and constructed every cabinet sheet repeatedly. Guides now cache immutable scoped accepted Project/Design plus whole-project aliases by Session identity, project identity/revision and scope/target. Scope changes retain labels. Only the selected sheet is constructed, through the same shared packet rules as export. Cut list and Shopping share report snapshots with Rc instead of cloning their contents. Offscreen guide drawings skip painting.

## Interaction and dimensional checks

- Cache identity is reused across warm frames without any cutting-report cache being populated. Material edit, Undo/Redo and replacement Session with identical project ID/revision refresh the guide. Invalid/deleted scope returns an error. Scoped design/parts match the application export seam; aliases remain whole-project labels.
- Selected-cabinet sheets match the full packet. Existing shared-part grouping retains machining differences and every physical alias.
- Both native window sizes exercise section/scope/cabinet navigation, selecting a cut row, opening its details, returning, scrolling and source/save immutability. Existing compact inspection test uses the new row-selection → Inspect route.
- Worked actual 3/4-inch upper checks show a 34-1/2-inch bottom and a 1/4-inch-wide/deep back groove 3/4 inch from the rear. Default 23/32-inch case stock and the 1/4-inch side groove are checked independently.
- New machining diagrams retain exact dimensions; template/pocket/edge-end operations never invent freehand holes or a false single face cut. Shelf-pin centers use the engine's actual `shelf_pin` kind, including an 18-inch shelf / 1/4-inch peg center at 17-7/8 inches. A nonzero 1/8-inch edge allowance leaves the machining datum on finished edges, not raw stock.

## Review

Architecture review approved immutable ownership and selected-sheet boundaries. It caught the actual shelf-pin operation name and requested allowance/datum coverage; both were corrected and covered. Initial visual reviews tightened the identifying strip, bounded material names, shortened matching-part labels, paired tables with assembly drawings on wide windows, and kept detailed method prose secondary. Selected thin pieces use green outlines and all matching source pieces highlight together.

## Final native and timing evidence

| Input | Cold guide before → after | Median scroll frame before → after | Final p95 |
| --- | --- | --- | --- |
| 30 cabinets / 1,440 parts | 564 → 124 ms | 16.24 → 1.82 ms | 1.88 ms |
| House-Main / 2,971 parts | 2,772 → 142 ms | 735.01 → 9.26 ms | 9.82 ms |

Ten final native runs pass at 1000×700 and 1600×1000: `plans-simple`, `plans`, `construction`, `cutting`, `shopping`. Each size's 15 read-only plans-simple snapshots is equal throughout. Inspected cut tables, selected-side/bottom highlights, machining/reference/metric values, front/kick-plate views and return from detailed inspection. Captures and input receipts are in ignored `output/ui/plans-approved/`; the runner's successful exit is not a claim that every control in the application was manually tested.

Full `make verify` passes: 560 all-feature tests, 335 headless tests, formatting, strict all-target/all-feature Clippy and optimized release build. The debug app was rebuilt. The normal timing audits remain ignored in CI and were run explicitly for the before/after measurements above. Final broad native evidence: 124 captures / 166 attempted inputs / 162 receipts across ten successful runs. An additional settings-free `plans-simple` capture run adds the explicit upper groove close-up under `output/ui/plans-closeups/`.

The native audit script's initial wide-screen reveal sought an unreachable scroll alignment; it now accepts a fully visible target and both sizes complete. The old part-inspection UI test was updated to the actual row-selection → Inspect workflow. No application behavior was waived to make either check pass.
