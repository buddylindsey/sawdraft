# Architecture hardening — TICKET-069 through TICKET-075

Implementation, independent review and verification complete, 2026-12-16.

The review and ticket specifications are in the final architecture-review section
of `TICKETS.md`. Changes build on the existing uncommitted work through TICKET-068;
they do not replace that work. The integration branch is
`implement/architecture-069-075`.

## Review boundaries

- A Luna implementation agent implemented the report boundary, action dispatch,
  formatting and regression-test changes.
- A focused Sol architect consultation established the report ownership,
  publication and background-job boundaries before implementation.
- TICKET-071 stabilization was escalated to Sol after review exposed several
  cross-screen lifecycle failures; this was bounded to the report worker/controller.
- A fresh Sol reviewer independently reviewed the final TICKET-071/072/073 scope.
- The coordinating agent independently reviews changes, runs final checks and
  native workflows, and owns ticket completion.

## Baseline and preservation

The initial working tree was captured separately before implementation. Local
comparison files are at `/tmp/sawdraft-architecture-069-075-baseline`, with a file
hash manifest beside that directory. They include the earlier uncommitted changes;
comparison against Git HEAD alone would incorrectly attribute those changes to
this pass.

A baseline full-house CLI packet was generated from the existing isolated house
fixture under `output/architecture-hardening-069-075/before-house/`. The original
`House-Main.cabinet.json` has a separately recorded hash and is not an edit target.
All new native captures, temporary designs and report checks belong under ignored
`output/architecture-hardening-069-075/`.

## Acceptance criteria verified

1. Failure/cancellation cannot replace or mix an earlier complete packet; successful
   export returns actual files in the newly published packet directory.
2. Public report APIs bind project, geometry, cuts, costs and scope to one immutable
   source. Plans remains independent of cutting optimization.
3. Calculation/export jobs keep UI interaction alive, bound queued work, reject
   obsolete results and recover after errors and cancellation.
4. Typed UI actions retain the target chosen at activation and cannot be swallowed
   by a feedback message.
5. Native and PDF fabrication measurements share exact shop-formatting semantics.
6. Candidate-preparation assertions inspect raw outputs and reject the deliberately
   incorrect linked-bookcase width.
7. All three sink check types cover acceptance, withdrawal, persistence,
   invalidation, stale requests and GUI routing.

The evidence below records the completed checks, review findings and practical
limits for these criteria.

## Incremental review findings

- The first preparation-test draft asserted that a countertop edit changed the
  design but did not assert the correct dependent dimensions. Review required
  independently expected geometry. The revised case changes base width to 42 in,
  top thickness to 1 1/2 in and ceiling to 96 in, then checks a linked-bookcase
  bottom at 36 1/2 in and an upper at 54 in with a 38 in box and 4 in crown.
- Sink lifecycle review required saved withdrawal as well as saved acceptance,
  stale requests from a different Session for every check type, and whole-project
  atomicity after rejected configuration changes. These were added to the tests.
- Early report-source review caught scoping from an already-filtered design while
  retaining the whole project. Review required keeping the whole source design
  too, always deriving new scopes from that pair, and sharing whole-project
  calculations across allocation scopes. The public source regression now covers
  A-to-B reselection and scoped-to-whole allocation reuse.

## Report-boundary verification

The coordinator independently reran 55 export unit tests and the first four public
source tests. The implementation added a fifth public regression afterward for
30-to-36-inch geometry and 3/4-to-11/16-inch material replacement with matching
document ID/revision; final suite execution includes that case.

The rebuilt debug CLI exported the isolated 97-cabinet house after the boundary
change. **All 22 returned files were byte-for-byte identical to the baseline**;
the only output change was their containing packet directory. This includes the
PDFs and CSVs. The original user project hash also matched the captured baseline.
Logs are `build-report-boundary.log`, `after-report-boundary.log`,
`export-verification.log` and `report-source-verification.log` under the local
output directory. This comparison precedes the remaining UI/job/formatting work;
final validation must check those changes too.

The first implementation slice passed `make verify`: **595 all-feature tests and
366 headless tests**, formatting, strict all-target/all-feature Clippy, and an
optimized release build. Log: `verify-report-boundary.log`. A subsequent focused
rerun passed the sink checkbox test after adding false-value UI assertions; the
coordinator inspected that follow-up. The independent reviewer found no production
blocker in TICKET-069/070/074/075. Its UI-withdrawal coverage finding was resolved.
Those four tickets completed the first slice. The following sections record the
remaining tickets and final combined verification.

## Background-job verification findings

The first native `report-jobs` walkthrough used the copied 97-cabinet house in a
debug build at both required sizes. Actual destination-button clicks succeeded
while calculation/export ran. Cold calculation took 790 ms at 1000×700 and
1,225 ms at 1600×1000; exports took 5,170 ms and 5,251 ms. These are local diagnostic
measurements, not release-build performance promises. The 23-file scoped packets
from the two window sizes were byte-identical, with no remaining staging folders.
Scoped GUI packets include contributor/context data and are not directly
byte-comparable to the 22-file whole-project CLI baseline.

Visual inspection caught a gap that controller-only assertions missed: completion
text existed in `status` but was not rendered on the normal Shopping or Plans
screens. The audit could also observe worker-idle before the UI drained its
terminal result. The implementation must retain unread results in its pending
signal and expose durable terminal feedback across destinations. A native rerun
after that fix is required before TICKET-071 is complete.

The TICKET-072 review also required keeping navigation consistent with captured
targets: adding a wall to a previously selected room must select that wall's
actual parent room, and fitting settings must open for the captured wall.

## Native reruns and output comparison

The terminal-feedback fix passed the independent native rerun in
`native-terminal/{1000,1600}/`. The audit now fails unless a successful export
result matches its captured source/project/scope and its feedback banner is visible
inside the window. Both logs contain `REPORT_EXPORT_DELIVERED_VISIBLE`; the
coordinator inspected the rendered completion banner. Cold calculation measured
783 / 1,329 ms and export 5,233 / 5,122 ms at the two sizes in the debug build.
Warm frame processing medians were 6.4 / 6.1 ms (95th percentile 12.0 / 12.8 ms).
These measure `show()` processing, not total input-to-display latency.

`native-actions/results.json` records **8/8 successful native runs**, **164
received clicks**, and 76 captured screens across `room-creation`,
`repeat-controls`, `island-setup`, and `typed-actions`, each at both sizes.
Assertions cover growing lists through 11 rooms, repeated wall/island creation,
copy-front-to-back/save/reopen, repeated upper sizing/splitting, undo/redo, and
return from insertion to fitting controls. Upper checks independently require
one 54-inch case or two 27-inch cases with the top mounted at 81 inches.

`native-fabrication/results.json` records **8/8 successful native runs**, **92
received clicks**, and 64 captures for `fabrication-units`, `cutting`, `plans`,
and `shopping-long`, each at both sizes. The units scenario clicks the actual
inch/mm selector, compares the saved project before/after browsing, and captures
cut rows, maps, drawer machining, assembly drawings and case parts. The coordinator
inspected representative captures, including long metric dimensions and 533 mm
drawer sides / 13 mm machining offsets. Capture counts do not imply every pixel
or every application control was individually reviewed.

After the production formatting changes, the debug CLI again produced **22/22
byte-identical whole-house output files** versus the original baseline (6.091 s
while native verification was also running). Evidence:
`final-house-debug-check.json` and `final-house-debug.log`. The default PDF policy
remains exact inch-first with metric fallback; native views respect the selected
display units. No export-unit option or persisted unit schema was introduced.

Representative scoped PDF pages were rendered with Poppler and visually inspected:
workshop page 9, cut-map key page 55, physical labels page 4, and machining reference
page 8. The inspected labels, dimensions and tables fit without overlap or clipping.
Images are in `pdf-review/`; this is a sample inspection, not a claim that all 1,137
pages across the four large-house documents were individually inspected.

## Final review resolution

The final independent production review found no open correctness findings.
It caught remaining native Plans thickness/front dimensions still using the old
rounded display; those now share the fabrication formatter. It also corrected an
independent test expectation: 1/64 inch is 0.396875 mm. A manufacturer-critical
1/2-inch value must display as 12.7 mm in both unit modes.

The representative output regression now selects a known calculated case side:
23 1/4 × 30 1/2 inches, or 590.55 × 774.7 mm. It verifies actual stock placement,
both-unit blank drawings, the dimension text command immediately following that
part's physical alias in the PDF map, and its own paper-label Raw command. It also
checks exact CSV dimensions and unchanged serialized source/design/cut-plan data.
The reviewer rechecked and closed the earlier whole-document-search weakness.

The first final `make verify` attempt stopped at strict lint because a new test
module preceded production items. The module was moved to the file end without a
lint exemption; focused tests, strict lint and formatting then passed. The complete
coordinator-owned rerun is recorded in `verify-final.log`.


## Final result

All seven tickets, TICKET-069 through TICKET-075, are marked **done** on
`implement/architecture-069-075`. No commit or push was performed.

The coordinator's final `make verify` completed successfully:

- Formatting and strict all-target/all-feature Clippy passed.
- **613 all-feature tests passed**, with two existing manual timing probes ignored.
- **368 headless tests passed**, with one existing manual timing probe ignored.
- The optimized Linux release build passed.

The full suite also caught two older blank-diagram expectations that retained a
trailing zero (863.60 / 584.20 mm); their exact new strings are 863.6 / 584.2 mm.
Those assertions were corrected to the independently known 34 / 23-inch values,
then the entire verification target was rerun successfully. No production change
was needed for that test correction. Failed interim logs remain beside the final
log so the validation history is explicit.

The final **release** CLI exported the isolated 97-cabinet house in **1.264 s**.
All **22 files matched the original baseline byte for byte**, including PDFs and
CSV data (`final-house-release-check.json`). This is a release CLI timing,
separate from the debug native GUI measurements above.

The original `/home/buddy/Documents/House-Main.cabinet.json` hash still matches its
pre-work hash. Ticket content before TICKET-069 is unchanged. The earlier
uncommitted implementation was preserved; four synthetic integration-test files
were intentionally relocated behind the private export unit-test boundary.
Final independent review has no open findings. Native evidence covers Linux at
the two documented window sizes; this pass does not claim Windows execution.
