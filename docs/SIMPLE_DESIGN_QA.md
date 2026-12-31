## Issue 91 — physical finish coverage in Details — 2026-12-29

Added buffered Auto / Cover / Leave uncovered controls on the selected physical
cabinet, separately from logical material ownership. Cabinet Left/Right/Back and
real independent-base Front/Left/Right/Back use Session-prepared effective
coverage. The Details scroll contains the editor and its Apply/Cancel row; the
existing fixed Duplicate/Delete actions remain below it. Choices wrap within the
panel, effective results and Auto explanations wrap below each face, and the
physical-owner label truncates with a full-name hover. A draft retains one preview
until its inputs change; session/revision/physical selection changes discard it.

Actual native eframe/Glow walkthrough: `examples/cabinet_finish_coverage_audit.rs`.
Fixtures mirror the locked issue-91 tests: touching long-named 30-inch uppers,
independent base, disabled base, absent spans, physical bookcase member from
`tests/support/type_plywood.rs`, and a 42 1/8-inch wall with a quarter-inch skin
that exceeds its 1/8-inch spare. No document renderer or report layout changed.

Commands actually run (shared target directory inherited from the environment):

```sh
cargo build --locked --all-features --example cabinet_finish_coverage_audit
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' /home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-cache/debug/examples/cabinet_finish_coverage_audit 1000 700 output/ui/issue-91/1000x700
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' /home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-cache/debug/examples/cabinet_finish_coverage_audit 1600 1000 output/ui/issue-91/1600x1000
```

The native binaries printed PASS at both sizes after all scripted actual
pointer/key actions, accepted-state assertions and 18 screenshots per size.
Final wrapper sessions subsequently reported exit 143; logs retain the complete
application PASS. Display access required sandbox escalation: the first ordinary
sandbox invocation failed with `XOpenDisplayFailed`. Earlier audit development
runs exposed a wrong navigation observation key, a scroll-edge assertion that
excluded controls exactly on the viewport edge, and an existing copy-destination
collision. Those deterministic audit defects were corrected; no application-test
failure was ignored or rerun as noise. Copy destinations now have unique names.

Inspected native PNGs at both sizes under `output/ui/issue-91/<size>/`:
`upper-auto`, `base-front`, `base-left`, `base-right`, `base-back`,
`physical-member`, `disabled-base`, `absent-span`, `wall-spare-actions`,
`started-work-review`, `plans` and `shopping`; also narrow `contact-fit-error`,
`base-actions` and `explicit-after-move`. The new controls fit horizontally and
can be reached by wheel input. Leave uncovered wraps to a second button row;
choices and their effective labels remain separate. Error text wraps, and
Apply/Cancel are reachable and fully visible in the action captures. Long forms
require deliberate vertical scrolling. Upper/disabled/absent-span checks assert
no kick widgets. The started-work review names the removed left skin and its
recorded 1 cut / 0 assembled quantities. Scripted cancellation, repeat acceptance,
undo/redo, autosave/copy reopen and mutation-free navigation assertions completed.
The 1600-wide Plans view shows the remaining back skin and Shopping includes
Exposed finish panels. The narrow Plans screenshot exposes existing long-name
chooser overflow outside the new Details editor; no Plans layout fix is claimed.
No PDF rendering or inspection was performed because this change leaves document
layouts unchanged. No physical build or Windows check is claimed.

Focused verification actually run:

```sh
cargo test --locked --all-features --test cabinet_finish_coverage
cargo test --locked --all-features --test finish_coverage_review --test finish_auto_refresh --test finish_owner_lifecycle --test finish_coverage_review_edges --test cabinet_finish_material_operations
cargo test --locked --all-features --test cabinet_finish_coverage --test finish_material_settings --test finish_assembly_presentation --test cabinet_material_details
cargo clippy --locked --all-features --lib --example cabinet_finish_coverage_audit -- -D warnings
cargo fmt --all -- --check
cargo check --locked --no-default-features --examples
git diff --check
```

All four locked tests pass (both documented sizes inside each test), plus 32
relevant regression tests. The missing-control baseline failure was reproduced
before implementation. Clippy initially reported two needless borrows, corrected
before its passing run. The native example is registered with `required-features = ["gui"]`; the
headless examples check passes. Full factory gates remain the runner's responsibility.

# Simple cabinet planning verification


## TICKET-060 — Responsive, measurement-first Plans (2026-12-14)

Cabinet guides prepare only the selected sheet over immutable scoped inputs; they
never optimize cutting/purchasing just to read instructions. House-Main's measured
median scroll frame drops from 735.01 to 9.26 ms, with cold guide opening from
2,772 to 142 ms. Cut tables lead, selected pieces highlight in assembly views,
and machining shows exact finished-edge references, face and cut dimensions.
Detailed methods are secondary; every physical alias and existing check remains.

Full verification passes 560 all-feature and 335 headless tests, formatting, strict
Clippy and release/debug builds. Ten native runs pass at both window sizes: 124
captures / 166 input attempts / 162 receipts, including Plans, construction,
cutting and Shopping. Each size's 15 read-only guide snapshots remains identical.
Additional groove close-ups are in `output/ui/plans-closeups/`. Source ownership,
worked shelf-pin/allowance checks, review findings, timing method and screenshots
are documented in [PLANS_QA.md](PLANS_QA.md). Control inventory: 708 call sites.

## Streamlined Materials & hardware — 2026-12-08

TICKET-059 replaces the settings window's accordion hierarchy with direct task
views. Materials starts with per-build-method assignments in a striped role table;
Hardware starts with the project's four default product choices. Flat navigation
opens a single-material editor, searchable product catalog, saw settings or stock/
offcut catalog. Catalog lists select one adjacent editor; added entries reveal their
own form. Construction uses one selected method with its direct frame/overlay form.
No construction recipe, schema, purchasing arithmetic or user design was changed.

The window is centered with a bounded non-shrinking scroll body and green Done
outside it. Native review caught and fixed an initial horizontal list layout; the
new list viewport is explicitly bounded so a wheel input reaches the list rather
than the adjacent editor. Material-popup tests likewise scroll the actual popup
viewport to reach later choices. The prior unconfigured-hardwood regression now
actually selects Maple and asserts its editor is present before checking that no
buying defaults, allowance clamping or revision were inserted.

Two new actual-input cases run at both sizes: selected-method assignments remain
isolated, reach the calculated side-part material, serialize and Undo correctly;
and flat view/catalog navigation leaves the project unchanged while showing one
selected editor and keeping Done visible. Existing add/search/rename/remove,
protected removal, invalid measurement/correct/retry, focused shelf drilling,
package-unit and background-command checks retain their operation seams.

The twelve final broad native runs pass at 1000×700 and 1600×1000: settings-simple,
catalog, controls, cleanup, shopping and repeat-controls. There are 168 captures,
306 attempted inputs and 302 click/edit receipts. Eight settings snapshots at each
size are deeply equal, verifying that browsing did not alter the project. Inspected
actual small materials/hardware/stock screens, wide product/hardwood editors and
fresh screenshots confirming the footer remains visible. Evidence is under ignored
output/ui/settings-final/ and output/ui/settings-layout-check/. The added native
settings assertions check unchanged revision and footer bounds for every page.

The final settings-only rerun under output/ui/settings-approved/ passes at both
sizes (16 captures / 28 receipts), with unchanged-revision and visible-Done
assertions on every view. All sixteen saved settings snapshots are deeply equal.
Full make verify passes **554 all-feature / 332 headless tests**, formatting, strict
all-target/all-feature Clippy and release build; debug app and audit rebuilt.
These are Linux software checks;
they do not validate a supplier's product, a physical build or Windows behavior.

## Expandable options and completed preview follow-up — 2026-12-05

TICKET-058 reviews expandable sections by actual task. The complete keep/change
table is in [EXPANDABLE_OPTIONS_REVIEW.md](EXPANDABLE_OPTIONS_REVIEW.md). Source
inspection covers 79 remaining disclosure call sites, not every generated runtime
combination. Before edits, 14 native walkthroughs passed at both supported sizes
(158 captures, 302 attempted inputs, 296 click/edit receipts).

Removed a single-choice More layouts wrapper in favor of a direct 108-inch vanity
option; suppressed empty/inapplicable Add above, per-front hardware and alignment,
empty Plans checks/progress, empty reusable-remnant and buying-note sections.
Same-face alignment excludes an island's other row and waits for a valid target.
Actual physical progress remains accessible. Common inspector disclosures reveal
their first controls in the owning scroll area on opening; closing does not scroll.
Position retains occasional fitting/site settings as purposeful nested groups.

The first after-run found that animated scrolling could move the next native click
target; the reveal is now immediate. All 18 final native runs pass: disclosures,
cleanup, cleanup-deep, controls, catalog, full-height, shopping, upper-instructions
and vanity-add at 1000×700 and 1600×1000. There are 184 captures, 350 attempted inputs
and 344 click/edit receipts (some canvas/menu/drag inputs are different receipt
types). Inspected expanded narrow drawer/position/fitting, wide Other layouts and
Plans, plus the earlier review screens. Final evidence is under ignored
output/ui/disclosure-review-final/. Three new actual-input regressions check first
control visibility without project edits, contextual sections/retained physical work,
and same-face targets. Existing direct-vanity failure/retry, stale draft, history,
save/open and other interaction regressions pass.

This also completes TICKET-057's interrupted checks. Stacked-upper input initially
failed with preparation count 6→26 over 20 idle frames. Wood/glass idle/edit/Add/Undo
tests now pass at both sizes with stable preparation and displayed/applied identities.
Two unit cases cover exact cabinet/context/Session keys and matching rendered box
proportions/accepted geometry. Bookcase painting consumes the same prepared assembly;
no secondary generation remains. Native assembly-previews/bookcase/full-height/
responsive runs in output/ui/improvement-pass-final/ passed, with actual invalid
width/retry, rendered shelves/two-box fronts, accepted sizes and disk reopen inspected.
The architect's focused read-only review found no concrete regression.

Final make verify passes **552 all-feature / 332 headless tests**, formatting,
strict all-target/all-feature Clippy and release build. The existing standalone
performance audit remains intentionally ignored in normal tests. Debug app and
native audit rebuilt. No original user project changed. These are Linux software
checks, not an independent novice trial, Windows test or physical build approval.


## Responsive Add dialogs, island setup and laundry — 2026-12-01

TICKET-056 addresses the reported 15-second button wait, difficult island setup and
half-inch row mismatch, and adds Washer/Dryer. The user confirmed front-first design
with a visible Copy front to back action, followed by independent back editing.

### Performance evidence and boundaries

Source inspection found two whole-project cut optimizations and purchase estimates
inside each new-cabinet Session preview, plus whole-project engine recalculation in
insertion artwork. These ran during modal redraws. A generated 30-cabinet
fixture (six independent walls with five three-drawer cabinets each) produces
31 cabinets / 1,488 parts after its proposed addition. Developer-operated debug
measurement of the same candidate fell from **437.31 ms** before to **6.15 ms** after
removing eager purchase comparison work. This does not reproduce the user's exact
15-second delay or benchmark their personal file.

Ordinary previews still prepare geometry, calculate readiness, compute physical-work
impacts and validate. Explicit preview_purchase_comparison retains cost comparison;
Shopping/Plans retain their reports. No-op bookcase/full-height normalization avoids
unnecessary project copies. The transient insertion cache stores exact surrounding
context, candidate input, Session UUID/revision, prepared Design and validation.
Multi-box caches include all draft configuration/placement/error inputs, preventing
regeneration of identities between unchanged frames. Acceptance still follows normal
Session preparation/validation. Cached artwork requires its exact surrounding context
(or exact prepared multi-box project), resolving the architect's rendering caveat.

A normal actual-input regression measures 20 unchanged modal frames at **2.54 ms/frame
(1000×700)** and **2.53 ms/frame (1600×1000)**, with **zero repeated full-preview
preparations**. Width editing rebuilds the preview, then unchanged frames reuse it;
Add and Undo produce the expected model. Normal lightweight layout checks still run.
The cache test covers exact-input changes, accepted revision changes and a different
Session with matching project/revision; assembly tests cover bookcase/full-height
stable redraws. Timing has no flaky CI threshold; deterministic reuse and geometry
assertions are the regression gate. Reproduce the candidate timing with
`cargo test --locked --test modal_performance -- --ignored --nocapture`.

### Island behavior

New islands use zero wall-fitting allowance; old saves retain their values. Copy
maps `back.offset = length − front.offset − width`, swaps left/right side treatments
and scribes, renews identities and copies each independent plinth. The promoted action
explains clearing a legacy fitting allowance before applying it. Equal end fillers
stay; asymmetric fillers, unsupported groups/support links and back appliances have
explicit blockers. Align back to front repositions an existing matching width/count
set without adding, resizing or replacing cabinets. Back matches front prevents a
second copy. Independent editing and Undo remain available.

Three domain cases verify unequal widths 15 / 30 / 44½ on a 90-inch island with a
legacy half-inch reserve, exact matching physical ends, unchanged front records,
fresh copied IDs, six independent plinths, existing-row alignment, unsupported cases,
no mutation on failure, Undo/Redo and save/reopen. A new actual-input case creates a
90-inch island, adds three 30-inch front cabinets, copies once and checks Top down;
the six existing island input cases pass, including repeat guards and other views.

### Laundry

Washer and Dryer are typed planning examples in both appliance entry routes. Editable
27×39×30-inch initial sizes, floor height, duplication/deletion/Undo and source/service
fields use existing operations. Shared vector art is schematic. They add no invented
cabinet parts, countertop bridge, refrigerator link or installation verification.
Project v18 freezes v17; cabinet v9 stays unchanged. A domain case and both-size input
case verify kind/geometry, artwork, pending installation checks, no extra materials,
old-schema rejection, save/reopen, duplicate/delete/Undo and empty-space insertion.

All six first native runs pass at both sizes: responsive (5 captures / 5 inputs),
island-setup (6 / 7), laundry (4 / 13), with accepted counts/dimensions, repeated copy,
alignment, Preview and disk save/reopen assertions. Actual narrow island top view,
washer dialog, wide laundry elevation and large-house modal inspected. Final evidence
is under `output/ui/responsive-island-laundry-final/`. No independent user trial,
Windows trial or appliance installation is claimed.

The six final native runs also pass (30 captures / 50 inputs total). The final
large-house native audit records 158 frames per size, median **3.693 / 3.909 ms**
and p95 **9.652 / 9.794 ms** for 1000 / 1600 widths. Startup/edited frames reached
about 111 ms; these local fixtures are not a universal latency guarantee. The full
app frame timer includes drawing, unlike the isolated candidate-preparation timing.
Final edited-modal and aligned-island screenshots were also visually inspected.

Full `make verify` passes: **546 all-feature / 332 headless tests**, formatting,
strict Clippy and release build; the standalone timing audit is ignored in normal CI.
Debug executable and native audit rebuilt. No original user project file rewritten.

## Configurable full-height cabinet — 2026-12-01

TICKET-055 implements the confirmed separate-box approach: one drawers-only floor
Base, ordinary door Upper boxes vertically above, and one independent kick plate.
The new Cabinets tile and focused editor set overall size/ceiling, drawer count and
shared visible-front height, individual bottom-numbered drawer heights and door-box
count. Box sizes & build views opens each physical box. Whole-unit move/duplicate/
delete, Session Undo/Redo and save/open use shared operations. Marked assemblies
have no countertop drawn between boxes. Grid editing is deferred.

`full_height.rs` owns the inverse front-height calculation and assembly operations.
Optional BuiltInGroup intent keeps old generic groups unchanged. Geometry-only
preparation resolves the locked lower height before ordinary group sizing; standard
hinge counts follow box height while explicit higher counts remain preserved.
Counts and actual dimensions remain in real Front/Cabinet records. Surviving IDs,
front settings and shelves remain stable; removing started boxes still produces
physical-work impacts. Architect review found and resolved one boundary issue:
managed door boxes now require exactly one Door/DoorPair front. No new stacking
fastener/joinery approval is invented; existing source/verification checks remain.

Six domain cases pass: a worked 3×8-inch drawer layout under a 108-inch ceiling
with 1 1/2-inch frame rails, half-inch overlays and a 4-inch kick plate yields a
27-inch drawer carcass (31 installed) and two 38 1/2-inch door boxes at 31 and
69 1/2 inches. Each box has its own side/bottom parts; only the lower has a plinth.
Tests also cover count/individual edits, new/removed/surviving IDs, ceiling/crown,
shelf/height-lock preservation, exact group movement, duplicate/delete/Undo, started
part review, one-to-eight door-box hinge resizing, minimum Shaker width, malformed
metadata, frozen v16 migration, project serialization and standalone one-box export.

Two actual-input regressions pass at 1000×700 and 1600×1000: create/configure/inspect/
save/reopen/delete/Undo; and oversized/invalid typed measurements with in-dialog
feedback, no partial changes and a successful retry. Four six-inch fronts produce
31 1/2 installed inches; changing one to ten produces 35 1/2, with upper boxes
sharing the remaining space. Count controls use simple minus/count/plus steppers;
a native trial exposed typing into DragValue not reliably committing, so that
interaction was replaced and rerun.

Final native `full-height` passes at both sizes: 7 captures / 13 attempted inputs
(12 click/edit receipts plus an accepted drag), with measured count/height/plinth
assertions, duplicate/delete/Undo and disk save/reopen. Actual small/wide controls,
individual front edits, whole-unit highlights and elevation inspected. A stray group
caption over the ceiling was removed. Evidence: `output/ui/full-height-complete/`.
No independent user trial or physical construction is claimed.

Full `make verify` passes: 537 all-feature / 328 headless tests, formatting, strict
Clippy and release build. Debug app and native audit example rebuilt.

## Mirrors — 2026-12-01

TICKET-054 extends the existing typed Misc element lifecycle with rectangular
mirrors. Both Add opening → Misc elements and empty-space → Other layouts offer
Mirror; exact size, offset, floor height, horizontal drag, Duplicate/Delete and
Undo/Redo use the same checked operations. Shared native/print vector artwork shows
a pale reflective rectangle without inventing frame/glass/mount fabrication or
purchases. Project v16 adds only the kind and version/title to frozen v15's schema;
old geometry and IDs migrate unchanged. Cabinet v9 remains unchanged. Architect
consultation found no blocker in the existing Misc extension.

The two new domain cases verify editable 24×36×1-inch / 40-inch-bottom defaults;
placement above a 72-inch vanity; exact move from offset 6 to 18; unchanged parts
and hardware; mirror/vanity/ceiling rejection; identity/type after rename/reopen;
and unchanged v15 migration with old-version rejection of mirror. The existing
Misc geometry/art/Undo/save tests now cover Mirror too. The repeated input test
adds, edits, duplicates, saves/reopens and deletes Mirror at both sizes; an additional
actual-input case enters through empty upper space, sets bottom to 42, drags and
uses Undo/Redo. These three focused test commands passed.

Native `mirrors` passes at 1000×700 and 1600×1000: 7 captures, 14 attempted inputs
(13 click/edit receipts and one drag) each, with accepted geometry assertions.
The actual drag moves the first mirror exactly from 6 to 18 inches; Undo restores
6. Duplication and editing place a second at 42 inches (centers 18/54 above the two
sinks), then Delete/Undo, Preview and disk save/reopen preserve the pair. Inspected
the small-window selected editor and large-window two-mirror Preview. Both remain
readable with fixed Duplicate/Delete controls. Evidence: `output/ui/mirrors/`.
Rectangular planning only; no mirror product/mounting specification or independent
user/physical installation trial is claimed.

Full `make verify` passes: 529 all-feature / 322 headless tests, formatting, strict
Clippy and release build. Local debug app rebuilt.

## Double-vanity insertion — 2026-12-01

TICKET-053 reproduces the user's reported Proposed changes window. This was a
forced review (`proposal(..., true)`) on the More layouts shortcut, not a crash.
A second-room reproduction showed 1→4 cabinets, 48→160 parts and 18 issues,
including every provisional sink, installation and pricing check. No old cabinet
was being removed. The helper also switched to the all-sides Cabinet workspace.

The shortcut now submits its entire checked batch through the normal end-of-frame
Session path, stays in elevation and closes Add after success. It does not suppress
real physical-progress impacts or remove construction-readiness checks. Fit errors
stay above Add/Cancel in the same modal; a failed/retried batch adds nothing. Stale
insertion revisions reject and require reopening. No schema or construction change.

Three actual-input regressions run at both supported sizes: successful three-cabinet
insertion on a second room, unchanged other room and recorded cut-part progress,
no forced review, one-step Undo/Redo and serialization; repeated insufficient-space
failure, visible feedback, cancel/resize/retry and repeated success; stale dialog
rejection followed by successful reopening. Existing seven placement-sizing cases
also pass. A normal preset currently consists of three 36-inch cabinets (108 inches
plus any fitting allowance); this change does not silently resize that recipe.

Native `vanity-add` passes at 1000×700 and 1600×1000 with 6 captures and 12 received
click/input receipts each. The walkthrough tries twice on a 60-inch wall, resizes
to 120 inches, adds exactly three cabinets at offsets 0/36/72, uses Undo/Redo and
saves/reopens. Explicit assertions check no review/Add dialog remains after success.
Actual small-window inline feedback and large-window accepted elevation inspected.
Evidence: `output/ui/vanity-add/results.json`, screenshots and native logs. The
regression failed against the original code before the production fix.

Full `make verify` passes: 526 all-feature / 320 headless tests, formatting, strict
Clippy and release build. Local debug executable rebuilt.

## Sink fronts, room dimensions and Misc elements — 2026-12-01

TICKET-052 adds a six-inch **visible** false front to new sink presets, starts new
walls at their owning room width (ceiling still inherited), and adds explicit room
width/depth shortcuts to Wall settings. Existing walls, island defaults, custom
sink fronts and automatic saved fronts are not resized on load. An older sink has
a direct Use standard 6-inch front action, tested from eight to six inches with Undo restoring eight.

Add opening → Misc elements offers TV, Fireplace and Custom element. Empty-space
insertion → Other layouts has the same entry points. Each uses the existing checked
opening dialog and exact width/height/depth/offset/bottom fields, selection, horizontal
movement and Duplicate/Delete/Undo/save/open behavior. Misc types persist separately
from custom appliances and produce no automatic parts or hardware, appliance-readiness
warnings, countertop bridge or linked refrigerator upper. Shared native/print vector
art remains an envelope illustration; fireplace heat/vent/combustible clearances are
not inferred. Manual reservations remain subject to existing placement checks.

Four domain cases verify a six-inch front with a five-inch clear opening under the
legacy half-inch-overlay recipe; unchanged existing eight-inch/automatic v14 fronts;
v14 rejection of new kinds and lossless migration; exact 47 1/2-inch element geometry;
TV above a base, floor fireplace, rejected overlaps/ceiling overflow, no extra parts,
hardware or counters, and Session Undo/Redo/serialization. Four actual-input cases
at both supported sizes cover menus, add/edit/duplicate/delete/re-add, disk save/open,
room-specific dimensions, independent walls/islands, insertion and explicit old-sink
conversion. Focused architect review found no architecture/compatibility blocker.

Developer-operated native `misc-elements` walkthrough passes at 1000×700 and
1600×1000: 13 captures and 28 received input/click receipts each, with accepted
sink/element/wall dimension assertions. Inspected the modal, existing sink action,
accepted TV/fireplace elevation, Preview and room-depth screen. Controls fit;
long inspector contents scroll above fixed actions. Evidence:
`output/ui/misc-elements-final/results.json` and its per-size screenshots/logs.
No independent user trial or physical fireplace installation is claimed.

Full `make verify` passed: 523 all-feature / 320 headless tests, formatting, strict
all-target/all-feature Clippy and release build. Local debug app rebuilt.

## Exploratory first-time-user testing — 2026-11-27

See [the beginner usability audit](NOVICE_USABILITY_QA.md) for the actual native
walkthrough, six prioritized findings, reproduction steps, evidence and limits.
This pass found issues not exposed by the established expert workflows; it does
not mark the application as validated for inexperienced users. TICKET-037 now
records their fixes and the repeated native walkthrough, including the additional
part-inspection return defect. Final checks: 384 all-feature and 257 headless tests,
strict lint, formatting, optimized build and native release smoke passed.

The developer harness now supports screenshot-driven coordinate input:

```sh
cargo build --all-features --example layout_visual_audit
xvfb-run -a -s '-screen 0 1000x700x24' env -u WAYLAND_DISPLAY \
  XDG_STATE_HOME=/tmp/sawdraft-explore-state LIBGL_ALWAYS_SOFTWARE=1 \
  target/debug/examples/layout_visual_audit 1000 700 output/ui/explore explore
```

Use a fresh output directory and isolated state directory for each run. The first
capture is `explore-000.png`, from an empty project. An optional project path after
`explore` instead loads that design as scratch; it does not become the active saved
file. Repeat at 1600×1000 when investigating size-dependent behavior.

Write one JSON command to `<output>/action.json`, with a strictly increasing `id`,
then wait for `explore-NNN.png` and its matching project snapshot before deciding
the next action. Coordinates are native logical window points. Examples:

```json
{"id":1,"click":[409,33]}
{"id":2,"text":"10 ft","replace":true,"enter":true}
{"id":3,"scroll":-300,"at":[910,580]}
{"id":4,"down":[210,346]}
{"id":5,"move":[281,346]}
{"id":6,"up":[281,346]}
{"id":7,"key":"Z","ctrl":true}
{"id":8,"quit":true}
```

Each line is a separate command, not one combined JSON document. Supported key
names are Escape, Enter, Delete, Backspace, Z and S. Existing scripted audit modes
remain available. This mode bypasses widget lookup/automatic scrolling, while
delivering pointer and keyboard events through the actual application UI.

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


## Interactive-control audit · 2026-11-28 (TICKET-038)

[The control audit](CONTROL_AUDIT.md) records intent, screen/location and necessity
for every inventoried rendering family, with a reproducible **667-call-site**
[CSV inventory](CONTROL_INVENTORY.csv). This is a source inventory, not 667 unique
runtime widgets or a manual-click count. Conditional cases, implicit egui chrome
and OS controls have explicitly different evidence levels.

Concrete fixes include one appliance editor, direct reserved-space insertion,
category-specific opening/appliance choices, individual-upper manual/automatic
height, applicable hardware/locks, no misleading Customize/Reset/current-check
buttons, removable incomplete plumbing reservations, removable opening checks,
working drawer-part/issue destinations, protected countertop/position dialogs,
local text undo and correct disabled design history, named bookcase/base/source
behavior, supported new hardware selling units/project currency, a working shared
Materials route, honest packet export labels, and no duplicate empty-room buttons.
Native inspection additionally caught a project menu left over its new Advanced
tools destination; an input regression now verifies it closes. Invalid JSON errors
are shown in the editing dialog rather than only on the background status line.

Actual native walkthroughs inspected **21 main-journey states and 15 advanced
states per size**, at **1000×700 and 1600×1000** (72 distinct saved screen states).
Screenshots and accepted-project JSON are under `output/ui/control-audit/<size>/`.
The final JSON-dialog correction was recaptured at both sizes. The primary loop
includes room settings, all insertion categories, dimensions/drawer/construction
editors, Materials/Hardware/Construction tabs, Plans, cut sizes/maps, Shopping,
price entry and grouped review. Advanced states include appliance evidence,
manual/automatic uppers, plumbing remove, clearances, bookcase source/split,
product specifications, Saw & stock/addition, source/invalid import, recorded work
and supply, and countertop appearance. A fixture load now resets egui popup and
disclosure memory so independent fixtures cannot accidentally inherit open menus.

Final `make verify` passed formatting, strict all-target/all-feature Clippy,
**398 all-feature tests**, **257 headless tests**, and the optimized release build.
The control-focused actual-input suite has **45 tests**, including 14 added in
this pass. Final optimized native launch/elevation capture passed:
`output/ui/control-audit/release-elevation.png`. `verify.log` holds the command
output. The inventory generator compiles and reproduces the checked-in CSV exactly.

Remaining deliberate follow-ups are guarded catalog deletion, advanced-catalog
list density and narrow-window name abbreviation. Existing source JSON remains an
advanced route rather than a new beginner feature. OS file/folder chooser clicks,
all implicit window-chrome combinations, Windows behavior, every possible project
combination and physical construction were not tested by this audit. PDF output
composition was not changed.


## Catalog cleanup and narrow names · 2026-11-28 (TICKET-039)

Completed the three actionable follow-ups from the control audit. Hardware and
stock catalogs now have compact expandable entries, case-insensitive multi-word
search, result counts and Clear search. Full names remain available on hover.
Renaming an entry keeps it visible through the edit, and new entries scroll until
the name field is visible. Opening products collapses hardware defaults; opening
stock collapses saw settings, leaving each section available to reopen. Focused
shelf-product inspection still opens its drilling inputs directly. Narrow area
selectors prioritize the actual name, and a canvas narrower than 850 logical
pixels puts the elevation title on its own line above controls.

Removal uses new shared Session previews in `src/application/catalog.rs`; the GUI
queues a request until current edits have been accepted. It refuses live hardware
references/uses (including unverified demand), historical product records, owned
stock/offcuts, matching recorded stock shapes, current cutting maps and selected
purchase offers. It reuses `project_work::stock_basis`. Successful removal requires
Apply in the normal review and is undoable; refusal reveals its explanation.
Progress, build history, supply records and handoff snapshots remain unchanged.
An existing handoff becomes stale through its normal source fingerprint rather
than being removed. Architect review found no blocker in these boundaries.

Eight application-operation regressions independently cover successful removal,
reference families, history, owned/recorded stock, mapped sheets/boards, a separate
procurement-selected offer, undo/redo, stale previews, reload and unchanged physical
facts. Five added actual-input cases cover search/rename/clear, removal/cancel/undo,
visible refusal feedback, new-stock field reveal and accepted edits, invalid-input
protection, and long-name navigation. The existing heading test now checks
nonintersection and usable title width rather than requiring one horizontal row.
The control-focused input suite has **50 tests**.

Inspected **10 native states at each of 1000×700 and 1600×1000**: long names,
compact/filtered products, removal review/apply/undo, protected product, filtered
stock, stock review and newly revealed stock. Screenshots and accepted JSON are
under `output/ui/catalog-cleanup/<size>/`. Native inspection caught and corrected
search-row expansion, list visibility beneath settings, and hidden new-entry/
refusal feedback; final captures show the corrected layout. The generated control
inventory now contains **679 call sites**, not a unique-widget/manual-click count.

Final `make verify` passed formatting, strict all-target/all-feature Clippy,
**411 all-feature tests**, **265 headless tests**, and optimized release build.
Final optimized native launch and long-name elevation capture also passed:
`output/ui/catalog-cleanup/release-elevation.png`. The complete verification log
is `output/ui/catalog-cleanup/verify.log`. The regenerated inventory is reproducible
and its generator passes Python compilation. No saved-format, cabinet-construction
or PDF-composition changes. Windows and native OS picker interaction remain manual
platform checks; these captures are Linux software QA, not physical build tests.


## Whole-cabinet multi-selection · 2026-11-28 (TICKET-040)

Single-cabinet Duplicate remains beside Delete. Design now supports Ctrl+click
(⌘+click input on Mac) to toggle whole cabinets in the active wall/island face.
All selected cabinets receive green outlines; a compact inspector shows their
names/sizes and fixed Duplicate selected, Delete selected and Clear selection
buttons. Ordinary click restores single editing; selection-only clicks change no
project data. Preview hides the controls/outlines while retaining selection.
Changing destination/area/face and removing stale objects clears transient IDs.
Group dragging is deliberately not offered; select one normally before moving it.

`application/selection.rs` owns accepted batch previews. Exact-size copies use
existing gap/fit/place operations in deterministic source order; every copy must
fit or the whole action is refused. Each successful batch is one Undo step.
Linked/grouped assemblies are rejected in full rather than silently detached;
the existing single-bookcase copy route remains. New cabinet/section/front/shelf/
sink identities are independent, copied site approvals are cleared, and original
supply/work/handoff facts are retained. Deleting started work uses the existing
review and preserves those records. Queueing actions after accepted field edits
keeps pending input/reviews from being bypassed.

Architect review caught an absent-base/legacy shared-base edge case. The shared
layout base-copy helper now resolves a materialized source snapshot. An explicit
no-base source uses a fresh disabled singleton record on its copy, preventing
new-cabinet preparation or later defaults from adding an unintended kick plate.
Custom/disabled and legacy base settings retain their meaning. The architect
confirmed this existing-format representation and found no further blocker.

Nine new Session-operation tests cover successful atomic copies, insufficient
space for a later copy, exact sizes/IDs/names, custom/disabled/absent/shared bases,
sink approval reset, saved reload, stale preview rejection, dependent-group/context
refusal, batch deletion/history and undo/redo. Eight new actual-input tests cover
modifier toggling (including simulated Command), ordinary click, Duplicate/Delete/
Clear, one-step undo, no-space feedback, protected text input and Preview, prevented
partial dragging, destination/face changes and started-work review/cancellation.
The control-focused input suite now has **58 tests**. The source inventory is
regenerated at **683 call sites**, not a unique-widget/manual-click count.

Inspected **eight native screen states at each of 1000×700 and 1600×1000**: single,
two selected, copies selected, undo, deletion, clearing, no room and ordinary
selection restored. Actual modifier pointer events drive the native harness;
project snapshots assert expected counts. Final captures are under
`output/ui/multi-selection/<size>/`, with source JSON and logs. Native inspection
led to a shorter count heading, named selection buttons, visible batch failure
feedback and consistent green duplication styling.

Final `make verify` passed formatting, strict all-target/all-feature Clippy,
**428 all-feature tests**, **274 headless tests**, and optimized release build.
The optimized executable also loaded the actual four-cabinet result and rendered
its elevation: `output/ui/multi-selection/release-elevation.png`. Full check output
is `output/ui/multi-selection/verify.log`. The inventory generator compiles and
reproduces its checked-in CSV. This is Linux native/input and operation testing;
it does not establish Windows/macOS OS integration or physical construction.
No saved schema, construction recipe, report composition or catalog selection
workflow was changed.


## Appliance copying, contextual choices and crown investigation · 30 November 2026

Appliance Duplicate/Delete are visible at the bottom of the ordinary Design
inspector. The new checked Session copy operation retains exact dimensions and
mount height, moves relative reserves, fits the full footprint (including negative-x
zones and enclosure panels), renews identities and resets installation approval.
The original refrigerator's upper stays linked to its original opening. Preview,
validation, accepted-input safeguards and Undo use the established application path.
Focused architecture review found no concrete blocker.

The inline chooser exposes all contextual appliance choices directly. Cooktop,
wall oven and custom appliance join lower choices; hood/vent, microwave and custom
appliance appear in the upper list. More appliances is removed. Explicit mounting
height and the checked actual-height placement path support elevated items.

Four new Session tests cover footprint/identity/verification/undo, no-room refusal,
original fridge links and hood height. Three new input tests at both documented
sizes cover visible appliance copying/undo, chooser membership/hood insertion and
adjacent upper crown plus local rejection feedback. Three new crown input tests
cover right-to-left ordinary uppers, both orders with current construction, and
multiple adjacent two-piece glass-top stacks selected through lower and upper boxes
with legacy/current profiles and different widths.

Native walkthroughs captured nine appliance/ordinary crown states plus four
stacked-upper states at each size. Inspected action/footer placement, both chooser
bands, draft/accepted hood, ordinary crowns and multi-stack crown results. Evidence:
`output/ui/appliance-crown-fixes/{appliances,stacks}/{1000,1600}/`, with accepted
project JSON next to PNGs. These include successful right-to-left crown application
to three neighboring two-piece stacks, selecting both the lower and square top.

**Unconfirmed reported case:** the user identified two-piece uppers, but the original
failure has not reproduced in these fresh projects. Crown rejects an over-ceiling
locked box and overlapping trim rather than silently modifying measured geometry;
that reason now appears in the inspector. No crown sizing/collision rule was weakened.
The affected saved project is needed to reproduce the remaining report confidently.

Final `make verify` passed formatting, strict Clippy, **438 all-feature tests**,
**278 headless tests**, and the optimized build. The release executable opened the
actual three-stack result and captured `release-elevation.png`. Full output is
`output/ui/appliance-crown-fixes/verify.log`. Linux software/input verification
does not establish Windows integration or physical-build verification.


## Replace cabinet layout · 30 November 2026

The existing single-section base/tall front selector is now explicitly labeled
Replace cabinet layout, with its current recipe and a statement that width, height,
depth and position are kept. The five existing recipes and Session acceptance,
work-review and Undo paths are unchanged. The popup height now accommodates all
five choices rather than partly clipping the last option at the default height.
This is local discoverability work; no domain/schema or construction rule changed.

Expanded the 25 recipe-transition operation examples to use a 29½-inch wide,
35-inch high, 24¼-inch deep cabinet at 6¾ inches from the wall start. Aside from
intentional new fronts/generated names, the complete cabinet data stays identical;
save/reload and Undo remain covered. Two added actual-input tests cover switching
both two drawers and drawer-over-one-door to three drawers with custom name and
measurements at both sizes, three slide sets in derived hardware, Undo, and review/
cancel when an old drawer part is already cut.

Native before/menu/after/Undo states use those same nonstandard measurements at
1000×700 and 1600×1000. Screens and accepted-project snapshots are under
`output/ui/cabinet-replacement/<size>/`. Native inspection checked visible wording,
all menu options, the changed drawer fronts, unchanged outer geometry and Undo.
Final `make verify` passed **440 all-feature tests**, **278 headless tests**,
formatting, strict Clippy and optimized build. Full output is
`output/ui/cabinet-replacement/verify.log`. These are Linux software/input checks;
no physical build or Windows test is implied.


## Windows stay on their wall · 30 November 2026

Reproduced the reported bug with actual input before implementation: add a window
on A, click + Wall, and the new wall displays the same obstacle. The model stored
only room coordinates; coincident default wall origins made one opening appear
editable on both. New openings now store their owner wall/face, and the shared raw
projection enforces that owner for drawing, selection and editing. Wrong-owner
operations reject before changing coordinates. Native inspection then found an invisible reserve on the blank new wall. Architecture
follow-up approved scoping assigned zero-depth/zero-clearance wall planes to their
owning face through one shared reservation gate. Measured volumes and explicit
clearances retain spatial intersections and draw a named noneditable Room clearance
reserve on neighboring elevations. Fabrication and operating-clearance checks use
the same rule as layout, reorder and crown checks.

Old files load without guessed ownership or altered geometry/source basis. Before
GUI wall creation, only uniquely attributable unowned openings in the selected room
are pinned to an existing face. Ambiguous ones remain shared until the user selects
Keep on this wall only. Source IDs, depth and clearance survive assignment. New-wall
Undo also now restores an existing active elevation rather than leaving a removed
run selected. Scoped output omits openings owned by omitted walls and clears affected
adjacent-object verification, preventing foreign openings in printed elevations.

Two added input regressions exercise windows/doors/pass-throughs at both sizes,
new-wall blankness, original-object retention, Undo, old-file attribution, ambiguous
manual assignment, new independent window creation and deletion without touching
the original. Six new operation tests cover exact ownership/moves/undo/redo,
v11/v12 validation and source basis, unique/ambiguous attribution and other-room
preservation, invalid same-room/face/kind references, and scoped elevation/reference
validity while measured-volume conflicts remain intact. Additional worked examples
verify that all four rotated plane orientations leave a co-located neighboring
wall's entire upper gap usable, accept a cabinet there, preserve explicit-clearance
reserves, and isolate island rear-plane ownership from the front face. Existing
quarter-turn and opposing-face transform tests remain applicable. The v11 schema is frozen;
project v12 adds optional ownership, cabinet v8 remains unchanged.

The native walkthrough captured eleven states at each of 1000×700 and 1600×1000:
original window, new empty wall, new wall's own window, its deletion, original-wall
return, original edit, Undo, shared older window, explicit assignment, the other
wall after assignment, and a labeled measured room reserve. Inspected the relevant
original/new/assigned/reserve screens at both sizes, including preserved 36×30-inch
original measurements and usable full-width space on the new wall. Evidence is
`output/ui/wall-opening-ownership/<size>/` with accepted-project JSON next to PNGs;
`before-fix-regression.log` records the reproduced failure. The developer native
harness was corrected to target floating opening-dialog fields/navigation popups
without scrolling the inspector behind them; app interaction regressions use
independent real egui input.

Final `make verify` passed **448 all-feature tests**, **284 headless tests**,
formatting, strict all-feature/all-target Clippy and optimized build. The release
executable reopened the actual saved two-wall/two-window result and displayed only
the original wall's own window (`release-elevation.png`). `verify.log` contains full
check output. Final architecture inspection found no concrete blocker. These are
Linux software/input and shared print-scene checks, not Windows/physical-build
verification or a manually inspected PDF packet.


## Aligned upper heights, refrigerator gap and second-wall insertion · 30 November 2026

The user confirmed matching top-box height takes precedence over square door aspect.
Added a shared local → room → project height resolver and explicit scope application
for managed wood/glass tops. Generic split stacks remain untouched; scope application
clears narrower exceptions and supplies future managed additions. Lower remainders,
width/depth/position locks, crown, 8/9-foot ceilings and actual materials/parts remain
owned by existing preparation/derivation. Generic upper resizing now skips managed
tops after their authoritative synchronization. A final architecture inspection
found no blocker, including the retained legacy flag's conditional square fallback.

Refrigerator uppers expose the existing box height and fit mode, plus nonnegative
extra gap above the clear opening. A worked case uses 72-inch body + 2-inch required
clearance = 74-inch opening, another 2-inch gap = 76-inch mount, then 108 − 1 top
allowance − 4 crown − 76 mount = 27-inch box. This explicitly verifies no doubled
manufacturer clearance; manual height, negative/oversized refusal and restoration
of automatic sizing are covered.

Reproduced the reported failure BEFORE fixing it through actual input: first wall
has a cabinet at 90 inches; second default-position wall receives a 30-inch cabinet,
two 30-inch ranges and a final 30-inch cabinet. The dialog closed and lost the new
cabinet after whole-project collision rejection against the first wall's placeholder
origin. New GUI walls/islands now begin as independent elevations. A shared placement
relationship preserves same-run fit/opposing faces and real positioned-room checks,
while independent elevations use local bounds and their own openings/reserves. Older
files keep their positioned meaning until explicitly changed. Scoped height edits
and physical-work reviews retain ordinary Session acceptance/Undo.

Insertion now validates the complete cabinet/bookcase/appliance candidate before
changing selection/closing. Rejections retain the entered form, with visible feedback
above the footer. Older-wall overlap can be corrected in place by Use this wall as a
separate elevation; rebase observes successful Session acceptance/review and retains
width/offset. The actual-input test asserts visible feedback, unchanged accepted
source before correction, retained 30-inch entry and successful subsequent Add.
Native inspection prompted moving feedback outside the scroll area and compacting
the height-scope buttons, keeping door/glass controls reachable.

Five new upper operation tests cover scopes/inheritance/future additions, differing
wood/glass widths, width edits, crown/exact lower dimensions, 8/9-foot ceilings,
repeat preparation, generic split protection, locks/atomic failure, old/new formats,
source basis, portable dimensions, Undo and refrigerator equations. Three placement
operation tests cover independent/mixed/positioned pairs, preserved genuine collision
rejection, local bounds/crown and owned/unassigned measured reserves. Five added input
tests cover the exact sequence, visible retained failure and inline correction, scope
controls/reset, manual/automatic fridge sizing, and canceling a height edit to a cut
box. Existing glass-toggle checks were corrected to scroll the inspector to the actual
control after the added panel changed its position. A shared measured fixture supplies
operation, input and native checks.

Final native walkthrough captured 15 states at each supported size (1000×700 and
1600×1000), covering local/room/project heights, retained height after width edits,
an 8-foot room, fridge extra gap/manual/automatic modes, the exact second-wall
sequence, and retained error/inline correction in older positioned files. Inspected
native screenshots confirmed matching top heights, accessible scope controls, visible
failure feedback and the retained final cabinet. The optimized release also reopened
the saved width-edited project and rendered its accepted elevation successfully.

Evidence: `output/ui/upper-settings/{1000,1600}/`, native logs, the before-fix
second-wall reproduction, `release-elevation.png` and `verify.log`. Final `make verify`
passed 461 all-feature tests, 292 headless tests, formatting, strict all-feature
Clippy and optimized release build. A preexisting unused reexport warning remains
in the headless configuration; the strict all-feature check passes. These fixtures
verify the reported workflows; they do not claim an inspection of the user's actual
saved project or physical construction.


## Attached-house regression: wall placement and fridge elevation (2026-11-30)

Used an in-memory copy of the user's supplied v12 project, leaving the original
untouched. South Wall and West Wall both save origin (0,12) and rotation 0, with no
placement-intent field. Loading preserves their original positioned meaning. The
West lower band has a 36-inch cabinet at 0, two 30-inch ranges at36/66 and empty space
from 96 to 167½. A36-inch insertion there overlaps the South sink case in shared
room coordinates. The new conditional toolbar notice explains the shared position
and offers one explicit active-wall correction. Error feedback names West as the
target and both colliding walls, rather than appearing to change selection.

The actual refrigerator opening is 72 inches high; its linked upper was 36 high at 72.
The before-fix input test deliberately failed: editing height 30/mount 78 left the
accepted mount at 72. The fixed mount editor writes the link's extra-gap input while
leaving the derived mount for geometry preparation, preserving position-lock
checks. Both height 30 then mount 78 and automatic fit with gap 6 now produce a30-inch
box at 78, with its top at 108. Negative/beyond-ceiling requests reject atomically.

The same native walkthrough exposed another obstruction: after selecting an upper,
switching the Add dialog to Bases could reject because the upper gap started at 0,
where a base already stood. Band switches now use the sole available gap when none
contains the original anchor. Multiple-gap ambiguity and full-band refusal remain.
No measured run positions are inferred or automatically changed.

Four new actual-input tests use a reduced nonpersonal fixture matching the relevant
v12 dimensions. They cover manual and automatic gap equivalence, save/reopen, Undo,
negative/oversized/position-locked rejection, named retained Add failure, explicit
West-only correction with unchanged South/coordinates, the upper-to-base band
switch, and a pre-Add correction hidden in Preview. The 74-test usability suite
passed. Focused architecture consultation and follow-up found no remaining blocker;
linked upper generic height-lock and island-face inputs are removed because those
values already follow dedicated controls/the opening.

Final native walkthrough captured eight states at each supported size (1000×700
and 1600×1000) using the actual supplied file: original South, manual fridge move,
West before insertion, named retained rejection, explicit separate elevation,
successful 36-inch test addition, Undo of that test addition, and final automatic
6-inch fridge gap. Inspected the error/footer, notice, accepted West cabinet and
South fridge at both sizes. Saved captures verify height 30/mount 78/gap 6; the final
project retains all 11 original cabinet identities, all original coordinates and
all other dimensions. The only design changes in the corrected copy are West's
explicit independent mode and the fridge gap/height/mount; version/revision also
advance. The temporary test cabinet was undone before producing the copy.

Evidence is in ignored `output/ui/house-wall-recovery/{1000,1600}/`, native logs,
the failing before-fix fridge test, `verify.log` and `tooling-lint.log`. Final
`make verify` passed 465 all-feature and 292 headless tests, format, strict Clippy
and optimized release build. The final developer-tool Undo change also passed
format and strict all-target Clippy. The corrected project passed release CLI
validation (no design errors); construction/manufacturer verification warnings
remain the user's original unresolved information. A corrected copy is delivered
separately from the untouched original. The optimized native release reopened it
and rendered its accepted elevation (`release-reopened.png`).


## Independent elevations replace room positioning (2026-11-30)

TICKET-046 deliberately supersedes the positioning-mode compatibility and repair
controls from TICKET-044/045, following the user's explicit acceptance of a breaking
change. Removed the flag from the runtime model/current schema, both repair actions,
mode checkboxes, advanced room-position controls, position dialog and insertion
rebase lifecycle. Project v14 validates frozen v13/older documents first, consumes
old flags and saves without them. Coordinates remain unchanged for saved opening
transforms. Cabinet v9's portable behavior stays unchanged.

Validation now uses local measured wall/island ends and ceilings. Cabinets, trim,
appliances and operating reserves on other elevations do not collide. Same-wall
bounds/overlaps, assigned site records and physical interactions between the two
faces of one island remain. A worked island case has a rear-face front operating
reserve intersected by a front-face appliance's measured service zone; it still
reports the conflict. The former room-coordinate collision tests now assert wall
independence while retaining their local physical-bound checks.

Legacy ownership uses a pure geometry projection below ownership resolution, so
unique candidates are deterministic and ambiguous records never leak onto several
walls. Unresolved records are preserved, carry a provisional issue and appear in
Room settings for explicit assignment. Focused architecture review caught missing
assignment for non-opening site records; v14 now accepts wall/face ownership for all
site kinds, and one shared assignment operation preserves every measured coordinate,
size and clearance. Added operation/input regressions cover ambiguous plumbing,
assignment and Undo. Room settings retains the selected wall, preventing assignment
from accidentally switching to the room's first wall. New wall creation pins all
uniquely attributable site records first. Follow-up architecture review found no
remaining concrete blocker.

Operation tests verify v12 absent and v13 true/false inputs become independent, v14
omits/rejects the retired flag, old coordinates persist, save/reopen, local bounds,
owned volumes, unresolved/unique attribution, and exact physical-progress/history/
handoff evidence. Input checks add directly on West after selecting a fridge upper
on South, preserve South and both coordinates, retain rejected oversized additions,
and confirm removed controls in ordinary/Preview/settings screens. Existing fridge
height/gap regressions remain intact.

Native walkthrough uses the captured original supplied 11-cabinet house (the user's
live source changed to 30 cabinets while testing, so no test action writes to it).
At both 1000×700 and 1600×1000, seven states cover original South, fridge move,
West before/ready insertion, direct accepted 36-inch addition, Undo and final fridge
gap. Thirteen additional states per size exercise owned and older ambiguous windows,
window geometry/Undo, generic plumbing assignment and clearance isolation. Inspected
the actual Add footer with no error/repair step, accepted West cabinet, selected
site records and their measured assignment controls. Final `make verify` passed 469 all-feature and 295 headless tests, formatting,
strict all-target Clippy and optimized release build. The latest saved project
snapshot also passed release CLI validation with zero design errors and reopened
in the optimized native app. Its existing construction/product verification issues
remain explicit; this change does not certify the build. Evidence is in ignored
`output/ui/independent-elevations/{1000,1600}/`, native logs, `verify.log`,
`current-project-validation.json` and `release-current-project.png`. No test action
modified the live house file.


## Repeated room creation (2026-11-30)

Reproduced TICKET-047 with actual input: after creating/renaming a second room and
adding its wall, the next New room click closed the menu without creating a third.
A native fixture starting with two rooms could create the third, then clipped the
New room button on the next opening. Saved JSON counts confirmed the apparent
creation screenshot still contained only three rooms. There is no two-room model
limit. The selector reused cached popup bounds from a shorter list; increasing its
maximum height alone did not repair that retained size.

The Room selector now keys its popup size/scroll state to room count, puts choices
in a bounded inner scroll list and keeps New room in a visible footer. It explicitly
closes after choosing/creating. Undoing room creation returns navigation to a room
that still exists. This remains a local GUI fix with no schema/calculation change
or extra top-level control.

The added actual-input regression creates ten rooms at each supported size, renames
each and adds its own wall, preserves the original room, scrolls to/selects the last
room, verifies footer placement, undoes the last room/wall/name, creates again and
saves/reopens the whole project. Native walkthroughs create rooms three through
eleven at 1000×700 and 1600×1000, with nine captures per size. Assertions check
accepted counts and selection, rather than relying only on screenshots. Inspected
the fourth-room menu and the ten-room scrolled menu: the footer remains readable
and clickable beneath the choices. Before-fix and final evidence is in ignored
`output/ui/room-creation/`.

Final make verify passed 470 all-feature / 295 headless tests, formatting, strict
Clippy and optimized release build. The final native-audit assertion adjustment
also passed strict all-target Clippy. No test action edited the user's live project.


## 2026-12-15 — DIY simplification

See [DIY simplification QA](DIY_SIMPLIFICATION_QA.md) for TICKET-068's project/recent
navigation, shared settings, assembled previews, bounded cutting views and shopping
cleanup. Sixteen native walkthroughs at both window sizes passed; the report includes
97-cabinet house timings, preserved-file evidence and the final automated checks.

## Exclusive project ownership (issue #2, 2026-12-18)

Session operations now own native file locks; Open, startup, Save As and separate
copies use that boundary. The conflict dialog explains the last saved snapshot
and offers Cancel or a separate copy. All 14 locked acceptance tests, both startup
tests, project workflow/file-preservation tests and all 120 usability UI tests
passed on Linux. Equivalent legacy recovery setups close the original owner
before reopening and retain their behavioral assertions.

Native audit launch attempts at 1600×1000 and 1000×700 under Xvfb both failed
before rendering with `XNotSupported(XOpenDisplayFailed)`; no native screenshots
or visual approval are claimed. Windows native locking was not exercised.
Independent review belongs to the factory runner. Filesystem/platform limits and
the retained stable sidecar requirement are documented in CONTRIBUTING.md.


### Review corrections and completed native audit (2026-12-18)

Reserved ownership-sidecar destinations are rejected before acquiring ownership
or performing shared atomic writes, including file-link aliases. CLI demo creation
now uses Session. The four new `project_file_regressions` tests prove that refused
sidecar replacement preserves both existing owners and original bytes, another
process still cannot write, and CLI demo generation rejects an owned destination
but creates/replaces an unlocked file and releases its ownership normally.

The earlier display failures above are superseded by an actual Linux native
walkthrough at **1000×700** and **1600×1000**. Sandbox display connections failed;
reviewed execution outside the sandbox could reach X11. A private Xvfb display
with `-noreset` and an isolated DBus session using the installed GTK portal let the
real eframe/Glow application and native destination/overwrite dialogs render.
The default GNOME portal in the isolated session did not show a chooser; the audit
selected GTK in its private portal configuration without changing user settings.

At each app size, inspected eight screenshots in ignored
`output/ui/project-ownership/{1000,1600}/`:

1. `01-conflict.png`: already-open explanation, long wrapped physical path,
   last-saved-snapshot limitation, and readable Copy/Cancel controls.
2. `02-conflict-cancelled.png`: Cancel returns to the independent current project.
3. `03-copy-destination.png`: the real GTK destination chooser, default separate
   filename, destination directory, and Save/Cancel controls.
4. `04-picker-cancelled.png`: chooser Cancel leaves the current project and
   conflict explanation available.
5. `05-overwrite-confirmation.png`: an existing destination requires explicit
   replacement, with the filename and Cancel/Replace visible.
6. `06-overwrite-cancelled.png`: cancelling replacement returns to the chooser;
   independently checked that the destination still contained the demo fixture.
7. `07-separate-copy.png`: a new separately named copy opens successfully.
8. `08-overwrite-copy.png`: explicitly approved replacement opens successfully.

The app captures have exactly the requested dimensions; chooser captures include
the private 1800×1200 desktop because native dialogs size independently of the app.
No dialog labels or action buttons overlapped or clipped. The audit checked original
bytes and rejection of a second owner on every rendered app frame. Both successful
copies were byte-identical to the original saved snapshot, while the owning Session
held deliberately different unsaved edits. Assertions also checked the active
copy name/path and preservation of the cancelled overwrite destination.

Reproduce with `cargo build --locked --all-features --example
project_ownership_visual_audit`, create a fresh output folder, then run the example
with `<output-folder> 1000 700` or `<output-folder> 1600 1000` on a working native
display/desktop portal. The example documents `command.json` actions and emits
`state.json` with widget rectangles. Use Open/Copy and the actual file chooser;
its fixture filenames are Original, Current, Existing and a chosen Separate copy.
The example retains the original owner and tests saved-byte/ownership invariants
throughout. Evidence manifest and logs are retained alongside the screenshots.

Checks actually run for these corrections: focused seven integration suites
(45 passed; 3 subprocess helpers ignored as authored),
`cargo test --locked --all-features --no-fail-fast` (580 passed; 5 ignored),
`cargo test --locked --no-default-features` (350 passed; 3 ignored),
`cargo clippy --locked --all-targets --all-features -- -D warnings`,
`cargo build --locked --release`, formatting and diff checks. All passed.
Locked acceptance files and approved legacy lifecycle corrections were retained.
Windows native behavior remains unexercised; these Linux results do not establish
Windows locking/replacement behavior. A fresh independent review remains the
factory runner's next gate; no independent approval is claimed by the implementer.

### Auxiliary project-file ownership correction (2026-12-18)

Backup rotation and recovery replacement/removal now acquire the same native
physical-file ownership used by editable Sessions. All five backup slots are
acquired before any rotation; checkpoint validation occurs inside recovery
ownership. Contention preserves the deliberate file and backup history. A saved
project remains usable when recovery cleanup is blocked, with the existing
cleanup warning and checkpoint retained for later retry.

Added four application-seam regressions in `project_file_regressions`: every
backup slot is independently opened and blocks rotation; observed recovery cannot
be replaced or discarded while open; identical destination recovery survives
save cleanup while open; and backup/recovery symlink targets respect ownership.
The tests check exact saved bytes, active ownership using a real CLI process,
and successful history/checkpoint operations after the independent owner closes.
The eight regression tests and the focused locked ownership/copy/choices,
workflow and file-preservation suites passed. No locked tests were edited.

No UI controls/layout changed in this correction. The native audit evidence above
was retained; selected existing conflict, overwrite-confirmation and completed-copy
screens at both sizes were inspected again. No new native walkthrough or Windows
execution is claimed. Fresh independent review is the factory runner's next gate.

Final verification for this correction: `make verify` passed, including formatting,
strict all-target/all-feature Clippy, 584 all-feature tests (5 existing ignored),
354 headless tests (3 existing ignored), and the optimized release build.
`git diff --check` also passed. The verification log is
`/tmp/issue-2-final-verify.log`; these checks were run after the auxiliary fix.

### Export ownership and write-path audit correction (2026-12-18)

Both cabinet export routes now use `persistence::export_cabinet`, with temporary
physical destination ownership through atomic publication. The GUI's completed
destination handler is `DesignerApp::export_cabinet`; even its own active project
is refused. The write-path inventory in CONTRIBUTING.md also covers report
CSV/PDF outputs, purchases copying, scoped CSV read/modify/write, retired-report
removal and native PNG output. These routes now protect owned project and
reserved-sidecar destinations, including supported symlinks.

Five additional regressions in `project_file_regressions` exercise real CLI
exports, the shared GUI operation and completed GUI handler, exact document output,
own/other active files, supported file links, reserved names, failure/success lock
release and report overwrite/removal protection. Protected bytes and rejection of
another editor are checked after refused exports. Existing locked tests and the
approved legacy lifecycle adjustments are unchanged.

New actual native captures were rendered and inspected at **1000×700** and
**1600×1000** under a private Linux Xvfb display outside the sandbox:
`output/ui/project-ownership/export/{1000,1600}/01-locked-export.png`,
`02-own-project-export.png`, and `03-export-success.png`. The first two show a
fully readable refusal and instruction to choose another file; the third shows
successful reusable-cabinet export. The elevation and existing controls remain
visible without overlap. The owning Session and original bytes are checked on
each rendered frame; the script also checks the exporting project's saved bytes.
The manifest is `output/ui/project-ownership/export/evidence.json`.

This audit exercises completed destinations through the handler the GUI actually
calls, not a new native chooser walkthrough. The native destination chooser and
its cancellation/overwrite handling are unchanged; the earlier native Open/copy
chooser evidence above remains applicable. Initial sandbox display access failed;
an intermediate rerun detected stale fixture readiness and was discarded. The
final run waits for command acknowledgments before each screenshot.

Reproduce with `cargo build --locked --all-features --example
project_ownership_visual_audit`, then run the example with a fresh output directory,
`1000 700 export` or `1600 1000 export` on a working display. Send `export` commands
with `name` equal to `Original.cabinet.json`, `Current.cabinet.json`, and a new
`Reusable.cabinet.json`; then capture each result. `state.json` reports the last
acknowledged command. No Windows native execution or independent approval is
claimed; fresh independent review is the factory runner's next gate.

Final checks for the export correction: `make verify` passed (589 all-feature
 tests, 5 existing ignored; 358 headless tests, 3 existing ignored; strict Clippy,
formatting and optimized release build). Log: `/tmp/issue-2-export-verified.log`.
The seven focused ownership/copy/choices/startup/workflow/preservation/regression
suites passed 54 tests with 3 authored subprocess helpers ignored. A headless
verification run exposed an intermittent release failure after a concurrent fork;
the final owner now explicitly unlocks before close. The corrected headless
regression suite passed ten consecutive parallel runs (120 tests total), followed
by the passing full verification above. `git diff --check` also passed.

## Issue #12: No-document welcome and Open (2026-12-19)

Normal launch now presents SawDraft / Welcome and one green Open project action,
using the shared native fonts, paper and green tokens. There is no accepted
Session, editor toolbar, report worker or recovery discovery until an owned load
succeeds. Explicit demo, snapshot and direct-file entry points retain their
existing editor path. Editor replacement and close guards are unchanged.

Inspected actual Linux eframe welcome, native Open chooser, cancellation feedback
and the opened Kitchen editor at **1000×700** and **1600×1000**. Screenshots are
in `.factory-out/native/{1000,1600}-{welcome,open,cancel,editor}.png`; the chooser
is a separate GTK system window. Titles, instructions and the primary action
are readable without overlap at both application sizes. The final walkthrough
uses a private Xvfb display and DBus session, isolated app and chooser preferences,
real XTest pointer/keyboard input and an isolated generated Kitchen demo file.
Opening preserves its bytes. The script and log are
`.factory-out/native_welcome.py` and `.factory-out/native/walkthrough.log`.
The chooser's portal backend is forced onto the private X11 display rather than
inheriting the desktop's Wayland display. Final captures use settled location
input and confirmation and show the actual editor.

Checks run: all five locked `welcome_open` acceptance tests passed, including
independently specified Kitchen measurements, missing/syntax/schema errors,
repeated cancellation/retry, idle filesystem isolation and independent-process
ownership. Two additional `desktop_document_open` tests verify first-load failure
releases its lock and first-document copy preserves the source and destination
safeguards; both also pass without GUI features. On the final attempt,
`cargo test --locked --all-features --no-fail-fast` passed, including all 28
`ui_workflow` tests. The runner's earlier `ui_workflow` failure did not reproduce
in either the focused or full-suite run; no existing assertions were changed.
`cargo check --locked --no-default-features`, strict all-target/all-feature
Clippy, formatting and diff whitespace checks passed. The full headless suite,
release build, factory Python checks and independent review belong to the runner.


### PR #20 CI follow-up: deterministic manual-save fixture (2026-12-19)

GitHub's Verify run 50517237870 reproduced the earlier local failure in
`accepted_save_does_not_capture_a_rejected_dimension`. A successful retry had
not explained it. Reproduced the same missing-file assertion deterministically
by advancing the autosave clock to one second and holding its writer with a
channel. The old fixture assigned `session.path` directly after constructing a
Session for a different destination. Autosave acquired the new destination's
lock, then the manual Save reported that the file was already open; the test
tried to read it before the worker published it.

The fixture now binds its intended destination through `DesignerApp::new` and
holds the injected autosave clock at zero because this test specifically checks
the manual Save button. It retains the real pointer/edit flow and the original
36-inch saved-width assertion. Added assertions verify that 80 inches is visibly
rejected, the accepted width remains 36 inches, no file exists before clicking
Save, the entire saved project matches accepted state, and the Session is clean
after Save. The app is dropped before cleaning its isolated directory and lock
sidecar. Autosave with rejected drafts remains covered by the existing controlled
clock/worker test in `automatic_project_save_ui.rs`. Production code and the
factory's locked `welcome_open.rs` acceptance tests are unchanged.

Verification: the focused test passed; `ui_workflow` and
`automatic_project_save_ui` passed together five consecutive times (31 tests per
run). Full `make verify` passed: 675 reported all-feature passes, 415 reported
headless passes, formatting, strict Clippy and the release build. Python packaging
tests passed all four tests. Counts include subprocess-reported results. Evidence
is in `.factory-out/pr20-save-regression/{reproduction,focused,stress,verify,python}.log`.
This test-only correction changes no rendered UI; the original native welcome
screenshots remain applicable. No GitHub CI result for the follow-up commit is
claimed by these local results.

## Issue #16 — single Project menu (2026-12-19)

Removed the routine toolbar Save button and adjacent save-options menu; retained
Project → New project / Open / Save As / Project settings / Recent projects.
Existing document operations, unsaved-work prompts and autosave rescue remain.
The native menu, settings and failure controls retain the shared paper/green
appearance and fit at 1000×700 and 1600×1000. Compared the rendered controls with
the Design baseline and walnut Shaker reference; this ticket explicitly supersedes
the reference's standalone Save action.

Actual Linux eframe screenshots were captured under isolated Xvfb displays and
visually inspected at both sizes:

- `.factory-out/native/{1000,1600}/project-menu.png`
- `.factory-out/native/{1000,1600}/settings.png`
- `.factory-out/native/{1000,1600}/autosave-final/retry-failure.png`

Menu/settings captures use the existing `project_ownership_visual_audit` example,
with a demo editor and isolated files. Failure captures use the existing
`automatic_save_audit`; its log confirms `ACTIVATED autosave.retry`. The failure
audit was stopped after the retry screenshot, before completing its native copy
chooser. Copy cancellation/success, repeated Open/Save As and keyboard input were
verified through the locked actual-input tests with injected chooser dependencies,
not through a new native chooser walkthrough. Scripts are saved in
`.factory-out/native_menu.py` and `.factory-out/native_failure.py`.
On resumption, both audit examples were rebuilt and the screenshots were captured
again and visually inspected. The sandboxed Xvfb launch could not access the
display; native runs succeeded with approved execution outside the sandbox.
The failure script waits for PNG writing to finish before stopping the audit.
The existing file-details Folder caption is widely spaced; the menu actions and
settings/failure controls are readable and fit at both sizes.

Passed on resumption:

- `cargo test --locked --all-features --test project_menu_ui --test project_menu_choices -- --nocapture`: all three acceptance tests passed; the subprocess ownership worker is intentionally ignored by the harness.
- `cargo test --locked --all-features --test automatic_project_save_ui --test ui_workflow --test usability_cleanup_ui`: all 152 tests passed, including rejected-save, minimum-window, file-location, equal-identity-open and focused-measurement-save preservation checks.
- `cargo fmt --all -- --check`, `git diff --check` and `cargo clippy --locked --all-targets --all-features -- -D warnings` passed.
- `cargo build --locked --example project_ownership_visual_audit --example automatic_save_audit` and both native scripts passed.

The coordinator corrected duplicate harness imports before this resumed attempt.
The implementer preserved all locked files and assertions. The full repository
suite, headless suite, release build and independent review remain the runner's
subsequent gates; no results for those gates are claimed here.

### Final factory retry

Reproduced the runner's library failure: the minimum-window assertion in
`three_tabs_are_pure_and_the_primary_screen_has_no_management_setup` still
indexed the deliberately removed `save` control. Updated that assertion to check
the Project menu fits and both removed controls are absent. The tab purity,
project preservation, canvas size and other original assertions remain intact.
This was a deterministic stale control lookup, not an intermittent failure.
All 149 library tests and the three locked acceptance tests now pass together.
Formatting, diff whitespace and strict all-target/all-feature Clippy pass.

Fresh native screenshots were captured and inspected at both sizes using
`.factory-out/native_check.py` with an isolated Xvfb display after the sandboxed
display launch failed. Current captures are
`.factory-out/native/{1000,1600}/{project-menu,settings}.png` and
`.factory-out/native/{1000,1600}/failure/retry-failure.png`. The single Project
menu, settings dialog and both rescue controls fit and remain readable. The
pre-existing Folder caption spacing remains visible. Native failure logs confirm
pointer activation of Try again; the audit ends after that screenshot. Native
chooser completion is not claimed; the locked actual-input chooser tests cover
cancellation, repeated invocation, successful Open/Save As/copy, ownership and
draft preservation at both sizes.
The final regression command
`cargo test --locked --all-features --test automatic_project_save_ui --test ui_workflow --test usability_cleanup_ui`
also passed all 152 tests. Current logs are in
`.factory-out/{focused,regression,clippy,native-build}.log`.

### Issue #17: named creation from welcome (2026-12-19)

Welcome now offers green New project and secondary Open project actions. The
centered New project form uses the shared compact appearance, labeled name and
editable folder fields, Browse, a wrapped filename preview, Create project and
Cancel. Creation calls `Session::create_owned`; the editor activates only after
publication and retains ownership. Editing a failed form clears its old feedback.
App-local settings remember only the last successful folder and preserve other
JSON settings; project JSON and recent-history storage stay separate.

Inspected actual Linux eframe forms and GTK folder choosers on private Xvfb
1600×1000 and 1000×700 displays, with isolated home/config/state directories and
DBus sessions. Used native XTest pointer and keyboard input. Form controls,
blank-name feedback and the wrapped long-name filename preview remain readable;
long paths and names scroll within their editable fields. Inspected chooser
cancellation retaining the form and form cancellation returning to welcome.
Created Kitchen natively at 1600×1000 and a long-named Bath project at
1000×700; inspected both empty designers and their Saved state. Screenshots are `.factory-out/native/{1600,1000}-{form,invalid,chooser,chooser-cancel}.png`,
plus `{1600,1000}-editor.png`, `1000-cancel.png`, `1000-long-name.png` and
`1000-chooser-fitted.png`. The private display has no window manager: GTK initially
requested 1096×822 even on the 1000×700 display (`1000-chooser.png`). Resized that
OS window to 1000×700 for inspection; Cancel and Select then fit and work. This
is recorded as an environment limitation, not a claim about managed desktop
window placement. Setup/input scripts are `.factory-out/start-native.sh` and
`.factory-out/native_input.py`.

Verification run: all five focused creation acceptance tests and all five
welcome/Open acceptance tests passed via
`cargo test --locked --all-features --test welcome_creation --test welcome_creation_chooser --test welcome_creation_preferences --test welcome_open`.
Their helper worker tests are intentionally ignored in the parent harness and
invoked by their acceptance tests in isolated subprocesses. Tests cover both
window sizes, configured Linux Documents discovery, independent reload after
ownership release, restart history, unrelated preferences and recent metadata,
blank names, filename sanitization, collisions/live owners, deterministic write
failure, cancellation and correction/retry. Evidence: `.factory-out/focused-tests.log`.
Also passed `cargo test --locked --all-features --test desktop_document_open --test project_file_creation`
(two first-open and four creation tests), `cargo check --locked --no-default-features`,
strict all-target/all-feature Clippy, formatting and diff whitespace checks.
The runner owns full-suite checks and independent review. Locked tests were
preserved; active-editor New/guarded transitions were not changed.

### Issue #15: active project save state (2026-12-19)

The toolbar now states that unapplied input is excluded from the saved project,
using the shared amber text token on its own row. A startup filename that has
never been written enters the existing pending autosave flow; it no longer
starts with a successful-save acknowledgement. Untitled projects retain their
Not saved label. No save-state machine, persistence format or draft acceptance
rules were added.

Native eframe/Glow windows were captured on an isolated Xvfb display at exactly
1000×700 and 1600×1000. Inspected Oak and West wing kitchen and laundry cabinets
for the whole family home with pending, in-flight, failed and successful saves.
The status is fully readable, titles use the existing ellipsis/full-hover
behavior, and neither overlaps Project, destinations, Undo/Redo or Save. Failure
retains visible Try again and Save a copy actions. Native pointer input activated
Try again and the resulting primary JSON was independently reopened and compared
with accepted state. Native pointer/keyboard input also rejected ceiling text
1/0 after saving: the exclusion notice is readable at both sizes and the accepted
108-inch ceiling remains unchanged. Captures wait for resized toolbar layout to
settle.

Evidence: `.factory-out/native-save-state/{1000,1600}-{short,long}/` contains
`pending.png`, `in-flight.png`, `failed.png` and `saved.png`;
`{1000,1600}-draft-settled/excluded.png` records the notice and rejected field.
The evidence-only harness is retained as
`.factory-out/native-save-state/audit.rs` (temporarily built as the
`active_save_state_audit` Cargo example, then removed from examples).

Checks passed: `cargo test --locked --all-features --test active_project_save_state`
(all four locked cases); `cargo test --locked --all-features --test
 automatic_project_save_ui --test automatic_save_preservation --test
 automatic_project_save --test ui_workflow` (48 top-level passes, two subprocess
protocol helpers ignored by the parent as intended); `cargo fmt -- --check`;
`git diff --check`; `cargo check --locked --no-default-features`; and
`cargo clippy --locked --all-features --lib -- -D warnings`.
The full factory checks and independent review remain the runner's responsibility.

## Issue #18 — readable recent-project picker

Continued the factory's partial implementation and preserved its accepted shared
clock-helper correction and locked picker assertions. Welcome and Project menu
now share visible name, wrapped folder/filename and elapsed last-opened text.
The welcome picker uses the existing owned Open operation; the menu retains its
replacement guard. Failed opens retain history and show left-aligned feedback.
Keyboard focus goes to rows rather than the scroll background; newly focused rows
are revealed immediately without animating the selection away from its label.

Actually run: `cargo test --locked --all-features --test recent_project_picker`
(4 passed, each at 1000×700 and 1600×1000). The 29 tests across
`recent_history_gui`, `recent_history_store`, `welcome_open`, `welcome_creation`,
`welcome_creation_chooser`, `welcome_creation_preferences`,
`project_file_creation`, and `project_file_ownership` passed; their seven process
protocol helpers retain their existing ignored markers. These tests cover actual
pointer/keyboard activation, ownership, original-byte preservation, failed and
cancelled operations, deduplication, creation/Save As, and real autosave ticks
leaving persisted history unchanged. Formatting, diff checks and strict
all-target/all-feature Clippy passed. The full suite is left to the factory runner.

Native eframe/Xvfb software-rendered screenshots were inspected at both required
sizes using `examples/recent_project_picker_audit.rs`: empty welcome and menu,
plus twelve long-name/path entries at the top and bottom of each list. Evidence
is in ignored `output/ui/recent-picker/{1000,1600}/{empty,menu-empty,welcome,menu}`.
Names/folders/times wrap inside the rows; Project-11 is readable at the bottom;
New/Open remain outside the scrolling list and accessible. Partial boundary rows
are clipped by the list viewport as expected. Colors and controls retain the
shared native appearance. These are native screenshots, not headless paint
assertions. Input/activation assertions are supplied by the locked GUI tests.

Reproduction: build with `cargo build --locked --all-features --example
recent_project_picker_audit`, then run the binary under `xvfb-run -a -s '-screen
0 1000x700x24'` (or 1600x1000), unset `WAYLAND_DISPLAY`, set
`LIBGL_ALWAYS_SOFTWARE=1`, and isolate `XDG_STATE_HOME` and `XDG_CONFIG_HOME`.
Pass output-directory, width, height and mode (`empty`, `menu-empty`, `welcome`,
`menu`). The initial sandboxed display launch could not connect to Xvfb; approved
execution outside that sandbox supplied the native captures. The audit's first
menu wheel coordinate was above the list; it was corrected to the list viewport
and both menu bottom captures were repeated and inspected.

## Issue #19 — safe recent removal

Welcome and Project menu share a separate Remove control for each recent row.
Removal calls the merging preference store only; it never transitions the active
document. Missing recent files offer Remove from recent projects and Dismiss in
a bounded window. Other Open attempts remain available, preserving the existing
retry workflow. Parse/permission failures retain history and show explicit
Could not open project feedback. Existing guarded replacement remains in force.

Actually run: `cargo test --locked --all-features --test recent_project_removal
--test recent_project_picker --test recent_history_gui --test recent_history_store
--test welcome_open`: 17 passed, three existing subprocess helpers ignored by
the parent runner. The four locked removal tests exercise both supported sizes,
actual pointer input, restart persistence, concurrent history additions, exact
file bytes, current session identity, Undo/Redo and ownership. Permission tests
ran as uid 1000 and exercised real permission denial. Initial checks found and
resolved a modal blocking the existing retry flow and missing explicit failure
wording on parser errors; these were deterministic failures, not flaky reruns.

Native eframe/Xvfb captures were inspected for list/removal, missing, malformed
and unreadable states on both welcome and menu at 1000×700 and 1600×1000 (16
captures). Evidence is in ignored `output/ui/removal/{1000,1600}/` with separate
`{welcome,menu}-{list,missing,malformed,unreadable}/top.png` files. Controls fit,
paths wrap in rows and missing-file windows, and existing welcome/editor screens
remain visible. At 1000px the existing editor status footer truncates long error
paths, while its explicit failure label remains visible. Removal uses the shared
secondary control appearance because it removes only a shortcut.

Reproduce with `cargo build --locked --all-features --example
recent_project_removal_audit`; run that binary with output-directory, width,
height, surface (`welcome` or `menu`) and state (`list`, `missing`, `malformed`,
`unreadable`). Use isolated XDG_STATE_HOME/XDG_CONFIG_HOME, unset WAYLAND_DISPLAY,
and set LIBGL_ALWAYS_SOFTWARE=1 under `xvfb-run -a -s '-screen 0 1000x700x24'`
(or 1600x1000). The sandbox could not connect to Xvfb; approved execution outside
it produced the captures. Also passed: `cargo fmt -- --check`, `git diff --check`,
and `cargo clippy --locked --all-features --lib --example
recent_project_removal_audit -- -D warnings`. The audit's Unix permission literal
was corrected after Clippy flagged its non-octal spelling.

Attempt 3 verification after the locked fixture's octal-permission correction:
all 17 focused tests above passed again (three existing subprocess helpers
ignored at top level), and `cargo clippy --locked --all-features --all-targets
-- -D warnings` passed. Formatting and diff checks passed. No locked tests or
implementation contents were changed during this attempt. The first test run
used a stale compiled library: its archive lacked the removal messages and
widget keys present in source. Updating the four implementation files' mtimes
forced recompilation; the rebuilt archive contains the removal implementation
and the tests pass. This was a verified build-artifact mismatch, not an
unexplained intermittent test failure. Existing native captures were reused;
representative list, missing, malformed and unreadable captures across both
sizes were re-inspected rather than recaptured.

## Issue #29 — active input before Save As (2026-12-22)

The six locked `save_as_active_input` cases pass at 1000×700 and 1600×1000,
using actual egui input and nondecreasing context time. They cover exact 67/2-inch
persistence, all three price targets, bookcase source, rejected text/correction,
chooser cancellation, proposal review, Undo/Redo, source bytes and ownership.
`save_as_submission_routes` additionally checks the keyboard route for a toolbar
measurement (including no chooser on rejection) and verified-bookcase source
validation/no-op correction. The focused file-choice, copy and regression suites
also pass; the existing keyboard Save test remains green. Formatting, library
Clippy and Clippy for the new test target pass.

Native `layout_visual_audit` exploratory runs used the rebuilt application on
Xvfb because the inherited Wayland/X displays were unavailable. At both sizes,
entered `1/`, invoked Project → Save As, and inspected the retained accepted
measurement, readable error and blocked-save status. Inspected the bookcase source
validator with whitespace replacing the source of a verified bookcase; Save As
stayed blocked and the accepted source/verification remained unchanged. The
source error wraps inside the existing scrollable details pane; scrolling exposes
the complete message without covering the fixed actions. Native screenshots:

- `.factory-out/native-final-1000/explore-004.png`
- `.factory-out/native-1600/explore-004.png`
- `.factory-out/bookcase-1000/explore-008.png`
- `.factory-out/bookcase-1600/explore-008.png`

Native interaction covered rejection feedback; successful copies and chooser
cancellation were verified through the injected chooser tests, not an OS picker.
An initial native run used the shared legacy unsaved-recovery location and caused
one concurrent locked test to see a recovery dialog. Its recovery JSON exactly
matched the captured audit project; it was moved to the audit evidence directory.
Subsequent native runs used isolated `XDG_STATE_HOME` directories. The final focused
suite passed with the ordinary test environment after that cleanup. Added test
harness corrections included real empty-field deletion and revealing scrolled
controls. The toolbar shortcut test exposed and verified the fix for submission
being requested too late for toolbar fields.

## Issue #31 — Pending project transitions (2026-12-22)

Added one transient Session-bound preflight and kept the existing Open/New guards.
Actual native `pending_transition_audit` runs passed at 1000×700 and 1600×1000
using isolated Xvfb displays. Inspected `resolution.png` and `failure.png` in
`.factory-out/native/1000/` and `.factory-out/native/1600/`. The three resolution
buttons fit, the rejected `1/` and accepted 36 remain readable beside the editor,
Fix it restores field focus, and entering 42 reaches the existing Couldn't save /
Try again / Save a copy controls without losing the selected cabinet. Long wall
names remain available in the elevation and truncated in the toolbar. Final
captures wait for window animations to finish. The audit uses an injected failed
writer and a queued destination; it does not exercise an OS chooser.

Commands actually run:

- `cargo test --locked --all-features --test transition_destination_failure --test pending_project_transitions --test pending_transition_save_as --test save_as_active_input --test save_as_submission_routes --test automatic_project_save_ui --test immediate_autosave_flush --test project_file_ownership` — 34 passed; two existing subprocess-protocol tests remain ignored as designed and are invoked by their parent tests.
- `cargo test --locked --all-features --lib ui::recent_projects` — two passed.
- `cargo clippy --locked --all-features --all-targets -- -D warnings` — passed.
- `cargo check --locked --no-default-features` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- `cargo build --locked --all-features --example pending_transition_audit` — passed.
- `xvfb-run -a -s '-screen 0 1000x700x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 target/debug/examples/pending_transition_audit 1000 700 .factory-out/native/1000` — passed; equivalent 1600×1000 command also passed.

The regression run caught premature chooser invocation for invalid shortcut input;
submission now resolves before the chooser opens. The initial native script clicked
a clipped inspection control and activated Duplicate instead; it was corrected to
use the already visible width field. These were deterministic failures with fixes,
not reruns of intermittent tests. Native display socket access required an approved
sandbox escalation after the first launch could not connect to Xvfb.

### Issue #31 review follow-up (2026-12-23)

Retained unresolved input obligations independently of editor cleanup and guarded
cabinet selection while resolving them. Successful validation explicitly resolves
the matching entity/field obligation. Destination failure authorization is now
separate from input/review outcomes, so editing cannot retry publication.

Added actual-pointer/input regressions at both sizes in
`tests/transition_destination_failure.rs`: selection during blocked Save As/Leave,
and accepting 42 after a failed copy destination becomes writable. Both retain
the intent and source ownership until explicit resolution/retry.

Repeated the focused eight integration binaries listed above: 36 tests passed;
the two subprocess helpers remain ignored as designed. Repeated Clippy with
warnings denied, the non-GUI check, formatting and diff whitespace checks: passed.
Rebuilt and ran the native audit at both sizes, with isolated XDG state directories,
and inspected all four regenerated resolution/failure PNGs in
`.factory-out/native/{1000,1600}/`. Controls fit, Fix it restores focus, and the
42-inch editor remains visible with Couldn't save and Try again. Initial sandboxed
native launches could not connect to Xvfb; approved display-socket escalation
allowed both runs to pass. No intermittent test failure occurred.

### Issue #31 final repair-flow follow-up (2026-12-23)

While a transition has unresolved input, destination tabs, inspector Close,
View all sides & parts, and toolbar/keyboard Undo and Redo preserve the current
editor instead of hiding it or clearing its validation feedback. Detail navigation
also checks the same guard. Cancel or deliberate input resolution releases it.

`blocked_input_preserves_editor_through_close_navigation_and_history` uses actual
pointer and text events at both supported sizes, with both Undo and Redo initially
available. Attempts to close the inspector, switch to Plans, undo or redo retain
the same intent, accepted project, live width field and rejected `1/` feedback.
Fix it restores focus; typing 42 and Enter completes that original Save As without
a new request.

Checks run in this follow-up:

- `cargo test --locked --all-features --test transition_destination_failure --test pending_project_transitions --test pending_transition_save_as` — 10 passed.
- `cargo test --locked --all-features --test save_as_active_input --test save_as_submission_routes --test automatic_project_save_ui --test immediate_autosave_flush --test project_file_ownership` — 27 passed; two subprocess helpers ignored as designed and exercised by their parent tests.
- `cargo clippy --locked --all-features --all-targets -- -D warnings` — passed.
- `cargo check --locked --no-default-features` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- `cargo build --locked --all-features --example pending_transition_audit` — passed.
- Native audit under Xvfb at 1000×700 and 1600×1000, using isolated XDG state — passed. The audit now attempts Close, Plans and Undo before checking Fix it focus.

Inspected `.factory-out/native/final-1000/{resolution,failure}.png` and
`.factory-out/native/final-1600/{resolution,failure}.png`. Resolution controls fit;
tabs and Close visibly disable while the width and rejected-input feedback remain
readable. Failure controls and the accepted 42-inch editor fit at both sizes.
The first sandboxed native launch failed to connect to Xvfb; approved display-socket
access allowed the audits to run. No intermittent test failure occurred.

### Issue #31 complete navigation guard follow-up (2026-12-23)

The shared pending-input guard now covers action buttons, entire room/wall chooser
handlers, Show editor, queued actions at enqueue and dispatch, cabinet deletion,
keyboard Delete/Backspace, and canvas interaction. Design navigation is disabled
without disabling its right-hand measurement editor. Keep previous and Cancel
release the guards. Blocked queued actions are discarded, never replayed later.
The resolution panel sits at the lower left in Design to expose its toolbar;
Shopping keeps its original top placement to expose the price editor.

Added `tests/transition_editor_guards.rs`: actual pointer/text input at 1000×700
and 1600×1000 attempts 16 escape actions, checks the same intent and accepted
project, then uses Fix it and types 42 to finish that original Save As. Separate
cases verify Keep previous and Cancel release room/wall creation and deletion.
`ui::action_tests::queued_actions_cannot_replace_an_unresolved_transition_editor`
checks actions queued before preflight, including fitting settings.

Checks run for this follow-up:

- `cargo test --locked --all-features --test pending_project_transitions --test pending_transition_save_as --test transition_destination_failure --test transition_editor_guards --test save_as_active_input --test save_as_submission_routes --test automatic_project_save_ui --test immediate_autosave_flush --test project_file_ownership` — 39 passed; two subprocess helpers ignored as designed and exercised by their parent tests.
- `cargo test --locked --all-features --lib ui::action_tests` — 5 passed.
- `cargo clippy --locked --all-features --all-targets -- -D warnings` — passed.
- `cargo check --locked --no-default-features` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- `cargo build --locked --all-features --example pending_transition_audit` — passed.
- Native audit under Xvfb at 1000×700 and 1600×1000, with isolated XDG state — passed. Inspected `.factory-out/native/guard-{1000,1600}/{resolution,failure}.png`: resolution buttons fit, toolbar and width remain exposed, and failure shows accepted 42 with Couldn't save / Try again / Save a copy.

The new regression first reproduced the reported hidden-editor bug. During test
construction a cloned cabinet reused child identities; the fixture now creates a
fresh preset. The expanded checks caught disabled Shopping repair fields and an
overlapping resolution panel; restricting canvas disabling to Design and retaining
Shopping's top panel placement fixed both. These were deterministic failures, not
intermittent reruns. The initial sandboxed native launch lacked display access;
approved display-socket access allowed both audits to pass. Locked tests were not
edited. Independent review and full-suite execution remain the runner's steps.

### Issue #31 repair-action follow-up (2026-12-23)

The pending-input button guard now allows the affected Record work / Correct
recorded quantities validator to run. Aggregate quantity errors register the cut
TextEdit as their focus target. Cabinet layout replacement is guarded before it
can remove drawer editors. The same guard covers custom front type, crown removal,
bookcase placement/height/width mode and shelf count, width locking, and Plans
cabinet/scope/tab changes that can hide unresolved editors.

Added two actual-input regressions in `tests/transition_editor_guards.rs`, each at
1000×700 and 1600×1000. Quantity cases cover both recording and correction: reject
999 cut, preserve the pending Save As while attempting Cut list, focus the real
cut field, then save valid 1 cut / 1 assembled. The drawer case rejects `1/`,
attempts Doors in Replace cabinet layout, verifies the original three front
records/editor remain, then corrects the same field and finishes the same intent.
Both tests failed deterministically before the fixes (missing focus and replaced
front records respectively). Locked tests were unchanged.

Checks run for this follow-up:

- `cargo test --locked --all-features --test pending_project_transitions --test pending_transition_save_as --test transition_destination_failure --test transition_editor_guards --test save_as_active_input --test save_as_submission_routes --test crown_ui --test bookcase_ui` — 32 passed.
- `cargo test --locked --all-features --test transition_editor_guards recorded_quantity_errors_remain_submittable_during_save_as` — passed after strengthening the assertion to verify saved 1 cut / 1 assembled.
- `cargo build --locked --all-features --example pending_transition_audit` — passed.
- Native Xvfb audits at 1000×700 and 1600×1000 — passed with isolated XDG state. Inspected `.factory-out/native/repair-{1000,1600}/{resolution,failure}.png`: resolution actions fit and leave the width field visible; failure retains accepted 42 and exposes Couldn't save / Try again / Save a copy. Initial sandboxed launch could not access its display; the approved display-access retry succeeded.

The full suite and independent review remain the runner's steps.

### Issue #31 structural-control consistency pass (2026-12-23)

Continued the existing coordinator and guards. Audited the confirmed reachable
structural controls and used `transition_input_pending()` before widget mutation:

- `planning_controls.rs`: the sink shape selector row. This preserves rectangular
  depth and bowl/apron/support records. Guarding the existing row also preserves
  its normal wrapping at narrow inspector widths.
- `sink_installation.rs`: mount and support-stock combo boxes, apron-enabled and
  support-enabled checkboxes. Material selection cannot overwrite a pending
  support thickness. Measurement/text fields and installation checks remain active.
- `full_height_editor.rs`: reusable drawer/door count +/- buttons and Fill to
  ceiling checkboxes. Individual front records and manual overall height remain
  available for repair.
- `cabinet_settings.rs`: construction-profile combo box and Keep height during
  automatic sizing checkbox. Custom construction and manual-height editors remain.

No new state, persistence queue, schema fields or lifecycle adapters were added.
Earlier navigation/front-layout guards and workshop Record/Correct exceptions are
retained. Unproven settings/catalog routes and unrelated faucet/shelf controls were
not expanded into this pass.

`tests/transition_structural_guards.rs` adds five parameterized actual-pointer/input
regressions at both 1000×700 and 1600×1000. They cover shape, mount, apron, support,
support material, both directions of drawer/door count, manual full-height sizing,
profile replacement and height fitting. Each repair case types `1/`, requests Save
As, attempts the structural action, checks the entire accepted project and original
intent, checks Fix it focus, corrects the original field, and loads the original
Save As destination to verify the exact measurement. Controls must work again after
correction; separate cases exercise Keep previous and Cancel for every control
family. The four repair groups failed before guards were added, each because a
structural action changed accepted records. Locked tests were not edited.

During test development, the sink fixture initially combined basin dimensions with
a drawer cabinet, so the real validator rejected support removal after resolution.
The fixture now uses the ordinary sink preset and a basin clear of its braces.
The alternate stock was moved to the first menu item so actual pointer input reaches
a visible option. These deterministic fixture problems were corrected without
changing production validation. An initial command named a nonexistent
`sink_fitting` target; the actual `sink_sizing` and `sink_spacing` targets were run.

Native checks used `examples/pending_transition_audit.rs` under Xvfb with isolated
XDG state. Its optional `sink` mode now preloads a measured sink and deliberately
scrolls to visible controls, attempts Round while depth is invalid, verifies the
rectangular field survives and Fix it restores focus, then accepts 21 inches and
shows failed-save recovery. Early audit setup attempts clicked an offscreen Add
sink control; preloading the fixture and allowing scrolling to settle corrected
the audit. Native inspection caught per-option guard scopes squeezing Round into
letter wrapping; the final guard surrounds the original selector row instead.
Sandboxed launches could not connect to Wayland/X11; approved display-socket access
with explicit X11 succeeded.

Inspected fresh native screenshots at both sizes:

- `.factory-out/native/structural-{1000,1600}/{resolution,failure}.png`: accepted
  width 36, unresolved `1/`, visible resolution actions, then accepted 42 with
  Couldn't save / Try again / Save a copy.
- `.factory-out/native/sink-{1000,1600}/{resolution,failure}.png`: disabled, readable
  shape controls with editable rectangular depth, then corrected depth 21 and save
  failure actions. At minimum size the long inspector uses its existing vertical
  scrolling; the resolution panel does not cover the inspector.

Checks run:

- `cargo test --locked --all-features --test pending_project_transitions --test pending_transition_save_as --test transition_destination_failure --test transition_editor_guards --test transition_structural_guards --test save_as_active_input --test save_as_submission_routes --test full_height --test sink_sizing --test sink_spacing` — 41 passed.
- `cargo test --locked --all-features --test transition_structural_guards --test pending_project_transitions --test pending_transition_save_as` after the selector-row layout adjustment — 11 passed.
- `cargo test --locked --all-features` — 743 passed, 17 existing ignored helpers/checks.
- `cargo clippy --locked --all-features --all-targets -- -D warnings` — passed.
- `cargo check --locked --no-default-features` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- `cargo build --locked --all-features --example pending_transition_audit` and
  native width/sink audits at both sizes — passed.

Independent review, commit and PR creation remain the runner's steps, as instructed.

## Issue #31: review while another measurement remains unresolved

The latest review follow-up keeps proposal Apply actionable while the shared
pending-input guard continues blocking navigation and structural changes.
Proposal creation, application and revision refresh retain drafts/errors for the
coordinator's unresolved fields; accepted fields refresh normally. Review remains
explicit: applying width 42 returns to the unresolved depth editor before the
original Save As may finish. Session still owns application and publication.

Added `tests/transition_review_repair.rs`, using real pointer/TextEdit events at
1000×700 and 1600×1000 with ordinary advancing revisions. The test records cut work,
rejects width and depth with `1/`, requests Save As, corrects width to 42, explicitly
applies review, checks the retained depth error and original intent/destination,
uses Fix it to restore depth focus, corrects depth to 25, and verifies the saved
copy and build history. It failed before the fix at the disabled Apply assertion
(width remained 36); it passes after the fix. Locked tests were unchanged.

Checks run in this follow-up:

- `cargo test --locked --all-features --test transition_review_repair --test pending_project_transitions --test pending_transition_save_as --test transition_destination_failure --test transition_editor_guards --test transition_structural_guards --test save_as_active_input --test save_as_submission_routes` — 28 passed.
- `cargo clippy --locked --all-features --all-targets -- -D warnings` — passed.
- `cargo check --locked --no-default-features` — passed.
- `cargo fmt --all -- --check` and `git diff --check` — passed.
- `cargo build --locked --all-features --example pending_transition_audit` — passed.

Extended the native audit with a `review` mode. Actual native runs under isolated
Xvfb passed at both sizes, including both explicit proposal applications and
completion of the original Save As. Inspected screenshots in
`.factory-out/native/review-{1000,1600}/`: `review-with-depth-error.png` shows usable
Apply/Cancel, and `remaining-depth-error.png` shows accepted width 42, the depth
error and separate repair controls. Existing resolution/failure audits also passed;
inspected `.factory-out/native/recheck-{1000,1600}/{resolution,failure}.png` for
visible repair fields and Couldn't save / Try again / Save a copy controls.

The first sandboxed native launch could not access X11. After display access was
approved, the shared-display audit failed to select the cabinet; isolated Xvfb
removed external focus interference and both sizes passed. No test was rerun to
hide an intermittent failure. Full-suite execution and independent review remain
the runner's steps for this follow-up.

### Issue #31 review-7 follow-up — first submission and disclosure ownership

The first Save As now captures rejected/dirty input obligations before choosing
whether proposal review or input repair is shown. The separate regression in
`tests/transition_review_repair.rs` starts with invalid depth, then focused width
42, then the **first** Save As. Applying the physical-work proposal keeps the
original intent/destination blocked on depth; either correction to 25 or explicit
Keep previous (24) finishes that same copy. Before this fix the new test observed
Idle after Apply, because the copy had already been published.

Input-owning disclosures use `editor_disclosure` before showing their header.
The helper freezes the current open/closed state only while the existing
`transition_input_pending()` predicate holds; editable bodies remain enabled.
Existing salts and defaults are preserved, including section/front/sink-specific
salts and dynamically named plumbing sections. `remember_disclosure` remains
observation/scroll behavior. One implementation detail differs from the proposed
lookup expression: egui 0.33.3 `CollapsingHeader::show_dyn` calls `ui.vertical`
before loading state, so the helper includes that stable `child` scope when
looking up the existing ID. Looking up the parent scope instead closed formerly
open sections using the fallback default; focused tests caught this immediately.

Audited disclosure boundaries:

- Simple inspector drawer sizes, position, appliance details and add-above;
  full-height individual drawers, boxes, position and installation.
- Fitting, custom layout, individual Column and Hardware, construction,
  exposed-side and build-note inputs; bookcase shelves and source checks.
- Sink planning and placement; installation parent, individual Sink and nested
  plumbing zones; independent/shared kick-plate settings.
- Room obstacle measurements, wall fitting/heights/tall-upper/kick-plate settings,
  room top-box defaults (the room inspector, not the settings window), opening
  height/depth, alignment, opening clearance, enclosure/service space and
  insertion fitting.
- Workshop recorded work and nested corrections, removed-work corrections in
  Progress, and supply recording disclosures. Read-only report/review sections
  retain normal disclosure behavior. Settings/catalog modal routes remain outside
  this change; `editing_enabled` excludes those windows from Save As.

Enter prices is reachable through Shopping → Enter prices with Save As enabled.
While its input remains unresolved, its window omits the title-bar close control
and disables collapse, leaving fields and scrolling active. The resolution
window uses the foreground layer so clicking the price title bar cannot cover
Fix it. Normal close/collapse returns after correction, Keep previous or Cancel.
Other input windows are excluded by `editing_enabled` (project settings, import,
advanced tools, countertop, width, wall and appliance dialogs).

Actual-pointer/input regressions run at 1000×700 and 1600×1000. They cover the
full-height drawer disclosure, sink parent/nested headers, construction parent,
workshop parent/correction headers, and both price-window title-bar controls.
They verify retained records, rendered repair fields, Fix it focus, original
Save As completion and restoration after resolution/cancellation. Deliberately
removing only the shared disclosure override makes the new test fail with
`full.individual hid repair`; removing only the price-window guard fails with
`window hid rejected price`. Logs are in
`.factory-out/disclosures-before-fix.log` and
`.factory-out/price-window-before-fix.log`. These were controlled red checks,
not retries of intermittent failures. The locked test files were not edited.

Native eframe/Glow audits ran on isolated Xvfb displays at both sizes. Reviewed
`remaining-depth-error.png`, `price-window-retained.png` and `failure.png` in
`.factory-out/native-review-{1000,1600}/`,
`.factory-out/native-prices-{1000,1600}/`, and
`.factory-out/native-sink-{1000,1600}/`. The rejected measurement/price remains
editable, repair controls fit, and Couldn't save / Try again / Save a copy remain
available. The price-resolution window overlaps part of the price list but leaves
the active field accessible; the list can scroll. Native assertions also verified
Fix it focus and completed copies. The sink flow exercised attempted collapse,
then correction and the deliberately injected storage failure. The initial
sandbox launches could not connect to X11/Wayland; approved isolated Xvfb runs
completed successfully. Independent review remains the factory runner's step.

Final checks for this follow-up: formatting and all-target/all-feature Clippy with
`-D warnings` passed. `cargo test --locked --all-features --no-fail-fast` passed
(747 passed, 17 existing ignored);
`cargo test --locked --no-default-features` passed
(430 passed, 8 existing ignored).
Full logs are `.factory-out/all-feature-tests.log` and
`.factory-out/headless-tests.log`. `git diff --check` passed.

## Issue #31: rejected input hidden before Save As (2026-12-23)

Continued the existing review-8 implementation. `EditorDisclosure` records the
ancestor disclosure IDs while a field is rendered; `field_disclosures` retains
that path with the editor entity and field key. A pending transition opens only
ancestors of its unresolved inputs and freezes the other disclosure states.
This restores a rejected field collapsed before the first Save As without
opening unrelated Position or Box sizes sections. Draft cleanup clears those
paths, and resolution/cancellation releases the existing shared guard.

`rejected_input_hidden_before_save_as_reopens_only_its_disclosure_path` exercises
full-height drawers, nested sink installation and construction overrides at
1000×700 and 1600×1000, including original intent/destination, focus, accepted
records, successful correction and restored disclosure controls.

The native audit's former `missing-drawer` shortcut to phase 317 was removed;
missing fields now fail an assertion. Its input driver now moves the pointer in
a separate frame before pressing and releases at the press position. This
prevents synthetic movement from dragging the scroll area; it also no longer
scrolls between a press and release. No-GUI audit builds exit with an error rather
than silently returning success. A diagnostic run and an empty no-GUI run are
not acceptance evidence.

Fresh eframe/Glow hidden-input runs completed on isolated Xvfb displays at both
sizes. Each actually opened a drawer field, typed and rejected `1/`, collapsed
the disclosure, requested Save As, observed the field reopen, used Fix it to
restore its focus, corrected it to 7 inches and completed the original copy.
Inspected `hidden-input-revealed.png` and `hidden-input-repaired.png` under
`.factory-out/native-hidden-{1000,1600}/`. The repair field remains enabled and
the resolution buttons fit at both sizes; the small inspector scrolls to show
long rejection text. Unrelated disclosures remain closed. These runs include
assertions on the accepted measurement, copy destination and consumed intent,
and their logs contain the completed-flow PASS marker.

Also reran the proposal/depth, Enter prices close/collapse and injected save
failure native modes at both sizes. Inspected the fresh
`remaining-depth-error.png`, `price-window-retained.png` and `failure.png` files
in `.factory-out/native-{review,prices,sink}-{1000,1600}/`. The price window's
repair field remains accessible despite the resolution window overlap, and the
failure banner exposes Try again and Save a copy. All eight native runs have an
explicit PASS marker after their assertions; zero exit status alone is not used.

A controlled red check removed only the ancestor-reopening expression, keeping
the disclosure freeze. The new regression failed at `hidden full_drawers_increase
at [1000.0 700.0]` (`.factory-out/hidden-before-fix.log`). Restoring the exact source
made the regression pass (`.factory-out/hidden-after-fix.log`). No locked tests
were changed and no intermittent failures were retried into a pass.

Current validation: 24 focused tests passed; the complete all-features suite
passed (748 passed, 17 existing ignored); the no-default-features suite passed
(430 passed, 8 existing ignored). Formatting, all-target/all-feature Clippy with
`-D warnings`, and `git diff --check` passed. Logs are under `.factory-out/`.
The runner owns independent review, remaining factory gates, commit and PR;
this implementer did not delegate or publish.

### Issue #31 — review-10 hidden workshop and price editors

The shared `alias_input_field` operation now copies both the editable field's
focus ID and its disclosure ancestry to aggregate validation keys. Both Record
and Correct quantity editors use it for their `.status` errors. The owning
Recorded building progress / Correct recorded quantities ancestors therefore
reopen even if the user collapsed them before requesting Save As.

Enter prices now restores itself when the current transition has unresolved
supplier-price input, before its closed-window early return. The existing
pending-input close/collapse protection then applies, with the price field still
editable. Correction, Keep previous and cancellation restore normal controls.
This adds no persistence queue, schema fields or command adapters.

Added separate actual-input regressions at 1000×700 and 1600×1000:

- `hidden_recorded_quantity_errors_reveal_owning_ancestors`: reject cut 999,
  collapse the correction disclosure, its recorded-work parent, or both before
  Save As; verify the cut editor is restored, Fix it focuses it, the same intent
  survives repair, and the original copy contains corrected (1, 1) quantities.
  The correction disclosure can collapse normally after completion.
- `closed_rejected_price_window_restores_owning_editor`: reject price `1/`, close
  with Done or title-bar X before Save As, then verify the original field and
  focus return. A 12.34 correction saves 1234 cents at the original destination;
  Keep previous and Cancel also release the close/collapse guards.

Both regressions were run before the fixes and failed at their missing-field
assertions (workshop line 424 and price-window line 157 in the pre-format source).
They passed after the fixes; locked tests were not edited.

Extended the real eframe/Glow native audit with `hidden-workshop` and
`closed-prices` modes. Each completed its actual reject/hide/Save As/reveal/
Fix it/correct/save flow at both sizes, with assertions and a final PASS marker.
Inspected fresh `workshop-input-revealed.png` and `price-window-retained.png`
under `.factory-out/attempt12-native-{workshop,prices}-{1000,1600}/`.
The workshop correction and its error fit in the scrollable panel, and the
price input remains accessible. At 1000×700 the resolution window overlaps the
price window's explanatory text but leaves the repair field and resolution
buttons usable. No extra sections are opened by the aggregate alias.

Reran the native invalid-width / failed-leave audit at both sizes and inspected
`failure.png` under `.factory-out/attempt12-native-failure-{1000,1600}/`:
accepted width 42 remains editable, with Couldn't save, Try again and Save a copy
visible. All six native logs end with the completed-flow PASS marker. Initial
sandboxed launches failed to access a compositor/display; isolated Xvfb launches
with approved display access succeeded. No failed native flow was skipped.

The runner remains responsible for independent review, final gates, commit and
PR creation. This implementer did not delegate or publish.

Validation for this continuation: the focused transition command passed all 26
tests; `cargo test --locked --all-features --no-fail-fast` passed 750 tests with
17 existing ignores; `cargo test --locked --no-default-features` passed 430 with
8 existing ignores. `cargo fmt --all -- --check`,
`cargo clippy --locked --all-targets --all-features -- -D warnings` and
`git diff --check` passed. Logs use `.factory-out/attempt12-*.log`. The native
example was built with `cargo build --locked --all-features --example
pending_transition_audit`. Release building is left to the runner.

## Routine recovery prompt retirement · issue #32 (2026-12-23)

Inspected actual native Welcome and primary editor screenshots at 1000×700 and
1600×1000 using `examples/routine_recovery_audit.rs`. Open uses a 36-inch primary
with a differing 42-inch sidecar; the editor shows 36 inches and Saved without a
recovery modal. Welcome New/Open actions, editor navigation, wall controls and
status fit at both sizes with no observed clipping or overlapping labels. The
native audit asserts unchanged primary/sidecar bytes and uses the production
DesktopApp Open button with an injected file choice.

Captures: `.factory-out/native-1000/{welcome,editor}.png` and
`.factory-out/native-1600/{welcome,editor}.png`. See [file workflow QA](FILE_WORKFLOW_QA.md)
for repeat commands and automated input coverage, including active-editor opens
and errors. Historical recovery-dialog captures remain evidence of earlier
behavior; they are not current UX requirements. The Session legacy helpers retain
compatibility coverage, while normal desktop recovery choices have been removed.

## Automatic Open transitions · issue #33 (2026-12-23)

Open and Recent Open now submit active input and settle the outgoing primary through
issue #31's Session-bound transition gate before the existing owned Open operation.
New and Quit retain their existing guards. Failed target activation preserves the
current Session, Undo and ownership; a completed outgoing flush remains saved.

Built `cargo build --locked --all-features --example layout_visual_audit` and ran
`python3 tools/run_native_audit.py --modes open-replace --widths 1000 1600 --jobs 2 --output output/ui/issue-33`.
Both native runs passed, capturing 16 screens each. Inspected successful incoming
activation, repeated missing-target failure and invalid-width resolution at both
1000×700 and 1600×1000. The failure text wraps beneath the Project toolbar, including
while cabinet inspection is open. The accepted 42-inch width stays visible; Fix it,
Keep previous value and Cancel fit without obscuring its repair editor. Incoming
screens show their own content, Saved and disabled Undo/Redo, without an unsaved-work
question. Captures/logs are under `output/ui/issue-33/{1000,1600}/open-replace/`,
particularly `automatic-open-missing-repeat.png`, `automatic-open-invalid.png` and
`open-incoming-resolved.png`. Initial sandboxed native launches could not connect to
X; approved execution outside the sandbox used isolated Xvfb displays successfully.

The native harness uses completed file choices and accepted edits; it does not
claim OS chooser automation or delayed-storage coverage. The five locked
`automatic_open_transitions` tests provide actual pointer/keyboard Open and Recent
input, focused 42 without Enter, frozen-clock/blocked-storage settlement, failed
saves with retry/rescue, invalid-input repair, target failures/cancellation, exact
file/history preservation and repeated equal-ID/revision replacement. All passed.
Existing `ui::report_job_tests` passed, including deterministic cancellation of the
outgoing report worker. Related transition, ownership, recent-history, file-choice,
legacy-copy preservation and focused usability checks passed. Formatting, strict
all-target/all-feature Clippy and `git diff --check` passed. Full suite and release
build remain the factory runner's checks.

### Factory follow-up verification

The runner exposed an obsolete recent-history prompt assertion and a real blocked
Open after a failed Save As destination. Open now abandons that failed copy
transition before settling the active original; pending saves and unresolved input
retain their guards. The recent-history test now verifies the complete outgoing
project was saved automatically before activation. No locked tests were changed.

Passed `cargo test --locked --all-features --lib --test project_menu_choices
--test automatic_open_transitions --test pending_project_transitions --test
project_menu_ui --test recent_project_picker --no-fail-fast` (167 passed, one
existing subprocess-helper ignore). After strengthening the outgoing-file assertion,
reran the exact recent-history unit test successfully. Formatting, strict
all-target/all-feature Clippy and `git diff --check` passed.

Rebuilt the native audit and repeated `python3 tools/run_native_audit.py --modes
open-replace --widths 1000 1600 --jobs 2 --output output/ui/issue-33-final`.
Sandboxed execution failed to connect to X; approved execution outside the sandbox
passed both sizes with 16 captures each. Inspected repeated missing-target errors,
invalid-input resolution and successful incoming activation at both sizes. Error
text and repair controls fit, the accepted 42-inch value remains visible, and the
incoming editor has disabled Undo/Redo and no save/discard question. This repeats
the native scripted workflow, not OS chooser automation. Logs for focused checks
are in `.factory-out/issue33-*.log`; full-suite verification remains with the runner.

## Issue #34 — Close project (2026-12-23)

Native `examples/close_project_audit.rs` exercised the actual DesktopApp update
path at 1000×700 and 1600×1000. Each run typed 42 without Enter, used Project →
Close project, checked persisted exact width and released ownership, then reopened
from Welcome recents with fresh Undo history. It repeated with width 44. Both
runs passed; the window remained open through Close. Inspected menu, Welcome and
reopened screenshots at both sizes, including a long project name, selected
cabinet/open inspector and unselected reopened view. Close and the Welcome
controls fit and remained readable. No new appearance tokens were needed.

Evidence: `output/close-project-audit/{1000,1600}/{0,1}-{project-menu,welcome,reopened}.png`
(ignored local artifacts). Build with `cargo build --locked --example close_project_audit`.
Run `target/debug/examples/close_project_audit WIDTH HEIGHT OUTPUT` with
`XDG_STATE_HOME` and `XDG_CONFIG_HOME` set to isolated directories. On this Linux
host the final runs used `env -u WAYLAND_DISPLAY DISPLAY=:1` with display access.
Initial sandbox launches could not connect to Wayland/X11; granted display access
resolved that environment limitation. Initial captures isolated preferences only;
final captures also isolated recent-history state.

The locked Close tests and `close_project_edges`, `project_menu_ui`,
`project_menu_choices`, `automatic_open_transitions`, `transition_destination_failure`,
`pending_project_transitions`, `pending_transition_save_as`, `desktop_document_open`
and `welcome_open` passed. Storage-barrier tests cover delayed writes, repeated
Close, failed saves/retry/rescue, invalid input and proposals; native walkthroughs
cover ordinary repeated Close/reopen, not OS chooser automation or injected failure
screens. Strict all-target/all-feature Clippy and `git diff --check` passed.

The first build reproduced E0599 for `editor_mut` despite its presence in source.
Cargo verbose/fingerprint output reused `libsawdraft-dbfdaf206d739c43.rlib`
(timestamp 14:03:09) while `src/ui/desktop.rs` was older (13:57:51). Cleaning only
this package with `cargo clean -p sawdraft` rebuilt the current implementation and
resolved the mismatch. This was stale compiled state, not an intermittent test.
Before the fixes, standalone-menu assertions and the new failed-copy/Close
regression failed as expected; both pass after the fixes.

The coordinator resolved the locked menu-helper formatting defect before the
resumed verification attempt. `cargo fmt --all -- --check`, `git diff --check`
and `cargo clippy --locked --all-targets --all-features -- -D warnings` now pass.
The resumed attempt reran all eleven focused test targets listed above: 29 tests
passed, with two existing subprocess-protocol helpers ignored by the outer harness.
No locked tests or implementation files were changed during resumed verification.
The retained native menu, Welcome and reopened screenshots were inspected again
at both sizes; the native walkthrough itself was not rerun. The full suites and
release build remain for the factory runner.

The next resumed attempt corrected the headless CI build failure by declaring
`close_project_audit` with `required-features = ["gui"]` in Cargo.toml, matching
the existing native audit examples. `cargo test --locked --no-default-features`,
the eleven focused targets above, formatting, strict Clippy, `git diff --check`
and `python3 -m unittest discover -s tools/tests` passed. The retained native
menu, Welcome and reopened captures were inspected at both sizes; the native
walkthrough was not rerun for this manifest-only correction. Full all-feature
tests and the release build remain with the runner.

## Issue #35 — Quit settlement (2026-12-23)

Implemented native-window and typed Quit adapters through the existing transition
coordinator. Quit waits for the latest accepted state and for any older worker
job, including an original-file write retained after Save As switches binding.
The editor, completion mailbox and ownership remain alive; exit is emitted once.
Existing repair, review, retry and copy-rescue behavior is reused. Naming an edited
untitled document resumes Quit; cancelling or successful failure rescue clears it.

All four locked `quit_safe_saving` tests passed, exercising both hosts at both
sizes with actual pointer/keyboard/root-viewport input and controlled writes.
The additional `quit_after_save_as_waits_for_original_binding_worker` test passed,
as did the private typed-Quit adapter unit test. Focused regression targets passed:
`automatic_open_transitions`, `close_project_edges`, `close_project_gate`,
`close_project_welcome`, `pending_project_transitions`, `pending_transition_save_as`.
`cargo check --locked --no-default-features --all-targets` passed. The attempted
headless `project_file_startup` target ran zero tests (GUI-gated), so it is not
headless behavioral evidence. No headless implementation was changed.

Native evidence: built `cargo build --locked --example quit_audit`, then ran
`env -u WAYLAND_DISPLAY DISPLAY=:1 python3 tools/run_quit_audit.py` with approved
display access. All 24 runs passed: 1000×700 / 1600×1000, DesktopApp / direct editor,
and normal / held write / invalid input / retry / copy rescue / untitled naming.
The runner delivers real X11 WM_DELETE_WINDOW messages to the native window;
it does not insert egui Close input. While a worker was held, repaint/screenshot
processing and another native close proceeded before release. Persisted widths
were exactly 42 (or the deliberately retained 36 for invalid input). Rescue and
naming cancellation stayed open before a fresh close. Final ownership was released.
Forty-eight native PNGs and per-run logs are under
`output/quit-audit/{1000,1600}/{desktop,direct}/{mode}/` (ignored artifacts).
PNG headers confirm exact requested dimensions. Inspected invalid-input and save
failure screenshots at both sizes: repair controls, retry and copy actions fit,
and field feedback stays readable. No new styling was introduced.

Platform limits: Linux X11 via DISPLAY=:1 only; this tests the native close event
path, not a human titlebar click, compositor-specific decoration, macOS menu Quit,
Windows shutdown, or native file-chooser focus/layout. Chooser cancellation and
success used injected choices. Proposal apply/reject and Fix it focus/correction
were exercised by locked actual-input tests, not this native walkthrough. Final
audit-source lint fixes only boxed host variants and adjusted branch syntax; the
example was rebuilt, but the 24-run walkthrough was not repeated for those changes.

Factory follow-up: the test author boxed the locked helper's host variants.
Strict `cargo clippy --locked --all-targets --all-features -- -D warnings` now
passes, as do formatting and `git diff --check`. The initial test invocation
reused stale package artifacts and reported the removed routine save prompt;
after `cargo clean -p sawdraft` forced compilation of the current source, all four
locked cases and the original-binding-worker regression passed. This was a
build-cache discrepancy, not an intermittently passing behavior test. No locked
files or production behavior were changed in this follow-up. Retained native
evidence was checked again: 24 passing logs and 48 correctly sized screenshots;
the 1000×700 invalid-input and 1600×1000 failure screenshots were re-inspected.
The native walkthrough was not rerun. Full-suite and release checks remain with
the factory runner.

Issue #35 final review follow-up: `take_closed_project` now checks the worker
before consuming readiness, retaining the editor/mailbox when Save As has made
the current binding clean but an original-file publication remains outstanding.
The new `close_project_after_save_as_retains_worker_until_welcome_can_quit`
regression reproduced the premature editor drop before the fix. It now passes
at both sizes through production `App::update`, real Project menu Save As/Close,
repeated native-close input, held storage, exact original/copy snapshots, ownership
checks, and the eventual Welcome handoff and normal native exit permission.

Reran all four locked Quit tests, both `quit_after_save_as` cases, the six focused
transition targets listed above, and the typed-Quit unit test; all passed.
Strict all-target/all-feature Clippy, headless all-target compilation, formatting,
and diff whitespace checks passed. Locked test files were left unchanged.

Rebuilt `quit_audit` and reran all 24 native cases with
`env -u WAYLAND_DISPLAY DISPLAY=:1 python3 tools/run_quit_audit.py --output output/quit-audit-followup`.
The first sandboxed launch could not connect to X11 (`XOpenDisplayFailed`);
the approved display-access run passed every case. New screenshots and logs are
under `output/quit-audit-followup/`. Inspected invalid-input and failure screenshots
at both sizes; repair/retry/copy controls and feedback remain visible. The same
Linux X11, injected-chooser, and platform limits described above apply. The new
Save As → menu Close → Welcome case is actual-input integration evidence, not an
additional native walkthrough scenario. Full-suite/release checks remain with
the runner.

## Issue #36 — named New from an active editor (2026-12-23)

Project → New project now submits outgoing input and settles saving through the
shared Leave gate before presenting the same named creation form used by Welcome.
The outgoing editor stays owned until Session publishes the new owned file.
Cancellation and target errors retain the current document and Undo; creation
errors retain form fields. New no longer uses the historical unnamed replacement
or routine Save/Discard flow described in earlier audit entries.

The owned-session handoff retains the window's autosave driver, worker mailbox,
writer/clock, report worker, pickers, recents and Welcome capability. Added actual
menu/form coverage for hosted and standalone editors, including Save As with an
older original-file write held through New, completion delivery after activation,
and another edit saved by the retained worker. Edited untitled work uses its own
Save As destination before the new empty project's form. Copy rescue invalidates
New. A new regression exposed disabled rescue controls when accepted state changed
after the form opened; the editor now remains usable while the gate is unresolved,
with the entered form retained for readiness or discarded on explicit cancellation.

Native evidence: built `editor_named_creation_audit` and ran it on Linux X11 at
1000×700 and 1600×1000 with isolated XDG preferences and injected folder/publication
callbacks. Each walkthrough typed 42 without Enter, chose New, entered a long
project name, selected a folder, failed publication once, retried, and activated
an owned empty project with fresh Undo. Both runs passed their exact saved-width,
published-project and control-bound assertions. Inspected all six screenshots:
name/folder form, retained publication error, and empty new editor at each size.
Labels and Create/Cancel/Browse controls fit, error text remains readable, and the
outgoing editor is visibly disabled while the form is ready. The long folder field
scrolls horizontally as before; no new styling was introduced.

Evidence is under `output/editor-named-creation-native/{1000x700,1600x1000}/`
(`run.log`, `0-named-form.png`, `0-publication-error.png`, `0-created.png`). The first
sandboxed launch failed to connect to DISPLAY=:1 (`XOpenDisplayFailed`); the approved
display-access runs succeeded. This checks the real eframe window/rendering and
input pipeline, not native OS folder-chooser layout or other operating systems.
Chooser cancel/collision/validation, held storage, proposal resolution and retry
are actual-input integration-test evidence rather than additional native scenarios.

Final verification passed: 305 tests across the library and 15 selected
integration targets (4 pre-existing helper tests remain marked ignored and
are invoked by their parent acceptance tests). The targets were
`editor_named_creation`, `editor_named_creation_publication`,
`editor_named_creation_edges`, all three `welcome_creation*` suites,
`project_menu_choices`, `project_menu_ui`, `pending_project_transitions`,
`automatic_open_transitions`, all three `close_project_*` suites,
`quit_after_save_as`, and `usability_cleanup_ui`. Full output is retained in
`output/issue-36-focused-tests.log`. Strict all-target/all-feature Clippy,
core-only all-target compilation, formatting and diff whitespace checks passed.
The native audit example is registered with `required-features = ["gui"]`.
Full repository-wide tests and release build remain with the factory runner.
No locked tests were changed in this resumed implementation; the coordinator's
accepted import-only harness correction was retained. No stale package artifact
mismatch occurred in this run.


## Issue #37 — active Save As destination (2026-12-23)

Native eframe/Glow rendering inspected at 1000×700 and 1600×1000 in both
Welcome-hosted and standalone editors. `examples/save_as_audit.rs` uses actual
pointer/key events, an injected destination chooser, a directory at the target
to force publication failure, and explicit retry. It independently reloads the
original (36 inches) and destination (42 inches). Captures are retained under
`.factory-out/native/save-as/{1000,1600}/{desktop,direct}/`:
`help.png`, `destination-error.png`, `now-editing.png`, `active-file.png`.

The success announcement now shows the filename first and the folder below in
the shared toolbar. Both remain readable with the long audit destination; normal
editing can replace the status while Project retains full file details and Copy
file location. The preservation help is visible beneath Save As. The Project
menu uses existing compact control spacing and a stable width; actions and
Advanced tools fit at the minimum size, with recents retaining their original
scrolling height. An attempted smaller recent-list viewport failed existing
reachability checks and was reverted. No test assertions were changed.

The existing `quit_audit` rescue scenario also ran at both sizes/hosts with
native X11 WM_DELETE_WINDOW delivery using `tools/run_quit_audit.py`'s helper.
Failure retained Try again / Save a copy; rescue showed the new destination and
cleared the pending exit; a later explicit close exited and released ownership.
Captures are under `.factory-out/native/rescue/{1000,1600}/{desktop,direct}/`.
The ordinary desktop display was unavailable; approved isolated Xvfb runs supplied
real native rendering. OS file-chooser layout and other operating systems were
not inspected. Close-project rescue, cancellation, ownership conflicts, aliases,
held writes, Undo/Redo and physical-work retention are covered by actual-input
and Session regression tests rather than separate native scenarios.

Verification: five locked feedback tests, 58 focused transition/Session tests,
and ten recent-picker/removal/history tests passed. Two existing subprocess
helper tests remain ignored as designed and are exercised by their parent tests.
Formatting, diff whitespace, strict Clippy for the locked test and new GUI-only
audit example, and headless example compilation passed. Full repository checks
and release build remain with the factory runner. USER_GUIDE's saving section
now describes the Project menu, keyboard commands, active destination, rescue
and using Save As before experimentation to preserve an earlier original.

## Issue #51 — plywood family catalog (2026-12-23)

Implemented and inspected the native Materials → Edit material details form at
1000×700 and 1600×1000. Evidence is in `.factory-out/native/1000/` and
`.factory-out/native/1600/`: `families.png`, `last-family.png`, `draft.png`,
`accepted.png`, `duplicate-error.png`, `invalid-error.png`, `hardwood.png`, the
saved `catalog-*.json` fixtures and `audit.log`. The GUI-only
`examples/plywood_catalog_audit.rs` injects actual pointer, wheel and keyboard
input into an eframe/Glow host and requests native viewport screenshots.

Reproduce after `cargo build --locked --example plywood_catalog_audit`:

```sh
env -u WAYLAND_DISPLAY xvfb-run -a -s '-screen 0 1000x700x24' target/debug/examples/plywood_catalog_audit 1000 700 .factory-out/native/1000
env -u WAYLAND_DISPLAY xvfb-run -a -s '-screen 0 1600x1000x24' target/debug/examples/plywood_catalog_audit 1600 1000 .factory-out/native/1600
```

Both native walkthroughs passed: scroll through forty long family names, edit
with keyboard and Tab, create/apply a measured variant without buying offers or
project defaults, reject equivalent-unit duplicates and zero/negative/malformed
actual thickness, cancel new/changed definitions, browse and reopen settings
repeatedly, and select hardwood details. Saved-file reload equals the accepted
project. Native assertions independently verify 3/4-inch nominal against
23/32-inch actual = 18.25625 mm and unchanged profiles, rooms and buying stock.
The locked actual-input tests additionally apply a rename to only family 39 and
exercise invalid nominal inputs and correction after cancellation.

Inspected native captures against the established compact settings controls and
the approved walnut Shaker concept: readable dark headings, green primary action,
light bordered controls and red validation. Long dropdown names truncate with
full hover text available; the selected family and editable name stay distinct.
Variant fields align without collision. The form and selector scroll separately;
Apply/Cancel, error text and Done remain outside the form's clipped viewport.
Hardwood buying controls remain accessible. There are no inactive color controls.

The first focused test run exposed a clipped Done button at 1000×700; reserving
110 pixels for the family footer fixed it. Native launches initially needed the
Wayland variable removed and permission to bind Xvfb's local socket. Two audit
fixture issues were corrected: text entry and Tab must use separate frames, and
repeat runs need unique file paths because startup intentionally opens an
existing saved file. These were diagnosed failures, not reruns of flaky tests.

Checks actually completed: all four locked tests; 137 existing tests across
`plywood_family_catalog`, `catalog_cleanup`, `usability_cleanup_ui` and
`automatic_project_save_ui`; two new draft validation/exact-preservation unit
tests; `make check-format`; strict all-target/all-feature Clippy;
`cargo check --locked --no-default-features --examples`; `git diff --check`;
and `python3 -m unittest discover -s tools/tests` (four tests). `make verify`
passed formatting and Clippy but was terminated with exit 143 while compiling
the all-feature tests, without a reported test failure. Its full test suites and
release build remain for the factory runner; this entry does not claim they passed.

### Issue #51 review follow-up — accepted material edits (2026-12-23)

Family drafts now distinguish explicitly edited actual thicknesses from untouched
fields and retain the accepted measurement baseline. Untouched rows display and
preserve current Material details measurements. A conflicting intervening edit
produces an inline message explaining how to cancel/reselect and review the
accepted thickness. The draft baseline resets only after the normal Session
proposal/review path has accepted the submitted family and measurements.

Added `tests/plywood_catalog_accepted_edits.rs` with three actual-input regressions:
immediate Material details editing followed by a family-only rename/Apply at both
sizes, conflicting explicit edits retaining the accepted saved file, and repeated
Apply refreshing the baseline without reselecting. All three pass, including
saved-file reload checks. The four locked tests remain unchanged and pass.

Rebuilt and reran the native audit at both 1000×700 and 1600×1000. Both passed;
fresh captures, saved fixtures and logs are in `.factory-out/native/{1000,1600}`.
Inspected draft, long-name and duplicate-error captures at both sizes: readable
controls, separate scrolling form, fixed Apply/Cancel/Done, and clear footer wording
that distinguishes family drafts from immediate material edits. Initial sandboxed
launches failed with XOpenDisplayFailed; the same commands succeeded after approved
local display-socket access. This was a launch-permission issue, not a flaky test.

Fresh verification: formatting and strict all-target/all-feature Clippy passed;
the complete all-feature suite passed (825 tests, 18 existing ignored tests),
including the locked tests and existing catalog/autosave/GUI regressions.
`make test-headless` passed (463 tests, 8 existing ignored tests).
`python3 -m unittest discover -s tools/tests` passed all four factory checks.
`git diff --check` passed. Full output is retained in `.factory-out/verify.log`
and `.factory-out/python-checks.log`.
`make build` then completed successfully (optimized release build), so this fresh
`make verify` run completed all five required stages with exit status 0. This
supersedes the previous attempt's incomplete verification record above.

## 2026-12-24 — issue #57 illustrative wood appearance

Native evidence is retained in `output/ui/wood-appearance/{1000,1600}` rather than
`.factory-out`. The `wood_appearance_audit` example exercises actual pointer and
keyboard input with 1000×700 and 1600×1000 native windows. The smaller walkthrough
was completed in wall/editor and end-view segments; the larger walkthrough ran
through all steps. Captures include coordinated walnut, mixed light plywood/dark
hardwood, cabinet selection, open shelves, long family names, buffered family and
material color drafts, an explicitly blue-gray applied island end panel, and a
missing thickness variant. Main elevation dimensions, grain, Shaker outlines,
pulls and green selection remain readable. Family and material color controls
fit/scroll with visible actions at both sizes. Missing variants retain project
checks despite their usable illustrative colors. Existing narrow island-end
captions still truncate/crowd; this appearance change does not alter that layout.

The audit initially omitted selecting a family before editing its color, then
attempted an applied panel at zero offset, where its thickness exceeded the island
boundary. Both fixture mistakes were corrected without weakening production
validation. Sandbox launches could not connect to Wayland/X11; approved X-display
access enabled the native runs. These were harness/access failures, not flaky
application tests. Earlier partial captures and logs remain alongside final ones.

The actual exported workshop wall-layout page was rendered with Poppler and
inspected (`output/ui/wood-appearance/print-elevation.png`). It retains the existing
neutral schematic print artwork and receives neither selected appearance colors
nor grain textures. Automated tests compare print scene geometry before/after
appearance edits. The added solid-render test checks configured color without a
texture; the locked tests verify shared texture reuse on repaint.

All four locked appearance tests pass. Additional tests cover mirrored explicit
end-panel materials/no-texture rendering and an open family editor after Undo.
The schema bump also updates exact current-version assertions in existing tests;
the older plywood-default and house-wall fixtures now omit the physical appearance
field that their frozen schemas predate. No migration/physical assertions were removed.
Previous v22 project and v12 cabinet schemas were checked byte-for-byte against
the former current schemas. Formatting, strict all-target/all-feature Clippy,
focused catalog/elevation/migration tests and the full headless suite pass
(508 passed, 8 existing ignored). Full all-feature verification and the release
build were attempted but interrupted by SIGTERM. All all-feature test targets
were then covered across the initial run and bounded follow-ups: 870 passed,
17 existing ignored, with no unresolved failures. The final usability target
passed all 121 tests. `test-coverage.json` maps every target to its final result.
The release build remains for the factory runner. See the retained check logs
for commands and outcomes; no uninterrupted `make verify` success is claimed.

### Issue #57 review follow-up — exposed hardwood frames (2026-12-24)

The elevation now projects the calculated `frame-stile` and `frame-rail` parts
with the effective Frame appearance before painting fronts/openings. This covers
outer framing and internal dividing members without recoloring the case or
shelves. Finished part extents, cabinet base offset and the existing shared grain
are reused; fabrication geometry and hardware drawing are unchanged.

The new `exposed_face_frames_are_independent_of_case_and_shelf_appearance` unit
test first reproduced the exposed-frame defect. It now checks all four exposed
outer members beside open shelves and overlay doors, independently changes Case
and Frame colors, and confirms that the open shelf remains plywood. The fixture
explicitly specifies its 30-inch height to match its independently placed probes.
The locked acceptance tests were not edited.

Fresh native captures and logs are retained under
`output/ui/wood-appearance/review/{1000,1600}`. The display required approved
socket access after the sandboxed launch reported `XOpenDisplayFailed`; this was
an access failure, not an intermittent application test failure.

Both complete native walkthroughs passed. Inspected fresh coordinated-walnut,
mixed-wood, selected/open-shelf and catalog-draft captures: the open cabinet's
outer frame remains dark hardwood against light plywood backs/shelves, with
readable green selection, dimensions, Shaker seams and pulls. Long names and
illustrative color controls remain readable with their existing scrolling.

`make build` completed successfully on this final production change:
`Finished release profile [optimized] target(s) in 1m 14s` (exit 0), retained in
`output/ui/wood-appearance/review/release.log`. `make test-headless` passed
508 tests with 8 existing ignored tests (`review/headless.log`). The prior
incomplete-release statement above is superseded by this successful build.

Final verification: `make test` completed successfully with 877 passed,
18 existing ignored, and zero failures, including all four locked appearance
tests, the new exposed-frame regression, catalog/elevation tests and the full
121-test usability target (`review/all-features.log`). Formatting and strict
all-target/all-feature Clippy passed in `review/verify.log`; final formatting
also passed in `review/format.log`. `git diff --check` passed. The frozen project
v22 and cabinet v12 schemas were checked byte-for-byte against their former
current schemas and remain identical.

The initial combined `make verify` was interrupted by SIGTERM during all-feature
testing after compilation, with no test failure reported. The separate complete
`make test`, `make test-headless` and `make build` runs above all exited 0. Every
required verification stage now has successful evidence on the final change;
this does not claim the initial combined invocation completed uninterrupted.

### Issue #57 review follow-up — opaque wood shading (2026-12-24)

Replaced alpha-changing gamma multiplication for backs and Shaker centers with
RGB-only shading that retains opaque coverage. The shared texture and solid
fallback now fully obscure the underlying Case/Frame appearance.

Added `shaded_back_and_shaker_center_do_not_blend_underlying_wood`: it composites
actual cabinet painter layers at an unobstructed interior point for open backs,
doors and drawers, with a constant opaque texture and without texture. Changing
the underlying case/frame from red to green must leave the selected blue surface
unchanged. It reproduced the original back leak before the fix. During test
development the fixture was corrected to explicitly color the independently
selected MDF door/drawer materials as well as the plywood back; the initial
fixture only colored the back. No locked tests were changed.

Checks run in this follow-up: all 157 library tests; all four locked
`wood_appearance` tests; `wood_appearance_history`; 15 tests across
`plywood_family_catalog`, `plywood_catalog_editor`,
`plywood_catalog_accepted_edits`, and `elevation_interaction`;
`make check-format`; `make lint`; and `git diff --check`, all passed. The runner
will rerun the full suite/headless/release checks; this follow-up does not claim
to have rerun those slower checks.

Fresh native screenshots are under `output/ui/wood-appearance/opacity/{1000,1600}`.
Display access required escalation after Wayland/X11 sandbox connection failures.
Inspected the fresh mixed-wood 1000×700 and selected coordinated-walnut 1600×1000
views: dimensions, selection, grain, recessed panels, shelves and pulls remain
readable.

The 1000×700 audit reached its final PASS before process shutdown returned 143.
The 1600×1000 audit received SIGTERM during the hardwood-draft capture (that PNG
is incomplete); its prior walnut, mixed, selected, shelves and family captures
are retained. A separate `--ends-only` run completed the remaining applied-panel
and missing-variant steps and reported PASS. Inspected its applied-panel capture.
These are not claimed as two uninterrupted exit-zero full native audit runs.

## Issue #59 — project/type plywood defaults and new sheet drafts (2026-12-24)

The initial captures below are retained historical evidence. Coordinator review
rejected their dense defaults layout; the contextual-layout verification below
supersedes those defaults and owner-summary inspections.

Native eframe/Glow actual-input audit: `examples/project_material_settings_audit.rs`.
Built with `cargo build --locked --example project_material_settings_audit` and ran
under `env -u WAYLAND_DISPLAY xvfb-run -a -s '-screen 0 WIDTHxHEIGHT x24'`
(with the actual screen arguments `1000x700x24` and `1600x1000x24`). Display
access required sandbox escalation after `XOpenDisplayFailed`; no display failure
is counted as a UI pass. Native screenshots are retained outside `.factory-out`:

- `output/ui/project-material-settings/final/{1000,1600}/`: unseeded standard
  project, Materials defaults, open family RGB picker, fresh sheet draft,
  accepted sheet, cancelled thin-sheet draft, open hardwood picker.
- `output/ui/project-material-settings/owners/1000/`: fourteen logical two-module
  bookcases, inline **12 affected / 2 custom**, cancellation and routine Apply.
- `output/ui/project-material-settings/partial/1600/`: partial imported back pin,
  inline **13 affected / 2 custom**, cancellation and routine Apply.
- `output/ui/project-material-settings/1000/`: retained first-run evidence;
  the audit incorrectly requested legacy `poplar` in a standard project that uses
  `walnut34`. Corrected the audit fixture; no production failure was suppressed.

Inspected defaults, owner summaries, creation fields and open picker screenshots.
Compact rows keep family/effective/source labels together; footer summaries,
Apply/Cancel and Done fit at minimum size. The scrolling form keeps new material
name, grain, allowance and exact nominal/actual inputs reachable. The opaque RGB
picker fits both screens and avoids offering an alpha channel that cannot be saved
in #RRGGBB. Existing materials/stocks and revisions remain unchanged while browsing
and cancelling. The native audit asserts new-sheet identity, exact 23/32-inch
(18.25625 mm) thickness, unchanged existing materials/stocks, and complete equality
of saved/reloaded Project bytes with accepted state. The thinner draft creates
nothing. Screenshot capture is observational, not an acceptance operation.

The seven locked tests send actual egui inputs at both sizes through Session.
They additionally cover role inheritance/provenance, independent accepted changes
while sparse drafts are open, physical-work review/cancel/history, exact variant /
missing-offer / price repair navigation, unknown nominal requirements, actual SV
picker input with Apply/Cancel, edging metadata preservation without an inactive
control, invalid/removable drafts and switching back to existing material.
The final focused command ran all seven plus `plywood_catalog_editor`,
`wood_appearance`, `cabinet_type_plywood`, `cabinet_type_plywood_reporting`,
`cabinet_type_plywood_edges`, `cabinet_plywood_overrides`,
`plywood_buying_diagnostics`, `plywood_buying_scopes`, `catalog_cleanup`, and
`automatic_project_save_ui`: **52 tests passed** (`/tmp/issue59-focused-final.log`).

Repaint/cache audit: `DefaultsDraft.preview` is retained until a draft field changes
or `Session::preview_is_current` rejects its Session identity/revision. Apply builds
from the current accepted Project plus sparse fields, never from a stale full draft.
Family/type provenance uses the same `plywood_default_selection` as construction.
Buying diagnostics run in `report_jobs::execute`, after captured report calculation;
settings only reads `cached_reports(true)`, keyed by Session/revision. Catalog repair
acceptance changes that key. No settings repaint directly calls the cutting optimizer
or `plywood_buying_diagnostics`. The candidate used to draw all rows is cloned once
per repaint, then refreshed only on a changed field.

### Contextual defaults correction and final verification

The final native eframe/Glow runs use
`output/ui/project-material-settings/contextual-final/`: `1000/` and `1600/`
contain the five-row landing screen, selected Bookcases part editor, settled
family/hardwood RGB popups, unseeded new-sheet draft, accepted sheet and cancelled
thin draft. `owners-1000/owner-summary.png` shows **12 affected / 2 custom**;
`partial-1600/owner-summary.png` shows **13 affected / 2 custom**. All four
walkthroughs exited 0. The native example waits 24 frames between actions so
popup animation settles before capture. Initial sandbox display access failed
with XOpenDisplayFailed; the authorized Xvfb runs supplied the native evidence.

Inspected the actual final captures at both sizes. All five general choices are
visible together, with bounded names, effective values and source labels. One
Part choices action selects only its scope and scrolls toward that editor; the
remaining part rows are reachable by ordinary scrolling at minimum size.
Diagnostics follow the choices. The footer shows only nonzero impact categories,
green Apply, Cancel and Done without clipping. Open RGB popups fit on-screen,
and the footer distinguishes buffered family/color edits from immediate details.
Creation retains separate measured material identity, exact nominal/actual facts,
and existing materials/stocks. Native Apply/save/reload and thin-draft cancellation
assertions passed. Tests separately exercise actual picker color changes and
physical-work review/history, including cancellation.

On final production source, the seven locked tests and all ten retained regression
targets passed: **52 tests**, log `/tmp/issue59-contextual-regressions.log`.
The first layout iteration failed the visibility/unknown-nominal text checks;
moving effective/source labels into the compact row fixed the cause. The accepted
locked tests were not edited. Cached preview/report-worker behavior described
above is retained: part-editor navigation does not invalidate the change preview,
and accepted Session identity/revision changes do.

Final-source `make test-headless` passed (514 passed, 8 existing ignored protocol
helpers; `/tmp/issue59-contextual-headless.log`). `make build` passed with the
optimized release executable (`/tmp/issue59-contextual-build.log`). These ran
sequentially after focused tests and native audits. `cargo fmt --all -- --check`
and `git diff --check` also passed. The runner owns the complete all-feature suite
and independent review; those are not claimed as implementation-step evidence.

Additional all-target/all-feature Clippy check passed with warnings denied
(`/tmp/issue59-contextual-clippy.log`). It first identified a collapsible price-repair
condition; that behavior-preserving cleanup and the native harness's equivalent
conditional cleanup were applied. All seven locked tests then passed again
(`/tmp/issue59-final-acceptance.log`), followed sequentially by successful
`make test-headless` and `make build` on the final source
(`/tmp/issue59-final-headless.log`, `/tmp/issue59-final-build.log`).

### Resumed adjudication: accepted baseline and Construction navigation

The approved nonlocked `usability_cleanup_ui` updates follow the compact Materials
heading/general choices and the Construction fallback route. Only the superseded
heading/location expectations and selector scrolling changed; geometry, calculated
parts, accepted-project equality, persistence, Undo and background-delete assertions
remain. The three factory-locked files were not edited.

`FamilyDraft::candidate` now reads existing material thickness from the accepted
Project, not earlier variant-row mutations. The original same-material conflict
unit test passed (`/tmp/issue59-accepted-baseline.log`), and all three
`plywood_catalog_accepted_edits` tests retain external-edit rejection and baseline
refresh protection. The first updated usability run exposed duplicate
`settings.profile` widget IDs on Construction (120 passed, one failed). The fallback
editor now reuses the method selected above the recipe fields. This was a concrete
production defect, not a flaky failure. Both affected navigation tests then passed.

Final-source focused command:

```sh
cargo test --locked --all-features --test project_material_settings --test plywood_catalog_editor --test wood_appearance --test cabinet_type_plywood --test cabinet_type_plywood_reporting --test cabinet_type_plywood_edges --test cabinet_plywood_overrides --test plywood_buying_diagnostics --test plywood_buying_scopes --test catalog_cleanup --test automatic_project_save_ui --test plywood_catalog_accepted_edits --test usability_cleanup_ui
```

All **176 tests passed**, including seven locked acceptance tests and all 121
usability tests (`/tmp/issue59-resumed-focused.log`). `make test-headless` passed
with **514 passed, 8 existing ignored helpers** (`/tmp/issue59-resumed-headless.log`).

Fresh native eframe/Glow Construction captures are in
`output/ui/project-material-settings/resumed-construction/{1000,1600}/`:
`construction.png`, `construction-methods.png`, and `construction-fallback.png`.
Built `cargo build --locked --example project_material_settings_audit`, then ran
`env -u WAYLAND_DISPLAY xvfb-run -a -s '-screen 0 WIDTHxHEIGHTx24' target/debug/examples/project_material_settings_audit WIDTH HEIGHT OUTPUT construction`
at 1000×700 and 1600×1000. Both exited 0 and asserted accepted Project equality
after method browsing. The sandboxed first launch failed with XOpenDisplayFailed;
authorized display access supplied the actual captures. Inspected the single method
selector, its open popup, and selected-method fallback dropdown: controls fit,
remaining fallback rows scroll, and Done remains reachable. Logs:
`/tmp/issue59-native-construction-1000.log` and
`/tmp/issue59-native-construction-1600.log`.

The earlier `contextual-final` Materials/defaults, picker, owner-summary and
new-sheet captures remain applicable because those rendered paths did not change.
Reinspected retained defaults at both sizes, the minimum-size open picker and sheet
creation form, optional part choices, and the 12/2 summary during this continuation;
these are retained captures, not newly executed creation walkthroughs.

Sequential final-source `make build` passed with the optimized release executable
(`/tmp/issue59-resumed-build.log`). `cargo fmt --all -- --check` and
`git diff --check` passed. No complete all-feature suite, Clippy run or independent
review is claimed for this continuation; those remain the factory runner's gates.

### CI continuation: autosave clock replacement

The five CI failures in run `51599301197` timed out waiting for the first held
publication. The scheduler retained `last_tick` from its original elapsed clock
when `set_autosave_clock` installed a zero-based test clock after opening the
editor. Startup crossing one second therefore prevented the injected 1000 ms
tick from dispatching. This explains the machine-speed dependency; it was not
fixed by rerunning until green or increasing a timeout.

Before the fix, all five saving targets passed at ordinary local speed
(`/tmp/issue59-saving-before.log`). Constraining the unchanged Close test to CPU 0
alongside three busy processes reproduced the exact CI timeout on both attempts
(`/tmp/issue59-saving-constrained-before.log`). A new actual-input regression
models the prior clock reaching 30 seconds before replacement and failed with
the same dispatch timeout (`/tmp/issue59-clock-red.log`). Its companion verifies
held ownership, no duplicate publication, actionable failure and explicit retry.

Clock replacement now rebases only the scheduler tick into the new time domain;
it retains in-flight jobs, destination reservations and failures. Both new tests
pass at both viewport sizes, with the periodic-save test covering both native
hosts (`/tmp/issue59-clock-green.log`). No existing or factory-locked tests changed.

No rendered behavior changed in this continuation. Reinspected the retained
`contextual-final/{1000,1600}/defaults.png`, minimum-size `open-color-picker.png`,
`new-sheet-draft.png`, `bookcase-parts.png`, `owners-1000/owner-summary.png` and
`partial-1600/owner-summary.png`. These remain prior native captures, not new
native runs: five general choices fit, the RGB popup is onscreen, the creation
form has reachable Apply/Cancel, and summaries show 12/2 and 13/2 respectively.

After the fix, each of the five exact CI failures passed **twice** with the same
CPU-0/three-busy-process constraint: 10 successes, zero failures
(`/tmp/issue59-saving-constrained-after.log`). Then the combined focused command
passed **195 tests** (`/tmp/issue59-ci-focused.log`):

```sh
cargo test --locked --all-features --test autosave_clock_replacement --test close_project_gate --test editor_named_creation --test quit_after_save_as --test quit_safe_saving --test save_as_destination_feedback --test project_material_settings --test plywood_catalog_editor --test wood_appearance --test cabinet_type_plywood --test cabinet_type_plywood_reporting --test cabinet_type_plywood_edges --test cabinet_plywood_overrides --test plywood_buying_diagnostics --test plywood_buying_scopes --test catalog_cleanup --test automatic_project_save_ui --test plywood_catalog_accepted_edits --test usability_cleanup_ui
```

Sequential final-source `make test-headless` passed **514 tests**, with eight
existing ignored helpers (`/tmp/issue59-ci-headless.log`). `cargo fmt --all --
--check` and `git diff --check` passed. No complete all-feature suite or independent
review is claimed for this continuation; those remain factory gates.

Sequential final-source `make build` passed with the optimized release executable
(`/tmp/issue59-ci-build.log`). The continuation changed no layout, schema, Session
identity/revision guard, existing test, or protected factory file.

## Issue #60 — cabinet Details plywood (2026-12-24)

Continued the preserved implementation and the coordinator-adjudicated locked
input tests. Details now uses EffectiveConstruction for family/material and
per-role provenance, ConstructionOwner::root for the target, and the existing
Session whole/role preview operations. Sparse pending choices rebase on the
current session/revision; whole replacement/reset clears exceptions, while role
edits retain partial inheritance. General replacement and role Inherit are
explicit selections even when their displayed value was already selected (this
also clears imported direct material pins). Validation is shown before Apply.
Existing started-work review remains the acceptance boundary.

The shared selector uses the compact appearance spacing inside a stable Details
UI scope. This keeps the existing bookcase height controls usable; an earlier
full-density insertion and an intermediate relocation changed the scroll geometry
and failed the retained bookcase input test. A temporary diagnostic copy recorded
the clipped height control; it was removed after fixing the layout. Existing and
locked test files were not weakened or edited. Repairs now filter cached whole-
project diagnostics by the selected logical owner, excluding supporting bases and
other cabinets. Report calculation still runs only through cached_reports(true)
and the existing background report jobs, not synchronously in Details repaint.

### Actual-input verification

The final combined command passed **50 tests**, including all five locked tests
and two added edge checks. Log: `/tmp/issue60-regressions-verified.log`.

```sh
cargo test --locked --all-features --test cabinet_material_details --test cabinet_material_details_edges --test cabinet_plywood_overrides --test cabinet_plywood_edges --test project_material_settings --test plywood_catalog_editor --test plywood_buying_diagnostics --test plywood_buying_scopes --test bookcase_ui --test automatic_project_save_ui
```

Coverage includes absent optional fields; browsing/Cancel and saved-state equality;
general and back-only choices; distinct drawer sides/bottoms and door/drawer panels;
whole reset and imported pins; regenerated modules and supporting-base independence;
stale drafts preserving accepted catalog edits; started-work review, Cancel and
Undo/Redo; exact missing nominal observation through Select All/Copy; usable variant,
offer and price repair navigation; and unknown nominal alternatives. Added tests
exercise explicit Inherit on a direct imported pin and unrelated-owner diagnostic
exclusion. Session/application regressions retain physical dimensions and history.

The first focused invocation reused a pre-existing compiled library without the
Details control strings despite their presence in source. A forced source rebuild
compiled the implementation and passed the five locked tests. Later failures were
reproducible layout regressions described above, not ignored flaky tests.

### Native evidence

Built `cargo build --locked --example cabinet_material_details_audit` and ran the
example in isolated Xvfb displays with `WAYLAND_DISPLAY` unset and
`LIBGL_ALWAYS_SOFTWARE=1`. Sandbox display connection failed; approved display
access enabled the actual native renderer. The example supplies pointer and Tab
keyboard events and checks accepted Project equality during browsing/cancellation,
back-only acceptance, whole replacement/reset and unchanged supporting-base data.

Inspected these retained captures (all outside `.factory-out`):

- `output/ui/issue60/final/{1000,1600}/choices/`: collapsed Details, long-name back
  dropdown/draft, back/general accepted state, buffered reset and accepted reset.
  Both native runs exited 0. Full-name dropdowns remain readable; selected names
  truncate with hover text, per-role source stays legible, and cabinet actions
  remain fixed. General Apply/Cancel fit at 1000×700; the expanded role list uses
  the existing deliberate Details scrolling to reach its remaining roles/actions.
- `output/ui/issue60/final/1000/{variant,offer,price}/repair-editor.png`: existing
  Materials family editor and filtered stock editor. Family Apply/Cancel and Done
  fit the minimum window; absent offers retain the usable + Stock/offcut action.
  All three native scenarios exited 0 and navigation preserved accepted state.
- `output/ui/issue60/final/1600/variant/repair-editor.png` and
  `output/ui/issue60/final-remaining/1600/offer/repair-editor.png`: same wide-window
  repair destinations, both exit 0. The first multi-scenario process received
  SIGTERM during the wide offer capture; the separate completed run is retained
  alongside that interrupted log, not substituted silently.
- `output/ui/issue60/targets/{1000,1600}/price/repair-target.png`: exact selected
  stock's purchase-unit dropdown and unchecked Price entered state. Both scenarios
  exited 0, with no record or price created by navigation. Blank price remains
  unknown. Variant captures in this first targets run overscrolled because the
  audit driver sent wheel input on successive animation frames; the driver now
  waits for native scrolling to settle before another click.

The native walkthrough checks layout and selected edit/repair flows; the complete
regeneration, imported-pin, stale-repair and physical-work assertions above are
actual-input integration tests, not claims of additional native screenshots.
No printed-document layout changed in this ticket.

The corrected native driver captured
`output/ui/issue60/settled/{1000,1600}/variant/repair-target.png`; both runs exited
0. Inspected the exact 3/4-inch missing variant, blank actual-thickness field and
existing-sheet/create-sheet choices, with family Apply/Cancel visible at both
sizes. This correction changes only the audit's input timing, not the UI.

`make test-headless` passed **514 tests**, with eight existing ignored helpers
(`/tmp/issue60-headless-verified.log`). An earlier attempt found the new native
example missing its `required-features = ["gui"]` declaration; adding that normal
Cargo example declaration fixed headless compilation. `make check-format` and
`git diff --check` passed. The full all-feature suite, full lint and independent
review remain factory gates; this implementation step does not claim those runs.

Final-source `make build` passed with the optimized release executable in 1m09s
(`/tmp/issue60-build-verified.log`). The prior release invocation received SIGTERM
without a compiler diagnostic; no success was claimed for it. The completed build
ran separately from tests. Final `make check-format` and `git diff --check` passed
(`/tmp/issue60-format-final.log`). No commit, push, issue update or PR was made.


### Issue #60 continuation: choice origin and final verification

The preserved correction exposes the winning cabinet choice and its origin from
`EffectiveConstruction::cabinet_selection`; the existing resolver consumes the
same result. No persisted schema or second inheritance algorithm was added.
Whole plywood displays only the logical root's general selection. Role pickers
show explicit root/member role choices, including display-only Custom material
pins; roles following a general choice show Inherit alongside their effective
material/source. The collapsed summary explicitly identifies Boxes / shelves.

The five unlocked edge tests now cover direct root material pins, winning member
family/material pins, general walnut plus Case oak, root general masking obsolete
member pins, intended-role reset, and draft reset/Cancel restoration. Browsing
and Cancel leave accepted state unchanged. The five locked tests were preserved.

On continuation, the complete focused/regression command above passed **53 tests**
(`/tmp/issue60-resumed-regressions.log`). This includes all five locked tests and
all five edge tests. No test failed during this resumed run.

Reviewed the retained final-origin native captures under
`output/ui/issue60/origin/{1000,1600}/{mixed,pin-root,pin-member,pin-family}/`.
All eight scenario logs end with PASS (the minimum mixed run is in
`/tmp/issue60-origin-1000-mixed-authorized.log`; the other seven use
`/tmp/issue60-origin-{width}-{scenario}.log`). Thus the interrupted worker had
completed these native runs before termination; they did not require rerunning.
This continuation inspected mixed-role, imported-pin, family dropdown and reset
captures at both sizes, rather than claiming new captures. Whole walnut remains
distinct from Case oak; inherited backs show Inherit/effective walnut. Root and
member direct pins show Custom: Catalog sheet. The long family name is readable
in its popup and truncated with hover in the bounded picker. Role controls scroll
inside Details, while Close and Duplicate/Delete remain fixed. Reset previews
show inherited values without accepting changes. Existing native repair and
ordinary editing evidence is retained in the preceding section.


Final-source continuation checks completed sequentially: `make test-headless`
passed 514 tests with eight existing ignored helpers
(`/tmp/issue60-resumed-headless.log`), then `make build` passed
(`/tmp/issue60-resumed-build.log`). `make check-format` and `git diff --check`
also passed. No production source changed during these runs. The full all-feature
suite, lint and independent review remain the runner's gates. No locked test,
protected factory file, commit, branch or remote state was changed.

### Issue #60 continuation: inspector layout regressions

Reproduced all three gates-5 failures on the preserved source: the reopened drawer
rail choice was missing, opening Drawer sizes did not reveal its first field at
1000×700, and Replace cabinet layout was clipped on selection. Baseline evidence:
`/tmp/issue60-reproduce-usability.log` (119 passed, two failed); the exact
`elevation_interaction` rail test also failed before editing.

Moved the ordinary plywood editor after dimensions, layout replacement and drawer
sizes, before deeper optional settings. Bookcase/full-height/component editors
also retain their basic controls first. The summary combines Boxes / shelves and
the material name on one bounded line; source and editing semantics are unchanged.
No existing widget identities, disclosure behavior, Session operations or locked
tests were changed. The existing regressions exercise the placement correction.

An intermediate move to the end of all controls passed both existing regression
targets but hid the unknown-nominal explanation required by the locked repair test.
Compaction alone retained the rail/disclosure regressions. Measured the actual
minimum viewport (378 pixels high) and found upper dimensions already fill it.
The final placement therefore keeps a short unknown-nominal warning above basics,
using the same cached background buying diagnostic and logical-owner filter;
the full explanation and working repair action remain in materials. This is not
an inheritance calculation or a new synchronous report job. Temporary diagnostic
test copies were removed; original assertions remain intact.

Final product-source verification passed 134 tests in
`/tmp/issue60-layout-final-focused.log`:

```sh
cargo test --locked --all-features --test cabinet_material_details --test cabinet_material_details_edges --test elevation_interaction --test usability_cleanup_ui --no-fail-fast
```

All five locked tests, five edge tests, three elevation tests and 121 usability
tests passed. The retained eight-target command from the preceding section
(excluding the two material Details targets already run) passed another 43 tests
in `/tmp/issue60-layout-retained.log`. No intermittent failure was discarded;
failures during development were the reproduced clipping regressions and the
specific intermediate-placement limitations described above.

The native audit now also opens ordinary Drawer sizes, chooses Full width,
reopens the menu, returns to Auto and checks that only that rail choice and the
expected revision changed. The first version of this new audit incorrectly
expected whole-Project equality after two intentional accepted edits; it failed
because the revision advanced. Its corrected checks validate each transition
and then preserve exact equality throughout material browsing/Cancel. Original
failure logs are retained in `output/ui/issue60/layout/initial-drawer-audit/`.

Refreshed actual native eframe/Glow captures at **1000×700** and **1600×1000**:
`output/ui/issue60/layout/{1000,1600}/{drawers,choices,mixed,pin-member,unknown,variant}/`.
All 12 scenario runs exited 0 and printed PASS. Built with
`cargo build --locked --example cabinet_material_details_audit`, then ran with
`env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s '-screen 0 WIDTHxHEIGHTx24' target/debug/examples/cabinet_material_details_audit WIDTH HEIGHT OUTPUT [MODE]`.
The choices scenario omits MODE. Logs are `/tmp/issue60-layout-native-{width}-{scenario}.log`.
Initial sandbox XOpenDisplayFailed required display access; all successful runs
used isolated Xvfb displays. No production renderer was replaced by test painting.

Inspected native drawer basics/disclosure/reopened rails and material editing,
mixed whole/role choices, direct imported member pins, unknown-nominal warnings
and exact missing-variant inputs at both sizes. Basic name/dimensions and Replace
cabinet layout are prominent; the disclosure brings its first controls into view.
Material editing scrolls deliberately, with visible Apply/Cancel in the whole
editor and fixed Close/Duplicate/Delete actions. Long names truncate in bounded
selectors and remain complete in the popup. Whole walnut stays distinct from
Case oak; Back follows general walnut via Inherit. The imported member back shows
Custom: Catalog sheet without browsing changes. Unknown nominal is visible on
selection; its repair action opens role choices without accepting edits. The
variant route opens an exact 3/4-inch nominal draft with blank actual thickness,
existing/create-sheet choices, and visible family Apply/Cancel at both sizes.
Native material choices include Tab input, back-only/general/reset acceptance,
Cancel and supporting-base equality checks. Existing native offer/price evidence
remains above; final actual-input tests reverified those routes too.

`make check-format` and `git diff --check` passed after the final audit edits.

Final-source `make test-headless` passed **514 tests**, with eight existing ignored
helpers (`/tmp/issue60-layout-headless.log`). It ran after native audits completed;
release compilation followed sequentially in the same target directory.
`make build` passed on final source (`/tmp/issue60-layout-build.log`). All required
implementation checks are complete. Full lint/all-feature factory gates and
independent review remain the runner's responsibility. No commit, push, branch,
protected factory path or locked acceptance test was changed.

## Issue #61 — contextual sheet buying offers (2026-12-24)

The existing stock fields now run inside an ID-scoped contextual draft when
opened from an accepted family variant or a plywood repair. Apply merges changed
and added offers into the latest accepted project; unrelated accepted changes
survive, and conflicting edits to the same offer require reopening. Cancel,
Done, the settings title-bar close and session replacement discard the draft.
Removal uses the existing Session guards on the click and rechecks on Apply.
No purchasing model, schema, cabinet supplier override or repaint calculation
was added. Generic stock editing remains immediate. The contextual heading shows
actual thickness to disambiguate identically named physical variants.

Final focused command (all **60 tests passed**):

```sh
cargo test --locked --all-features --test variant_buying_offers --test project_material_settings --test cabinet_material_details --test cabinet_material_details_edges --test plywood_catalog_editor --test plywood_buying_diagnostics --test plywood_buying_scopes --test catalog_cleanup --test physical_stock_history --test automatic_project_save_ui
```

Log: `/tmp/issue61-focused-final.log`. This includes all four locked tests and
actual pointer/keyboard input at 1000×700 and 1600×1000. The purchasing fixture
independently requires two sheets shared by two cabinets, then bills one package
of two; unknown, zero and CAD 65.25 remain distinct. It also covers repeated
browsing, accepted-state rebasing, owned/referenced removal guards, canceled
removal, saved state and session replacement. Two historical repair assertions
now click Apply after Add; their exact target-ID assertions remain in force.
The locked Rust test and locked native checklist were not edited.

Native build and commands, run sequentially after compilation:

```sh
cargo build --locked --example variant_buying_offers_audit
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/variant_buying_offers_audit 1000 700 /tmp/issue61-acceptance/1000x700
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/variant_buying_offers_audit 1600 1000 /tmp/issue61-acceptance/1600x1000
```

Both exited 0 and printed PASS. Logs are `/tmp/issue61-acceptance-small.log` and
`/tmp/issue61-acceptance-large.log`. Native execution required approved display
access; the ordinary sandbox could not connect to Wayland or X11. The successful
runs used isolated Xvfb displays and the real eframe/Glow renderer.

Retained artifacts: `output/ui/issue61/{1000x700,1600x1000}/`, outside
`.factory-out`. Each contains `mixed-project.cabinet.json`, native screenshots
and a `print/report-revision-7-*/` export containing workshop, labels, cut maps,
machining-reference PDFs and accompanying schedules. These ignored local output
files are available for coordinator inspection, not committed repository assets.

The native walkthrough starts with the standard project catalog and two upper
cabinets. Through the family creation fields it creates two distinct, identically
named Measured walnut sheets: nominal 3/4, actual 23/32, and nominal 1/4, actual
7/32. It adds 48×96 unknown-price and 60×120 CAD 65.25/package-of-two offers for
the thick material, and a CAD 0.00 offer for the thin material. It reopens the
configured variants, cancels added/removed draft offers, checks Done and title-bar
close, and follows a used-sheet missing-price repair while project defaults are
still a draft. Canceling that repair leaves both accepted stock and the defaults
draft correct. Finally it accepts the new project default and assigns one
cabinet's Back to a separate family using the standard 1/4 plywood. The other
cabinet inherits the new thin walnut. JSON assertions and inspection confirm
separate physical IDs, exact thicknesses, prices and the single back override.

Inspected native unknown/zero/positive price forms, sheet dimensions, currency,
selling-unit popup, scroll reachability and fixed Apply/Cancel/Done at both sizes.
The footer truthfully explains buffering. Shopping shows two 23/32 sheets with
unknown cost, one 7/32 sheet at known zero, and one separate 1/4 plywood back.
The available positive-price alternate is not selected by this particular cutting
plan; the locked purchasing test separately verifies positive package billing.
The mixed Details capture shows the cabinet basics; saved JSON and the PDFs,
rather than that capture, are the evidence for the back exception.

PDF inspection used `pdfinfo`, `pdftotext -layout` and
`pdftoppm -f PAGE -l PAGE -scale-to 1200 -png -singlefile PDF OUTPUT`.
Rendered images and extracted text are retained under
`output/ui/issue61/1000x700/rendered/`. Inspected workshop page 1 (shopping),
page 10 (material legend), both label pages, and first pages of cut maps and
machining reference. Workshop rows distinguish 7/32, 23/32 and 1/4 stock; U01-CBACK
labels identify the separate 1/4 plywood, while U02-CBACK uses 7/32 walnut.
Known zero and missing prices agree with native Shopping. Poppler emitted
font-cache-directory warnings but exited successfully and produced readable
renderings. This was inspection of existing exports; no PDF layout was changed.

Evidence boundaries: native runs cover the new forms and mixed-project flow;
owned/referenced removal and replacement-session checks use the locked actual-
input egui tests rather than a second native repetition. Earlier hardwood,
physical-history and geometry regression coverage remains intact. This record
supports the parent #7–#9 combined acceptance; it does not close those issues.

Development failures were deterministic and corrected: the first locked run
found Done below the 700-pixel window (fixed by reserving footer space); an
expanded native audit targeted an unused offer with no missing-price diagnostic
(corrected to the used standard-project sheet). No intermittent test was rerun
until green. The final focused run above passed on the final production source.

Final sequential checks: `make test-headless` passed **514 tests**, with eight
existing ignored subprocess helpers (`/tmp/issue61-headless.log`), then
`make build` passed in the optimized release profile (`/tmp/issue61-build.log`).
`cargo fmt --all -- --check` and `git diff --check` passed. Logs for final focused,
headless, build and both native runs are also copied into `output/ui/issue61/`.
The factory's complete all-feature/lint/independent-review gates remain the
runner's responsibility. No commit, push, branch or protected path was changed.


### Issue #61 coordinator UI follow-up (2026-12-24)

Restricted the buffered-offer footer and reserved footer height to the actual
Stock & offcuts view. Navigating to Saw settings preserves the offer draft but
now truthfully says its visible controls apply immediately. The disabled Sheet
sizes & prices action explains on hover that the family and variant must be
applied first. No domain, purchasing, persistence or PDF behavior changed.

Reran the 60-test focused command above on the final production source: all
passed, including the four locked tests. Log: `/tmp/issue61-followup-focused.log`.
`cargo fmt --all -- --check` and `git diff --check` passed. Built the native audit
with `cargo build --locked --example variant_buying_offers_audit` (passed).
Extended that audit to visit Saw settings with an offer draft and then return;
accepted state remains unchanged and the draft remains available.

Native commands (both exited 0 with PASS):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/variant_buying_offers_audit 1000 700 output/ui/issue61-followup/1000x700
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/variant_buying_offers_audit 1600 1000 output/ui/issue61-followup/1600x1000
```

The first sandboxed small-window launch failed before opening a window with
`XOpenDisplayFailed`; approved display access resolved that environmental
restriction. This was not a test assertion failure or an intermittent rerun.
Logs: `/tmp/issue61-followup-{small,large}.log`. Inspected native captures
`saw-settings-with-offer-draft.png` and `resumed-offer-draft.png` at both sizes:
correct footer wording, reachable Done and offer Apply/Cancel, and retained
48×96 draft. Also inspected the small positive-package-price form and large
zero-price form. Each output directory retains the mixed saved project and its
revision-7 PDF exports together with the screenshots. Prior combined PDF
inspection remains recorded above under `output/ui/issue61/`; these two UI
follow-ups do not alter those export layouts or calculations. The disabled
hover explanation was verified in source; no hover screenshot was captured.

Final-source sequential checks also passed: `make test-headless` (514 passed,
8 existing ignored subprocess helpers), then `make build` (optimized release).
Logs: `/tmp/issue61-followup-headless.log` and `/tmp/issue61-followup-build.log`.
The format check and `git diff --check` passed again. Copies of all follow-up
logs are retained in `output/ui/issue61-followup/`. The complete all-feature
suite and lint remain the factory runner's gates; they were not rerun here.

### Issue #61 removed-offer validation follow-up (2026-12-24)

Successful contextual removal now resolves and clears only the removed offer's
width/length input state. Failed guarded removal leaves the inputs intact, and
surviving offers retain their validation errors and draft edits. This fixes the
case where an invalid measurement on a removed offer stranded Apply permanently.
No control layout, purchasing calculation or export behavior changed.

Added `tests/variant_offer_removal_inputs.rs` (the locked files are unchanged).
Its actual pointer/keyboard inputs at 1000×700 and 1600×1000 rename a surviving
offer, enter an invalid width on an existing removable offer and remove it,
then add another offer, enter an invalid width and remove it. Apply accepts the
surviving edit and autosaves exactly the expected project. A second scenario
keeps an invalid surviving width: Apply stays blocked until that field is
corrected, proving removal does not erase unrelated validation obligations.

Before the fix, `cargo test --locked --all-features --test
variant_offer_removal_inputs` failed deterministically at “removed offer's
invalid input must not strand Apply” (`/tmp/issue61-removal-before.log`).
After the fix, this focused command passed all 61 tests:

```sh
cargo test --locked --all-features --test variant_offer_removal_inputs --test variant_buying_offers --test project_material_settings --test cabinet_material_details --test cabinet_material_details_edges --test plywood_catalog_editor --test plywood_buying_diagnostics --test plywood_buying_scopes --test catalog_cleanup --test physical_stock_history --test automatic_project_save_ui
```

Log: `/tmp/issue61-removal-focused.log`. After extending the new regression to
also cover newly added offers, reran `cargo test --locked --all-features --test
variant_offer_removal_inputs`: passed (`/tmp/issue61-removal-final.log`).
`make test-headless` passed 514 tests with 8 existing ignored subprocess helpers
(`/tmp/issue61-removal-headless.log`). `cargo fmt --all -- --check` and
`git diff --check` passed. There were no intermittent failures.

Native/PDF evidence remains the retained earlier walkthrough and coordinator
inspection recorded above, including both window sizes and the saved mixed
project. This validation-state-only follow-up did not repeat native screenshots
or PDF rendering; its new scenarios were exercised through actual egui inputs.
Reinspected the retained `resumed-offer-draft.png` native captures under
`output/ui/issue61-followup/{1000x700,1600x1000}/`: both retain readable ID-scoped
material context and visible Apply/Cancel/Done footers. These are earlier native
captures, not new screenshots of this follow-up.

Final-source `make build` passed (optimized release), after headless tests
completed; log: `/tmp/issue61-removal-build.log`.


## 2026-12-27 — Project files, room shortcuts and microwave upper

User decisions: the new upper has doors above an open microwave compartment.
New project filenames use `.cabinet`; existing `.cabinet.json` and `.json`
projects remain readable and retain their current autosave destinations.

- Project menus show a filename and containing folder, with the full path on
  hover or Copy file location. Recent rows retain project name, filename,
  containing folder and last-opened time in a bounded, wrapping row.
- Wall shortcuts explicitly copy the room width/depth once into this wall's
  length. They do not link separate walls.
- Add cabinet → Upper area → Upper with microwave opening uses the existing
  Upper/Section/Open/FixedShelf model. The editable lower opening moves its
  existing divider; changing cabinet height or automatic ceiling sizing preserves
  the aperture. Plans and purchases derive the actual divider and doors.
- The 20-inch depth and 17-inch aperture are editable planning examples, not
  verified appliance clearances. The height is the face-frame aperture. Microwave
  installation approval, ventilation, support and electrical details remain
  product/site decisions; no appliance cutouts or verified fit are inferred.

Regression evidence: `tests/microwave_upper.rs` independently checks a 30 × 36
upper with 1½-inch framing: 27 × 17 lower aperture, 14½-inch upper aperture,
divider underside at 18½ inches. A 19-inch aperture moves that divider to 20½
inches without replacing its identity. Tests cover invalid edits, undo/redo,
JSON round-trip, ambiguous custom layouts and a ceiling change through Session.
`tests/usability_cleanup_ui.rs` exercises insertion, depth/opening edits and undo
through actual egui input at 1000 × 700 and 1600 × 1000.

`examples/everyday_usability_audit.rs` captures the native eframe/Glow application
at both sizes and exports the same project's PDF. It exercises the Project menu,
wall settings, selected microwave cabinet and insertion dialog. Local evidence is
retained in the conversation's `artifacts/usability-dec27/` directory. Printed
wall elevation, carcass/divider and door/frame sheets were visually inspected.
The drawings show two doors and a real fixed divider with dimensioned cut parts.

Packaging checks build/extract a real Debian package from a small ELF fixture and
verify launcher metadata, MIME XML, dependencies and both extension detections in
an isolated MIME database. This does not install a system-wide association.
Windows positional launch is covered by Rust argument tests; native Windows
Open With and OS file-picker dialogs were not exercised on this Linux machine.

During verification, old creation fixtures still expected `.cabinet.json`, and
a primary-file test helper counted only `.json`. Expectations now use the new
suffix and the helper counts both formats; ownership, backup, save/retry and
collision assertions remain intact. Native inspection also caught multiline
recent rows losing details under truncation; bounded wrapping preserves them.

Validation completed: formatting and strict all-target/all-feature Clippy; full
all-feature suite (four targets initially reported old filename expectations,
all reported failures corrected and successfully rerun); complete headless suite;
optimized release build; four release-package Python tests; native captures and
PDF export at both documented sizes. The final native Project menu retains all
recent-file details without displaying the full directory chain; the small
insertion dialog keeps Add/Cancel and all primary measurements visible.

Reproduce native captures after `cargo build --locked --example everyday_usability_audit`:

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/everyday_usability_audit 1000 700 /tmp/sawdraft-audit-1000
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' target/debug/examples/everyday_usability_audit 1600 1000 /tmp/sawdraft-audit-1600
```

## Issue 81 — independent kick coverings (2026-12-28)

Exported the accepted Session fixture with front and both returns through `export::export_all`, using `cargo run --locked --example issue81_evidence`. The temporary example source is retained at `output/issue-81/issue81_evidence.rs`; exported packet: `output/issue-81/pdf/report-revision-1-8e059c231ef742b8817240600106c3b2/`.

Rendered and visually inspected workshop page 3, cut-map page 1 and paper-label page 2 with Poppler (`pdftoppm -scale-to 1400 -png -singlefile`, selecting each page). Captures: `output/issue-81/{workshop,cut-maps,part-labels}.png`. The workshop shows separate front/return aliases, raw dimensions and final dimensions, plus the shortened structural supports. The cut-map key and paper labels retain matching aliases and raw stock dimensions; narrow strips use the map's adjacent key. No document layout or native controls changed. No new native screenshots were taken. Poppler printed font-cache write warnings but successfully produced readable images, which were inspected.

Focused Session tests cover finished recess, actual thickness, front-over-return corners, impossible depth, wall bounds, separate owners/scopes, combined buying/cutting, missing finish variants, owner overrides, low-base versus upper collision, cancel, undo/redo and saved physical history. Full factory gates remain the runner's responsibility.

Issue 81 review follow-up: base collision bounds now use the same cabinet-owner rear-origin transform as generated platform parts. Session regressions independently check a 24-inch owner with a 23-inch span (finished run Y=5..24), and a mirrored span with a 2-inch row gap plus an existing 3/4-inch back panel (Y=2 3/4..21 3/4). Low obstacles at both occupied ends reject atomically; obstacles outside the real bounds apply without changing parts. Both regressions failed against the prior envelope and pass with the correction. Ran `cargo test --locked --all-features --test placement_sizing --test room_space_modes --test finish_kick_edges --test finish_kick_fitting` (23 passed), `cargo test --locked --all-features --test kick_plate --test island_matching` (5 passed), and `cargo fmt --all -- --check` (passed). This follow-up changes collision coordinates, not native controls or document layout; the earlier PDF evidence above is retained, not regenerated.

## Issue #82 — finish materials in existing settings (2026-12-28)

Implemented project finish family selection in Materials and logical-cabinet finish
exceptions in Details, using the existing buffered Apply/Cancel transaction. The
compact summary uses EffectiveConstruction for effective material and provenance;
Use default finish clears material exceptions, including captured member pins,
without clearing face intent or editing independent supporting cabinets. Existing
finish_material_problems queries supply dormant-coverage repairs through the same
family, sheet-offer and price editors. No document layout changed.

Focused verification passed (32 tests total, including actual-input UI suites):

- `cargo test --locked --all-features --test finish_material_settings_edges --test finish_material_settings --test finish_material_browsing`
- `cargo test --locked --all-features --test project_material_settings --test cabinet_material_details --test variant_buying_offers --test finish_material_resolution --test finish_material_edges`

These cover buffered project walnut selection, a 6 mm cabinet exception, material-only
reset with face intent retained, exact 7/32-inch resolution, save/reopen, history,
independent Case/hardwood choices, missing nominal-quarter variants, offer/price
repairs, repeated opening and mutation-free Cancel/Done. The browsing test observes
the existing scheduler submission count and an uninitialized held report source.
The added edge tests cover a nondefault trim allowance and clearing captured
logical-member material pins without changing face intent or the support cabinet.

Native checks were executed with eframe/Glow under Xvfb at **1000×700** and
**1600×1000**, using `examples/finish_material_settings_audit.rs`. All four modes
(`normal`, `variant`, `offer`, `price`) completed at both sizes. Build/run pattern:

```sh
cargo build --locked --all-features --example finish_material_settings_audit
# Run for (W,H) = (1000,700) and (1600,1000); MODE is normal/variant/offer/price.
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' \
  "$CARGO_TARGET_DIR/debug/examples/finish_material_settings_audit" \
  W H output/ui/issue-82/WxH/MODE MODE
```

Screenshots were inspected, including these paths under each size directory:

| State | Screenshot within `output/ui/issue-82/{1000x700,1600x1000}/` |
| --- | --- |
| Long project family dropdown and buffered effective/source labels | `normal/project-options.png`, `normal/project-draft.png` |
| Long cabinet dropdown, Custom exception and inherited Project summary | `normal/details-options.png`, `normal/details-accepted.png`, `normal/details-default.png` |
| Existing variant repair and nominal 1/4 versus actual 7/32 | `variant/repair-options.png`, `variant/repair-variant.png` |
| Scoped existing stock editor; keyboard-entered 48×96 offer | `offer/repair-offer.png` |
| Existing exact-offer price editor; checked known-zero amount | `price/repair-price.png`, `price/repair-price-known-zero.png` |

At the smaller size, Details and setup bodies deliberately scroll; fixed cabinet
Duplicate/Delete and project Apply/Cancel/Done remain reachable. Long labels are
bounded, and family controls retain full-name hover text. Native scripts exercised
pointer input, Tab navigation, reopening, Cancel and Apply. Offer mode asserts the
accepted material, 48×96 dimensions and unknown price; price mode asserts accepted
`Some(0)`. Native browsing assertions observe no new scheduled report jobs after
warming setup checks. Inspection of the added repaint path confirms it calls
`finish_material_problems`, not `calculations` or a synchronous optimizer. No
sampling-profiler trace was collected; scheduling assertions are deterministic,
not timing evidence. Save/reopen/history assertions are in the Rust input tests,
not claimed as native scripted file-dialog coverage.

Development failures were deterministic and corrected: the missing-variant route
originally left its new row too low for usable popup access, so repair now reveals
that row. The native audit driver initially treated stock footer actions as part
of the scroll viewport and sent click/type/commit together; its corrected driver
excludes fixed footer actions and sends click, type, then Tab on separate frames,
matching the existing input harness. These were fixed before the final native
passes. Initial sandbox display access returned XOpenDisplayFailed; the authorized
native runs used the available escalated display access.

Additional completed checks:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-features --lib --example finish_material_settings_audit --test finish_material_settings_edges -- -D warnings`
- `cargo check --locked --no-default-features --examples`
- `git diff --check`

The unchanged factory runner owns full-suite, full lint and release-build gates.
No PDF rendering was run because this change does not alter document layout.

### Issue #82 retry verification — 2026-12-28

The factory's `bookcase_ui` regression was reproduced deterministically: a mouse
press after moving from the contextual Add action to the bookcase height selector
was interpreted as a background content drag. The taller finish summary allowed
that drag to move Fill to ceiling above the viewport. Inspector background drag
scrolling now applies to touch input; mouse wheel and scrollbar scrolling remain
available. The unchanged bookcase input test passes, including Custom → Fill,
ceiling edits, shelf selection and destination navigation. A compact-summary
experiment did not fix the cause and was reverted before final verification.

Project finish labels and setup diagnostics now share the domain finish resolver
without a placeholder cabinet. Project-default repairs work with zero cabinets
and when every cabinet has an exception. A missing built-in product reveals the
existing finish chooser instead of attempting to open a nonexistent family.
Added actual-input edge tests exercise these cases at both documented sizes.

Final focused checks passed (38 tests):

- `cargo test --locked --all-features --test bookcase_ui --test finish_material_settings --test finish_material_browsing --test project_material_settings --test cabinet_material_details --test variant_buying_offers --test finish_material_resolution --test finish_material_edges`
- `cargo test --locked --all-features --test finish_material_settings_edges`
- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-features --lib --example finish_material_settings_audit --test finish_material_settings_edges -- -D warnings`
- `cargo check --locked --no-default-features --examples`
- `git diff --check`

Rebuilt `finish_material_settings_audit` and reran all four native modes at both
1000×700 and 1600×1000 using the Xvfb command above with display access. Outputs
replace the corresponding `output/ui/issue-82/{size}/{mode}` PNGs. Inspected the
project draft/options and cabinet accepted/default screens, plus variant,
offer and known-zero price editors at both sizes. Labels remain bounded, controls
and fixed footer actions are reachable, and the scripted state/scheduler assertions
pass. The sandbox-only attempt returned XOpenDisplayFailed; the subsequent native
runs used approved display access. No PDF layout changed and no PDF rendering or
sampling-profiler trace is claimed. The factory owns full-suite verification.

### Issue #82 final retry — inspector scroll regression (2026-12-28)

Reproduced the factory's `ui_workflow` failure before changing code. The beginner
workflow opened detailed cabinet inspection after scrolling Design Details; both
surfaces reused the same scroll position despite different headers and field
layouts. Diagnostic observation showed Width at y=170–192 while the viewport
started at y=217, so the pointer could not focus it. This was deterministic,
not an intermittent test. Removed the temporary diagnostic logging after tracing
the cause. Detailed inspection now has its own scroll identity, preserving the
Design Details position independently.

Passed 66 focused tests with:

```sh
cargo test --locked --all-features --test ui_workflow --test bookcase_ui --test finish_material_settings --test finish_material_browsing --test finish_material_settings_edges --test project_material_settings --test cabinet_material_details --test variant_buying_offers --test finish_material_resolution --test finish_material_edges
```

Also passed `cargo fmt --all -- --check`,
`cargo clippy --locked --all-features --lib --example finish_material_settings_audit --test finish_material_settings_edges -- -D warnings`,
`cargo check --locked --no-default-features --examples`, and `git diff --check`.
The locked tests were unchanged.

Rebuilt `finish_material_settings_audit` and extended its normal mode to open
View all sides & parts after using the finish controls, capture `inspection-top`,
and return without changing accepted state. Reran normal mode under Xvfb at both
1000×700 and 1600×1000. Inspected `normal/project-draft.png`,
`normal/details-options.png`, and `normal/inspection-top.png` under each
`output/ui/issue-82/{size}` directory. Width is visible in inspection at both
sizes, long finish names are bounded, and the controls/footer remain usable
through scrolling. Each `normal/retry-audit.log` records the completed native
script and state assertions. The initial sandbox display attempt returned
XOpenDisplayFailed; native runs completed with approved display access.
The earlier repair-mode screenshots remain available; this retry reran normal
mode only. No PDF layout changed, and no PDF render or sampling-profiler trace
was collected. Full-suite checks remain the factory runner's responsibility.

### Issue #82 review-3 — Session-owned finish selection (2026-12-28)

Moved logical-owner/member finish-material override/reset into
`Session::preview_cabinet_finish_material`; the sparse buffered cabinet draft now
calls that operation. No presentation changed. Retained the native evidence above
and existing `output/ui/issue-82/{1000x700,1600x1000}` screenshots; this retry did
not rerun native capture or PDF rendering.

Added direct-operation tests for physical-member-selected set/reset, exact trim,
face/base-face modes, enablement, unchanged supporting cabinets and unrelated
cabinet fields, read-only previews, sparse reset and missing-target rejection.
Passed 30 focused tests with:

```sh
cargo test --locked --all-features --test cabinet_finish_material_operations --test finish_material_settings --test finish_material_browsing --test finish_material_settings_edges
cargo test --locked --all-features --test cabinet_plywood_overrides --test cabinet_plywood_edges --test finish_material_resolution --test finish_material_edges
```

Also passed `cargo clippy --locked --all-features --lib --test cabinet_finish_material_operations --test finish_material_settings_edges -- -D warnings`,
`cargo fmt --all -- --check`, and `git diff --check`. Locked test files remain
unchanged. The factory runner owns full gates.
### Issue #88 — finish buying purposes (2026-12-28)

Completed the bounded native/PDF walkthrough in the locked
`tests/finish_buying_requirements_native_walkthrough.md`; that checklist and its
five integration tests remain unchanged. Production native Shopping and the
workshop buying summary share `project_work::stock_purposes`, matched to material
and actual sheet thickness. Quantities and prices still come from captured
Parts/cutting/procurement, not from purpose captions.

Reproducible source is retained in `examples/issue88_finish_buying_audit.rs`,
registered as a GUI-only Cargo example. It copies the accepted Session fixture
setup from the locked tests, applies enabling through preview/apply, exports the
captured source, and drives real egui input in eframe/Glow. Build and native
commands actually run (the cache path is this environment's CARGO_TARGET_DIR):

```sh
cargo build --locked --all-features --example issue88_finish_buying_audit
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' /home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-cache/debug/examples/issue88_finish_buying_audit 1000 700 output/ui/issue-88/audit-1000x700
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' /home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-cache/debug/examples/issue88_finish_buying_audit 1600 1000 output/ui/issue-88/audit-1600x1000
```

Both commands completed with `PASS finish buying native`. The sandboxed first
attempt failed with `XOpenDisplayFailed`; the approved display-access runs above
succeeded. During audit development, the second Advanced tools traversal stalled
because egui retained disclosure state between independent fixtures. The audit
now resets egui memory on fixture load; both full traversals then passed. A
focused `variant` run at each size captured the expanded error group. `--export-only` regenerates the same fixture PDFs
without requiring a display; a scenario name runs only that native scenario.

The following paths are relative to **both**
`output/ui/issue-88/audit-1000x700/` and
`output/ui/issue-88/audit-1600x1000/`. Actual native captures were inspected:

| Capture | Observed result |
| --- | --- |
| `raw/finish-row.png`, `raw/wall-row.png`, `raw/cabinet-row.png` | Project/wall: two 48×96 finish sheets, CA$100. Cabinet standalone: one sheet, CA$50. Four final 24×30 panels still use 24.25×30.25 fixed-grain raw blanks. Other sheet groups remain separate. |
| `raw/selection-keeps-scope.png` | Selecting cabinet b in Design and returning to Shopping retains the explicit cabinet-a buying scope and full Kitchen / Finish wall / a path. |
| `allocation/combined-allocation.png` | Cabinet share is CAD 50.00 of combined project purchases, explicitly not a separate shopping list. This supplemental fixture only makes unrelated stock/hardware/hardwood prices known zero; finish price and all dimensions are unchanged. The original raw fixture correctly reports allocation cost unavailable/incomplete because other groups lack prices. |
| `mixed/finish-row.png`, `mixed/finish-details.png`, `mixed/hardwood.png` | Four finish sides, two backs and two kick fronts share one two-sheet walnut row at CA$100. Long supplier name and the three purposes wrap without crossing cost/quantity columns. Expanded row says Required 2.00 sheets. Wider stiles remain Poplar: 2.58 rough board ft, CA$12.92 at CA$5/board ft, with a separately visible two-sheet case/structural-base group. |
| `measured/measured-row.png` | Identically named actual 1/4 and 3/16 stock have separate one-sheet rows at CA$50 each; unrelated back stock says Cabinet backs rather than finish panels. |
| `zero/finish-row.png`, `unknown/finish-details.png` | Both retain two finish sheets. Known zero shows CA$0.00 and CA$0.00/sheet; unknown shows Add price and an empty price field. Other unpriced groups keep the whole-project cost incomplete. |
| `offer/summary.png`, `offer/purchasing-notes.png`, `offer/repair-entry.png` | Two parts need suitable stock, distinct from optional missing prices. Review preserves the incomplete-project explanation; Open in Design selects the affected cabinet. The valid cabinet exception remains one sheet at CA$50. |
| `variant/review.png`, `variant/repair-entry.png`, `variant/finish-row.png` | Missing nominal variant identifies the unresolved family and both required left/right coverings; it is a build-details error, not a price request. The valid cabinet exception remains one sheet at CA$50 with Exposed finish panels. |

Every scenario asserts accepted Project equality, session/revision report key and
all generated Parts after scrolling, disclosures, scope changes, selection and
returning to Design. Export compares those same facts and verifies saved/reopened
JSON equality. No extra coverings, orders or progress changes were observed.
The mixed fixture also asserts the independently worked wider-stile finished
board-foot increase (4 × 0.25 × 30 × 0.75 / 144).

Each scenario retains `accepted.cabinet.json` and `print/report-revision-2-*/`
with the workshop PDF and its normal CSV references. The raw and allocation
fixtures additionally export `standalone-run`, `standalone-cabinet`,
`allocation-run` and `allocation-cabinet`. Allocation CSVs explicitly identify
`combined_project_allocation` and say rounding happens once in the combined plan;
there are no allocation cut maps or independent procurement summaries. The
fully priced fixture's wall and cabinet shares are 10000 and 5000 CAD cents.

Poppler-rendered pages were visually inspected at 1500-pixel resolution under
`output/ui/issue-88/audit-1000x700/<scenario>/rendered/`:

- `page-01.png` for raw, mixed, measured, zero, unknown, offer, variant and
  allocation: readable full supplier name, purposes, actual thickness, buying
  units, hardwood quantity and currency. The mixed PDF shows the same one
  two-sheet finish/back/kick purchase and 2.58 board ft / CA$12.92 Poplar row.
- `raw/rendered/run-01.png` and `cabinet-01.png`: two finish sheets / CA$100
  for the standalone wall and one / CA$50 for the standalone cabinet.
- Buying checks: page 11 for raw/zero/unknown/measured/allocation, page 12 for
  mixed, page 11 for offer/variant. Ready fixtures have no checks beyond the
  heading; incomplete fixtures retain the incomplete-project warning.
- Offer/variant pages 13–14: Not released and Build checks. Missing offer lists
  both held finish keys with no compatible available stock; missing variant
  identifies the unresolved family/nominal requirement, retains held keys and
  prints the separate build-detail messages. Rows, wrapping and page boundaries
  remain readable. These are not Buying checks continuation pages.

The exact PDF paths and rendered page numbers are indexed in
`output/ui/issue-88/audit-1000x700/pdf-manifest.json`. Example render command
actually used (substitute the selected exported PDF and relevant page):

```sh
pdftoppm -f 1 -l 1 -scale-to 1500 -png output/ui/issue-88/audit-1000x700/mixed/print/report-revision-2-94275278b3524952ba673d9cf023a887/workshop-revision-2.pdf output/ui/issue-88/audit-1000x700/mixed/rendered/page
```

Also inspected the earlier coordinator-provided finish captures in
`output/ui/issue-88/finish-{1000x700,1600x1000}/` and rendered their narrow
workshop pages 10–12. Page 10 is an empty Buying checks page; pages 11 and 12 are
Materials used and Build checks. Those older upper-only captures are supplemental;
the retained new audit supplies the mixed-kick, scope and price-state evidence.

Checks actually run: all five locked `finish_buying_requirements` tests;
`report_sources` (5), `mixed_material_exports` (4), `finish_material_resolution`
(5); `cargo fmt --all -- --check`; example build and
`cargo clippy --locked --all-features --example issue88_finish_buying_audit -- -D warnings`;
`git diff --check`; the native commands above and focused variant runs; PDF
rendering/visual inspection and allocation-CSV provenance checks. Full repository
factory gates remain the runner's responsibility. No Windows or physical
fabrication check is claimed.

## Issue 89 — fitted finish appearance and Plans (2026-12-29)

Implemented presentation only: accepted frame Parts can extend outside nominal
cabinet bounds without stretching openings; selected bounds include the fitted
edges. Each independent base paints its calculated front finish Part with its
own material. Elevation and Plans width captions use the installed envelope.
Finish-row inspection explicitly pairs Cut blank / Trim to and fixed grain;
selecting cabinet finish selects the shared Top companion view. No new cuts,
fit arithmetic, schema or saved intent is introduced.

Actual native eframe/Glow captures were run on Xvfb, for zero and 1/4 inch case
insets at 1000x700 and 1600x1000. Reproduction:

```sh
cargo build --locked --all-features --example issue89_finish_assembly_audit
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' "$CARGO_TARGET_DIR/debug/examples/issue89_finish_assembly_audit" 1000 700 output/ui/issue-89/1000x700/zero 0
```

Use 1600 1000 for the wide case and `inset 1/4` instead of `zero 0`
for the inset case. The sandbox's first display attempt failed with
XOpenDisplayFailed; the same command succeeded with authorized display access.
The audit uses native pointer/wheel input, captures actual viewport screenshots,
and asserts accepted project/revision/Parts equality after browsing. Its initial
comparison of two different Session IDs was corrected to capture the app's own
Session; no product state mutation was found. Wheel events now wait between
measurements to avoid screenshot-only scroll overshoot.

Inspected images under `output/ui/issue-89/{1000x700,1600x1000}/{zero,inset}/fixture/`:
`design.png`, `selected.png`, `preview.png`, `finish-row.png`,
`finish-placement.png`, `b-kick-rows.png`, `c-kick-rows.png`, and the selected-cap
and placement captures. Zero-inset upper shows 30 1/2 inch finished width;
inset upper shows 30 inches, with unchanged inner openings. Red hardwood stays
separate from blue finish stock; both bases show independent blue fronts only
in the toe height. Preview hides dimensions/selection. Green selection follows
the fitted outer edges. Long names remain bounded; full names/materials retain
the existing hover access. Printer and section/cabinet navigation fit both sizes.
At narrow size the selected dimensions and placement follow the table in the
scroll area; final zero-fixture placement captures show both complete diagrams.
The Top projections show the rear cabinet cap and the two kick caps meeting
returns, with no exploded gap or added fastening. The grouped alias header and
cut rows preserve U01-FIN-L/R and B01/B02-TK-FIN-B/F/L/R independently.

The audit exported the same captured source through `export_all`. Rendered and
visually inspected workshop pages 1, 3, 5, 7 and 11, saved in
`output/ui/issue-89/pdf/page-{1,3,5,7,11}.png` (Poppler, scale-to 1600).
Page 5 retains U01-FIN-L/R raw 24 1/4 x 30 1/4 and final 24 x 30;
pages 7/11 retain separate base aliases, raw caps 4 1/4 x 30 3/4,
final caps 4 x 30 1/2 and returns 4 x 20 1/4. CSV inspection confirmed
`parts-all.csv` raw/final dimensions, AlongLength/no rotation, and matching
`labels.csv` U01-FIN-L. Shopping page reports 60 physical pieces, no held pieces,
and explicit incomplete costs. Text and page boundaries are readable.
The existing PDF wrapper still uses “Finish:” and front/right placement tiles;
its explicit caption/grain/top-companion redesign belongs to #92 per the
coordinator architecture handoff. No PDF layout redesign is claimed here.

Checks actually run: `cargo test --locked --all-features --test
finish_assembly_presentation` (5 passed); retained `finish_side_fitting` (5),
`finish_back_fitting` (4), `finish_kick_fitting` (9), `finish_kick_edges` (6),
`plans_ui` (2 passed, existing timing audit ignored), `wood_appearance` (4),
`report_sources` (5); example build; `cargo clippy --locked --all-features --lib
--example issue89_finish_assembly_audit -- -D warnings`; `cargo fmt --all --check`;
`git diff --check`; native workflows above and PDF render/inspection.
Full factory gates remain owned by the runner. No Windows or fabrication test
is claimed.

Retry 3: registered `issue89_finish_assembly_audit` with Cargo's
`required-features = ["gui"]`, matching the other native audit examples. Its
crate-level GUI guard otherwise removed `main` during the headless gate.
`cargo test --locked --no-default-features --no-run` now compiles all headless
test targets successfully. Re-ran the five locked presentation tests and the
seven retained regression targets listed above, format, focused Clippy, and diff
checks. Reinspected retained narrow zero-inset `finish-placement.png`, wide
zero-inset `design.png`, and rendered PDF `page-5.png`; the production rendering
is unchanged in this retry. Native execution and PDF generation were reused
from the preceding attempt, not repeated. The full factory gates remain for the
runner.

## Issue #90 — Review exposed surfaces (2026-12-29)

Added a single buffered coverage review on the existing Session preview/apply
boundary. One candidate combines project enablement and explicitly selected
physical-face replacements. Rows show existing treatment, effective proposal,
Auto explanation, material and physical owner; fitted dimensions come from the
accepted and prepared-candidate placement envelopes. Existing validation and
started-part history remain authoritative. A stale review cannot accept or
rebase selected replacements. No PDF layout changed.

Actually run:

- `cargo test --locked --all-features --test finish_coverage_review --test finish_coverage_review_edges`:
  all four locked actual-input cases and three additional edge cases passed.
  These cover plain/decorative legacy Cancel/reopen, cut substrate/trim/stile
  history, one atomic acceptance/undo, independently calculated 30 + 1/4 + 1/4 =
  30 1/2-inch fitted width, unchanged boxes/openings, insufficient wall fit,
  fixed actions, long owners, autosave, invalid/local-disabled replacements and
  stale-review rejection. The locked cases exercise both 1000×700 and 1600×1000.
- `cargo test --locked --all-features --test finish_legacy_replacement --test finish_legacy_replacement_edges --test finish_coverage_edges --test finish_auto_refresh --test finish_side_fitting --test finish_back_fitting --test finish_panel_persistence`:
  all 28 existing regressions passed.
- `cargo test --locked --all-features --test preview_contract --test automatic_save_review`:
  eight existing tests passed; the existing isolated recovery subprocess entry
  remains marked ignored by its original harness (no test changes).
- `cargo test --locked --no-default-features --test finish_coverage_review_edges`:
  both application-operation cases passed without GUI features.
- `cargo clippy --locked --all-features --lib --example issue90_finish_coverage_review_audit --test finish_coverage_review --test finish_coverage_review_edges -- -D warnings`,
  `cargo fmt --all --check`, and `git diff --check` passed.
- `cargo build --locked --all-features --example issue90_finish_coverage_review_audit`
  passed. The real eframe/Glow audit used pointer clicks, wheel input and native
  viewport screenshot events, with a controlled autosave clock. All six native
  runs passed: `legacy`, `long`, `blocked`, each at 1000×700 and 1600×1000.
  It checks accepted state and saved JSON after Cancel/Apply and repeat browsing.

Native command pattern actually used, once for each size/scenario combination:

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' \
  "$CARGO_TARGET_DIR/debug/examples/issue90_finish_coverage_review_audit" \
  1000 700 "$PWD/output/ui/issue-90/1000x700" legacy
```

Use `1600 1000`, matching output directory and `long`/`blocked` for the other
five runs. Sandbox execution could not open the X display; the authorized native
runs used the same command outside the sandbox. During audit development,
repeat runs initially reopened the previous saved fixture and a strict inset
containment check rejected edge-aligned controls/large regions. The audit now
starts from its named fixture and uses appropriate visible-region scrolling;
these deterministic audit defects were corrected before the six final runs.

Twenty-six native PNGs are retained under `output/ui/issue-90/`. Visually
inspected the initial legacy review, accepted Design, long-owner rows, all three
started-part consequences, and blocked wall/started-work states at both sizes.
Full owner names wrap inside the review; Apply/Cancel remain fixed below the
scroll viewport. Green Apply is enabled after a valid explicit replacement and
disabled for insufficient wall fit. The narrow accepted elevation reads
30 1/2 inches; original box locations and opening geometry are unchanged.

Representative inspected evidence:

- [1000×700 replacement/history](../output/ui/issue-90/1000x700/legacy/replacement-impacts.png)
  and [1600×1000 replacement/history](../output/ui/issue-90/1600x1000/legacy/replacement-impacts.png).
- [1000×700 long owners](../output/ui/issue-90/1000x700/long/last-owner.png)
  and [1600×1000 long owners](../output/ui/issue-90/1600x1000/long/last-owner.png).
- [1000×700 blocked fit and started work](../output/ui/issue-90/1000x700/blocked/started-work.png)
  and [1600×1000 blocked wall](../output/ui/issue-90/1600x1000/blocked/wall-fit.png).
- [1000×700 accepted elevation](../output/ui/issue-90/1000x700/legacy/accepted.png).

No full factory gate, physical fabrication, Windows test or PDF rendering is
claimed by this implementation pass; the runner owns the full repository gates.

Issue #90 retry 3: reproduced the reported `usability_cleanup_ui` failure as
four deterministic narrow-window regressions. The separate review-entry toolbar
row reduced the inspector viewport, displacing front headings/disclosure targets
and causing appliance-editor pointer clicks to fall through to the canvas. Moved
Review exposed surfaces into the existing Room/Wall navigation row. All 121
`cargo test --locked --all-features --test usability_cleanup_ui` cases now pass,
including those four failures, without changes to their tests.

Resolved the coordinator's row-text observation: display the physical material's
name and nominal specification plus readable Auto / Cover / Leave uncovered.
Unresolved material rows direct the user to Project settings → Materials. Added
an actual-input regression covering all three labels, a resolved sheet and a valid
family missing its quarter-inch variant; Cancel retains the project in each case.
`cargo test --locked --all-features --test finish_coverage_review --test finish_coverage_review_edges`
passed the four locked tests and original three edge checks; after adding the
text regression, reran `--test finish_coverage_review_edges` with all four passing.
The same 28 finish regressions, eight preview/autosave regressions, headless
two operation checks and focused Clippy command listed above passed in this retry.

Rebuilt and refreshed all six native audits and their 26 PNGs at the same paths.
The first narrow native run exposed an audit synchronization race: its fixed
twelve-frame delay checked disk revision 4 while the autosave worker was writing
accepted revision 5. The audit now polls actual GUI frames for matching saved
state under its existing bounded stall guard. This preserves the autosave check
and does not alter product saving. All six subsequent scenario/size runs passed.
The initial sandbox Xvfb attempt failed with `XOpenDisplayFailed`; the authorized
native runs used the same command outside the sandbox.

Inspected refreshed narrow initial/replacement/accepted screens, wide initial
review, long-owner rows at both sizes, narrow blocked started-work and wide
blocked wall-fit screens. Full names/material names wrap clearly, footer actions
stay fixed, blocked Apply stays disabled, and the accepted narrow screen retains
one Room/Wall navigation row and reads 30 1/2 inches. No PDF output changed.

## Issue 92 — matching finish workshop instructions (2026-12-29)

The ordinary workshop wrapper now prints the shared fitted Front/Top assembly
scenes, with all finish face keys together, plus explicit Cut blank / Trim to
captions and fixed grain on the physical blank cards. Geometry, aliases, cut
quantities and buying remain captured-source data; no fastening method is added.

Evidence root (outside the worktree):
`/home/buddy/Documents/Codex/2026-11-21/can-you-find-cabinet-plans-in/finish-factory-cache/issue-92`.
The `final/` directory retains the locked mixed fixture's PDFs/CSVs and rendered
PNGs. Inspected workshop pages 4/6 (upper rear cap, side blanks and full keys),
8/9 (quarter-inch base, both caps/returns), 15/16/17 (measured 3/16-inch base and
cabinet), and 24 (full long supplier names, nominal quarter stock versus actual
3/16 and 1/4 thickness). `workshop-revision-3-review-NN.png` names the pages;
`material-review-24.png` is the stock legend. Inspected `monochrome-16.png` too.
Full keys, separate raw/final captions and dimension strokes are readable, with
no observed clipping or overlapping dimensions. Small context thumbnails are
supplementary to the larger shared assembly views. Existing compact stock names
are intentionally shortened; the full selected stock and thickness stay in the
material legend. Long cabinet titles retain the packet's existing ellipsis.

Also rendered and inspected `part-labels-revision-3-review-5.png`,
`cut-maps-revision-3-review-2.png` and
`machining-reference-revision-3-review-09.png`: B02's seven measured finish keys
and raw dimensions match the assembly cards, fixed grain and batch rows. Captured,
repeated and reopened packets are retained in `captured/`, `repeat/`, `reopened/`;
inspected captured page 15 and repeat/reopened page 16 PNGs. The locked test
compares semantic CSVs/workshop text and project/progress/cuts/buying snapshots,
including saved cut progress and a live owner edit after source capture.

Built the existing real eframe audit with
`cargo build --locked --all-features --example issue89_finish_assembly_audit`.
Ran it at both sizes using
`env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' "$CARGO_TARGET_DIR/debug/examples/issue89_finish_assembly_audit" WIDTH HEIGHT "$CARGO_TARGET_DIR/issue-92/native-WIDTHxHEIGHT"`.
Initial sandbox runs failed with `XOpenDisplayFailed`; the same commands with
authorized local display access passed at 1000x700 and 1600x1000. Inspected
`native-1000x700/fixture/{finish-row,finish-placement,b-kick-placement}.png` and
`native-1600x1000/fixture/{design,finish-row,c-kick-placement}.png`. Native quarter
stock Front/Top geometry and keys agree with the corresponding printed views;
the narrow layout scrolls and the wide layout keeps selected rows beside the
assembly. Measured stock is covered by the locked PDF fixture. The audit checks
unchanged project/report key/Parts after actual selection/scrolling/Preview input.

Checks actually run: all four locked `finish_workshop_export` tests (final run
with `SAWDRAFT_KEEP_FINISH_PACKET=1`, `-- --nocapture`); the six retained integration
suites `finish_assembly_presentation`, `finish_back_fitting`, `finish_kick_fitting`,
`finish_kick_edges`, `finish_buying_requirements`, `report_sources` (34 tests);
`cargo test --locked --all-features --lib export::` (59 tests); all passed.
`cargo fmt --all -- --check` and `git diff --check` passed. Full factory gates
remain the runner's responsibility; no fabrication or Windows validation claimed.

## Issue 93 — 96-cabinet finish report reuse — 2026-12-29

The fixture is `tests/support/finish_scale.rs::fixture()`, loaded through the real
`DesignerApp`/Session. It has exactly 96 physical cabinets, independent walls,
mixed cabinet types, a supported bookcase, an opposing-row island, long names,
an explicit finish exception and recorded cut work. Production changes retain
up to eight completed named report bases with their captured sources, using the
existing session/project/revision/scope/purchase keys and publication guards.
The two project bases survive eviction of older cabinet/wall bases. Older
accepted revisions/sessions are pruned; explicit Retry clears the history.
Evicted cabinet bases may legitimately calculate again; this is bounded reuse,
not an unlimited report archive or a new worker architecture.

Actual checks run:

- `cargo test --locked --all-features --test finish_scale_responsiveness`: 4/4
  pass, including both documented sizes. Before implementation all four failed
  deterministically on redundant warmed project submissions.
- `cargo test --locked --all-features --lib ui::report_job_tests`: 10/10 pass.
  This retains blocked-worker/session/revision/scope/generation regressions and
  adds display/export-source reuse, explicit Retry and bounded many-scope
  history with preserved project cutting coverage.
- `cargo test --locked --all-features --lib ui::cutting_data::tests`: 1/1 pass.
- `cargo build --locked --all-features --example issue93_finish_scale_audit`;
  `cargo clippy --locked --all-features --lib --example issue93_finish_scale_audit -- -D warnings`;
  `cargo fmt --all -- --check`; `git diff --check`.

Native reproduction (shared `CARGO_TARGET_DIR` was the sibling
`finish-factory-cache`, not this worktree's target directory):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' "$CARGO_TARGET_DIR/debug/examples/issue93_finish_scale_audit" 1000 700 output/ui/issue-93/1000x700
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET xvfb-run -a -s '-screen 0 1920x1200x24' "$CARGO_TARGET_DIR/debug/examples/issue93_finish_scale_audit" 1600 1000 output/ui/issue-93/1600x1000
```

Both applications emitted `PASS native scale`, wrote complete `observations.txt`
and `actions.txt`, and captured actual eframe/Glow screenshots. The narrow Xvfb
wrapper returned 143 after the PASS/completion record; the wide wrapper exited 0.
The sandbox initially denied the display connection (`XOpenDisplayFailed`);
these captures used authorized local display access. No physical workstation or
Windows checks were performed.

At each size the audit used actual pointer/key/wheel events to open Materials,
select cabinet/project Shopping scopes, scroll the long scope popup and Shopping,
open/scroll/cancel the large finish review twice, open/scroll/cancel Details face
editing, revisit Plans and accept an explicit left-face Cover choice. The actual
Position field then moved `scale-0-1` from 42 to 48 inches. Each acceptance added
one revision (2 → 3 for the explicit face choice, 3 → 4 for the move). Cancel and
ordinary browsing retained the accepted Project, including all progress records.
The move added the two expected case skins and matching independent-base skins,
quantity one and actual thickness 1/4 inch, with 1/4 inch total raw allowance on
each axis. Native Plans shows finished width 30 1/4 before and 30 1/2 after.

Repeated warmed browsing had zero submission delta twice at total count 4,
including the first scoped export, and again at count 10 after both edits and
exports. The native layout edit warmed two distinct keys once each: Details
requests WholeProject materials and Shopping requests IndependentScope project
buying. The locked accepted-move test keeps Shopping current and verifies its
single new request independently. Returning from the cabinet scope to either
warmed project report adds no jobs. Held old-session/revision results still fail
the original publication guards.

Inspected actual `shopping-project.png`, `shopping-scrolled.png`,
`details-faces.png`, `review-scrolled.png`, `plans-before.png`, `plans-after.png`
and `shopping-after.png` across the two sizes. Long review owner/face names wrap
readably; the fixed Apply/Cancel footer remains visible while the middle of the
96-cabinet review scrolls. Details controls require ordinary viewport scrolling
at the narrow size. Plans retains full cabinet names, matching part aliases and
separate fitted/raw dimensions. Shopping retains the 96-cabinet scope and readable
material purposes and totals. These debug/software-rendered runs show that
navigation/scroll inputs complete; they are not a frame-rate benchmark. The large
review renders visibly more slowly than the ordinary destinations (several
seconds per scripted multi-frame scroll/capture action); no smooth-60-FPS claim
is made. Background cutting stays on ReportJobs.

PDFs were exported via the GUI's captured-source `request_export_to` seam for
cabinet `scale-0-0` before/after, under each size's `before-pdf`/`after-pdf` folders.
Used Poppler `pdftoppm -f N -l N -scale-to 1400 -png` on workshop pages 1, 3–7
and cut-map pages 1–2, saving `rendered-before`/`rendered-after`. Inspected the
actual shopping, case/base assembly, raw-versus-fitted and cut-map page images.
Aliases B01-FIN-L/R/B and B01-TK-FIN-* agree across drawings, cut maps and CSVs.
The after guide shows the fitted 30 1/2-inch envelope and 24 1/4 × 30 1/4-inch raw
side blanks trimmed to 24 × 30 inches. No new clipping/overlap was observed on
the inspected pages. This is a sample of relevant pages, not every exported page.

Whole-project native Shopping stays at 283 sheets (164 quarter-inch and 119
three-quarter-inch), with hardwood 176.23 → 176.35 board feet. The independent
cabinet packet changes from 21 to 23 physical pieces, 3 to 4 sheets, and
1.4875 → 1.55 board feet (PDF rounds the first to 1.49). The scoped increase is
not an additional whole-project purchase. CSV procurement/parts/aliases/grouped
cut lists are byte-identical across the two window-size exports for each state.
Prices are absent in the fixture: native Cost unknown and PDF $0.00 known / Cost
incomplete / Price needed remain explicit. The fixture's existing build/supply
checks also remain visible; these screenshots do not assert construction readiness.

Audit development corrected two harness assumptions: screenshots must be consumed
on their event frame, and a frame-count wait bound races a background calculation
while Preparing repaints rapidly. The final harness uses an elapsed-time stall
guard. Its initial one-total-job expectation after the native move was also
corrected to account for the two distinct legitimate bases described above;
the locked tests were never changed. One later locked-test invocation was
terminated with SIGTERM before completion; the complete final run passed 4/4
without an intermittent assertion failure. Full factory gates remain runner-owned.

### Issue 93 retry: lint and review-validation follow-up

Read the current issue/comments and coordinator's
`issue93-review-validation.md` consultation. Confirmed that `dialogs` previously
called full reference/layout validation on each immutable finish-review frame.
`FinishReview` now retains that display result until `refresh` replaces its
candidate. Every frame still checks preview/session/revision currentness;
replacement errors still block Apply, and `Session::apply` retains its full
authoritative validation. No schema, optimizer, worker or public API changed.
Renamed the nested test helper module to `material_input` to fix all-target
Clippy's module-inception error without editing the locked scale tests.

Additional checks actually run in this retry:

- `cargo test --locked --all-features --test finish_scale_responsiveness --test finish_coverage_review --test finish_coverage_review_edges`: 12/12 pass (all four locked scale tests included).
- `cargo test --locked --all-features --lib ui::finish_review::tests`: 3/3 pass.
  Test-only counters at the display-validation seam prove one evaluation across
  96-cabinet repaint/wheel/Cancel input at both sizes, one fresh evaluation after
  an explicit replacement at the same revision, cached failure blocking Apply,
  corrected replacement acceptance, and stale revision/same-ID replacement
  Session rejection through both the actual button and direct Session apply.
- `cargo test --locked --all-features --lib ui::report_job_tests`: 10/10 pass.
- `cargo build --locked --all-features --example issue93_finish_scale_audit`;
  `cargo clippy --locked --all-targets --all-features -- -D warnings`;
  `cargo fmt --all -- --check`; `git diff --check`: pass.

Repeated the complete native commands above with outputs under
`output/ui/issue-93/review-validation/{1000x700,1600x1000}`. Both exited 0 and
emitted `PASS native scale`. The default sandbox again rejected X display access;
the successful runs used authorized local display access. Both Xvfb instances
ran concurrently with the same debug build, and other focused checks overlapped;
these operation durations include harness/rendering and contention, not isolated
validation time or a frame-rate benchmark. The harness records dispatch of Open
separately from the following Wheel interval, which includes preview construction
and first display validation. Repeated Capture intervals exercise warm frames.

| Native operation (two repetitions) | Prior 1000x700 | Current 1000x700 | Prior 1600x1000 | Current 1600x1000 |
| --- | --- | --- | --- | --- |
| Open dispatch | 0.24-0.26 s | 0.25-0.27 s | 0.25-0.26 s | 0.30 s |
| Wheel including first review display | 3.87-4.08 s | 1.47-1.57 s | 3.90-3.91 s | 1.59-1.64 s |
| Warm review Capture | 3.69-3.73 s | 0.64-0.74 s | 3.99-4.01 s | 1.02-1.10 s |
| Cancel | 3.00-3.02 s | 0.35-0.41 s | 3.03-3.06 s | 0.41-0.42 s |

Residual review preparation/rendering cost remains; this is bounded reuse of the
unchanged candidate's validation, not a general UI performance rewrite. Inspected
the new `review-scrolled.png`, `plans-after.png` and `shopping-after.png` at both
sizes: long mixed-owner review rows wrap, the fixed Apply/Cancel footer remains
reachable, Plans shows the 30 1/2-inch finished width, and project Shopping shows
283 sheets / 176.35 board feet with explicit unknown prices. Each completed audit
again proves zero warm-browsing submissions at counts 4, 4 and 10, unchanged
accepted state on Cancel, one face acceptance and one layout acceptance, and the
four expected new quarter-inch skins after the six-inch-gap move.

Re-exported the cabinet's before/after guides and cut sheets from captured GUI
sources at each size; rendered workshop pages 1, 4-7 and cut-map pages 1-2 with
Poppler to each new `rendered-before`/`rendered-after` folder. Inspected new narrow
before/after shopping page 1, narrow after base-cover page 4 and cut-map page 1,
and wide after fitted-case page 5 and raw/trim-side page 7. Scope, totals, aliases,
30 1/2-inch fitted envelope and 24 1/4 x 30 1/4-inch raw side blanks agree with the
previous evidence; no new overlap/clipping observed in this sample. All 19 CSV
exports are byte-identical between window sizes for each before/after state.
No physical workstation, Windows, fabrication or smooth-frame-rate claim is made.


## 2026-12-29 — Combine local usability work with finish panels

Combined the preserved microwave upper/project-file usability changes with
master through finish-panel issue #93 (69783bf). Merge resolution retains all
native audit example declarations and both sets of QA notes. Shared UI changes
merged without a code conflict.

The all-feature run passed 1,045 tests and found one outdated menu assertion
expecting `Folder:` instead of the deliberately shortened `In <folder>` label.
Updated that assertion to verify the actual containing folder while preserving
filename, Save As, Copy file location, viewport and unchanged-project checks.
The complete affected usability target then passed 122/122; all other targets
had already passed. Formatting, strict all-target/all-feature lint, the complete
headless suite (614 tests), optimized release build, and four Python release
packaging tests passed. No production behavior was changed to satisfy the test.

Ran the merged native everyday_usability_audit at 1000x700 and 1600x1000; both
exited 0 and exported PDFs. Inspected the small Project menu and microwave Add
dialog, plus the large microwave Details and wall settings screenshots. Actions
and measurements remain reachable, the compact menu retains project identity,
and the new finish review entry coexists with the local controls. Images/logs
are retained in the conversation's artifacts/local-integration directory. PDF
export succeeded; this integration pass did not repeat rendered-PDF inspection
or Windows testing. Earlier feature-specific visual evidence remains above.


## 2026-12-31 — Issue 112 direct launch

Verified the issue-112 worktree based on `efd159b78aa4ecb610fd7d5da9a17089d47d19a2`
with the launch changes in `src/main.rs` and `src/ui/desktop.rs`. Platform:
Linux 7.2.6, native eframe/Glow on private Xvfb, unprivileged UID 1000.
The production `debug/sawdraft` executable was launched without arguments,
with positional `My House.cabinet`, and with `--project My House.cabinet`.
Inspected native screenshots at 1000×700 and 1600×1000: Welcome, both successful
launch forms, missing/malformed/unsupported files, a chmod-000 regular file,
and the ownership-conflict dialog. Errors wrap readably, New/Open remain visible,
and Cancel/Open separate copy fit the dialog. Existing successful recent entries
remain visible on errors; failed paths do not become recent entries.

Run artifacts: `.factory-out/native/{welcome,valid-positional,valid-project,missing,malformed,unsupported,permission-denied,ownership-conflict}-{1000x700,1600x1000}.png`.
Exact native capture commands and isolation setup are in
`.factory-out/capture-native.py`; no private user projects were used. Protected
fixture contents were unchanged. Initial conflict captures selected the owner
before the second window appeared; the retained captures wait for and select the
second process window. These are native screenshots, distinct from egui tests.

`cargo test --locked --all-features --test desktop_launch` passed all four actual-input
scenarios at both sizes, including 36-inch → 42-inch edit, Close/reopen with fresh
Undo, stable identity, recents, and conflict Cancel/copy. The locked
`desktop_launch_executable` test passed all both-argument-form scenarios with local
X display access. Its sandbox-only run failed because Xvfb could not allocate a
display; no application behavior was changed to address that environment limit.
The five related regression suites passed 33 tests (two subprocess workers are
intentionally ignored by their harness). Startup parsing, GUI/headless compilation,
formatting, help/schema commands, missing-input validate/export nonzero exits,
and explicit `--demo --snapshot /tmp/issue112-demo.png` also passed.
Native chooser copy completion and native keyboard editing/Close/Quit were not
repeated here; their functional coverage is the actual-input desktop/ownership
suites. Comprehensive repository gates remain with the factory runner.

### Issue #115 — direct-launch ownership, 31 December 2026

[The ownership QA record](ISSUE115_OWNERSHIP_QA.md) maps acceptance to the focused
checks and native screenshots at 1000×700 and 1600×1000. Actual conflict Cancel,
Welcome New, GTK copy cancellation/completion, occupied destination and failed
publication were inspected. Both successful copies displayed the 36-inch saved
snapshot while the owner held 42 inches unsaved; protected source bytes stayed
unchanged. Production code and shared appearance are unchanged.

### Issue #116 — repeated project transitions, 31 December 2026

[The transition QA record](ISSUE116_TRANSITIONS_QA.md) maps the acceptance criteria
to the retained combined regression and existing transition, input-resolution,
report-job and recents coverage. Production native direct-launch A/Close/Recent/
Open B/New/Close flows and pending-input Quit were inspected at 1000×700 and
1600×1000; 16 screenshots are retained. A saved 42 inches, distinct B retained 30
inches and its original bytes, and named New destinations were verified. No
production behavior changed; comprehensive gates remain with the factory runner.
