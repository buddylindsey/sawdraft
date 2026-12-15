# Repeat-use control audit · 1 December 2026

Later follow-up: [the file workflow investigation](FILE_WORKFLOW_QA.md) found an
Open/New stale-frame failure this pass missed. Its conflicting-snapshot tests
supersede the earlier identical-file Open checks below.

The earlier control review missed growing menus and actions that worked once but
failed on reuse. This pass adds same-project mouse/keyboard tests, reruns native
walkthroughs, and checks real Linux file dialogs using scratch documents. It fixes
the failures found; it does not redesign the screens.

## Failures corrected

| Failure | Result |
| --- | --- |
| Wall/Island menu cached its earlier, shorter bounds. Add actions could be clipped, and a click could reach the elevation behind the menu. | Bounded scrolling choices, pinned add footer, count-sensitive popup identity and explicit close after selection/creation. The input test grows one room to ten alternating walls/islands. |
| Custom layout **+ Shelf** always tried 12 inches. Another click could overlap the previous shelf and be rejected. | A shared planning operation finds a free interval using calculated cabinet/part geometry. Existing shelves retain their IDs, positions and depths. No-space rejection stays beside the action; remove a shelf and retry works. |
| Shelf pins in an earlier column could not find the next partition because it had not been generated yet. | Generate all supports before section contents. Both columns now accept repeated shelves with two supports/four bores per adjustable shelf. |
| Internal-partition pin bores used cabinet-bottom rather than part-bottom coordinates. | Subtract the support's actual bottom datum. With ¾-inch stock, an 18-inch shelf underside and ¼-inch pins: side ordinate **17⅞ inches**, partition ordinate **17⅛ inches**. Both support the same shelf elevation. |

The last correction changes generated drilling on existing partition-supported
shelves. Regenerate their drawings before drilling; physical-work fingerprints
already include machining, so recorded pieces can be flagged as changed. This is
a coordinate correction, not a new construction recipe or hardware approval.

## What was exercised

`tests/internal/repeat_use_ui.rs` adds **14 actual-input tests**, each at
**1000×700 and 1600×1000**. These use the real app's egui mouse/keyboard events,
selection, scroll areas and accepted Session state. Repetition occurs within one
app/project instance; the tests assert results rather than merely finding buttons.

| Interaction family | Reuse / result checked |
| --- | --- |
| Rooms, walls and islands | Existing ten-room regression; new dropdown test adds nine areas without losing the original wall. Native menu/footer captures and accepted counts. |
| Cabinets | Duplicate/delete/Undo/Redo three times; cycle all five everyday base-front layouts three times while retaining dimensions and position. |
| Appliances | Duplicate/delete/reselect/Undo/Redo three times. Add/remove both enclosure panels and three service/swing reservations repeatedly. |
| Windows, doors, pass-throughs | Each type added/deleted/undone/redone three times, with wall ownership asserted. |
| Sinks | Grow one to three sinks and remove back to one three times; independently check centered positions and unchanged section identity. |
| Shelves | Add repeatedly at distinct valid positions; reject a full layout three times without mutation, remove one, retry successfully. Six operation tests cover actual thickness/depth, independent base height, drawers/structural shelves, both columns, pin bounds, Undo/Redo and serialization. |
| Crown | Three styles and None repeated three times; top height and restored cabinet envelope checked. Existing stacked-upper and refrigerator regressions retained. |
| Bookcases | Above-base creation, configured heights, ceiling fill, even shelf spacing, delete/recreate three times. |
| Hardware and stock catalogs | Add/name/close/reopen/remove, preview cancellation and retry; original catalog contents restored. |
| Design navigation | Preview, inspection, all seven side/section views, return, destination navigation and all four Materials tabs repeated three times; source unchanged. |
| Plans and cut list | Tab and material-filter cycles, return to Design; existing native guide sections, part/map links, scope, empty and excluded-part walkthroughs rerun. |
| Shopping | Review-price route, visible price editing, exact saved cents and leaving/returning repeated. Existing scope, bulk/stock purchasing, long-list and optional recorded-supply tests retained. |
| Construction, drawers, bases, clearances, installation, grouping, upper settings | Existing native `controls`, `cleanup-deep`, `construction`, `architecture`, `drawer-rails`, `bookcase`, `crown` and `upper-settings` walkthroughs rerun; existing numerical and actual-input regressions run in the full suite. These are supporting coverage, not fourteen new repeat tests for every advanced field. |
| Import, source, previews and recovery | Native valid/invalid JSON, change preview/cancel, unsaved replacement, recovery choices/errors, saved/reopened fixtures; Session and input regressions retained. Real picker checks below supplement these. |
| Optional recorded work | Existing supply/quantity/handoff/changed-and-removed-part tests and native walkthroughs rerun. Recording actual work is intentionally separate from design Undo; an already-current verification can be disabled deliberately. |

The regenerated [control inventory](CONTROL_INVENTORY.csv) has **683 lexical call
sites** across every UI source family. It is a source-review index, not 683 unique
widgets or 683 manually clicked controls. The broader placement/necessity decisions
remain in [the control audit](CONTROL_AUDIT.md). Conditional choices, arbitrary
user values and every combination of settings are not exhaustively covered.

## Native evidence

The isolated Linux native runner completed:

- **48/48 baseline cases:** 24 modes at both sizes; 450 captures, 836 attempted inputs.
- **12/12 follow-up cases:** repeat-controls, controls, files, plans, cutting and
  shopping at both sizes; 168 captures, 280 attempted inputs.
- **2/2 final repeat-controls cases:** final calculation and scrolling changes;
  36 captures, 52 attempted inputs. Each case has 26 actual widget click receipts,
  including five Add wall, four Add island and three Add shelf receipts. Accepted
  project assertions separately verify counts, selection and shelf positions.

These are **654 generated captures**, not a claim that all 654 images were inspected
one by one. Representative changed menus, shelf inspectors, file/recovery/import
dialogs, catalog review, cut maps and Plans/Shopping screens were visually checked.
Logs distinguish `INPUT` attempts from `RECEIVED` widget clicks; a click receipt
alone still does not prove its intended state change.

Ignored evidence lives under `output/ui/repeat-audit/{baseline,final,final-repeat}`.
Each capture has a corresponding accepted project JSON; runner results include
exit status, counts and log paths. Same-instance test click traces can be enabled
with `SAWDRAFT_AUDIT_TRACE_DIR`; they record keys/state summaries, not entered text.

## Real file and export dialogs

An additional Xvfb session with an isolated D-Bus/GTK portal and XDG directories
used real system dialogs, rather than a mocked picker. Only temporary copies were
used; the user's house project was not saved or changed.

- Save a new scratch project; Save As a second file; Save again without a chooser.
- Cancel Save As, retry, save a third file; compare exact parsed project content.
- Cancel Open, retry, reopen the first saved project; inspect opened status/design.
- Export from Plans to the scratch folder. Cancel Shopping export, retry and export
  to a separate scratch folder. Both produce a readable 19-page PDF and 19 CSVs;
  aliases, parts, grouped cuts and procurement rows agree between the two routes.
- Export selected reusable cabinet JSON; verify its format/version and selected
  dimensions, reopen the export dialog and cancel. Read it back through Import's
  actual file picker for validation/preview, accept the second cabinet at 30 inches,
  then Undo and compare the original room/cabinet content exactly.

The headless display has no window manager, so the GTK picker required explicit
focus/positioning. This is test-environment setup, not a SawDraft fix. System dialog
behavior was checked on Linux only; no Windows or macOS native testing is claimed.
Scratch dialog captures, receipts and exported documents are retained under
`output/ui/repeat-audit/system-dialogs`; display authentication is excluded.

## Reproduce and maintain

```sh
make verify
SAWDRAFT_AUDIT_TRACE_DIR=/tmp/sawdraft-controls cargo test --locked --test usability_cleanup_ui
cargo test --locked --test shelf_insertion
cargo build --locked --all-features --example layout_visual_audit
python3 tools/run_native_audit.py --output output/ui/repeat-audit/recheck --modes repeat-controls controls files plans cutting shopping
python3 tools/control_inventory.py --output docs/CONTROL_INVENTORY.csv
```

Full verification passed **490 all-feature tests / 301 headless tests**, formatting,
strict all-target/all-feature Clippy and optimized release build. Preserve these
repeat tests when changing menus, dialogs or editors: test action → result → next
action in the same session, including cancel/retry and target switching. A fresh
fixture for every click would miss the original failure again.
