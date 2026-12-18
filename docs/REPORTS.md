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
