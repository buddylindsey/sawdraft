# Common-appliance implementation and QA

## Upright-freezer uppers · 1 December 2026

TICKET-051 extends the existing linked-upper workflow to upright freezers. One
opening-level eligibility check combines refrigerator/freezer kinds with the
non-reserved requirement. Creation, resizing, persistence validation, the clickable
elevation target and both contextual editors use it. Existing `FridgeLink`, API
names and control/hit IDs remain compatible; visible text includes freezers.

Worked regression: a 30-inch-wide, 72-inch-high freezer at offset 24 under a
108-inch ceiling receives a 30×36 upper at height 72. A 6-inch extra gap produces
mount 78 / height 30; changing the opening to 74 produces mount 80 / height 28. Crown uses
the existing top-reservation rules. Opening product/source/clearance data remains
unchanged. Unsupported kinds, reservations and changing a linked opening to an
ineligible type are rejected.

Three numerical/reference cases and one repeated actual-input case pass. The
input case runs at 1000×700 and 1600×1000 and covers canvas/context Add, Preview,
gap edits, Undo/Redo, linked Edit, Delete/re-add and disk save/reopen. Target
geometry tests exercise both cold-appliance kinds across both island faces and
four rotations. Native `freezer-upper` passes at both sizes with 9 captures and 11
input/click receipts each, plus accepted count/dimension assertions. Screens were
visually inspected. Evidence is under ignored `output/ui/freezer-upper/`.

Full make verify passed 515 all-feature / 316 headless tests, formatting, strict
Clippy and release build. The local debug executable was also rebuilt. No schema
shape/version or installation-approval change; older builds may reject new freezer
links under their previous reference validation.

Date: 2026-11-24. TICKET-015. Developer-operated checks; no independent user trial or physical installation is claimed.

## Delivered behavior

Add opening → Appliance opens the appliance picker before requiring floor space. Choices include dishwasher, refrigerator, upright freezer, range/stove, hood/vent, cooktop, wall oven, microwave, wine/beverage cooler, ice machine and custom appliance. Existing floor-gap insertion retains its target and adds freezer/cooler choices. Selecting a base offers Add cooktop above cabinet; selecting a range offers Add hood above range.

Dimensions, horizontal offset and Bottom above floor are editable before insertion and afterward. Fit/error feedback and Add/Cancel remain outside the scrolling form. The actual-height gap is reacquired at the explicit horizontal position; no other free area is substituted. Dialog revisions reject stale commits. Layout preview/apply, undo, real clearance zones and source identities remain authoritative. Contextual actions inherit the selected source row, including an island's opposing face while another face is visible.

Shared `drawing/appliance_art.rs` owns face details for native and exported elevations: dishwasher controls, single-door freezer/vents, range/oven glass and knobs, hood chimney/canopy/vent, thin cooktop/knobs, microwave display/window, cooler shelves and ice-machine vents. The native adapter supplies restrained metallic shading and readable captions. Printed captions use a light background and compact opening dimensions, including over dark glass. Thin cooktop pointer targets can be expanded without changing geometry. Long elevation names truncate with access to the full name and leave fit/zoom controls clear.

New project files use v6; the v5 schema is frozen. Cabinet templates remain v4. Existing labels, kinds, dimensions, records and physical identities are retained. No string-label inference migrates old Other appliances into a new type. Appliance examples do not add cabinet parts or purchased appliance costs. Raised/standalone cooking items cannot create counterfeit countertop spans.

## Verification actually performed

- Complete all-features suite: **227 tests pass**. Ten new regressions cover actual-height placement over a completely full base band, hood/range separation, cabinet part/hardware preservation, editing/undo, overlap/ceiling/row/stale rejection, shared artwork/countertop exclusion, frozen-v5 validation and all-kind v6 round trip, contextual island-row selection, and long-title clearance. A final printed-caption-only change received focused domain/UI tests (24 cases), strict all-target Clippy and rebuilt release checks.
- Formatting, diff whitespace check, strict all-features/all-targets Clippy and headless compilation pass. The optimized release was rebuilt and opened the saved demonstration using its real native window.
- Real eframe pointer, keyboard and scroll input at **1600 x 1000** and **1000 x 700** selected a base, added a cooktop, selected the range and added a hood, then used the appliance-first picker to add freezer, cooler, dishwasher, wall oven, microwave and ice machine. Assertions on the actual accepted source confirmed **nine appliance openings and one original cabinet**. Screenshots were inspected at both sizes. Initial small-window title crowding was fixed and rechecked; fit/error feedback is pinned with the actions.
- `examples/appliance-planning.cabinet.json` is the editable source from that native walkthrough, with a README command. It validates with **zero geometry errors**, 48 cabinet part rows (48 dimensionally ready), and 12 provisional installation/operating findings. This is a visual planning example, not a verified complete installation. All actual appliance models/body/clearance evidence remain unset.
- Exported the same source through the release CLI. Rendered/inspected its printed elevation with system Poppler; all nine illustrations, thin cooktop, raised hood/oven/microwave and clear opening measurements agree with the source. Dark-glass label contrast was corrected and re-rendered. Ordinary cutting/purchasing remain cabinet-only; there is no generated appliance/countertop cutting or ductwork.
- A focused cabinet architect review cleared the shared-model/migration/placement boundary. Its one concrete finding (wrong island row for contextual actions) was corrected and regression-tested, then cleared on follow-up. This review did not substitute for tests/native/print QA.

Local generated evidence is under `output/ui/appliances/`: `appliances-1600.png`, `appliances-1000.png`, hood/cooktop dialogs at both sizes, `release-appliances.png` and `printed-elevation.png`. The actual exported packet is under `output/pdf/appliances/`. These ignored local artifacts are QA evidence, not static source artwork.

## Sources and limits

[KitchenAid built-in appliance categories](https://www.kitchenaid.com/major-appliances/built-in-appliances.html) supports the common range, cooktop, dishwasher, microwave, oven, refrigeration and hood vocabulary. It is product/workflow reference, not dimensional approval for these generic presets.

[KitchenAid gas cooktop manual W11468901B](https://www.kitchenaid.com/content/dam/global/documents/202312/owners-manual-w11468901-revB-KA.pdf), printed pp7-8, separates cabinet clearance/cutout data and discusses below-counter obstructions and model-specific hood instructions. This supports retaining actual body/service inputs and installation checks; none of that model's numerical clearances are asserted as universal rules here.

All preset dimensions and bottom positions are deliberately editable planning examples with unverified model/source/body/clearances. The one-inch cooktop strip is surface appearance, not its penetrating body or counter cutout. Entered body/service envelopes that overlap a cabinet remain errors; the app does not silently notch cabinets, shorten drawers, build an oven enclosure, or engineer duct/electrical/gas routing. Actual integrations need their selected manufacturer's and site's supported details. Existing refrigerator-upper links remain refrigerator-specific.
