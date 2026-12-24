# Report ownership and publication

`Session::report_source()` captures the accepted Project and Design together with
the Session instance, project ID and revision. It is read-only and does not mutate
Session or run the cut optimizer. Cloning a source shares its immutable snapshot,
aliases and lazy calculation bundle. Accessing `project()` or `design()` is a
lightweight path for guide consumers; `calculations()` is the
explicit boundary that calculates cuts and estimate once for that source.

Use `with_scope` to keep the scope and purchase meaning with the captured source.
Independent scope reports filter the original whole-project Design before lazy
cutting and pricing. Re-selecting a scope from an already scoped source starts from
the retained whole-project snapshot. Combined allocation keeps the whole-project
cuts and estimate, then filters contributors for the selected scope. Scope names
are presentation text; `ReportKey` identity uses Session instance, project ID and
revision, scope kind and ID, and purchase basis.

Export entrypoints accept a `ReportSource`, not separate Project, Design, CutPlan
and Estimate values. Whole-project, independent-scope and combined-allocation
reports therefore retain their distinct meanings without a public unchecked
combination API. CLI and GUI exports use the same owner.

## Material refresh regression evidence (issue #56)

Material selections, plywood variants, supplier offers and prices use the same
accepted `Session::apply` boundary (`src/application.rs`). A changed candidate
increments the project revision and recalculates the accepted Design. Capturing
another source therefore produces a new revision key and cloned inputs; an older
source, including one whose calculations are still cold, retains its old inputs.
`cached_reports` and `poll_report_jobs` in `src/ui/shopping.rs` compare the current
Session/revision/scope/basis and requested generation before reusing or installing
results. No material-specific invalidation cache or report-side inheritance is
needed.

The existing regressions cover this contract in three groups:

- **Accepted inputs and scoped results:** In `tests/report_sources.rs`,
  `captured_report_inputs_and_cuts_stay_bound_to_the_accepted_geometry_and_materials`
  independently reconciles old/new cuts and retained scoped inputs.
  `tests/project_plywood_defaults.rs` checks accepted general/role selection with
  exact material IDs and dimensions. In `tests/material_specific_requirements.rs`,
  `resolved_large_blanks_separate_wood_and_thickness_and_round_shared_offers`
  requires separate birch, walnut and walnut-thin sheets and a 46000-cent total;
  `offcuts_entered_after_a_material_change_survive_design_undo_and_redo` checks
  current walnut cuts after an accepted selection change, and
  `independent_cabinet_and_wall_demand_use_shared_offers_and_scope_local_confirmations`
  checks scope-local demand. `tests/plywood_buying_scopes.rs` covers retained old
  missing-variant diagnostics and repaired whole-project/cabinet results.
- **Variants, offers and prices:** In `tests/plywood_buying_diagnostics.rs`,
  `linked_owner_diagnostics_keep_component_ids_and_survive_variant_repair`
  compares repaired and retained old-source diagnostics.
  `zero_price_repairs_cost_without_rewriting_captured_unknown_source` checks
  different old/new keys, one required/purchased sheet, explicit zero price and a
  complete 7800-cent total, then evaluates the old cold source and retains its
  unknown price/incomplete total. Supplier-offer acceptance/history is covered by
  `tests/physical_stock_history.rs`; the GUI price-edit path is covered by
  `tests/internal/ux_shopping.rs::materials_prices_dialog_edits_existing_offers_without_opening_construction_properties`.
  Offer edits use the same revision/snapshot guard; the delayed-result regression
  below exercises a generic accepted edit, not a separate offer-specific race.
- **Late results and lazy reads:** In `src/ui/report_job_tests.rs`,
  `replacement_session_and_edit_cannot_install_old_calculation` blocks the worker
  deterministically and rejects its old result after an accepted edit or Session
  replacement. `completed_obsolete_scope_retires_request_and_can_be_requested_again`
  covers scope changes; `blocked_calculation_coalesces_and_frames_and_guide_navigation_continue`
  checks one submission across repeated frames, responsive guide access, cache
  identity and warm export reuse. `src/ui/report_jobs.rs` tests bounded queue
  replacement while preserving an accepted export. In `tests/report_sources.rs`,
  `guide_inputs_are_lightweight_and_scoped_sources_always_start_from_the_whole_snapshot`
  checks lazy reads and shared calculations. Read-only browsing preserves accepted
  state in `tests/plywood_catalog_editor.rs::cancel_and_repeated_browsing_preserve_accepted_profile_project_and_disk`
  and `tests/internal/repeat_use_ui.rs::repeat_audit_navigation_preview_details_and_settings_never_mutate_source`.

This is existing-coverage verification, as authorized by issue #56's coordinator
acceptance note. No production behavior or tests changed. Focused verification on
2026-12-24 ran the seven integration targets named below (42 tests), the
`--lib report_job` filter (10 tests), the GUI price-edit and read-only navigation
tests (one each), formatting, Clippy with warnings denied, and the four Python
tool tests. All passed. Commands:

```sh
cargo test --locked --all-features --test report_sources --test plywood_buying_diagnostics --test plywood_buying_scopes --test material_specific_requirements --test project_plywood_defaults --test plywood_catalog_editor --test physical_stock_history
cargo test --locked --all-features --lib report_job
cargo test --locked --all-features --lib materials_prices_dialog_edits_existing_offers_without_opening_construction_properties
cargo test --locked --all-features --test usability_cleanup_ui repeat_audit_navigation_preview_details_and_settings_never_mutate_source
make check-format lint
python3 -m unittest discover -s tools/tests
```

The factory runner owns the full repository checks after this implementation
phase. Native screenshots were not taken: this change only records evidence and
does not change UI controls, layout, artwork or document rendering.

## Packet paths and recovery

An export renders every CSV and PDF, including scope context and provenance, into
a task-owned staging directory inside the chosen destination. After every output
has been written and checked, one same-filesystem directory rename publishes the
complete packet as `report-revision-<revision>-<unique-id>/`. Export returns the
actual final file paths; consumers should follow those paths rather than assume
files are written directly in the chosen folder. The rename is the publication
commit point. A failed render or rename leaves prior packets and other destination
files intact. Failed tasks remove only their own staging directory.

A process crash can leave a hidden `.sawdraft-staging-<unique-id>` directory. Treat
it as incomplete; remove only that exact SawDraft staging directory after checking
that no export is running. Published `report-revision-*` directories are complete
snapshots and should be managed as user output. SawDraft does not delete older
packets, unrelated files, or retired CSVs from the chosen destination.

Synthetic report fixtures that intentionally pair hand-built Design data with
derived cuts and estimates live in `src/export/test_*.rs` behind the export unit
test boundary. Public integration contracts for accepted snapshots and scope
selection live in `tests/report_sources.rs`.

## Native report jobs

Shopping and Cut List submit immutable sources to one worker instead of optimizing
or exporting on the UI thread. The worker has one running job, one replaceable
pending calculation and one accepted pending export. Equivalent calculations
coalesce; replacing a queued calculation produces a discarded result so its UI
request can be retired. An accepted export survives calculation requests.
Repeated exports coalesce only when source key, destination and detailed-output
choice all match; another export is rejected with visible feedback while one is
accepted. These limits apply across New/Open: the application transfers the worker
and cancels work for the outgoing Session rather than abandoning running optimizers.

The GUI polls completed, failed and discarded results. Calculation installation
requires the expected generation, Session instance, project ID/revision and
scope/purchase basis. Terminal results retire their request even when navigation
makes the result obsolete. Errors stop the busy state and expose an explicit retry.
The scoped report cache remains independent of the whole-project cache used for
allocation; a cabinet label never acquires whole-house quantities. Export captures
its source at activation and reuses its calculation bundle when available.
Completion and failure messages name the captured project, revision and scope,
including when the accepted design changes while export is running.

Plans/build instructions retain their separate lightweight accepted-design cache:
they neither schedule jobs nor acquire an optimizer dependency. Navigation and UI
repainting continue during calculations. An updating Shopping list restores its
scroll position when current rows return, preserving price-editing context without
presenting old cuts or buying counts as current.

Cancellation is cooperative: an optimizer already running finishes its calculation
before the next checkpoint. A cancelled export cannot publish afterward: cancellation
and directory rename use the same lock. Once rename succeeds, cancellation returns
false and the packet remains complete. `PublicationControl` is single-use, including
after failure or successful commit. Dropping the worker owner cancels active work
and closes its queue without waiting on the UI thread. Worker panics become failed
results and the worker can accept a retry.

### Reproducible native audit

Build `layout_visual_audit` in the configuration being measured, then run its
`report-jobs` mode at both 1000×700 and 1600×1000. An optional final project path is
loaded into memory without saving over that source; without it a 30-cabinet fixture
is used. For example:

```sh
cargo build --example layout_visual_audit
xvfb-run -a target/debug/examples/layout_visual_audit 1000 700 output/ui/report-jobs/1000 report-jobs /path/to/copied-house.cabinet.json
xvfb-run -a target/debug/examples/layout_visual_audit 1600 1000 output/ui/report-jobs/1600 report-jobs /path/to/copied-house.cabinet.json
```

The mode navigates via actual destination controls during cold calculation and
export, captures warm Shopping/Cut List and busy navigation, and waits for terminal
work before the final capture. `REPORT_JOB_MS` records cold calculation and export
separately, with frame counts; `REPORT_FRAME_MS` records busy and warm frames.
State the build configuration with any timing result. A fast job may finish before
a scripted navigation click; the barrier-controlled lifecycle tests, rather than a
millisecond threshold, establish navigation/repaint behavior while work is blocked.
This recipe is planned verification until the native mode is actually executed.
