# Future improvements

Ideas to revisit, not active implementation tickets. Promote an item into a scoped
specification before changing the application or saved project format.

## F-001: Measured wall grid and guided project setup

**Recorded:** 2026-12-15  
**Status:** Future proposal; not implemented  
**Purpose:** Make wall layout predictable for cabinet runs while supporting more
freeform built-ins, bookcases, appliances and other room elements.

### Proposed experience

- **New project:** A short setup dialog selects inches or millimeters and the main
  grid spacing: default 1 inch for imperial or 10 mm for metric. Offer a compact
  Project settings dialog to revisit units, grid/snapping and layout defaults.
- **Fine placement:** Support a 1/16-inch or 1 mm fine grid. Treat this separately
  from the coarser main grid. Proposed behavior: normal dragging uses the main
  increment; an obvious fine-placement mode uses the fine increment. Keep exact
  dimension entry available. Final control/shortcut design is still open.
- **Readable elevation:** Show major grid lines at the normal working zoom and
  reveal finer lines when zooming in. Do not draw thousands of tiny cells or
  create a separate saved object for every cell. Grid visibility and snap behavior
  are independent; Preview stays free of grid lines.
- **New room and first wall:** Ask for the room name, first wall label, measured
  wall width and height, and a starting layout. A room still holds multiple
  independent walls and islands; first-wall width is not the room's floor width.
  Adding another wall reuses the wall setup, with inherited defaults editable.
- **Layout presets:** Bases + uppers; bases only; bookcases only; bases + bookcases;
  full-height built-ins; and custom/free placement. Presets populate useful
  starting zones and defaults rather than locking the wall into one furniture type.
- **Project defaults:** Base installed height, countertop reference thickness,
  counter-to-upper gap and typical ceiling height are initial candidates for the
  settings dialog. Keep other advanced construction settings out of initial setup.
  Permit room/wall overrides. Explicitly distinguish installed base height,
  including its independent toe-kick, from cabinet-box height.

### Vertical zones and the user's example

With a 35-inch installed base, 1-inch countertop reference and 18-inch clear space:

| Zone | Height above floor |
| --- | --- |
| Base cabinet including toe-kick | 0 to 35 inches |
| Countertop reference | 35 to 36 inches |
| Counter-to-upper space | 36 to 54 inches |
| Ordinary upper starts | 54 inches |

Use this as a configurable planning default, not a universal construction or
appliance-clearance rule. Ordinary uppers should not automatically occupy the
reserved counter-to-upper space. Appropriate appliances and other objects may
use it when their own placement and clearance requirements allow it. A bookcase
above a base can start at its configured support surface rather than inheriting
the kitchen backsplash gap. Full-height objects may span several zones.
Countertop inputs remain visual/placement references, not countertop fabrication.

### Architecture direction and safeguards

Keep exact dimensional geometry as the source of truth; derive the grid and
placement guides from it. The existing `Length` type already stores exact rational
measurements. A 1/16-inch or 1 mm grid is a placement aid, not the smallest allowed
construction dimension: actual stock thickness, joinery, hardware fits and existing
saved measurements must remain exact. Switching units or grid spacing must never
resize or silently round existing work.

Extend the existing wall-local placement contract rather than creating a second
coordinate model for freeform objects. Every wall remains independent; opposing
island faces retain their shared installed-space rules. Bounds, overlaps, openings,
reserved zones and product-specific clearances must use the accepted geometry,
including objects that cross zone boundaries. Preserve cabinet-edge alignment and
neighbor snapping; define predictable priority between edge snaps and grid snaps
when this becomes a spec.

Project settings supply defaults for new items, with explicit room/wall overrides.
Changing a default must not unexpectedly move or resize existing cabinets: any
bulk reapplication needs an explicit preview through the existing edit workflow.
Saved defaults/overrides, undo/redo, reopening, migration and physical-piece identity
need architect review before implementation. This proposal does not replace the
current construction model with grid cells or require a rewrite.

### Questions to settle when scheduled

- Exact fine-placement control and edge-versus-grid snapping priority.
- Which settings belong at project, room and wall scope; how inherited values are shown.
- How users intentionally override reserved zones while retaining relevant checks.
- Whether presets initialize zones once or keep explicit relationships as the wall changes.

### Future verification

Exercise imperial and metric entry, mixed-unit hardware sizes, unit changes without
geometry changes, coarse/fine dragging, edge alignment, door/window interruptions,
8- and 9-foot ceilings, full-height and above-base bookcases, independent walls and
both island faces. Verify source dimensions, save/reopen, undo and generated parts
remain consistent. Check dense grid rendering and dragging performance on a
90-plus-cabinet project. This entry records proposed work, not completed testing.

## F-002: Angled 3D views in the workshop PDF

**Recorded:** 2026-12-15  
**Status:** Future proposal; not implemented  
**Purpose:** Help a DIY builder see cabinet depth and how the finished cabinets
relate, using a couple of understandable viewing angles.

Add compact 3D cabinet views from two useful angles to the PDF. Consider putting
wall/group views beside the elevation on the wall introduction page, with individual
cabinet views where they clarify assembly. Keep the existing elevation and labeled
2D cut/joinery drawings as the measurement reference. This is a printed visual aid,
not a request for CNC support or a full 3D design workspace.

Derive views from the same accepted cabinet geometry, openings, fronts and shared
piece identities. Keep cabinet labels consistent with the elevation and build
pages. Choose angles that reveal depth without hiding important parts; avoid
invented joints, exploded offsets or geometry unsupported by the saved design.
Balance two-angle views against legibility and packet length, especially for a
90-plus-cabinet house. Decide whether to show assembled shells, transparent/cutaway
views or selected subassemblies when this feature is scoped.

The current implementation adds a 2D elevation divider before each wall's cabinet
build pages (TICKET-067). The possible 3D additions remain future work.
