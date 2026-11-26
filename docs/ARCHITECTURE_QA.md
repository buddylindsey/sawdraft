# Architecture stabilization verification

TICKET-028 through TICKET-031 keep the existing Design, Plans and Shopping workflow and portable formats. Implementation is in `e28115d`; focused sink-host/handle corrections are in `7c107be`. The preparation and accepted-state boundaries are recorded in ADR 0002.

The final source passes **337 all-features tests**, **229 headless tests**, strict all-target/all-feature Clippy, formatting and the optimized release build. The rebuilt executable opened the saved 96-inch ceiling example and its actual native elevation was inspected. This includes 20 new regressions: seven shared sink-verification tests, four preview-contract tests, three candidate-preparation tests, four shared sink-sizing tests and two additional UI tests. Existing UI tests also cover stale-review feedback. Four existing synthetic fixture families moved under the application unit-test boundary; their tests still run in the full suite, without a production setter for accepted project/design.

## Operation evidence

- Installation, apron and support checks are invalidated against finalized physical inputs, including cabinet placement/interior, materials, drawer geometry/slide rules and product/site records. Price, countertop/faucet appearance and external handle/hinge-count changes preserve unrelated checks. Moving a stable sink identity to another host compares both host interiors. Source/plumbing/support facts remain present.
- Explicit checks belong to a Session/revision and apply after automatic sink placement. Old or missing-target requests fail; cancelled requests do not approve later edits. Actual input at both supported sizes changes a previously checked sink's bowl depth from 9 to 8 inches, observes the unchecked installation flag, and deliberately checks it again.
- Two previews from one revision cannot overwrite each other after one applies. Progress, supply recording, handoff, undo/redo and matching-ID/revision file replacement invalidate prior previews. Rejection is atomic. Fresh previews recompute physical impacts; recorded quantities/history survive design apply and undo.
- Scoped report caches distinguish replacement Sessions with matching serialized identity/revision. A real-input Shopping regression replaces the source material name in such a Session and verifies the current report rather than the cached predecessor.
- Mixed bookcases and ordinary built-ins prepare repeatedly without changes to geometry, identities, parts, cut allocations or estimate output. Contextual and direct-draft crown edits agree for ordinary and square-door upper stacks; locked failures leave the source untouched. Existing refrigerator, bookcase, independent-base, migration, scoped report and physical-work regressions remain passing.
- Shared sizing reproduces the existing 48-inch width, 32 3/4-inch required depth and 24/16 1/2-inch centers. The depth is independently worked from 3/4 setback + 1/4 back + 30 bowl + two 1/2 clearances + 3/4 frame. Fractional profile changes remain exact; custom/multiple sinks retain the established positioning behavior. Invalid drawer/bowl conflicts remain blocked; valid proposals follow normal apply/undo. The source is not mutated by proposal calculation.

## Native evidence

The developer-operated native audit uses actual pointer, keyboard and wheel input in eframe. Mode `architecture` captures eight states at **1600×1000** and **1000×700**: checked sink, edited/unapproved sink, deliberately rechecked sink, measured sizing preview, stale preview after an application handoff operation, cancellation, contextual crown and numeric 96-inch local ceiling. The handoff operation deliberately simulates an application-level revision change while review is open; the ordinary GUI continues to block background editing.

Images and source snapshots: `output/ui/architecture/{1600,1000}/architecture-*.png` and matching `.cabinet.json`. Assertions check approval flags, bowl depths, retained 36-inch accepted width during the unaccepted sizing preview, and actual 50/38-inch upper-box heights beneath 108/96-inch ceilings with four-inch crown. Saved source comparisons confirm that the three sink states differ only in the deliberate bowl-depth/approval/revision changes, and that cancelling the stale review retains the complete accepted project including handoff. The stale message and Cancel action remain visible; Apply is disabled. The small-window inspector scrolls and keeps Duplicate/Delete available.

Reproduce with `cargo run --example layout_visual_audit -- 1600 1000 output/ui/architecture/1600 architecture`, using a native/virtual X display; substitute `1000 700` for the smaller size. Rebuilt release smoke evidence is `output/ui/architecture/release.png`.

## Review and limits

Independent Standards and Spec reviews cover the fixed implementation diff from `f880be9`. Spec review found moved-sink approval bypass and unrelated handle invalidation; both gained regressions and were cleared in follow-up review of `7c107be`. Standards review and follow-up have no actionable findings.

No physical construction, manufacturer certification or independent woodworker usability trial is claimed. The collision/readiness engine remains authoritative and sizing is a proposal. No schema, construction recipe, optimizer algorithm or PDF composition changed; no new PDF visual review is claimed. The operation parity tests compare derived output for equivalent accepted inputs rather than assuming an internal refactor is harmless.
