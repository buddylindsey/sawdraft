# Simple cabinet planning verification

## SawDraft branding verification — 2026-11-26

The product header, native window title and command-line help now use SawDraft;
the Cargo package, library and executable are `sawdraft`. Existing document
format identifiers and recovery paths remain compatible with Cabinet Designer.

- `make verify` passed: formatting, strict all-target/all-feature Clippy, 337
  all-feature tests, 229 headless tests and the release build.
- Release CLI smoke checks passed for help, both schema commands, demo save/load
  and calculation. Saved project JSON retains its existing format and version.
- Refreshed [the actual native README screenshot](images/design.png) at
  1600×1000 from `examples/crown-styles.cabinet.json`.
- Ran the existing native crown audit at 1000×700 with
  `cargo run --locked --example layout_visual_audit -- 1000 700 output/ui/sawdraft/1000 crown`.
  Inspected the Design editor, Plans and Shopping captures: the SawDraft header
  remains readable and separate from project navigation, destination tabs and
  save controls. Local audit captures and project states are under the ignored
  `output/ui/sawdraft/1000/` directory.

## Original verification

Developer verification for TICKET-013, 2026-11-24. These are developer-created sample layouts and developer-operated input checks, not the user's measured house, a physical cabinet build or an independent usability study.

## Result

The ordinary application has Design, Plans and Shopping tabs. A fresh room/run reaches its first cabinet without opening the old navigator or requiring production setup. The elevation uses dimension-driven Shaker fronts and an embedded walnut material texture; the compact editor has fixed, visible Duplicate/Delete actions. Plans and Shopping reuse the existing build/cutting/procurement calculations. Saved production/supply facts remain compatible through secondary tools.

New project documents are v4, with an optional inherited/local run ceiling. Cabinet templates remain v3. The retained v3 schema validates old projects before migration. Existing identities, material assumptions, source handoff, partial work and original parts are covered by migration/history regressions.

## Automated verification

The complete all-features run passes **198 tests**. This retains the previous 176 cases and adds 12 core-operation and 10 GUI-interaction regressions. Strict all-feature/all-target Clippy, formatting, headless compilation and GUI builds pass. A portable optimized release executable is built. The final identifying Plans thumbnail was simplified to avoid overlaid opening labels; its 38 affected GUI cases and strict lint/build checks were rerun afterward. Full dimensions remain in the neighboring header, detailed inspection and paper output.

Checks cover:

- Exact free dragging, unequal reorder, affected-neighbor previews/drop agreement, Escape/invalid cancellation, fixed appliance interruption, undo/redo, stable cabinet/front identities and independent bases.
- Deleting a middle cabinet leaves its actual opening and neighbors intact; selected-gap insertion, partial fills and multiple gaps stay correctly targeted.
- Upper/lower free intervals have distinct band identities. New lower targets use actual cabinet height, excluding externally supplied countertop thickness.
- A 35-inch window sill leaves a clickable insertion target for a 34½-inch base. Actual pointer input completes adding that base below the window.
- Room door/window creation, editing and coordinate transforms, all quarter turns and opposing faces, true vertical/depth intersection, applied front/back-panel projections and remote-obstacle filtering.
- Selecting a wall opening from an empty-area chooser closes the insertion modal. It leaves one usable wall-opening editor.
- A local 96-inch ceiling is independent of neighboring 108-inch runs, including automatic upper sizing and save/reopen. Invalid input preserves accepted geometry.
- Pure navigation/rendering, Shaker/source dimensions, exact measurements, explicit deeper inspection and stable target/return behavior.
- Existing supply, partial work, removed original parts, handoff/source changes, legacy import defaults and monetary/cut-plan contracts.

The controlled 144-inch illustration uses zero fitting reserve and 30 + 48 + 24 + 30 inches of installed items, leaving 12 inches. Ordinary defaults retain their real fitting allowances. No universal clearance or sink/mounting certification was added.

## Native application walkthroughs

Actual PNG dimensions were checked at **1600×1000** and **1000×700**. Native eframe interactions used isolated X11 virtual displays and temporary project/state locations. The example has two drawer bases, a sink base, two uppers, a dishwasher opening and a window. No source project is changed by rendering a preview.

The walkthrough visited Design, Drawer sizes, Cabinet plans, Cut list, Shopping and the opening menu at both sizes. The minimum-size editor retains Delete without scrolling. Shopping has no duplicate egui control-ID diagnostics; width-sensitive plan columns were checked after correcting their initial narrow layout. Detailed controls remain deliberate secondary actions.

Separate native flows exercised:

1. Empty project → add room → first measured run → 8-foot ceiling → first drawer cabinet, with no Fit action, handoff or purchasing setup.
2. Delete → click the freed opening → choose three drawers → reject a 40-inch width → accept a 30-inch replacement.
3. Drag the 30-inch drawer base past the 48-inch sink base; verify resulting offsets 48 and 0 inches, then Undo. Fixed dishwasher geometry remains untouched.
4. Select/edit a window's sill; remove the left base/upper and add a 30-inch floor-level room door through the opening editor.

Raw evidence/logs are under `/tmp/cabinet-reset-qa` and `/tmp/cabinet-reset-*.log`. Selected native captures are also retained in `output/ui/simple-planning`. The native harness and calculations assert resulting project facts rather than only taking screenshots.

## Paper output

The final optimized release executable exported the same five-cabinet sample to `output/pdf/simple-planning/workshop-revision-1.pdf`. It is **42 pages**, including named Design/elevation and width context, Buy, grouped cuts/maps, shared methods and cabinet build chunks. The ordinary B01 drawer base uses three Build pages (27–29); the extra two uppers and sink account for a larger project packet than the earlier three-cabinet 29-page fixture. This is a sample count, not a promised universal limit.

Rendered inspection covered the actual wall/window and Shaker elevation, purchase scope/quantities/unknown-price state, B01 cabinet/part tables and the rabbet/back-groove/drawer sections. The illustrated 30-inch drawer base retains its 34½-inch installed height, independent kick plate, ¾-inch side thickness, ½-inch bottom-rabbet depth, ¼-inch back-groove dimensions, 643.8 mm drawer inside width and selected metric slide dimensions. Source dimensions and physical aliases remain in technical CSVs. Walnut texture is absent from printed fabrication drawings; unresolved support/operating/hardware facts stay explicit.

## Independent review

### Standards

One actionable finding was raised: coarse obstacle filtering omitted applied-panel/front depth, allowing layout/drawing and calculation to disagree. It was fixed using complete installed envelopes and regression-tested at both front and applied-back projections. Focused re-review of `8160371` cleared it; no remaining actionable Standards findings.

### Spec

Review found the 36-inch lower insertion band could hide space beneath a 35-inch sill even though the 34½-inch base fits, and that switching from gap insertion to wall-opening editing retained a second dialog. Both fixes have real-input regressions. Focused re-review of `8160371` cleared both; no remaining actionable Spec findings.

Final review outcome: **Standards 0 outstanding; Spec 0 outstanding**. The later Plans-thumbnail adjustment changes only identifying-sketch annotation density, retaining detailed dimensions and the reviewed calculation contracts.

## Visual refinement after homeowner feedback

The follow-up Design pass uses the approved mockup's stronger hierarchy: bundled regular/bold Liberation Sans fonts, large green Add/Save/tab actions, outlined Duplicate/Delete controls, darker dimension strokes, stronger Shaker outlines, a selected-name pill and a preview beside the editable dimensions. Checks and fitting tools are deliberate disclosures instead of permanent extra rows. Plans, Shopping, insertion forms and detailed inspection retain compact sizing. Font license/attribution ships under `assets/fonts`.

The complete 198-test all-features suite and strict all-target Clippy pass. The 38 affected workflow/UI tests and strict lint were rerun after the final compact-header correction; long names are measured and shortened visually, with the full name available on hover. Native walkthroughs at 1600×1000 and 1000×700 covered Design, drawer sizes, Plans, cuts, Shopping and opening menus. Fresh-project/8-foot-ceiling/first-cabinet and delete/refill/reject-overflow flows also completed with project-state assertions. The rebuilt optimized release executable produced `output/ui/simple-planning/design-bold-1600.png`; a smaller-window capture is `design-bold-1000.png`. These are actual native screenshots. The larger chooser initially clipped later appliance entries; its popup now uses compact row sizing and the undercounter-preset regression passes. Rendered viewport comparisons allow less than 0.1 pixel of floating-point noise; exact source geometry checks remain exact.

This pass changes presentation only. It adds no construction rules, schema or quantity calculations. The independent reviews above apply to the preceding functional implementation; this bounded styling pass was checked locally with the automated and native checks described here.

## Window and style continuity

Window elevations now use the shared warm frame/glass palette, strong contour and selected outline. Their name and exact dimensions have separate positions inside the measured opening. Decorative frame/sill widths and reflected light remain entirely within that opening and do not specify physical casing, materials or clearances. The shared drawing/export scene is unchanged.

All 198 tests and strict Clippy passed; the 12 affected window/elevation GUI cases and strict lint passed again after separating the dimension caption. Native 1600×1000 and 1000×700 captures were inspected, including selected-window editing, a sill change and adding a room door. The optimized release was rebuilt and captured. Evidence is `output/ui/simple-planning/design-window-styled-1600.png`, `design-window-styled-1000.png` and `window-selected-1600.png`. [VISUAL_STYLE.md](VISUAL_STYLE.md) documents the baseline and is linked from README, project agent instructions and the shared appearance module.

## Handles, dimension guides and shopping BOM

Upper-door pulls now sit near the bottom of the doors. Native cabinet/appliance width labels share a centered layout, avoid collisions, suppress repeated span labels and remain inside the canvas. The total run length is centered; the ceiling label has its own readable position. The 120-inch run with adjacent 15- and 21-inch appliances has a real-input/render regression at both supported sizes, asserting label separation/centering, canvas containment and unchanged source geometry.

Shopping uses grouped BOM tables: item/specification, quantity to buy, use notes, estimated cost and optional Details. Hardware has a named product/SKU beside each/pair/set quantities; notes group actual ready part roles such as carcasses, door panels, drawer bottoms and face-frame rails/stiles. Package coverage, spare quantities, recorded supply, unknown costs and unfulfilled offers retain the existing reconciliation. The added regression exercises named Each hardware, mixed panel/carcass use notes, Details/Close and unchanged project facts; existing package and measured-board tests retain their quantitative checks.

All 200 all-features tests passed, including the two new regressions. The 21 affected GUI cases and strict all-target Clippy passed after final guide/detail adjustments; the eight BOM cases passed again after bold table typography. Native 1600×1000 and 1000×700 walkthroughs inspected guides, upper handles, sheet/hardwood/hardware tables and opening/closing BOM Details. The optimized release executable was rebuilt and captured. Selected screenshots: `design-guides-handles-1600.png`, `appliance-guides-120-1000.png`, `shopping-bom-1600.png` and `shopping-bom-hardware-1000.png` under `output/ui/simple-planning`. This pass changes screen presentation, not saved schemas, construction calculations or PDF structure.


## Doorless pass-through doorway (2026-11-24)

TICKET-016 adds **Add opening → Pass-through doorway** beside Room door and Window, including the clicked-gap route. One authoritative room obstacle reserves its measured floor-to-header envelope; width, height and horizontal position use the existing edit/drag/delete/undo operations. The passage has an empty interior and jamb/header contours, with no leaf, handle, glazing or inferred swing. Its visual frame adds no framing, trim or door purchases. Old doors/windows retain their geometry and behavior.

All **231 all-features tests** pass, including four new domain/UI regressions. Checks independently establish a 36-inch floor opening from 36 to 72 inches, free space above its 80-inch header, collision rejection, floor/ceiling bounds, add/move/delete/history across all quarter-turn run rotations, source identity, v6-door migration, v7 save/reopen and absence of a handle/window crossbar. The ordinary GUI regression adds a 42-inch passage, selects/resizes it, deletes it, restores it and verifies saving. Formatting, strict all-target Clippy, headless compilation and optimized release build pass.

Actual native pointer/keyboard input at 1600×1000 and 1000×700 added a pantry passage, dragged it six inches, undid the move, added an ordinary door beside it, edited the passage, deleted it and restored it. Assertions verified actual offset, dimensions, floor datum, types and both retained source objects. Captures were inspected; selected passages use the same strong green outline as the existing native visual style. The release executable opened/rendered the same saved example. The example validates without geometry errors, and its ordinary PDF elevation was rendered with system Poppler and inspected: passage 40×84 inches has no handle or leaf, while the adjacent 30×80-inch door retains its handle. No physical installation or independent user trial is claimed.

Local evidence: `output/ui/pass-through/passage-selected-1600.png`, `passage-selected-1000.png`, `door-and-passage-1600.png`, `door-and-passage-1000.png`, `printed-elevation.png`, `release-pass-through.png` and `pass-through-demo.cabinet.json`. The corresponding generated packet is under `output/pdf/pass-through/`.

The focused architect cleared shared-model/operation and migration changes. The project contract is v7 with byte-identical frozen v6 validation; standalone cabinets remain v4. Type helpers cover zero-depth wall-plane intersections, add/edit/move/delete routing, selection, both insertion routes and exports. Passages must start at floor zero, including AI/native-file input; explicit measured depth/clearance survives editing. The older room editor initializes a new passage at zero depth instead of its former generic 24-inch obstacle-depth default. No universal opening size, wall thickness, framing detail or structural approval is inferred.


## Clean elevation Preview (2026-11-24)

TICKET-017 adds a green Preview toggle with Back to design on the ordinary elevation. Preview suppresses canvas measurements/captions, empty-space markers, selected outlines, fit/check overlays, measurement inputs and side panels. The same actual cabinet/window/appliance/counter artwork remains. Room/run selection, Fit, zoom and middle-drag pan are available. Canvas click/primary-drag and Delete do not edit in Preview. Returning restores the selected object, editing controls and preferences. Preview is transient UI state with no project-format, engine, purchasing or printed-plan change. An empty room returns to setup rather than trapping the user in a preview without an exit.

The complete **232-test all-features suite** passes. The new mixed kitchen regression checks hidden measurement widgets and captions, absent editors/checks/fitting controls, attempted drag/Delete leaving the entire accepted project/selection/dirty flag unchanged, and restored measurement/editor widgets on exit. The affected 21 UI tests and strict all-target Clippy were rerun after the final empty-room/counter-dialog visibility guard. Formatting, headless compilation and optimized release build pass.

Real native input at 1600×1000 and 1000×700 entered Preview on the saved kitchen example, attempted to move a cabinet, and returned to design. Source assertions verified the full project remained identical; measurement widgets and editor were absent in Preview and present afterward. Actual captures were inspected, including glass uppers, Shaker fronts, window, countertop, two faucets and dishwasher. Local evidence: `output/ui/preview/clean-preview-1600.png`, `clean-preview-1000.png`, `back-to-design-1600.png` and `back-to-design-1000.png`. Evaluation was developer-operated; no independent user trial is claimed. This isolated presentation change uses existing project/scene contracts and needs no schema or construction-rule change.


## Refrigerator-upper click target (2026-11-24)

TICKET-018 fixes the user's confirmed failure when clicking white space above a refrigerator. The fixed upper band previously began at counter + upper gap (typically 54 inches), and a 72-inch refrigerator intersected that band, suppressing its entire horizontal interval even though 72–108 inches remained free. A literal pointer-click regression reproduced the failure before the change and passes afterward.

The native elevation now shows **+ Cabinet above fridge** using the actual candidate returned by the existing checked `add_fridge_upper` operation, scoped to the current run/face. Its stable target identity comes from the refrigerator opening, not the temporary candidate's new cabinet ID. The target is drawn/hit-tested after other gaps, disappears for linked/occupied/no-height cases and is absent in Preview. Clicking recomputes against the mutable current draft, adds the linked cabinet and initializes its full editor context; normal frame-end preview/apply preserves Undo and physical-work safeguards. Both simple and advanced inspector actions reuse the helper; deferred advanced field edits are retained. No schema, construction formula or printed-scene change was introduced.

All **236 all-features tests** pass, including four new regressions: literal above-fridge click/selection/Undo; target suppression in Preview and return after Undo plus inspector selection; exact 72-inch mount and 22-inch height under a 96-inch ceiling with two-inch allowance across all quarter-turn rotations/both island rows; and occupied/linked/no-height target rejection. Rendering checks retain the original source unchanged. Formatting, strict all-target Clippy, headless compilation and optimized release build pass. The bounded architect review cleared geometry, target priority, mutable-draft handling, selection and ordinary apply/history behavior.

Real native pointer/keyboard input at 1600×1000 and 1000×700 clicked the target between neighboring uppers, verified a 36-wide × 36-high upper mounted at 72 inches under a 108-inch ceiling, undid it, added through the refrigerator inspector, and entered/exited clean Preview. Source assertions confirmed actual dimensions, selection/editor, target disappearance and Undo restoration. Actual captures were inspected. Local evidence: `output/ui/fridge-upper/clickable-space-1600.png`, `clickable-space-1000.png`, `upper-added-1600.png`, `upper-added-1000.png`, clean Preview captures and `fridge-upper-demo.cabinet.json`. The linked cabinet keeps independently editable width/depth and existing manufacturer/site checks; this usability fix is not installation approval. Evaluation was developer-operated, not an independent user trial.


## Keyboard removal and mixed appliance dragging (2026-11-24)

TICKET-019 fixes two reproduced failures: Delete previously depended on rendering the selected cabinet inspector, and appliances had no elevation drag-start path. Delete/Backspace now calls the same checked removal helper as the visible button, including with the inspector closed. Text input, dialogs/popups, component selection and clean Preview suppress removal. Deletion preserves the neighboring offsets and leaves clickable space; ordinary project apply/history and physical-work safeguards remain authoritative.

Intentional cabinet/appliance drags share one pure operation for snapping, preview and drop. Free moves are preferred; a reorder changes only the crossed floor-level block, retaining exact dimensions, physical identities, independent bases and exterior space/gaps. Installed enclosure panels and operating reserves participate in fit checks. Reserved placeholders, locks, grouped/linked assemblies and measured wall openings remain protected; elevated appliances do not repack floor cabinets. Automatic fitting and the legacy cabinet-only operation keep their conservative appliance reservations. Project v7 and cabinet v4 formats are unchanged.

All **246 all-features tests** pass. Seven new domain cases cover both directions/initial orders with equal and unequal widths, complete source/base preservation, history, enclosure thickness, deliberate gaps, reserves, protected objects, elevated appliances, passage barriers, opposite island rows and stale overlap rejection. Three new GUI regressions cover actual keyboard removal/Undo, dishwasher dragging and suppression during text editing, Preview and a settings dialog. Strict all-target/all-feature Clippy, formatting, headless compilation and the optimized release build pass. The focused architect found two validation issues during review; same-row barrier filtering and symmetric appliance collision ownership were corrected and regression-tested. Final review found no further blockers.

Actual native pointer/keyboard input at **1600×1000** and **1000×700** started with a 24-inch dishwasher at offset 0 and a 36-inch cabinet at offset 24 in a 60-inch run. Dragging either item across its neighbor produced cabinet offset 0 and dishwasher offset 36; Undo restored the original. Both Delete and Backspace removed the cabinet with the inspector closed while leaving the dishwasher at 0. Text-field Backspace retained the cabinet. Preview rejected dragging and both removal keys; an out-of-run drop and Escape left the accepted offsets unchanged. Source assertions checked each result, and captured screens were visually inspected at both sizes. Evaluation was developer-operated, not an independent user trial.

Local evidence: `output/ui/rearrange/before-1600.png`, `dishwasher-swapped-1600.png`, `cabinet-swapped-1000.png`, `delete-key-1000.png`, `backspace-key-1000.png`, `text-edit-safe-1000.png`, `preview-safe-1600.png` and `mixed-drag-demo.cabinet.json`. No printed-document layout or construction rule changed.


## Multiple sinks, neighbor snapping and varied-layout audit (2026-11-24)

TICKET-020 adds ordinary **+ Add sink**, numbered sink details/removal and **Space evenly** controls in both insertion and cabinet editors. One sink starts at the horizontal midpoint; n sinks use the centers of n equal width intervals without changing carcass sections. Default arrangements follow width/count changes; custom centers survive. The insertion form no longer overwrites a typed center every frame. Existing sink dimensions/identities/product/site records survive resizing; changed positions invalidate installation verification. Added sinks have new IDs and no copied support/apron/plumbing records. Cabinet-width suggestions solve the redistributed envelopes before rounding. Formats and construction readiness checks remain unchanged.

Near compatible edges, the drag ghost now attracts within **16 screen pixels**, then uses a closer 8-pixel range for other edge/center references. Installed panels and facing reserve widths participate in adjacency; required gaps remain. Every target is checked through the same move/reorder operation as preview/drop. Shift bypass was exercised at a different zoom. Protected items, invalid drops and explicit fitting behavior retain their safeguards.

The repeatable matrix uses these independent worked layouts at **1600×1000 and 1000×700**:

| Layout | Worked expectations and visual checks |
| --- | --- |
| Compact 60-inch run | 24-inch dishwasher + 36-inch cabinet; total/ceiling separation |
| Fractional 120 1/2-inch run | 18 1/4 + 30 1/8 + 21 1/8 + 24 + 27 inches; final cabinet begins at 93 1/2 |
| Narrow appliances | 15 + 21 + 30 + 54 = 120 inches; separate appliance/width captions |
| Kitchen | 30 + 48 + 24 + 42 = 144 inches; centered 45-inch sink, kitchen faucet, window and uppers |
| Double vanity | 60-inch box, 18-inch round sinks centered at 15 and 45 inches |
| Triple sinks | 96-inch box, centers at 16, 48 and 80 inches; mixed rim shapes and faucet counts |
| Refrigerator, 8-foot ceiling | 72-inch fridge; upper mounts at 72, is 22 high and ends at 94, leaving the entered 2-inch allowance |
| Room openings | 180-inch run; window, 36-inch pass-through, 30-inch room door, upper and 36-inch pantry |
| Stacked uppers | 90-inch run, three 30-inch spans; ordinary/stacked/wood/glass fronts |
| Island front | Three 32-inch spans, center appliance; only front-row objects drawn |
| Island back | Same span widths, distinct two-drawer center; opposite row unaffected |

`tests/layout_visual_audit.rs` checks object x positions, widths and heights against one screen scale, exact source/save round trips, total-width centering, all measurement-label containment/separation (including window and wall height), and one width label per distinct horizontal span. Rendering does not mutate the source. `tests/sink_spacing.rs` additionally checks fractional/default/custom centers, count/resize/fit operations, complete identity/site preservation, new-sink record clearing, Undo/Redo, save/reopen and independently worked width suggestions. `tests/neighbor_snapping.rs` covers either approach direction, attraction boundaries, enclosure panels/service reserves, locks, invalid targets and opposite faces. Two new real-input GUI tests exercise multiple sinks through insertion and editing, customization, even spacing, removal, resizing and persistence.

The complete **256-test all-features suite** passes. After the final visual adjustments, the 29 affected matrix/GUI tests were rerun and pass. Formatting, strict all-target/all-feature Clippy, headless compilation and optimized release build pass. The focused architect reviewed the new shared operations and found no blockers; that review did not substitute for coordinator testing.

The actual native audit completed **38 captures**: all 11 layouts at both sizes, sink editors, adding a third sink (centers 10/30/50 in a 60-inch box), removing it (15/45), explicitly changing a center to 14, edge attraction and Shift bypass at another zoom. Native source assertions verify the interactions. Overview captures/contact sheets and selected full-size originals were visually inspected. The audit found and corrected three presentation defects: ceiling/total captions crowding on short runs, repeated upper/fridge width captions on the same span, and wall-height text overlapping a narrow window's dimensions. The last two defects now have matrix assertions. No remaining dimension-label collisions or object clipping were found in these cases. Long appliance/run names deliberately shorten in the minimum-size view while exact dimensions stay available. This is developer-operated geometry and workflow verification, not a universal installation/engineering approval or an independent user trial.

Evidence is under `output/ui/layout-audit/1600/` and `1000/`, with a corresponding saved project for every capture. Useful originals include `fractional.png`, `fridge-8ft.png`, `room-openings.png`, `stacked-uppers.png`, `double-vanity-three-added.png`, `custom-sink-center.png`, `snapped.png` and `shift-free.png`. The native runner is retained at `tools/layout_visual_audit.rs` and shares `tests/support/layout_variations.rs` with the automated matrix.

To repeat the numerical and native audit from the repository, build and run the following; the virtual display isolates the test window from normal desktop use. The native runner writes only its generated evidence and isolated temporary project state.

```sh
cargo test --all-features --test layout_visual_audit --test sink_spacing --test neighbor_snapping --test simple_design_ui
cargo build --example layout_visual_audit
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/cabinet-audit-wide xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/layout_visual_audit 1600 1000 output/ui/layout-audit/1600
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/cabinet-audit-small xvfb-run -a -s '-screen 0 1280x900x24' target/debug/examples/layout_visual_audit 1000 700 output/ui/layout-audit/1000
```


## Cohesive DIY Shopping surface (2026-11-24)

TICKET-021 implements the approved `docs/design/shopping-concept.png` direction: full-width Shopping, bold quantity-first tables, sage totals/headers, warm row tints, green printer action, and embedded supply illustrations/material swatches. The default screen carries a representative actual cabinet/appliance elevation, explicit full buying-scope path and cabinet count. It keeps Design selection/context while removing inherited cabinet properties and generic checks from the normal Shopping surface. The stable Design → Plans → Shopping navigation remains. Category icons and approximate wood colors are illustrative; real product names/SKUs, dimensions and buying units remain authoritative. There is no wood-selection feature or new persistent schema.

Tables group sheet goods, hardwood, hardware and glass where present. Part-use labels now say Cabinet boxes, Cabinet backs, Face frames, Shaker frames and Independent kick plates. Row/chevron expansion reveals purchase explanations and price input, and brings the new detail into view. Materials & prices opens a compact price list. Missing price and missing feasible supplier offer are different states. The single Before you buy banner reveals affected requirements and routes cabinets back to Design. A complete cost, known incomplete subtotal and empty-design guidance have distinct wording. Empty totals normalize signed zero. Unknown prices remain blank, explicit zero remains free, and invalid text leaves the accepted value intact.

Price edits change existing stock/hardware/board-foot offer prices through the ordinary draft → preview → apply/history seam. The calculated procurement model and package rounding are unchanged. Selling-unit captions agree with actual package billing: a package containing three pairs is priced per package, rather than falsely labeling its price per pair. The existing worked regression independently retains six logical pairs = two packages at USD 12 = USD 24, and two sheets = one USD 100 package. Existing confirmed supply, pending orders, measured-board requirements and scoped allocation remain intact. The green Print/export action continues to use the existing scoped PDF packet and shopping CSVs; this pass changes no document layout and does not claim a separate shopping-only PDF.

All **260 all-features tests** pass. Four new real-input UI checks cover full-width context and icon placement at both sizes, long-name bounds and read-only navigation/Delete suppression; price edit/invalid/zero/unknown/Undo/Redo/save-roundtrip behavior with retained units and geometry; compact catalog price editing; and empty-list guidance. Existing BOM/package and explicit-scope regressions were updated for the new headings/full scope captions while retaining quantitative and scope-stability checks. The final 40 affected Shopping/navigation UI tests passed again after visual polish. Strict all-target/all-feature Clippy, formatting, headless compilation and optimized release build pass. This is a UI/presentation change over existing contracts; no separate architecture delegation was needed under the project's bounded-UI exception.

The retained native audit completed **12 scenarios at each of 1600×1000 and 1000×700**: project and run shopping, hardwood/hardware scrolling, row details, valid price edit, invalid price, restoring unknown, price dialog, checks disclosure, return to Design, long names and an empty project. Source assertions verify price acceptance/rejection. Saved native projects were independently compared to confirm that pricing preserved rooms/cabinets, materials, profiles, supply confirmations, progress and build history. The native examples use explicitly illustrative prices, not researched supplier quotes. Captures were visually inspected at both sizes, including later long/empty-state checks. Inspection corrected signed-zero display, a missing-font chevron (now drawn as a vector), detail-panel background extent and full-scope visibility. No overflow was found in the checked normal/minimum layouts; long names wrap or shorten with full scope available. This was developer-operated QA, not an independent user trial.

Native evidence is under `output/ui/shopping/1600/` and `1000/`: `shopping-project.png`, `shopping-run.png`, `shopping-hardwood-hardware.png`, `shopping-row-details.png`, `shopping-price-edited.png`, `shopping-invalid-price.png`, `shopping-price-unknown.png`, `shopping-price-dialog.png`, `shopping-review.png`, `shopping-design-return.png`, `shopping-long-names.png` and `shopping-empty.png`, with saved source JSON beside each. Re-run with the existing `layout_visual_audit` example, using the same isolated-display commands above, replacing the output folder with `output/ui/shopping/<width>` and appending `shopping` after it.

The built-in image-generation tool produced `assets/shopping/supplies-atlas.png`; the atlas is embedded for offline use and sampled without changing the original image. [Asset provenance and full generation prompt](../assets/shopping/README.md) record its exact tile order and illustrative boundaries. Shared visual tokens and future-extension guidance are in [VISUAL_STYLE.md](VISUAL_STYLE.md).

## Illustrated Plans follow-up (2026-11-25, TICKET-022)

Implemented the approved Plans composition in the actual Rust/egui app: Cabinet guides / Cut list, one explicit scope, a cabinet identity strip with true depth reference and independent-base breakdown, six stable illustrated section positions, actual part-envelope assembly drawings, supported case and drawer groove sections, local physical-key/material/size/grain schedules and relevant recipe steps. Parts and instructions share a row on wide windows. Narrow windows retain every section button while the guide scrolls separately. The source cabinet/part inspector and return-to-Design workflow remain available; inherited properties and generic issue panels no longer crowd the default guide.

The assembly projection is drawing-owned and takes explicit calculated parts, including shared membership, rather than filtering a full cabinet scene with unrelated front/sink overlays. Shaker front rails/stiles are grouped with fronts, and upper mounting rails with the cabinet box. Printed captions distinguish frame width, box height and depth to the face-frame front. The existing drawer-side groove drawing was extracted unchanged for both native and PDF use; the exported representative PDF is byte-identical before/after that extraction. Existing joinery profiles, quantities, saved schemas, progress and procurement arithmetic are unchanged. The current recipe is named/versioned, and unresolved part groups/checks remain visible.

Verification:

- All **263** all-feature tests pass. New actual-input checks exercise every section at 1600×1000 and 1000×700, true case dimensions, named run scope, cabinet/upper selection, inspection/back, Cut list and return to Design without source edits. Independent examples check a 30-inch-wide base: 35 installed minus 4 base = 31 box height; 24 frame-front depth minus 3/4 frame = 23 1/4 case depth; independent base depth is 20 with the example's 4-inch setback. An inset upper checks 30 minus 1/2 and 1/4 = 29 1/4 case width, 11 1/4 case depth, and 38 1/16 local box height unaffected by its 54-inch mounting elevation.
- Strict all-target/all-feature Clippy, formatting/diff checks, headless compilation and optimized release build pass.
- Native audits at both supported sizes captured 12 scenarios each: box, kick plate, frame, drawers, fronts, scrolled parts, hardware, upper, upper box, cuts, return to Design and empty project. Sources saved beside the captures match across navigation. The first audit caught clipped small-window navigation and awkward approximate-inch drawer dimensions; final captures use compact section buttons and exact shop-readable fraction/metric presentation. Final visual polish also removed mirrored-side duplicate joint sections and suppressed labels belonging to occluded members so drawer part keys do not overlap.
- Rendered the affected base packet pages 36–38 and upper pages 45–47. The representative nine-cabinet packet remains 64 pages; the ordinary three-drawer regression retains three cabinet-specific build pages and every physical part alias. This UI pass does not replace the PDF's compact packet composition with the screen's card layout.

Rerun the retained native audit from the repository root after `cargo build --example layout_visual_audit`:

```sh
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/plans-audit-state xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/layout_visual_audit 1600 1000 output/ui/plans-audit/1600 plans
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/plans-audit-small-state xvfb-run -a -s '-screen 0 1280x900x24' target/debug/examples/layout_visual_audit 1000 700 output/ui/plans-audit/1000 plans
```

The [concept](design/plans-concept.png) is the previously generated and user-approved visual reference from this chat. Its sample dimensions and schematic joint depictions are illustrative. Native section icons are original vector artwork; measured assembly/joint diagrams use calculated geometry, rather than the raster reference. These are developer-operated visual/workflow checks, not a physical build, new joinery approval or an independent novice-user study. Orthographic views are opaque; their adjacent schedule retains members hidden by projection, and individual part drawings carry the complete machining record.


## Cohesive Cut list (2026-11-25, TICKET-023)

The native cutting view now matches Plans/Shopping: Cut your parts, a green print/export action, illustrated sage allocation totals, one amber review action, material filtering, and grouped raw-size tables with aligned columns. Raw versus finished dimensions and grain stay beside each quantity. Expandable members retain actual mapped instance keys, separately named schedule-only keys, source cabinet references, inspection and named map links. Excluded instances are not mislabeled as ready. Review before cutting clears material filtering; filtered empty-map/no-ready/no-unresolved states are explicit.

Maps use the existing stock rectangles/placements/remnants with bold outlines, understated material colors, stock dimensions, length/grain indication and a matching interactive legend. Sage is a planned reusable remnant. The UI distinguishes physical allocation/yield from purchase totals and does not call all unused area scrap. Wide windows show the bounded legend beside the map; small windows retain a disclosure. Existing short part aliases resolve against the whole design, and native human sheet/board names keep their original reference on hover. No optimizer, saved format, profile, report arithmetic, fabrication CSV or PDF layout changes were made.

Verification: **267 all-feature tests pass**, including four new real-input cases for both window sizes, material/scope changes, source/design/cut-plan immutability, empty views, later-map focus and part inspection/return. The independent limited-stock case supplies three 20-inch-square blanks but only two 24-inch-square sheets: two instances map without rotation and one remains excluded; only P01/P02 appear among mapped keys, while the distinct 19 3/4-inch finished width stays visible. A mixed hardwood case supplies one owned 24-inch-square board for three blanks: P01 is mapped and P02/P03 remain in the bulk schedule without invented board maps. Existing procurement, stock availability, grain/kerf/trim, feasibility replay and export regressions pass. Strict lint, formatting/diff, headless and optimized release checks pass.

Native checks at 1600×1000 and 1000×700 capture ten scenarios each: raw sizes, filtered hardwood, bulk-only no-map state, physical maps, scrolled later maps, unresolved work, named run scope, return to Design, long names and an empty project. Captures and same-source JSON are in `output/ui/cutting-audit/{1600,1000}`. Input checks caught a column-width reservation defect and ensured material-popup scrolling and expanded small-window rows are exercised in their actual visible viewport; the corrected views were recaptured. The final small-window pass moved totals/review into the scrolling content and focuses the first matching map on entry, leaving enough viewport height for the sheet drawing; each map retains its own material/size context. These are developer-created fixtures and developer-operated checks, not a physical shop build or a new optimization guarantee.

```sh
cargo build --example layout_visual_audit
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/cut-audit-wide xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/layout_visual_audit 1600 1000 output/ui/cutting-audit/1600 cutting
env -u WAYLAND_DISPLAY ACCESSKIT_UNIX_BACKEND=disabled NO_AT_BRIDGE=1 WINIT_UNIX_BACKEND=x11 XDG_SESSION_TYPE=x11 XDG_STATE_HOME=/tmp/cut-audit-small xvfb-run -a -s '-screen 0 1280x900x24' target/debug/examples/layout_visual_audit 1000 700 output/ui/cutting-audit/1000 cutting
```

## Everyday woodworking cleanup (2026-11-26)

TICKET-026 implements the developer-operated usability assessment while retaining Design, Plans and Shopping. The cabinet editor has one editable name, one dimension set and one fixed Duplicate/Delete footer. Drawer sizes, all-side inspection, Position, construction/hardware, custom layouts and the independent base remain accessible; occasional add-above actions are last. Room setup and Materials & hardware are visible. Material names/thicknesses, construction assignments, hardware and saw/stock settings use focused tabs, separate from Enter prices. The insertion chooser uses small schematic category tiles and explains the right fitting allowance and maximum-fill action. Build-review headings retain full reasons/exclusions, and native cut sizes/maps follow the selected units with explicit approximation precision.

All **309 all-features tests** pass. Five new actual-input cleanup cases cover both sizes: a 120-inch wall with 1/2-inch fitting allowance, adding a 30-inch cabinet, category navigation, delete/refill, source-pure report navigation, actual-material editing without geometry changes, settings-dialog Delete suppression, room creation/fitting edits, construction-method override replacement and Appliances-to-Uppers category reset. Existing dishwasher/cabinet swap, sink editing, independent bases, bookcases/crown, purchasing and output regressions pass. Controls are checked for duplicate widget diagnostics and opening construction must preserve drawing width. Strict all-target/all-feature Clippy, formatting/diff checks, headless compilation and the optimized release build pass.

The native audit completed **21 scenarios at each of 1600x1000 and 1000x700**, saved under `output/ui/cleanup/<size>` with source JSON beside each screenshot. Inspected frames include cabinet/drawer/position/construction controls, all chooser categories, room setup, materials/assignments/hardware, prices, Plans, cut sizes/maps, shopping and purchasing review. Native inspection found a duplicate purchase-allowance disclosure ID; it now includes material identity. Long headings/combo contents no longer force the inspector wider, and fixed actions remain visible while content scrolls. The audit uses a deterministic input clock for scroll animation on fast virtual displays. The rebuilt release executable was also launched with `--demo --view elevation --snapshot output/ui/cleanup/release.png` and its real native screenshot was inspected. This is developer-operated QA, not an independent woodworker trial. PDF/export composition and calculation contracts were not changed.

Repeat the existing isolated-display audit command documented above with output `output/ui/cleanup/<width>` and mode `cleanup` appended after the output path. The native runner is `tools/layout_visual_audit.rs`.

Independent Standards and Spec review covered implementation `19090ea`. Standards found one stale insertion-category issue across lower/upper band changes; `fa335a0` resets the category and restricts appliance dispatch, with a two-size input regression. Both axes cleared the follow-up. A final bounded Standards review cleared inspector/control-ID corrections in `92d0d26`. User changes to AGENTS.md were preserved outside these commits.


## Deeper usability cleanup (2026-11-26)

TICKET-027 removes the remaining gap-management panel and duplicate all-side cabinet editor. Wall fit now shows the selected band, free/total width, fitting-settings link and existing detailed width chain. Wall settings groups fitting, counter/upper heights, default independent kick plates and advanced room placement. Height explanations use the effective local wall ceiling. Custom fronts/shelves have named controls, explicit measurement references and readable Remove actions. Selected material/alignment/clearance controls show human names. Part/drawer inspection retains exact dimensions and machining without ordinary source/assembly-sequence noise. The project-name menu has a chevron and Project name & currency route; build checks explicitly cover the whole project.

Actual native pointer/keyboard runs captured and inspected **nine states at each of 1600×1000 and 1000×700**: Wall fit, wall fitting settings, upper-height settings, all-side inspection, custom drawer layout, construction settings, project menu, project-name/currency window and existing-sink sizing preview. Fixed Duplicate/Delete actions remain visible during cabinet inspection. Both sizes retain scrolling and readable custom Remove controls. At small drawing scales appliance names truncate on one line instead of breaking into fragments. Snapshots of wall-fit/settings/height navigation and project-menu/dialog navigation compare exactly equal as project JSON. Other scenarios reload fresh fixtures; their generated identities are not compared across reloads.

Evidence is under `output/ui/cleanup-deep/{1600,1000}/deep-*.png`, with a matching `.cabinet.json` per capture. The deterministic native audit is `cargo run --example layout_visual_audit -- 1600 1000 output/ui/cleanup-deep/1600 cleanup-deep` (use an X display). The optimized executable was rebuilt and its actual demo elevation captured in `output/ui/cleanup-deep/release.png`.

**317 all-features tests pass**, including eight added deeper-cleanup regressions. Actual-input tests cover both supported sizes for compact Wall fit, the independently expected 42-inch upper envelope under a 96-inch local ceiling, all-side/part return context, named front removal preserving other physical IDs, project rename from Shopping, non-dropdown single construction choice, sink installation records, saved sinks on a Base cabinet, and switching from an island back face to a wall front. Reference-name navigation preserves source records. The existing-sink regression checks a proposed 48-inch width and 32 3/4-inch depth (3/4 setback + 1/4 back + 30 bowl + two 1/2 clearances + 3/4 frame), with centers at 24 and 16 1/2 inches. Cancellation preserves the complete source project. The deliberately invalid sink/drawer fixture keeps Apply disabled with its collision/readiness evidence; a sizing preview does not approve construction.

Strict all-target/all-feature Clippy, formatting, **211 headless tests** and the release build pass. Independent Standards review reports no actionable violations. Spec review found two lost legacy capabilities—existing-sink size proposals and dimensional controls for saved non-Sink cabinet kinds with sinks—which were restored in `f4b293e`; follow-up reviews clear both fixes. No model/schema, optimizer, construction assumptions or PDF composition changed. No new PDF-rendering or independent woodworker trial is claimed.

## Architecture stabilization (2026-11-26)

TICKET-028 through TICKET-031 retain the compact workflow while centralizing candidate preparation, sink-check invalidation and shared sizing. Previews/check requests bind to the current Session revision, accepted data is read-only to callers, and report caches distinguish reopened Sessions. See [ARCHITECTURE_QA.md](ARCHITECTURE_QA.md) for worked measurements, tests, native evidence and review limits. Existing synthetic fixture families now run as application unit tests under `tests/internal`; historical commands using a former integration target such as `--test simple_design_ui` are superseded by `cargo test --all-features` or `cargo test --lib application::tests::simple_design_ui`.


## Drawer rail sizing (2026-11-27)

TICKET-032 adds **Drawer sizes & style → Top & bottom rails** and the same selector
in individual drawer details. Auto uses one exact shared model resolver; fixed
widths and Full width are explicit choices. New profiles use 1 1/2-inch rails on
6-inch fronts, then height/4 up to their standard frame width. Saved older profiles
retain full-width behavior. Profile and front settings survive standalone import,
project save/reopen and normal physical-work/history handling.

Verification: **344 all-feature tests** and **235 headless tests** pass; strict
all-target/all-feature Clippy, formatting and diff checks pass. After the final UI
spacing correction, the nine focused drawer/elevation tests pass again. Worked
6/7/8/9/12-inch examples use 2 1/4-inch stiles and independently expected rails,
panel blanks, rail lengths and origins. Coverage includes clear-opening locks,
invalid widths/short fronts, unchanged doors/false fronts/boxes/stiles, legacy
front geometry and strict old schemas, standalone profile conflict remapping,
started-part impacts, and undo/redo. Both shared printed elevation paths show the
expected 19 1/2 × 3-inch exposed panel on a 24 × 6-inch visible front.

The real eframe app was exercised on isolated X displays at **1600×1000** and
**1000×700**. Four states per size capture automatic shallow rails, the options
menu, fixed full width, and automatic resizing after a height edit to 8 inches.
Native checks assert 1 1/2, 2 1/4 and 2-inch rail parts respectively. Screenshots
and matching project JSON are in `output/ui/drawer-rails/{1600,1000}`. Visual review
caught a wrapped selected value; the selector now gets its own line and width.
The small-screen audit correctly clicks popup items outside the inspector rather
than trying to scroll those popup coordinates into its viewport. The inspector
scrolls deliberately and retains fixed Duplicate/Delete actions. This is
**developer-operated QA**, not a physical cabinet build or an independent user
trial. Printed geometry has regression coverage; no new PDF layout change or
PDF visual inspection is claimed.

Rerun after `cargo build --locked --example layout_visual_audit`:

```sh
xvfb-run -a -s '-screen 0 1600x1000x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 target/debug/examples/layout_visual_audit 1600 1000 output/ui/drawer-rails/1600 drawer-rails
xvfb-run -a -s '-screen 0 1000x700x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 target/debug/examples/layout_visual_audit 1000 700 output/ui/drawer-rails/1000 drawer-rails
```


## Rooms, walls and islands (TICKET-034, 2026-11-27)

The everyday hierarchy is Room → named Wall or Island. The underlying Run model,
portable schemas and existing saved names/geometry are retained. New areas receive
distinct numbered names; navigation shows area kinds and room counts. Room settings
opens directly, lists that room's walls/islands before measurements, and offers
contextual creation. Wall/island length, settings, fit and report-scope captions use
the same vocabulary. Empty rooms offer both creation choices. This is organization
of independent elevations, not connected-corner or horseshoe construction support.

Added actual-input tests in `tests/usability_cleanup_ui.rs`: create two additional
walls plus an island in one room, preserve the original wall and other room,
rename areas, navigate from the room's list, create the first wall in an empty
room, switch rooms without carrying the wrong wall, choose a room-wide shopping
scope, and round-trip the saved project. Navigation compares complete accepted
projects including revision. A narrow-window regression checks that a long area
name cannot wrap the navigation/creation/settings controls onto another row.

Native `layout_visual_audit` mode **rooms** exercises the actual application at
1600×1000 and 1000×700, with two rooms, two kitchen walls, an island and an initially
empty Library. Thirteen captures per size cover room/area menus, island settings,
room organization, long names, empty-room guidance, first-wall creation/Undo and
room-wide Shopping. Captures and matching projects are in `/tmp/sawdraft-rooms-1600`
and `/tmp/sawdraft-rooms-1000` for this session. Native inspection caught and fixed
an expanding long-name selector, a redundant room-settings menu and old Run wording
in the empty-room prompts. Full selected names remain available on hover.

Reproduce after building the example:

```sh
xvfb-run -a -s '-screen 0 1600x1000x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1   target/debug/examples/layout_visual_audit 1600 1000 output/ui/rooms/1600 rooms
```

Repeat at 1000×700. No PDF, purchasing arithmetic, construction rule or schema was
changed by this UI pass. Physical room coordinates and corner fitting still require
the existing explicit planning controls; the new labels do not position walls.

Final `make verify` passed: **359 all-feature tests, 245 headless tests**, formatting, strict all-target/all-feature Clippy and release build. The rebuilt release also passed an actual native launch/elevation snapshot at 1000×700. The coordinator reviewed the focused UI/wording diff; no domain/schema migration or separate architecture review was needed.


## Save, file locations and recovery (TICKET-035, 2026-11-27)

Walked the existing beginner journey through edit → Save → Plans → Shopping,
then New/Keep editing/Discard and startup recovery. Save As is now directly beside
Save under **…**; both file menus show actual filename/folder and copyable location.
The native chooser is configured from the active filename/folder, or a sanitized
project title for the first save. Its OS-provided selection/cancellation UI was
not driven in the virtual desktop; path selection outcomes are checked through
Session save/open operations, and chooser naming rules have a focused unit test.
No custom file browser or new project schema was introduced.

Actual key-input tests reproduce focused measurement → Ctrl+S without Enter,
and confirm the new measurement is in the saved file. Ordinary Save still saves
the accepted design with a clear warning for rejected/unapplied text; Save & continue
cannot silently discard that text. Navigation/file menus preserve project contents.
Tests cover exact save/reopen and backup behavior, Save As changing the active file
while retaining the original, failed Save As/Open preservation, Keep editing,
discard/New, checkpoint dismissal without a repeated prompt, same/lower revision
recovery differences, exact recovery of physical progress, and preservation of
changed/unrelated recovery data. Cleanup failures report a successful save with a
kept-checkpoint warning rather than reporting the deliberate write as failed.

The read-only architecture follow-up caught an identical legacy checkpoint that
silently disabled later autosaves. Discovery now records observation independently
from whether a prompt is needed, with a reproducing regression. Follow-up inspection
found no further concrete issue. Legacy shared unsaved location is retained; an
unrelated checkpoint is preserved and the user is directed to Save As. This work
does not provide simultaneous multi-process editing or a new autosave-history UI.

Native audit **files** captured 17 states at each of 1600×1000 and 1000×700, under
`/tmp/sawdraft-files-1600` and `/tmp/sawdraft-files-1000`. Inspected actual Save/menu
paths, edited/saved states, Plans/Shopping, unsaved choices, fresh New, one-step
restore, recovered Save and a corrupt-checkpoint error/dismissal. A missing-font
arrow was replaced with the existing supported ellipsis. Recovery error text is
bounded and includes the file path; decision buttons remain reachable.

Exported the captured saved design (108-inch wall, one 36-inch cabinet) via the CLI
to `/tmp/sawdraft-files-packet`: PDF/CSV export succeeded, 51 source-part rows refer
to the single cabinet, and the rendered elevation agrees with the saved design.
No construction or purchasing formula changed. This is software/visual QA, not a
physical build or Windows desktop test.

Reproduce the native flow after building the example:

```sh
xvfb-run -a -s '-screen 0 1000x700x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1   target/debug/examples/layout_visual_audit 1000 700 output/ui/files/1000 files
```

Repeat at 1600×1000. All generated fixtures, saves, checkpoints and corrupted test
files were isolated under temporary directories; no user recovery file was removed.


The final native pass also starts a fresh project, adds Wall 1 and a 30-inch cabinet
on a 96-inch wall, then saves/reopens an isolated scratch file through the same
Session operations used for native picker outcomes. Saved and reopened JSON match
exactly at both sizes. The real OS picker itself remains outside the driven audit.
Final checks: **373 all-feature tests, 252 headless tests**, formatting, strict
all-target/all-feature Clippy, optimized build and native release smoke passed.
After extending the audit, its native build and strict lint were rerun successfully.


## Recovery explanation and comparison (TICKET-036, 2026-11-27)

The prompt now explains its trigger: opening a project discovers an automatic copy
with different saved information. It names the saved file and automatic project,
shows room/cabinet summaries and highlights such as wall length changes, cabinet
sizes, additions/removals and changed workshop records. The first three highlights
lead; additional differences and exact file locations are disclosures. This is a
summary, not an exhaustive JSON diff. Copy creation is described as about every
30 seconds while design changes are unsaved, using the same interval constant as
the timer. No crash, preferred version or newer timestamp is inferred.

Choices explain their effects: Open automatic copy leaves the saved file intact
until Save; Use saved file deletes that automatic checkpoint; Decide later retains
it, with Save As advised for further work. A project without a chosen saved file
has its own explanation and Discard label. Decision buttons and their concise
explanations sit outside the scrolling body. Long comparisons cannot hide actions.

Architecture consultation approved ignoring only root Project.revision for the
prompt comparison. A raw exact snapshot remains observed for cleanup/restore;
profile revisions, history, physical progress, supply and all other values still
participate. Operation tests cover both revision directions, quiet observation,
subsequent autosave and exact restoration after real differences. Actual-input
checks verify the trigger text, worked 120 → 108-inch wall comparison, visible
choices at both sizes, and source/file preservation while deciding/later.

The **files** native audit was rerun at 1600×1000 and 1000×700; captures are in
`/tmp/sawdraft-recovery-dialog-1600` and `/tmp/sawdraft-recovery-dialog-1000`. The
named-file recovery comparison was visually inspected. Existing full file-workflow
states still cover Save, New, restore and error paths. This pass changes explanation
and prompt filtering, not checkpoint format or the safe lifecycle from TICKET-035.

Final verification: **375 all-feature tests, 253 headless tests**, formatting, strict all-target/all-feature Clippy and release build passed. The final native file walkthrough completed 17 states per supported size; the optimized release passed launch/elevation smoke.
