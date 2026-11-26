# Crown style verification

TICKET-025, 2026-11-26. Developer software checks; no physical molding build/installation or independent user study.

## Shared ownership and geometry

Architecture consultation selected optional group crown for bookcases/built-ins and optional actual-top-member crown for upper stacks, including fridge links. Existing `top_trim` stays separate. `crown.rs` owns resolving the edited owner, validating configuration, deriving installed envelopes/end coverage and provisional requirements. Ordinary upper, square-top stack, linked refrigerator and built-in resizing all reserve the same height. Style geometry is shared by native/print elevation and selector profile previews.

Independent worked cases: 108 ceiling − 54 mount − 4 crown = 50-inch upper case; a local 96-inch ceiling gives 38 inches. A base35 + cap1 starts the bookcase at36; 108 −36 −4 gives68 inches of boxes. A 108-inch floor case has one4-inch plinth, two50-inch boxes and4-inch crown. Square-door stacks retain an18 15/16-inch top and31 1/16-inch lower box under4-inch crown. A fridge opening84 high leaves a20-inch upper plus4-inch crown. Repeated normalization does not subtract again; None restores the automatic available case height.

Nine project-operation tests cover all styles, ceiling changes, manual/locked rejection, room projection and measured opening conflicts, shared adjacent returns (two36-inch fronts, two1-inch exposed extensions and two13-inch returns =100 inches estimated coverage), group allowances, split/duplicate/undo, strict old/current contracts, standalone top export, scoped requirements, CSV exports and started-case physical impacts. Style-only changes at equal height preserve cut case fingerprints; changed case heights retain original physical work through normal impact/history. Crown emits no ready rectangular cut pieces and keeps buying totals incomplete.

## Interface and native evidence

Two actual-input UI tests select all three styles and None on an upper, add/edit crown above a base, select the drawn crown, undo a height change, and switch Plans/Shopping/Preview without source drift. Existing bookcase UI tests use the same extracted harness and continue to pass. Native audit mode `crown` uses the real eframe application at1600×1000 and1000×700; captures under `output/ui/crown-audit/<size>` cover overview, upper, profile picker, style change, clean preview, floor bookcase, plans and shopping. AccessKit Unix is disabled and Wayland unset for the isolated X11 audit. `examples/crown-styles.cabinet.json` records the comparison fixture.

## Physical limits

The approved comparison is `docs/design/crown-styles-concept.png`. Profile sources and their limits are in CONSTRUCTION.md. No stock profile, miter allowance, fastening or cost is asserted from that image. The diagram bands are presentation geometry only. Box dimensions are real calculations; crown remains separately named provisional trim with a clear buying/cutting exclusion.
