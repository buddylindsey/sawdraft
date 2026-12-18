# First three alpha readiness gates

2026-12-15 · application baseline `0c5f844` plus test-only TICKET-061 changes.
Linux native eframe; no production behavior, construction rules or user files changed.

## Result

| Gate | Result | Remaining concern |
| --- | --- | --- |
| Protect saved work | Normal workflows pass; one reproducible blocker | Inconsistent linked-bookcase geometry silently changes on opening. |
| Account for cut parts | Pass for tested designs and mutations | Accounting is not proof of globally minimal sheet use or physical build validity. Explicit exclusions still need resolution. |
| Beginner design → shopping → plans | Scripted native flow and export pass; usability needs work | The default two-cabinet packet is 28 pages, with dense text, small diagrams and difficult measurement presentation. |

Testing is complete for this pass. These results do **not** declare the release
ready. Fix or explicitly surface the bookcase geometry repair before inviting
people to rely on saved projects. The packet's readability deserves a focused
follow-up, not another broad product redesign.

## 1. File preservation and recovery

Ran the 21 project-workflow, four file-preservation and nine bookcase-persistence
tests. Coverage includes Save As switching the active file without rewriting the
original, failure preserving dirty work/path/checkpoint, backup-write failure,
unchanged-save backup retention, corrupt Open, changed/unrelated recovery copies,
revision-only differences, restore/dismiss and symlink saves.

Added a whole-project and calculated-parts comparison over five disk save/open
cycles for a canonical linked bookcase. The original expected model is captured
before any Session constructor can normalize it.

A read-only probe of the supplied House-Main file found:

- 97 cabinets; 2,971 source part rows.
- Raw deserialized project equals the parsed project, including all geometry.
- Five save/open cycles on a temporary copy preserve the entire project and parts.
- Original file bytes compared equal after the audit; no original or original
  backup/recovery files were changed.
- All cut demand reconciles: 1,032 mapped units, 930 bulk-hardwood scheduled units,
  and 1,009 explicitly excluded units. The last category is **not** a build-ready
  purchase/cut list; passing accounting does not approve those exclusions.

### Reproduced blocker: silent linked-bookcase repair

Construct a linked bookcase on a 36-inch base, then give its saved root cabinet a
30-inch width while leaving its managed group/link unchanged. `save_project`
accepts and writes that 30-inch value. `load_project` changes it to 36 inches;
calculated parts change too. A Session opened from the result is clean, so the
user receives no unsaved-change signal. Loading alone leaves disk bytes intact,
but a subsequent deliberate save can replace the original dimensions.

`noncanonical_linked_bookcase_load_currently_changes_saved_geometry` explicitly
characterizes this current behavior. Its passing result proves reproducibility,
**not** that the behavior is acceptable. The current House-Main file does not
trigger it. A fix needs an explicit compatibility decision: preserve the source,
reject with a useful recovery route, or present a reviewable repair. Merely
marking a silently repaired project dirty does not explain what changed.

### Native file flows

At both 1000×700 and 1600×1000, exercised edit → Save, Cancel New → retain edits,
Discard New, first-project save/reopen, recovery restore → deliberate Save,
corrupt recovery dismissal, and repeated switching between two same-ID/revision
files. Added outcome assertions for retained dimensions, dirty state, saved
content, recovery preservation and checkpoint removal after saving restored work.
Inspected the recovery explanation and available actions at the smaller size.

Limits: Save As paths and export destinations are supplied by the audit harness;
this round does not retest the real OS file/folder pickers, process termination
while writing, disk-full behavior, Windows/macOS, or power-loss durability.
Existing write-failure tests simulate a blocked backup destination. Corrupt-primary
GUI recovery remains a known gap; see [file workflow QA](FILE_WORKFLOW_QA.md).

## 2. Independent source-to-cut accounting

Added `tests/support/cut_accounting.rs`, checking the plan against source Design
parts rather than trusting the placements to define their own expected geometry.
It checks source revision, IDs, exact raw dimensions, grain/rotation, material and
thickness, stock dimensions/category/availability, offcut uniqueness, mapped
instance uniqueness, trim/bounds/panel limits and nonoverlap. Every source quantity
must equal mapped + schedule-only + explicitly excluded quantities. Schedule-only
entries must be ready bulk hardwood; mapped parts must be ready.

The existing full guillotine-cut/kerf replay now invokes this oracle first. The
oracle is also exercised for rotated fits, measured lumber, finite/offcut stock,
wrong-thickness rejection and provisional parts. Eleven layout fixtures cover
fractional sizes, kitchens, multiple sinks, refrigerator uppers, room openings,
stacked uppers and island faces, each through project, room, wall and cabinet
export scopes using the same Session/scoping operations as the app.

Mutation checks demonstrate rejection of wrong size, missing unit, duplicate
physical instance, unknown part, wrong material, forbidden rotation and excess
excluded/scheduled quantity. A valid executable plan for seven **9×19** blanks is
rejected against source demand for seven **10×20** blanks—the old replay-only
check could not detect that mistake.

A worked mixed example reconciles seven sheet blanks + six bulk-hardwood blanks +
five excluded blanks. The native beginner project's 89 source part rows reconcile
to 50 mapped blanks and 39 hardwood schedule-only blanks, with no excluded blanks.

Limits: unmapped entries expose quantities, not per-instance IDs. This test proves
conservation by part/count for scheduled and excluded demand, not individual
identity of those unmapped units. It does not independently certify every
construction formula, mounting method or hardware specification, and does not
claim a mathematically optimal nesting solution.

## 3. Beginner workflow and actual packet

New `early-release` native audit starts empty, adds a 96-inch wall and 30-inch
three-drawer cabinet, resizes it to 24 inches, exercises Undo/Redo, then adds a
36-inch drawer-over-doors cabinet. It saves/reopens, visits Shopping, scrolls the
material list, opens the cabinet-box guide and cut sizes, and exports using the
same scoped-export function as the GUI. Assertions check sizes/counts, no blocking
design errors, saved-state equality and absence of edits from browsing/export.

Both window sizes pass. This is a developer-operated regression journey, not a
fresh study with an independent novice. Screenshots confirm visible Add/edit/
Duplicate/Delete controls, whole-project scope, sheet/board-foot totals, accessible
material rows after scrolling, cut sizes and selected-part assembly diagrams.

Both runs export 20 nonempty files. The small-window project's actual PDF was
rendered with Poppler: all 28 pages reviewed in contact sheets, with full-size
checks of purchasing, cutting and build/machining pages. Content is present and
no obvious page-edge clipping was found in those views. Purchasing shows six
sheets across four distinct material/thickness groups and 11.96 board feet,
matching the UI. These are whole-sheet purchases, not six equivalent sheets.

Readability findings:

- Two cabinets produce 28 pages; some continuation pages have only one entry.
- Purchasing repeats status/procurement details as paragraphs instead of the
  app's easily scanned material table. `USD 0.00 known; INCOMPLETE` is less clear
  than the UI's `Cost unknown`.
- Small cabinet/connection diagrams and machining tables still require extensive
  cross-reference between part, material and note keys.
- Exact hardware dimensions can switch to metric while adjacent values use
  inches. Notes can expose fractions such as `187/508 in` for a 9.35 mm fitted
  spacer. Numeric precision is retained, but the presentation is awkward.
- Generated scope prefixes/IDs crowd out useful project names in PDF headers.
- Shopping initially devotes much of the short window to warnings, though the
  entire content scrolls and the purchasing table becomes usable after scrolling.

Suggested follow-up: a compact default packet with a clear materials table,
larger cabinet/assembly sketches, adjacent machining dimensions and optional
reference details. Keep exact source values and explicit unresolved-build notes.

## Verification and reproducible evidence

- Full all-feature suite: 565 passing tests.
- Full headless suite: 340 passing tests.
- Focused bookcase/workshop tests rerun after final test strengthening.
- Formatting and strict all-target/all-feature Clippy pass.
- Initial six native runs: 82 screenshots, 94 attempted inputs, 90 click/edit
  receipts; all pass. Additional file-flow assertion rerun at both sizes passes.
- No release publishing, commit/push, packaging test or physical build this pass.

Commands:

```sh
cargo test --locked --test workshop --test bookcase_persistence --test file_preservation --test project_workflow
cargo build --locked --example layout_visual_audit
python3 tools/run_native_audit.py --output output/ui/alpha-readiness --modes files open-replace early-release --jobs 2
```

Ignored local evidence is under `output/ui/alpha-readiness/` and
`output/ui/alpha-readiness-final/`. The packet is
`output/ui/alpha-readiness/1000/early-release/packet/workshop-revision-8.pdf`;
its rendered pages/contact sheets are in `output/ui/alpha-readiness/pdf-rendered/`.
The house probe used a temporary Rust executable linked against the tested library
and the shared accounting oracle, and removed its temporary project copies.

## Visual packet follow-up

TICKET-062 implements the focused cut-piece/assembly-label pass. See
[visual build QA](VISUAL_BUILD_QA.md) for the changed packet, sticky-note/paper-label
workflow, scope/accounting tests and native/PDF evidence. The findings above
remain the historical TICKET-061 baseline; the file-normalization blocker is not
resolved by the presentation changes.
