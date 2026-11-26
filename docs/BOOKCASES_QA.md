# Open bookcase verification

TICKET-024, 2026-11-26. Developer software checks; no physical cabinet/load test or independent beginner study was performed.

## Model and calculations

Bookcase intent uses one existing BuiltInGroup column and ordinary real cabinet boxes. The group owns envelope/module order; the root marker owns only support and match-width intent. Architecture consultation confirmed those boundaries and the need to retain the physical omit-middle setting separately when exporting a module.

The worked 108-inch ceiling / 35-inch base / 1-inch cap gives a 36-inch start and a 72-inch box; a local 96-inch ceiling gives 60 inches. A custom 48-inch box remains 48 inches when the support height changes. A 108-inch floor case has one 4-inch plinth and two 52-inch boxes, with precisely four requested shelves and no implicit pantry shelf. A 40-inch panel handling limit splits a 72-inch box into two actual boxes. Mixed fixed/adjustable shelf kinds and source IDs survive splitting; locks and shelf-thickness collisions reject invalid operations.

Project-operation tests cover linked movement/widths, floor-module/appliance swaps, custom plinth preservation/duplication, delete/undo, fresh assembly identities, source confirmation, actual shelf/case parts, raw plywood area reconciliation, feasible cutting allocations and printed shelf identities. Cut-shelf resize tests preserve the original physical work, impact/history and undo. Persistence tests freeze v7/v4, migrate to v8/v5 without adding bookcases, reject invalid metadata/supports, round-trip actual modules/shelves, and export/parse/import a detached floor box without fabricating an extra middle shelf. Historical pantry behavior is unchanged.

## GUI and documents

Actual-input egui tests add floor and above-base bookcases, set custom/fill heights, change 108 to 96 inches, click an actual shelf and switch its support style, and navigate Plans/Shopping without changing the project. The choice and form viewports are scrolled before clicking clipped controls.

The native audit runs the real eframe application at 1600×1000 and 1000×700 with the fixture in `tools/layout_visual_audit.rs`. Captures under `output/ui/bookcase-audit/<size>` show overview, base selection, whole bookcase, individual shelf, Plans and Shopping. Disable the AccessKit Unix backend and unset Wayland for the isolated X11 audit; otherwise initialization can stall before a window is created. Native inspection caught a zero-height new plinth after another group had materialized spans; this is fixed and covered by a mixed-placement regression. Selection/inspector chrome and duplicate/delete remain usable at the small size.

`examples/bookcases.cabinet.json` is a planning fixture with an above-base and floor-standing bookcase. The ordinary packet under `output/pdf/bookcases` includes named module dimensions, elevation shelves, buying exclusions, cut schedules and per-box build guides. Its unconfirmed stack/mounting and adjustable-pin details remain explicit; the fixture does not assert a verified physical construction method. Automated procurement/cutting tests use a clearly marked test-only confirmation and fixed shelves to independently check released quantities.

## Independent review corrections

Separate Standards and Spec reviews found four edge cases: an alternate base could leave the clicked insertion target while its preview stayed at the old offset; invalid bookcase width errors survived switching/canceling the dialog; count edits reset existing fixed shelves to adjustable; and cross-box moves changed calculated shelf/edging part IDs. Base choices/candidates now stay within the selected opening and the preview follows the chosen support. Both insertion namespaces are cleared on recovery. Existing shelf support choices are retained when adding/removing shelves. Group-scoped physical shelf/edging IDs follow reparenting while actual cabinet ownership, coordinates and scoped reports follow the destination box. Actual-input recovery/alternate-base tests and physical cut-progress/edging regressions pass.

## Final checks

The full all-features suite passes 290 tests (12 core bookcase, 7 persistence and 4 actual-input bookcase UI tests, plus regressions). Strict all-target/all-feature Clippy, formatting, no-default-features compilation and the release/native audit builds pass. Final native screenshots at both supported sizes were regenerated after the identity fixes and inspected. The regenerated 28-page sample PDF's elevation and floor-module construction page were rendered and inspected: actual shelf positions and the two 52-inch box/4-inch independent-plinth measurements agree with the model. Unknown physical details remain provisional.

## Standards

Both original findings were resolved in e5a8a7c: support/preview stayed in the selected gap, and both insertion namespaces are cleared during input recovery. Focused independent re-review found no new actionable Standards findings; the new tests and shared shelf identity helper were inspected. That reviewer did not independently rerun the suite/native captures.

## Spec

Both original findings were resolved in e5a8a7c: count changes preserve existing support kinds, and physical shelf/edging IDs and Cut progress survive moves between boxes. Focused independent re-review found no new concrete regression and independently executed all 12 compiled core bookcase tests and four actual-input UI tests successfully. The coordinator performed the complete regression/native/PDF checks above. No scope expansion was identified.
