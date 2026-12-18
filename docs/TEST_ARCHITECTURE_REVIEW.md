# Test architecture review — 2026-11-26

The cabinet_tdd reviewer and cabinet_architect reviewed application source at `83b0307`, the existing test families and their architecture contracts. The suite generally uses the intended boundaries: independently worked calculations, Session operations for accepted changes, portable-file tests and focused egui input tests. Three bounded improvements would increase confidence. These are test gaps; none establishes an incorrect current production cut or accepted cabinet.

## Prioritized findings

### 1. Reconcile cutting output with source demand (P2)

`tests/workshop.rs:60–74` checks seven placements and replays full cuts and kerf. The replay helper accepts Project and CutPlan, but not the input Design. It establishes that the emitted blanks are executable leaves; it cannot establish that those leaves have the requested dimensions/material or represent unique requested physical instances.

The portfolio regression at `tests/workshop.rs:509–537` adds meaningful expectations for A/B/C IDs, positions, first-cut position and rotation. Alias and export tests also constrain labels. Those checks do not replace a general source-demand reconciliation.

**Demonstrated test-helper weakness:** a temporary Rust program included the existing workshop test file unchanged and called its actual replay helper. A plan optimized from seven valid 9×19-inch parts passed the same count/replay checks even when the demand being checked was seven 10×20-inch parts. A separate correctly sized plan with all seven placements labeled as instance 1 also passed replay. This deliberately supplied wrong output to the assertion helper; it did not mutate or demonstrate a defect in the optimizer.

Pass the source Design into the existing helper. Reconcile exact raw dimensions with allowed rotation/grain, material compatibility and unique valid part/instance keys. Mapped, schedule-only and excluded quantities should partition source demand without omissions or inventions. Add focused bad-plan counterexamples proving those assertions fail. Retain the physical cut/kerf replay and independent portfolio examples; a new testing framework is unnecessary.

### 2. Compare prepared candidates without repairing them first (P2)

`tests/candidate_preparation.rs:34–51` constructs new Sessions before comparing candidates and derived outputs. Session construction normalizes bookcases. The helper can therefore repair a raw prepared mismatch before asserting equality. The mixed-group idempotence case at line 54 uses an unchanged accepted fixture; the changed crown case at line 74 does not change its bookcase dependencies.

**Demonstrated test-helper weakness:** another temporary program included the existing candidate-preparation test file unchanged. It made a one-inch raw bookcase-width discrepancy, asserted the original projects were unequal, and then successfully called the current equality helper because Session construction normalized the mismatch away.

**Resolution (2026-12-16):** `tests/candidate_preparation.rs` now compares the raw projects and designs from the existing `ChangePreview` values, and derives cuts and estimates from those same values. A negative control confirms a deliberately changed bookcase width fails the comparison before any new Session can normalize it. Additional cases exercise a supporting-base width, countertop thickness and crown fit; existing preview checks continue to cover repeated preparation, apply, no-op revision and identity preservation. This directly protects ADR 0002's finalization owner.

### 3. Cover successful and withdrawn apron/support confirmations (P2)

`tests/architecture_operations.rs:152–167` covers an Installation request in a preview, cancellation and missing-target Support rejection. `tests/usability_cleanup_ui.rs:671–703` covers accepted Installation checkbox input. The successful Apron and Support request branches, and an explicit `verified=false` withdrawal, lack equivalent behavioral coverage.

**Resolution (2026-12-16):** `tests/architecture_operations.rs` now sends explicit true and false requests for Installation, Apron and Support through Session preview, validation and apply. It covers undo/redo, cancellation, stale requests, missing targets/configuration, preservation of entered product/support facts, and save/reopen. A thin UI-route test clicks each of the three actual checkboxes and confirms only the intended approval flag changes. Existing basis-change tests continue to cover selective invalidation. The original finding remains a coverage gap only; no production behavior change was required.

## Architecture agreement

Use Session preview/validate/apply for accepted geometry, revision, finalization, verification, history and cache contracts. Use pure domain operations with independent worked values for numerical rules. Compare prepared results directly; constructors that normalize are unsuitable assertion adapters for preparation correctness.

Keep deliberately synthetic Part/Design/procurement/packet fixtures. Their independent quantities and prices make numerical failures clear, and ADR 0002 explicitly allows them inside the application test boundary. Workflow tests should use public operations when that lifecycle is the behavior under test. Preparing coherent UI fixtures before constructing DesignerApp is a useful later cleanup; wholesale migration or removal of internal fixtures is unwarranted.

The two reviewers challenged apparent missing handoff and sink-persistence coverage against the full suite. Existing counterexamples in `tests/ui_workflow.rs:1756–1794` and `tests/sink_spacing.rs:61–92` establish those behaviors, so the broad missing-coverage claims were discarded. No architectural disagreement remains in the findings above.

## Complete source-family inventory

All 45 test-bearing Rust sources were reviewed by family: 38 integration files, four internal files and three inline sources. The three shared support files, internal discovery module, native example runner, Cargo feature configuration and documented invocation/evidence were also inspected.

| Principal seam / behavior | Test sources (names under tests unless qualified) |
| --- | --- |
| Exact measurements, construction, interference | construction; construction_interference; ux_measurements |
| Layout, placement, operating reserves | appliances; kick_plate; layout_workflow; mixed_reorder; neighbor_snapping; operating_clearance; pass_through; selected_space; simple_design |
| Planning and stable assembly identities | bookcases; crowns; planning_additions; sink_spacing; sink_sizing |
| Session, prepared changes and physical facts | architecture_operations; candidate_preparation; preview_contract; project_workflow; internal/project_work |
| Portable contracts and migrations | bookcase_persistence; refinement_persistence |
| Cutting, procurement, costs, packets and exports | build_packet; bulk_hardwood; estimate_regressions; packet_contract; purchasing_scopes; shop_reports; workshop |
| Actual-input selection, editing and scope wiring | bookcase_ui; crown_ui; elevation_interaction; layout_visual_audit; placement_sizing; plans_ui; ui_workflow; usability_cleanup_ui; internal/cutting_ui; internal/simple_design_ui; internal/ux_shopping |
| Inline focused checks | src/export/shop.rs; src/ui/appliance_insert.rs; src/ui/elevation_view.rs |

Internal families are discovered through the application unit-test module. GUI families are feature-gated. The separately invoked native audit example is additional evidence, not something ordinary cargo test executes.

## Fresh execution and limits

- `cargo test --all-features --no-fail-fast`: 337 passed, zero failed.
- `cargo test --no-default-features`: 229 passed, zero failed; this is the headless subset, not 229 additional independent tests.
- `cargo clippy --all-targets --all-features -- -D warnings`: passed.
- Source inventory: 337 test functions across 45 test-bearing files, with no ignored tests found.
- Temporary probes compiled against the built library and included existing assertion helpers. Sources/results remain under `/tmp/cabinet-test-oracle-probe/`; no repository application/test file was changed. The cutting probe is `probe.rs`/`result.txt`; the preparation probe is `preparation_probe.rs`/`preparation_result.txt`.

The fresh runs belong to the coordinator; reviewers inspected code and cross-checked the logs rather than duplicating expensive runs. Previous native, release and PDF records remain historical evidence; those checks were not rerun for this review. This audit does not measure coverage percentage or establish that historical changes were written test-first.

A subsequent small improvement is to assert the intended collision/readiness evidence in the invalid sink-sizing test, rather than accepting any validation error. Prioritize the three findings first. No product/test implementation or ticket-status change is part of this review.
