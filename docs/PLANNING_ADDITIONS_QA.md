# Planning additions: implementation and practical checks

Date: 2026-11-24. TICKET-014 extends the approved simple Design / Plans / Shopping workflow. Evaluation was performed by the developer through automated project operations, real native input and rendered exports; no independent user trial or physical cabinet build is claimed.

## What shipped

- Two ordinary self-built drawers or one tall attached pullout front with an independently editable tray box (six-inch sides initially). No purchased waste kit is silently added.
- Two actual upper boxes with square individual top door leaves. Width edits coordinate the pair, ceiling/profile changes recompute the leaf geometry, and invalid envelopes or locked-partner changes reject atomically. Wood/glass top choices reuse the same identities/history operations. Deleting one box leaves its neighbor in place.
- Glass removes wooden center panels. Shopping counts two supplier-sized inserts for a two-door top; resizing or changing frame geometry produces a new product identity, so old checked glass cannot satisfy new glass automatically. Frame/retention work remains provisional.
- Restrained appliance artwork, a configurable gray one-inch visual top on new runs, and measured rectangular/round sinks with one/two faucet symbols. Existing top thicknesses and cabinet sizes are retained. Appearance-only changes do not alter fabrication or invalidate construction evidence.
- Current project v5 / cabinet v4 contracts, frozen older schemas, original-version validation and compatible migration. New defaults are omitted where necessary to retain canonical historical fingerprints.

## Tests actually run

The complete all-features suite passes **217 tests**, including 12 new domain cases, four new native-UI logic workflows and the sink-envelope severity regression. Strict all-target Clippy, formatting, headless compilation and the optimized release build pass.

Worked checks include a 35-inch installed base with a four-inch independent platform: two automatic visible fronts are each 14 1/4 inches; one tall front is 29 inches while its tray sides remain six inches. A nondefault upper profile (frame 1 3/4, overlay 3/8, gap 3/16) independently yields a 16 9/32-inch top box with square leaves. Changes of width, ceiling, profile, position and deletion retain exact dimensions, history and meaningful identities. Zero-height shelf sizing is rejected without division by zero. Locks and malformed saved stacks are covered.

Measured basin conflicts and explicit plumbing clashes remain errors. An outside-size fallback with missing actual bowl measurements reports provisional fit instead of a confirmed collision; both exclude affected parts. Round diameter/faucet validation and save/reopen are covered. New sink insertion exposes measured inputs before Add, and the commit/cancel footer remains available outside the scrolling form.

Focused architect reviews cleared the shared-model/migration boundary and subsequent zero-height, lock, persisted-stack and hinge-applicability findings. The architect's final bounded review also confirmed that the fallback sink distinction preserves readiness; it did not claim independent native testing.

## Native walkthrough

Actual eframe pointer, keyboard and scrolling events exercised the app at **1600 x 1000** and **1000 x 700**. The sequence selected an upper, added a real top box, selected its generated identity, switched to glass, selected a kitchen sink, chose two faucets, opened/edited countertop appearance, then visited Shopping and scrolled to the purchased glass row. Source assertions confirmed Glass and two faucets after the clicks. Minimum-size controls scroll within their panel and Duplicate/Delete remain visible. A contrast fix keeps selected green controls readable with white text.

Retained local captures:

- `output/ui/simple-planning/planning-additions-1600.png`: saved kitchen demo with tall trash front, two drawers, stacked glass upper, dishwasher, gray countertop and two tall-neck faucets.
- `output/ui/simple-planning/planning-additions-1000.png`: minimum-size square-top editing.
- `output/ui/simple-planning/round-bathroom-1000.png`: two round sinks, compact faucets and the local eight-foot ceiling.
- `output/ui/simple-planning/counter-controls-1000.png` and `glass-buying-1600.png`: controls and named purchasing row.

Images are local generated QA artifacts, not source assets or static replacements for cabinet geometry.

## Export check

The editable example is `examples/planning-additions.cabinet.json`; README includes the command to open it. It contains a kitchen and an eight-foot bathroom vanity. Explicit example bowl dimensions avoid brace collisions; they are planning examples, not manufacturer evidence. The CLI reports **zero geometry errors**, with **269 part rows / 177 ready rows**. Unverified sink installation, glass construction, square-door hinges and site hardware remain provisional. Prices are unknown, and totals must not be presented as a complete released job.

The example's ordinary PDF/CSV export is under `output/pdf/planning-additions/`. Representative kitchen/bath elevations, Buy, trash pullout, two-drawer and glass-upper build pages were rendered with system Poppler and visually inspected. Printed elevations show actual glass infill, two faucets and the top; no countertop fabrication material is added. Glass is named as **2 each** with supplier-sizing/retention notes; vague configured-unit labels were removed. The glass build chunk has four frame members per leaf and no wood center panel. Unsupported hinge profiles emit no drilling coordinates; hardware lists identify provisional requirements and distinguish profile references from released instructions. Shared construction methods and each cabinet's exact sizes remain intact. The ordinary packet remains a detailed build packet; this feature does not redesign all its existing pagination.

## Sources and limits

- [Rev-A-Shelf wooden waste containers](https://rev-a-shelf.com/kitchen/waste-containers/wood) supports the recognizable bottom-mounted pullout/tall attached-front workflow. It supplies no load approval for our self-built tray; actual bin clearance, load and front fastening must be confirmed.
- [Cabinet Joint wall cabinets](https://www.cabinetjoint.com/rta-cabinets/wall-cabinets/) provides examples of transom/two-tier wall-cabinet organization. Our square-leaf dimensions are calculated from this project's frame/overlay/gap, not copied from an unrelated manufacturer's box.
- [Cabinet Joint glass installation](https://www.cabinetjoint.com/video-library/installing-glass/) and [Rockler glass retainers](https://www.rockler.com/glass-retainer-clips) illustrate product-specific retainers. They do not establish a universal glass cut size, thickness, load or compatible groove. The app counts supplier-sized inserts and holds unsupported wood-frame construction.
- [Blum concealed hinges v18](https://d2.blum.com/services/BEC003/concealedhinges_ep_dok_bus_$sen-us_$aof_$v18.pdf), pp69/90, is the existing embedded COMPACT 38N355B.08 evidence. Its outer-hinge spacing must exceed door width, which square doors cannot satisfy. That restriction is preserved. The explicit per-product applicability flag permits a future sourced alternate profile; the test-only alternate is not a production recommendation. Actual weight and installation remain to be checked.

Countertop and faucet graphics convey the room's appearance. No countertop purchases, faucet holes or plumbing machining are inferred. CNC, 3D, new production administration and new joinery systems remain outside this change.
