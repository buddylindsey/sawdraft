# Interactive-control audit · 28 November 2026

Follow-up: [1 December repeat-use audit](REPEAT_USE_AUDIT.md) corrects failures this
earlier pass missed and adds actual Linux file-picker checks. Its newer coverage
record supersedes the OS-chooser exclusion below for the exercised Linux routes.

The main Design → Plans → Shopping workflow is worth keeping. The most serious
problems were misleading actions and duplicate/context-inappropriate editors, rather
than a need for more screens. This pass traces the native UI controls to their
handlers/model fields, fixes the concrete defects below, and checks actual input
and native rendering at 1000×700 and 1600×1000.

## What was reviewed

[CONTROL_INVENTORY.csv](CONTROL_INVENTORY.csv) is the line-level source inventory.
Regenerate it with:

```sh
python3 tools/control_inventory.py --output docs/CONTROL_INVENTORY.csv
```

This is a lexical review aid, not a Rust parser or an exhaustive accessibility
tree. It includes shared helpers, container headings and conditional/loop call
sites: one row may generate many runtime controls, and helper rows may overlap
caller rows. Source lines change with edits. Canvas/keyboard/OS controls require
the separate checklist below. **The inventory count is not a count of controls
manually clicked or a claim that every combination has been tested.**

The inventory's rendering families were reviewed for binding/action, intended
result, location, duplication and necessity. Evidence below distinguishes source
review from exercised paths. “Input” means real egui mouse/keyboard events through
the app; “native” means rendered eframe screenshots inspected on Linux. Existing
regressions are supporting evidence, not newly performed human usability studies.

| Rendering family / source | Placement and necessity decision | Evidence / outcome |
| --- | --- | --- |
| Toolbar, project menu, navigator, display units (`navigation`, root `ui`) | Keep stable destinations and project lifecycle actions. Optional navigator and recorded work stay under Advanced tools. Save As and contextual Materials shortcuts are intentional. | Input + native. Disabled Undo/Redo now reflect history; nested menu actions close the menu explicitly. |
| New/Open/Save/replacement/recovery (`files`, root dialogs) | Keep current-file information, draft protection and explicit recovery choices. File locations remain optional detail. | Input/session regressions + prior native file/recovery walkthrough. OS chooser interaction remains outside this audit. |
| Room/wall/island organization (`simple_design`, `project_setup`, root properties) | Room measurements precede organization. Keep toolbar creation and contextual room list; remove duplicate empty-state creation buttons. | Input + native; empty-room, room switching and first wall tests. |
| Wall fit, height references, position/rotation (`planning_controls`, `project_setup`, root wall fields) | Wall-specific settings belong under Wall settings. Keep physical references separate from presentation dimensions. Rotation offers supported quarter turns. | Source + input/native wall-fitting evidence; focused correction dialog blocks background commands. |
| Elevation, preview, all-side drawing (`elevation_view`) | Keep canvas selection/dragging, gap insertion, fit/zoom/pan and clean Preview. Detail views belong behind a selected cabinet. | Input + native; selection, snap/swap, fast drag, cancellation and return-to-owner regressions. |
| Add-to-space / gap choices (`insert`) | Keep one inline chooser and explicit preview/Add/Cancel. Room openings belong in Other layouts; extra appliances belong in Appliances. | Input + native. Reserved-space shortcut now selects a reservation immediately. |
| Appliance insertion (`appliance_insert`) | Keep category/type, measured envelope and position in insertion; detailed installation evidence stays in selected-object details. | Source + existing appliance-input tests; native appliance choices. |
| Cabinet basics (`simple_design`) | Name, width, height, depth, fronts and visible Duplicate/Delete belong to the selected cabinet. | Input + native. Manual height now applies to one upper, and restoring automatic sizing actually resizes it. |
| Custom sections/fronts/shelves (`cabinet_settings`) | Keep advanced custom arrangement behind its disclosure; ordinary layouts retain the simple selector. | Source + input/native custom-layout evidence. Hardware choices only appear for applicable front/shelf types. |
| Drawer dimensions/products/parts (`drawer_inspection`, `simple_design`) | Per-drawer dimensions stay under Drawer sizes; deeper rules and part inspection remain optional. | Input + native. Generated-part buttons use names and open working part inspection. |
| Cabinet construction/finish/locks (`cabinet_settings`) | Keep local overrides separate from shared Materials & hardware. Do not expose controls that cannot affect this cabinet. | Input + native. Customize disappears after use; reset appears when applicable; height/depth lock wording/context corrected. |
| Independent kick plates (`base_editor`) | Retain each cabinet's physical base and explicit options. | Source + existing base-operation tests/native build views. Reset is offered only when values differ. |
| Sink size/count/shape/faucets (`planning_controls`) | Everyday visual dimensions remain in cabinet details; manufacturer requirements remain separate. | Source + input/native single/multiple-sink regressions. |
| Sink installation/support/apron/plumbing (`sink_installation`) | Keep these under installation details. Reservations must be editable/removable without removing the sink. | Input + native. Add no longer creates an immediately rejected collision; new reservations are explicitly incomplete, and positions use named box references. Remove is undoable. |
| Appliance basic/detail/enclosure/service (`simple_design`, `layout_editor`, `layout_extras`) | Keep one basic envelope/name/delete editor; advanced disclosure contains body dimensions, clearances, panels and evidence. | Input + native. Removed duplicated basics/IDs; advanced edits affect the selected appliance. |
| Door/window/pass-through (`simple_design`, `insert`) | Keep measured openings on Design and their own contextual editor. | Source + existing actual-input tests/native layout evidence. No invented door/window construction implied. |
| Built-in modules (`layout_editor`, `layout_extras`) | Keep grouping/column/resize behind advanced group settings; module inspection leads to its cabinet. | Source + existing built-in operation/input coverage. Retain preview before geometry changes. |
| Bookcases (`bookcase_editor`) | Placement, overall size and shelves stay in selected-object details; source checks remain a disclosure. | Input + native. Base choices use this face; On base disabled when unavailable; source commits on Enter; Split gives feedback when already within limits. |
| Crown (`crown_editor`) | Top finish stays contextual to uppers/bookcases and reserves real vertical space. | Source + existing crown-input/geometry coverage and native crown QA. |
| Operating clearances/alignment (`clearance_editor`, `layout_editor`) | Keep named alignment targets and optional site checks under Position. These are different from closed-fit allowances. | Input + native. Remove check is undoable; current verification is visibly disabled rather than a repeat no-op. |
| Materials/construction assignments (`project_setup`, `catalog` UI / shared Session operations) | Shared material names/thicknesses, recipes and hardware belong in one settings window. | Source + input/native four-tab settings. Supplier/source labels and price currency clarified. |
| Hardware catalog/prices/drilling (`project_setup`, `catalog` UI / shared Session operations) | Retain product evidence and actual selling units. Focused shelf-product route must not show a hidden-effect Add action. | Input + native. New hardware choices use count units; saved dimensional units preserved with correction guidance. |
| Saw/stock/offcuts (`project_setup`, `catalog` UI / shared Session operations) | Keep advanced stock geometry out of default Shopping; bulk board-foot mode remains available. | Source + native stock addition; cutting/purchasing integration tests. Guarded cleanup and searchable entries were added in TICKET-039. |
| Shopping totals/BOM/detail/price entry (`shopping_view`, `shopping_bom`) | Keep scope, actual buying units, reasons/exclusions and row price editing together. | Input + native; deep price scrolling, scope and report-cache regressions. Materials shortcut opens shared settings. |
| Advanced purchasing / received/order facts (`shopping`) | Keep optional, separate from the ordinary buying list; facts must survive design undo. | Source + native recorded-supply route; existing Session work/supply tests. |
| Plans / assembly / part progress (`workshop_view`, root progress controls) | Keep cabinet guides, part inspection and optional work recording; no new production sequence. | Source + input/native guide/detail checks; existing work/quantity tests. |
| Cut sizes/maps/legend/missing parts (`cutting_view`, `cutting_maps`) | Keep named material filters, map/part links and scoped exports. Allocation counts are distinct from purchases. | Source + native; existing cutting/input tests. |
| Issue navigation / Progress (`navigation`, `progress_view`) | Keep checks near their owner; optional management stays advanced. | Source + input/native. Door/sink/section/shelf issues go to the owning cabinet, drawer issues to their editor, calculated parts to inspection, enclosure issues to the appliance. |
| Import/source JSON/change previews (`root ui`) | Retain the explicit advanced route and validate/preview/apply boundary. No application while merely typing; errors stay inside the JSON dialog. | Source + native invalid import/source window; existing import/stale-preview/session tests. |
| Export (`shopping_view`, `workshop_view`, `files`) | Same scope packet action is useful on both Plans and Shopping. | Source + existing export tests. Both now say **Export PDF & lists…**; folder title/hover explain output and printing. Native folder-picker selection not exercised. |

## Keyboard, canvas and implicit controls

- Delete/Backspace removes the selected whole cabinet only outside text editing and
  protected dialogs. Text deletion remains local. Existing input tests cover
  deleting/refilling cabinets and preserving context.
- Ctrl+S submits the active measurement before saving; invalid input cannot silently
  become a saved change. Ctrl+Shift+S opens Save As. Native file dialogs are a boundary.
- Ctrl+Z/Ctrl+Y use design history outside text editing. Text fields retain their own
  undo; the new regression verifies typing undo does not remove a cabinet.
- Escape cancels insertion and pending drags; Back to design exits Preview. First click selects a
  cabinet; a subsequent component selection opens the corresponding detail. Empty
  areas create intentional insertion targets; drag press origin, swapping and
  snapping use the accepted layout operations.
- Canvas wheel zoom, middle-button pan, Fit, +/− and Preview/Back to design are view
  operations. Part/map hit targets inspect the physical object rather than editing
  its dimensions by dragging a report.
- Scrollbars, disclosure arrows, combo popups, text selection and window close/collapse
  chrome are egui controls. Review included clipped/scrolled detail states and
  popup destinations. Every implicit chrome variation was not individually clicked.
- Native app close uses unsaved-change protection; dialog X closes that dialog.
  Closing live-edit settings preserves accepted edits; insertion/import previews
  require their explicit application action. OS decorations, clipboard integration,
  platform file pickers and Windows behavior need platform/manual checks.

## Corrections made

The findings are implemented, not merely suggestions: single appliance editor;
reserved-space routing/category cleanup; per-upper manual/automatic height;
contextual hardware/locks; honest disabled/reset/customize states; removable and
initially incomplete plumbing reservations; removable opening checks; working
part/issue links; protected countertop/position dialogs; source-menu closure;
bookcase placement/source/split feedback; valid new hardware selling units and
project currency; shared Materials routing; accurate export labels; removal of
redundant empty-state buttons; local text undo. Tests preserve exact accepted
project data and verify undo where applicable. No saved-format migration or new
construction recipe was introduced.

## Follow-ups completed · TICKET-039

The three actionable follow-ups from this audit are implemented:

1. **Safe catalog cleanup:** expanded hardware and stock entries offer Remove
   unused. The shared Session operation checks live references and derived uses,
   historical supply records, owned/offcut inventory, current cutting maps and
   selected purchase offers. A successful request opens the normal change review;
   Cancel retains the entry and Undo restores an applied removal. Refusals explain
   the reason in the entry and reveal it by scrolling. Owned stock and supply/work
   records are preserved. Current field edits must be accepted before removal.
2. **Catalog density:** products and stock use searchable, individually expandable
   entries with counts and Clear search. Search matches name/SKU/type or stock
   material/type, ignoring case. Editing a matching name keeps its entry visible
   through the edit; a new search refreshes the results. Newly added entries open
   and reveal their name field. Opening product specifications collapses the
   defaults section, which can still be reopened. Focused shelf-product inspection
   continues to show its single product and drilling inputs directly.
3. **Narrow-window names:** selected wall/island names no longer spend dropdown
   width on a repeated kind prefix. Narrow selectors have more room and the
   elevation heading gets its own line when the canvas is narrow. Long names retain
   full menu/hover text; arbitrary names can still exceed a physical screen.

Platform/file-picker/implicit-window-chrome coverage boundaries remain as described
above. This work does not claim Windows testing, independent human usability
validation or physical cabinet construction. Construction and save formats are
unchanged. The current CSV is regenerated after these changes; the initial
TICKET-038 snapshot contained 667 call sites, not 667 unique widgets.

## Reproduction and evidence

`tests/usability_cleanup_ui.rs` contains the new input regressions. Run the complete
CI-equivalent check with `make verify`. The native harness has `cleanup` for the
main journey and `controls` for installation/catalog/advanced paths:

```sh
cargo build --all-features --example layout_visual_audit
xvfb-run -a -s '-screen 0 1000x700x24' env -u WAYLAND_DISPLAY \
  XDG_STATE_HOME=/tmp/sawdraft-audit-small LIBGL_ALWAYS_SOFTWARE=1 \
  target/debug/examples/layout_visual_audit 1000 700 output/ui/control-audit/1000 controls
```

Repeat at 1600×1000 with a separate output/state directory. A fixture load resets
egui popup/disclosure memory to represent an independent launch. PNGs are actual
native captures, with accepted-project JSON alongside each. Screenshot evidence
is generated locally under the ignored `output/ui/control-audit/` directory.
Final commands/counts and visual results are recorded in [SIMPLE_DESIGN_QA.md](SIMPLE_DESIGN_QA.md).


## Subsequent selection update · TICKET-040

Design now offers whole-cabinet Ctrl/⌘+click multi-selection, visible outlines/count,
Duplicate selected, Delete selected and Clear selection. Ordinary click restores
single editing. Shared Session previews make batches atomic and undoable, retain
base intent and physical facts, renew copied identities and clear copied sink
approvals. Linked/grouped batches are refused rather than detached. Preview, text
editing, room/face/destination navigation and pending work reviews retain their
protection. This is a cabinet-selection feature; catalog rows and appliance/site
records retain their existing interactions. The inventory is regenerated for the
new rendering family. Evidence: [Design/UI QA](SIMPLE_DESIGN_QA.md).


Follow-up · 30 November: appliances now have pinned Duplicate/Delete in Design,
one contextual inline chooser replaces More appliances, and hoods/vents belong to
the upper choices. Crown rejection has local feedback. Ordinary and multiple
square-top stack crown flows pass fresh-project input/native checks; the reported
saved-project two-piece failure remains unconfirmed. See SIMPLE_DESIGN_QA.md.
