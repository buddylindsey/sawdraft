# Crown style verification

TICKET-025, 2026-11-26. Developer software checks; no physical molding build/installation or independent user study.

## Shared ownership and geometry

Architecture consultation selected optional group crown for bookcases/built-ins and optional actual-top-member crown for upper stacks, including fridge links. Existing `top_trim` stays separate. `crown.rs` owns resolving the edited owner, validating configuration, deriving installed envelopes/end coverage and provisional requirements. Ordinary upper, square-top stack, linked refrigerator and built-in resizing all reserve the same height. Style geometry is shared by native/print elevation and selector profile previews.

Independent worked cases: 108 ceiling − 54 mount − 4 crown = 50-inch upper case; a local 96-inch ceiling gives 38 inches. A base 35 + cap 1 starts the bookcase at 36; 108 −36 −4 gives 68 inches of boxes. A 108-inch floor case has one 4-inch plinth, two 50-inch boxes and 4-inch crown. Square-door stacks retain an 18 15/16-inch top and 31 1/16-inch lower box under 4-inch crown. A fridge opening 84 high leaves a 20-inch upper plus 4-inch crown. Repeated normalization does not subtract again; None restores the automatic available case height.

Eleven project-operation tests cover all styles, ceiling changes, manual/locked rejection, room projection and measured opening conflicts, shared adjacent returns (two 36-inch fronts, two 1-inch exposed extensions and two 13-inch returns = 100 inches estimated coverage), group allowances, split/duplicate/undo, strict old/current contracts, standalone top export, scoped requirements, CSV exports and started-case physical impacts. Style-only changes at equal height preserve cut case fingerprints; changed case heights retain original physical work through normal impact/history. Crown emits no ready rectangular cut pieces and keeps buying totals incomplete.

## Interface and native evidence

Three actual-input UI tests select all three styles and None on an upper and above-base bookcase, edit crown height, exercise stacked and refrigerator upper selectors, select the drawn crown, undo a height change, and switch Plans/Shopping/Preview without source drift. Existing bookcase UI tests use the same extracted harness and continue to pass. Native audit mode `crown` uses the real eframe application at 1600×1000 and 1000×700; captures under `output/ui/crown-audit/<size>` cover overview, upper, profile picker, style change, clean preview, floor bookcase, plans and shopping. AccessKit Unix is disabled and Wayland unset for the isolated X11 audit. `examples/crown-styles.cabinet.json` records the comparison fixture.

## Physical limits

The approved comparison is `docs/design/crown-styles-concept.png`. Profile sources and their limits are in CONSTRUCTION.md. No stock profile, miter allowance, fastening or cost is asserted from that image. The diagram bands are presentation geometry only. Box dimensions are real calculations; crown remains separately named provisional trim with a clear buying/cutting exclusion.

## Independent review correction

The Standards reviewer reproduced two 36-inch uppers at offsets 12 and 49 inches, each with one-inch crown projection: their trim overlapped although the boxes fit. A shared world-space envelope check now rejects crown/crown overlaps and crown overlaps with installed cabinets on other runs. Focused tests cover that narrow gap, a separate-run cabinet and separate-run crown; matching adjacent trim still has fitted internal ends without doubled returns. Portable export→parse→import now verifies a fresh owner and unchanged case/top fit; actual UI tests also cover the stacked lower-box and refrigerator upper selectors.

Cove band tessellation now has a continuous surface/outline rather than internal decorative-looking seam lines. Native wood UVs remain continuous across its bands, and printed polygons respect absent strokes. These remain illustrative surfaces, not machining contours.

## Final verification

The complete all-features suite passes 304 tests; strict all-target/all-feature Clippy, formatting, no-default-features compilation and release/native builds pass. The final profile-icon and Shopping-card presentation edits also passed all seven actual-input crown/bookcase UI tests and lint/build checks. Native audits at both 1600×1000 and 1000×700 completed nine captures each, including the six-inch crown height edit and undo. Their final profile picker, height editor, clean elevation and named Shopping requirements were visually inspected.

The regenerated ordinary comparison packet is `output/pdf/crown-styles/workshop-revision-1.pdf` (42 pages). Rendered elevation, Buy page 5 and upper-construction continuation were inspected: crown sits above the actual boxes and within the 108-inch ceiling, the upper box is 50 inches, three named provisional trim requirements carry estimated linear coverage, and no invented crown cut/machining instructions appear. Cove is one continuous curved face in PDF/native output; the final small profile icon uses the same contour without tessellation seams. `crown-requirements.csv` has three scoped source rows. No physical trim construction has been tested.

## Standards

Independent review found the narrow-gap overlap reproduced at 12/49-inch offsets; 901d96b resolves it with shared room-space crown/cabinet and crown/crown checks. The reviewer independently ran the focused overlap regression successfully and cleared the follow-up. Final continuous-face mesh indexing and hit geometry were also source-reviewed and cleared in a11bc0e. Final native/PDF inspection was performed by the coordinator.

## Spec

Independent review found no actionable specification regressions. The follow-up inspected fresh-owner portable import, ordinary/bookcase all-style/None UI, stacked/fridge selectors, shared fit checks and truthful provisional trim reporting. Scope remains a visual/planning crown feature with real case-height consequences; product/miter/backing details and crown prices remain explicitly unresolved.
