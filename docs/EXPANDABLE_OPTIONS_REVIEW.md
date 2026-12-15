# Expandable options: task-based UX review

5 December 2026 · TICKET-058

The answer is **no: every expandable section was not earning its place**. The
larger problem was a mixture of useful specialist controls, empty sections and
one-option menus, combined with expansions that left their fields off screen.
Keep everyday tasks direct and expose extra detail where it has a real purpose.

## Changes

- Double vanity is a direct choice in Add → Other layouts, with its 108-inch
  requirement in the label. Removed the one-choice More layouts wrapper.
- Add above this cabinet appears only on bases or independent uppers that have
  an available action. Stacked and appliance-linked uppers no longer offer an
  empty expansion.
- Hardware for this front is absent for open sections, false fronts and aprons.
- Align edges appears when another cabinet/appliance on the same island face
  exists. Actions wait for a valid target. Opposite-face choices are excluded.
- Plans only offers recorded building progress when the selected cabinet has a
  record, and construction checks when there are checks. Existing records remain
  editable through the same original-physical-work controls.
- Cut maps omit an empty Reusable leftovers disclosure; unused-area totals remain.
  Shopping omits empty Purchasing notes.
- Common inspector sections reveal their first controls when opened. The reveal
  happens immediately, only on opening, so a following click does not chase a
  moving target. Read-only expansion does not create design changes.
- Kept Position's specialist fitting subsection, shortened to Fitting & locks.
  Its allowances and locks are occasional settings; expanding Position should
  still provide a short list rather than expose every constraint at once.

## Placement and necessity decisions

This table covers the source families, including conditional and optional routes.
The source inventory contains 79 expandable-section call sites after the cleanup;
this is not 79 independently exercised runtime states. Native/input evidence below
is separate from source inspection. Ordinary choice lists are retained when they
select a real room, object, material, product, front type or report scope.

| Task / location | Options | Decision and reason |
| --- | --- | --- |
| Project menu | File actions, display units | Keep direct. These affect the whole document. |
| Project menu → Advanced tools | JSON, recorded supply/work, navigator | Keep optional. They support explicit advanced workflows without crowding Design. |
| Open/recovery | More differences; file locations | Keep conditional detail. Main recovery choices and document identity stay visible. |
| Add to space | Cabinets, Appliances, Other layouts | Keep visible categories; relevant to choosing what occupies the space. |
| Add to space | Fitting details; change empty area | Keep explanation/target changes secondary to the chosen space and width. |
| Add → Other layouts | More layouts → double vanity | Remove wrapper; offer recipe directly, including its required width. |
| Selected cabinet | Drawer sizes & style | Keep. Common dimensions/styles belong here; reveal fields on opening. |
| Selected cabinet → Position | Offset; Fitting & locks; Align edges; Opening clearance | Keep grouped by positioning purpose. Hide unusable alignment; retain rare fit/site detail separately. |
| Selected cabinet | Construction & hardware | Keep separate from sizes. These are real per-cabinet build/product decisions. |
| Construction & hardware | Exposed sides; Build notes | Keep secondary. Side treatments affect parts; notes are intentional builder context. |
| Selected cabinet | Custom layout → columns/fronts/shelves | Keep advanced. Standard replacement layouts and drawer controls remain direct. |
| Custom layout → front | Hardware for this front | Only show for a drawer or hinged door. Other front kinds produced an empty section. |
| Selected cabinet | Add above this cabinet | Keep when actions exist; omit empty stacked/linked-upper cases. |
| Kick plate | Independent cabinet, built-in, or inherited settings | Keep contextual. The section identifies which real base/settings are edited. |
| Selected sink | Sink-specific details; Placement & sizing | Keep count-aware. Normal size/shape/faucets precede exceptional position/body requirements. |
| Sink installation | Sink evidence; supports; plumbing reservations | Keep secondary. These are distinct manufacturer/site inputs, not duplicated basic sink sizing. |
| Selected appliance | Details & clearances → panels/service/door swing | Keep secondary. Main envelope and height stay direct; typed misc elements omit appliance-only sections. |
| Reserved empty space | Height and depth | Keep secondary to width/position. This defines a real 3D exclusion, not cabinet stock. |
| Bookcase | Shelf heights; source/construction checks | Keep. Shelves are physical geometry; construction evidence remains optional detail. |
| Full-height cabinet | Individual drawers; physical box views; position; installation | Keep. Shared initial sizes stay direct; exceptional per-drawer/box details remain grouped. |
| Room settings | Existing/unassigned site records | Keep only when records exist; unresolved assignments are exposed for correction. |
| Room settings | Small top cabinet defaults | Keep. Room/project shared top heights need a stable home. |
| Wall/island settings | Width/fitting; counter/upper heights; kick plates | Keep task groups. Length/ceiling remain accessible on Design. |
| Wall heights | Tall upper construction | Keep occasional split operation separate from ordinary square-top additions. |
| Materials & hardware | Material names/thickness; purchase allowance | Keep build thickness separate from buying allowance. |
| Materials & hardware | Construction methods; frame/overlay; product/package specs | Keep per-method/product grouping. These apply across cabinets and need clear scope. |
| Saw & stock | Cutting settings; sheet/board/offcut entries | Keep out of ordinary Shopping. Bulk board-foot buying remains available. |
| Plans | Part drawings & machining | Keep optional per-section references. Main assembly/parts/instructions stay in the guide. |
| Plans | Construction checks; recorded building progress | Only offer when nonempty; progress remains an optional real record. |
| Cut list | Parts & maps; narrow-screen map legend | Keep traceability and label lookup near the affected blanks/maps. |
| Cut list | Reusable leftovers | Only offer when a reusable remnant exists. Unused area is still shown. |
| Shopping | Expanded BOM row; price window; supplies | Keep quantities and named products first; detailed reasons/prices remain attached to their row. |
| Shopping review | Object checks; purchasing notes | Keep grouped owner checks; omit a zero-note expansion. |
| Optional recorded supply/work | Scope/cost allocation; received supply; handoff/change history | Keep off the default journey. These protect recorded facts across design changes. |
| All-side/part/drawer inspection | Exact dimensions, machining references, box-size calculation | Keep explicit technical references secondary to readable dimensions. |
| Change review / issue detail | Old/new parts, affected members, technical references | Keep conditional. These explain consequences before accepting changes. |

## Verification

Before edits, seven native walkthroughs passed at both sizes: 14 runs, 158
captures, 302 attempted inputs and 296 click/edit receipts. This includes actual
expanded Design/settings/catalog/Plans/Shopping/full-height screens. Receipt counts
exclude some canvas and menu events and are not an exhaustive manual click count.

Three new actual-input regressions cover reveal without geometry/revision edits,
context-specific visibility plus retained physical progress, and same-face alignment.
Existing double-vanity tests exercise the direct choice, fit failure/retry, stale
draft rejection, Undo/Redo and saved dimensions.

The new native disclosures route asserts first-field visibility after expansion,
no empty stacked-upper Add above, no empty new-project work history, and a directly
available vanity choice. Expanded small/wide screens are visually inspected. The
first after-run exposed a missed native clearance click during animated scrolling;
the reveal was changed to immediate positioning and rerun. Final totals and full
check results are recorded in TICKET-058 and SIMPLE_DESIGN_QA.md.

Evidence is in ignored output/ui/disclosure-review-before/, disclosure-review-after/
and disclosure-review-final/. These are Linux software walkthroughs, not an
independent beginner study or Windows/touch-device certification.
