# Native specifications and AI handoff

## Two document kinds

SawDraft uses readable JSON:

- A whole-house document has format "cabinet-designer" and format_version 24.
- A reusable cabinet document has format "cabinet-designer-cabinet" and format_version 14.

SawDraft was previously named Cabinet Designer. The existing format identifiers,
`.cabinet.json` files and their readable JSON contents are retained for
compatibility; the product rename does not require converting your projects.
New projects and Save As suggest the `.cabinet` extension. Existing `.cabinet`,
`.cabinet.json` and `.json` project files can still be explicitly opened, and
autosaving keeps the selected existing path until Save As succeeds.

The public contracts are schema/project.schema.json and schema/cabinet.schema.json. These use JSON Schema Draft 2020-12; the schema dialect, application document version, construction profile revision, hardware profile revision and project edit revision are different concepts.

A project contains rooms, straight runs, cabinets, sinks, material/stock catalogs, construction and hardware rules, prices, cutting preferences and physical build progress. A cabinet document contains one cabinet and embedded catalogs/profiles so it can be reused independently of a global installation.

The GUI, CLI and external tools use the same data. PDF, CSV and SVG previews are derived output; editing an exported part list does not change the source design.

## AI workflow

1. Export a standalone cabinet from an existing project, or use a supplied example.
2. Give the AI that JSON, the cabinet schema and these conventions.
3. Ask it to change supported cabinet dimensions/front arrangements, preserving valid references.
4. Import its JSON into a selected room and run.
5. Review the proposed drawing, changed dimensions, issues and cost before applying.
6. Resolve missing sink/hardware specifications before treating the affected parts as ready to cut.

For example: "Create another 30-inch base with three equal-height drawers, using this example's materials and slides. Keep its construction profile; use null front heights for equal automatic sizing. Return a complete cabinet-designer-cabinet v8 document."

An AI can emit supported parameters, not arbitrary executable formulas or new machining operations. First-release drawers are ordinary self-built rectangular boxes; custom shapes and different drawer construction systems are deferred.

## Lengths and reference planes

Length fields are strings, not bare JSON numbers. Accepted input includes 36 in, 34 1/2 in, 3/4, 533 mm and 8 ft. Inches are the default when a unit is omitted. Decimal input has at most six decimal places. Zero-denominator, malformed and out-of-range inputs are rejected.

Canonical saved lengths are exact reduced fractions in inches. Manufacturer millimeters convert exactly (25.4 mm = 1 inch); a displayed rounded dimension is not used to recalculate parts. Advanced specifications may enter metric hardware values directly. Drawing coordinates alone use floating point.

Axes for cabinet-local construction are X left-to-right, Y rear-to-front and Z bottom-to-top. Part.axes identifies the width and length directions; thickness follows the remaining axis. Drawings and machining notes identify their reference face/edge.

Cabinet width is the face-frame assembly width. Depth is rear to the face-frame front, excluding projecting doors/drawer fronts. Installed base height includes the separate platform; its carcass height does not. Upper mount_height is the assembly's height above the floor. Run placement and rotation position it in a room.

Section.width is the CLEAR opening width, not its share of the outside cabinet width. Null section widths share the remaining opening space after face-frame stiles and explicit sections.

Front.height is the assembled VISIBLE front height. Null front heights share the remaining layout space, accounting for rails and overlays. Front.opening_height optionally locks the CLEAR opening instead. Only one of height and opening_height may be non-null; both null share the remaining section space. Drawer-box height is separate. Drawer front, drawer box and slides are distinct items.

Sink center_x/center_y and plumbing/support zones use the cabinet-local references documented by the construction engine. Supply actual product and installation data rather than inferring it from an outside width.

## Identities and embedding

Every source entity has a stable unique id. References identify actual material, stock, hardware and profile definitions. Duplicate ids and missing references are errors.

Standalone imports create new cabinet/section/front/sink identities. Identical existing definitions can be reused. A conflicting same-id material/hardware/profile is imported under a new identity and references are reconciled; it must not overwrite the original project's settings.

Whole-project imports must identify the currently edited house and show a proposed change preview. Use Open to inspect an unrelated house document. This prevents an AI-generated cabinet from silently replacing another project.

Part identities are derived deterministically by the supported construction engine. Progress, labels, drawings and cutting plans refer to those identities.

## Construction and hardware profiles

Profiles snapshot the supported construction parameters and manufacturer rules used by a project. Editing a global example or installing a later application must not silently reinterpret an existing project's embedded settings. New projects use the explicit DIY 2026 construction profile and default 563F slide. The prior 563H slide and earlier cabinet recipes remain distinct legacy profiles. See CONSTRUCTION.md for the approved recipe, source-specific calculations, unresolved prototype/site details and legacy behavior.

Adopting DIY 2026 construction on an existing cabinet is a deliberate preview showing dimension changes and started-part impacts. Cancel leaves the project unchanged; Apply is undoable/redoable. Preserve selected materials, prices and SKUs. Do not silently replace saved profiles or physical work.

Profile customization is limited to operations the application understands. A structurally valid document can still describe an impossible opening, undersized carcass, incompatible slide, unverified sink support or an uncuttable part.

## Catalogs, purchasing and prices

Material entries separate nominal descriptions, actual thickness and purchasing/rough thickness. Stock entries identify physical sizes, availability, existing/offcut state, selling unit and price.

Money is entered as integer cents with a project currency label. Missing price is null and means UNKNOWN. Explicit zero is a known zero. No live prices or currency conversions are implied.

Hardware profiles declare accessory product references and quantities per installed unit; imports remap these references with their definitions. Required locks/brackets/screws are calculated once by the construction engine, not hard-coded by the cost estimator.

The selling unit and package quantity must match the hardware quantity basis. A drawer needs one selected runner pair, separate required locking devices/brackets where applicable, its wooden box and its separate front. Do not add purchased finished drawer boxes.

Finished hardwood volume is not the same as rough-stock purchasing board feet. Material allowances and physical stock/package rounding must be shown explicitly.

Sample-project prices are labeled examples; replace them with supplier quotes. Sheet counts are determined by feasible cutting layouts, not area division.

## Readiness and validation

Validation has two stages:

1. JSON/schema/reference validation checks the document contract, supported versions, identifiers, fields, types, measurement syntax and basic data.
2. The construction/layout/cutting/cost engines check actual derived behavior: positive and compatible dimensions, sink/hardware fit, construction, stock feasibility and missing prices.

Provisional planning is allowed. Invalid/provisional parts are excluded from ready-to-cut plans and listed as exclusions. A complete-looking render is not proof of fit or an instruction to cut.

Changing dimensions/profiles after physical work has started shows which cut/assembled pieces differ. Their recorded physical dimensions remain available; editing JSON does not change the wood.

## Saving, opening and compatibility policy

Accepted changes to a named project are saved automatically on the periodic
one-second check. Opening and viewing a project do not rewrite it. The
positional filename and `--project` CLI forms open the project in the normal
hosted desktop editor; Close project returns to Welcome. New projects and Save
As suggest `.cabinet`, while an explicitly opened `.cabinet.json` or `.json`
project keeps its existing filename during automatic saves.

Save As publishes to the chosen destination transactionally: the new destination
becomes active only after successful publication. Cancellation or failure keeps
the original destination active. Atomic replacement and five previous-save
backup copies protect the last saved state. Byte-identical saves do not rotate
this history. Save follows existing file symlinks and preserves the link; the
Session then uses the physical target path. The primary-file replacement is
atomic; rotating multiple older backup files is not a single atomic transaction.
On a failed automatic save, the editor offers retry or Save a copy; successful
copy rescue continues editing the new copy. Close/Open/Quit wait for saving to
settle and require invalid input or proposals to be resolved first.

Older supported files migrate in memory. Opening does not rewrite the source;
an intentional accepted edit or Save As writes the current document version.
Unknown newer document versions are rejected with an explanation, and the
original file is not rewritten. Version 1 documents are validated using the
retained v1 schemas and migrated in memory to version 2. Each floor cabinet
receives its own independent kick-plate snapshot using its current dimensions
and embedded run/profile settings; old shared run bases are replaced by
independent assemblies. Recheck previous cut plans: a shared-base part can
change size, and newly independent bases introduce additional part IDs.
Build progress/history remain recorded. Later migrations retain independent
bases; deliberate saves now write the current project version 24.

Keep native project files in addition to shop reports. Reports carry source project/revision identifiers so old printed cutting plans remain identifiable.

## Version 2 layout intent

Runs persist appliance_openings (range, dishwasher, ice_machine, refrigerator, other), built_ins and optional platform_spans. Openings reserve clear width/depth/height at an offset, row and mount_height, with optional body dimensions, model/source and supplied clearances. Service and door_swing zones are opening-local boxes; enclosure panels use actual material thickness outside the clear opening and have independent verification/source fields. Appliances themselves produce no purchased parts.

A cabinet may carry an above_appliance FridgeLink to a refrigerator or upright freezer on the same run. The historical FridgeLink name and serialized fields are retained; this eligibility extension does not change the schema. Plain reserved spaces and other appliance kinds are ineligible. Older builds may reject a newly saved freezer link under their former reference validation; use an updated build to reopen it. Auto height uses the clear opening top and a chosen top reference/ceiling allowance, independent of countertop references. Width/depth and dimension/position locks remain explicit.

Built-in groups contain columns of stable cabinet module IDs, overall dimensions and base/trim/ceiling/side allowances. Modules remain ordinary cabinets with their own parts and editable fronts, including kind open for open shelving. Construction remains provisional until a supported site-specific source is supplied.

PlatformSpan is the compatibility name for an independent kick-plate assembly. Spans have exactly one live floor-cabinet member, part_prefix must equal that cabinet ID, and they have their own platform settings. Canonical part prefixes are unique across the project. Adjacent cabinets never merge kick plates. Null platform_spans uses independent per-cabinet bases from run defaults; an explicit empty array disables all bases. Deleting one cabinet removes only its own planned kick plate. Physical progress continues to refer to stable part IDs.

Shopping scope is a GUI selection, not a second cabinet model. A standalone scoped plan recalculates purchases while retaining source parts/geometry/revision; allocation reports show a share of combined project purchases and are not standalone shopping lists.

## Selected-space insertion and plain reservations

The GUI's Add here draft is session-only. Placement is revalidated against the chosen available interval, row, and actual item height; failure never searches a different gap. Width and position use the same exact measurement contract as ordinary cabinet edits.

Version 2 appliance_openings may include reserved_space: true for a plain empty reservation. The optional flag defaults to false and is omitted on save when false, preserving the semantics and shape of older appliance openings, including Other. True requires kind other, no appliance body/clearance metadata or evidence, no enclosure panels, and no service/swing zones. Reference/schema validation rejects contradictions. Plain reservations keep their identity and dimensional layout constraints but generate no cabinet parts, hardware, appliance manufacturer warning, or purchase cost. Normal appliances retain verification requirements.

This additive v2 field does not change exact dimensions or physical cabinet identities. Older application builds with strict unknown-field validation cannot open files containing the new true flag; use an updated application for those files.


Undercounter refrigerator and custom undercounter-appliance presets reuse an ordinary `Other` appliance opening with an editable name and `reserved_space: false`. Width, height and depth are clear opening geometry; the label does not imply manufacturer-verified clearance or introduce a refrigerator-upper link. No format version or schema change is involved. Interactive cabinet-sizing drafts, elevation selection stages and viewport choices are not persisted project data.

## Version 3 project-work records

The reader validates original v1/v2/v3/v4 documents against their respective schemas, then migrates older projects. Legacy hardwood explicitly keeps measured-board purchasing; new projects default to bulk board feet. Unknown future versions are rejected. Physical identities, original progress parts, prices and stock sizes survive migration.

`hardwood_purchasing` selects bulk board feet or measured boards per hardwood material, with optional cents per board foot and supplier/source. Material rough thickness and allowance remain authoritative. Bulk offers do not create board geometry.

`material_records` are cumulative snapshots for one exact named scope and compatible `SupplyBasis`: material/thickness/shape for sheets and measured boards, material/rough thickness for bulk volume, or product/revision/logical unit/package coverage for hardware. Existing checked quantity excludes receipts; available equals checked plus received, pending equals ordered minus received. Received cannot exceed ordered. A scope confirmation never automatically becomes supply for every room or cabinet. Changed/incompatible historical supply remains inspectable without reducing current requirements.

Progress optionally stores cut and assembled counts; assembled is included in cut, and neither may exceed the original part quantity. Legacy whole-row states retain their meaning. Started work keeps its original fingerprint; corrections and superseding are explicit, with old quantities retained in build history. Design undo never undoes a physical cut or receipt.

`workshop_handoff` snapshots parts, source/requirement fingerprints and unresolved checks. Receipts or recorded work do not invalidate source geometry merely by advancing edit revision. Exporting never records a handoff.

`operating_clearances` record a cabinet end/front, reserve width, required opening gap, pull projection, intended opening angle, adjacent object and manufacturer/site evidence. Verification is valid only for its current source inputs and passing geometry checks. Installed reserves participate in fit/insertion; overlaps with existing filler/fitting space count once. Raw scribe/milling stock remains distinct. Cabinet templates carry evidence but new installation identities require renewed site verification; they never carry procurement or production facts.

Short labels in packets are presentation aliases assigned from the whole project before scope filtering. `aliases.csv` resolves every physical instance to its native identity. Controlling manufacturer dimensions remain metric; any display approximation is marked and exact technical values remain available.

For v3 and later, an actual hardwood material with no purchasing entry uses BulkBoardFeet with unknown price. Explicit MeasuredBoards entries override that default; legacy migration writes explicit MeasuredBoards entries. Merely inspecting material settings does not insert configuration or change source revision.


## Version 4: local ceilings and wall-opening editing

Runs may carry `ceiling_override`, an optional exact length. Missing/null inherits the owning Room.ceiling; new rooms retain the 108-inch default. Effective run height drives layout, upper/built-in and refrigerator-upper calculations, drawing bounds and fit. An explicit 96-inch run does not change its neighboring runs. Original v3 files validate against the retained v3 schema before migration; v3 supply, progress, original parts, handoff and material purchasing semantics remain intact. Format migration alone is normalized out of the handoff source fingerprint. Actual ceiling edits still change that basis. At that migration, cabinet templates remained version 3 because they contain no Run; planning additions below advance them to version 4.

Room doors and windows remain `Room.obstacles`, with stable identities and room coordinates. Run-facing operations transform exact quarter-turn rectangles to/from local position; there is no second decorative opening model. New door/window openings use a zero-depth wall plane at the selected face baseline, with no invented casing depth, swing or clearance. A door starts at floor zero. Window z is its sill/bottom height. Existing measured positive depths and explicit clearances retain their meanings; true vertical/depth intersection determines which cabinets and available bands are affected. The raw projection is used for drawing/editing body dimensions; the clearance-expanded footprint is used for reservations.

The three everyday GUI destinations are Design, Plans and Shopping. Their selection, pan/zoom, insertion drafts and free-gap targets are presentation state, not extra inventory or production records. Free gaps derive from accepted geometry, including their vertical band; adding/deleting does not create an artificial placeholder ledger. Pure move/reorder previews preserve physical identities, dimensions and independent bases, and accepted changes continue through project preview/apply and undo. Existing recorded work and supply facts remain separate from design undo.

## Planning additions (project v5 / cabinet v4)

Project v4 and cabinet v3 schemas are frozen alongside earlier versions. Input is checked against its declared version before migration. Older accepted dimensions, external-top thicknesses, IDs, physical progress and supply records are retained. Newly absent front infill is wood; sinks are rectangular with one faucet. Legacy kitchen faucet illustrations are initialized to tall-neck once. Appearance-only defaults are omitted in canonical JSON and excluded from fabrication/operating-evidence fingerprints.

- `Front.infill` is `wood` or `glass` for doors. A glass front has no wood center panel. Its provisional wood-frame allowance and supplier-sized glass requirement are separate. Derived `HardwareKind::GlassInsert` catalog IDs bind the front, current leaf geometry and frame profile/thickness. Resize or frame changes create a new unresolved product identity; previously checked inserts are not automatically interchangeable. Supplier cut size, thickness, retention and pricing must be confirmed. Revisions and product identities remain meaningful.
- A small upper with `square_top_doors: true` belongs to a two-box upper stack, order 1 above order 0. The actual door leaf dimensions follow frame width, overlay and paired-door gap. Its exterior height uses the v13 local/room/project top-box height when configured; otherwise actual square leaf geometry supplies the legacy default. The lower box absorbs the rest of the upper envelope. Both boxes share width, depth, horizontal position and row. Use the shared stack-width operation to intentionally change both; implicit changes respect partner locks. Loading validates these invariants without repositioning the saved boxes. Standalone export/duplication detaches the policy and preserves accepted dimensions.
- `Run.external_top_thickness` remains the single top-thickness input. New runs use one inch, with `countertop_color` RGB `[155,158,158]` and `countertop_visible: true`. Old thicknesses remain unchanged. Appearance rests on actual cabinet tops and bridges adjacent undercounter appliances; it does not fabricate countertop material. Editing thickness preserves accepted cabinet heights; newly added bases use the run's existing surface-height reference minus that thickness.
- `Sink.shape` is `rectangular` or `round`; a round sink has equal width/depth (diameter). Existing bowl, minimum-cabinet, support and plumbing inputs still control construction checks. `faucet_count` accepts 1 or 2; `faucet_style` is `gooseneck` or `compact`. The GUI initializes new kitchen sinks to gooseneck and other rooms to compact. Faucet symbols do not create drilling or plumbing dimensions. AI-authored kitchen sinks should explicitly specify `gooseneck`.
- One/two drawer layouts reuse ordinary Drawer fronts and exact automatic front-height sharing. A trash pullout is one tall front with a separately specified six-inch tray-side height by default. Container fit, load rating and anti-racking attachment require confirmation; no purchased commercial waste kit is added implicitly.

`HingeRules.require_spacing_wider_than_door` defaults to true, preserving the embedded Blum COMPACT rule. Square doors cannot satisfy that product's rule and remain provisional for that selection. An alternative verified product profile may explicitly set false only with applicable manufacturer evidence; positive, non-overlapping cup placement and ordinary overlay/thickness/count checks still apply. The square-door test profile is synthetic and is not a shipping product approval. Actual door weight and site installation still require checking.


## Common appliances (project v6 / cabinet v4)

`ApplianceKind` adds `freezer`, `range_hood`, `cooktop`, `wall_oven`, `microwave` and `wine_cooler`. Existing kinds and custom labels retain their original meanings. The original project v5 schema is frozen; files validate against their declared version before migration. Version 6 changes no old geometry, catalog identities, costs, progress or recorded supply. Standalone cabinet documents remain v4 because run appliance openings are not part of that document.

Every appliance is still a measured `ApplianceOpening`: positive width/height/depth, row, horizontal offset and `mount_height` (bottom above floor), with separate real body dimensions, installation clearances and service/swing zones. The new shared presets are editable visual-planning examples with model/source/body and clearance evidence absent. Their sizes and bottom positions are not product approvals or universal standards. New kinds do not add wood parts, purchased appliance prices, countertop cutouts or duct machining.

`appliances::target/place` acquire the actual free interval at the draft's stated horizontal position and vertical extent, then use existing transactional gap placement and conflict checks. They never redirect to another gap. The appliance-first GUI works even when floor space is full; contextual actions inherit the selected source's row. The short cooktop envelope sits above the current counter as a surface preview. Supplying an actual body/service envelope that penetrates a cabinet must continue to report a conflict until an explicit supported cabinet integration is supplied; appliance kinds do not exempt overlaps.

Only supported floor-level undercounter openings may bridge a visual countertop. Hoods, cooktops, wall ovens, microwaves and upright refrigeration do not create spans from their raised or short envelopes. New shared vector face details drive native and printed elevation graphics; rendering and selection do not change fabrication or source revisions.


## Doorless passage (project v7 / cabinet v4)

`ObstacleKind::PassThrough` serializes as `pass_through`. It is one measured room obstacle, using the same exact run-to-room transforms, positive opening dimensions, collision/gap checks and preserved identities as doors/windows. Its bottom is floor zero; add/edit/move and native-file validation enforce that condition. New measured passages use a zero-depth wall plane, with no invented wall thickness or casing. Imported explicit depth/clearance values remain intact when edited. Passages reserve their vertical opening; space above the header remains available if other fit conditions permit.

An open interior and jamb/header lines distinguish a passage from a door leaf/handle or window glazing. Screen selection and printed output share this geometry. Adding a passage generates no framing, trim, door, hardware or swing requirements. Door and Window retain their existing representation and behavior. Project v6 is frozen and validated before migration to v7; old kinds, measurements, IDs, material/build facts and canonical source-basis behavior are preserved. Cabinet documents remain v4 because room obstacles are outside standalone cabinets.


### Multiple-sink placement defaults (no contract change)

The existing `Cabinet.sinks` array and each `Sink.center_x` remain authoritative. Project v7 and cabinet v4 are unchanged. New default centers use exact `(2i+1) × width / (2n)` arithmetic; no section or partition is added. An arrangement follows width/count changes only if the entire prior vector matches its default pattern and surviving centers were not explicitly edited in the same transaction. Loaded files retain accepted positions; there is no persistent automatic-placement flag. A deliberately entered center identical to the default is therefore indistinguishable from that default. An explicit Space evenly action resets horizontal centers. Placement changes clear installation verification and retain measured cabinet-coordinate plumbing/support facts for rechecking. Added sinks have new identities and no copied site-specific records.


## Bookcase persistence (project v8 / cabinet v5)

A bookcase is stored as ordinary cabinet modules in a `BuiltInGroup` plus optional `Cabinet.bookcase` intent on the first module of its single column. The intent contains `base_cabinet_id` (null for floor-standing) and `match_base_width`. Group geometry and module order remain authoritative; shelves remain ordinary section shelves. The project validator checks support identity, same-run/base-kind constraints, group membership and other bookcase invariants after schema validation.

Project v7 and cabinet v4 schemas are frozen and validated before migration. Migration to project v8 and cabinet v5 changes only the document version and existing defaults; it does not add bookcases or alter accepted geometry, identities, profiles, progress or supply records. A standalone cabinet export drops `bookcase` intent and the module's built-in stack references because its external group and supporting base are not part of the reusable single-cabinet document. Import gives the cabinet fresh identities under the existing standalone-import rules.

`Cabinet.omit_tall_middle_shelf` is a physical box-construction setting, independent of group intent. It defaults false for existing pantry recipes. Bookcase Tall boxes set it true and retain it on standalone export/import so detachment does not invent a fixed middle panel. A detached Tall box using this setting is provisional pending a supported structural/installation method. Shelf elevations are local to each real box; the UI converts these to heights above the complete bookcase box bottom (excluding plinth/support). Custom above-base height is relative to that support; `BuiltInGroup.height` remains an absolute top elevation.

Bookcase shelf part IDs use `<group-id>/shelf/<shelf-id>`, with dependent edging at `/front-edge`. Their actual `cabinet_id` and local origin still identify the box currently containing the shelf. Moving a shelf between boxes or spacing it evenly retains the physical shelf/edging identity and unchanged work fingerprints. Ordinary non-bookcase shelves keep their existing cabinet/section-based IDs; duplication/import create fresh source identities.

## Crown persistence (project v9 / cabinet v6)

Optional `crown` on a `Cabinet` or `BuiltInGroup` contains only `style`, `height` and `projection`. Styles are `square_stepped`, `angled_shaker` and `soft_cove`. Absence/null means None. Height is installed vertical height; projection is the positive outward face projection. Both lengths use the ordinary exact-string contract. Height must be positive and projection nonnegative.

One group owns a bookcase/built-in's crown. An independent upper owns its own crown; in an upper stack only the actual top member may own it. Member cabinets cannot duplicate their group's crown. Selecting another member resolves the common owner. Upper splitting transfers crown to the top member, and duplicated groups/stacks retain their own independent configuration. Standalone export of a group's top box copies its crown intent onto the detached cabinet. A detached Tall bookcase module retains its physical omit-middle setting and remains provisional under the existing construction rules.

Saved cabinet height remains case/installed cabinet height, excluding crown. Group height remains overall top elevation, including crown; `top_trim` and `ceiling_allowance` remain separate older allowances. Automatic sizing reserves crown once. Old project-v8/cabinet-v5 schemas are frozen; migration to v9/v6 supplies no crown and preserves prior geometry, identities, profiles and work.

`Design.crowns` contains derived installed envelopes and provisional front/return coverage. It is not a collection of ready rectangular cut parts. Scoped reports retain each requirement with its actual top-box owner, and exports include `crown-requirements.csv` with project/revision context. Product/stock, miter waste and construction details remain unresolved rather than invented from a visual style.


## Drawer horizontal rail sizing (project v10 / cabinet v7)

`ConstructionProfile.drawer_rail_default` is `full_width` or `height_aware`.
Missing policy means `full_width` and is omitted when serialized, preserving old
profile snapshots and evidence. New projects explicitly select `height_aware`.
`Front.drawer_rail_width` is an optional exact Length override on drawers only;
missing/null follows the embedded profile. Neither field changes door frames,
false fronts, vertical stiles or carcass face-frame members.

The shared `Front::horizontal_rail_width` resolver uses the calculated **visible
front height**, including automatic and clear-opening-locked fronts. Height-aware
width is `min(front_frame_width, max(1 1/2 in, visible_front_height / 4))`. This is
an application proportion default, not a historical standard or structural
certification. Fixed overrides must be positive and no wider than the profile's
front-frame width. The construction engine also checks panel opening and joinery
fit; impossible short fronts remain errors rather than receiving a slab substitute.

Current schemas are strict. Project v10 and cabinet v7 schemas are frozen alongside
the earlier schemas. Older files migrate without enabling height-aware sizing;
new fields require current versions. Standalone export/import carries the embedded
policy and overrides. Editing the setting uses ordinary Session preview/apply,
physical-work impacts and undo/redo, retaining physical part keys.


## DIY construction and purchasing notes (project v11 / cabinet v8)

Project v10 and cabinet v7 schemas are frozen alongside v9/v6 and older schemas. Missing new recipe fields preserve legacy construction; newly created projects opt into DIY 2026. The profile, measured-thickness planning fields and hardware rules travel with standalone cabinet documents. Adoption is explicit and uses standard Session preview, apply, cancel and undo/redo. Existing material choices, prices, SKUs, physical part identities and recorded progress remain protected.

Parts retain raw stock `thickness` and may have optional `finished_thickness` for planned milling. For example, a drawer-front spacer cut from 3/4-inch walnut is planed to 9.35 mm with a 3/4-inch frame, centered 1/4-inch panel and 3 mm box/front setback. These are spacer geometry and a slide setback, not plywood thicknesses. Measure actual stock before joints or slide fit; raw buying/volume and finished planing volume use their respective thickness basis. Do not turn a nominal label into a measured value.

The pull-bolt-only front attachment is prototype status pending a physical test. Required bolt product/thread/length/hole spacing remain unknown; do not infer grade, length or drill pattern. Front stock may be cut while the app prevents this prototype from being marked installation-assembled. Unquantified glue, pocket screws, brad nails and visible-pocket plugs are named checklist consumables, not made-up package counts. Tall/bookcase/stacked/glass/crown joinery and site-specific mounting remain unresolved, without invented loads or certified hanging counts.


`ConstructionProfile.recipe` is `legacy` (omitted by default) or `diy2026`.
`panel_fit_clearance` is the total panel-blank allowance across each dimension;
missing means zero for legacy. `pull_bolt_id` optionally references unresolved
front-attachment hardware. `SlideRules.mount` defaults to `undermount`;
`side_mount` uses `outside_width_deduction`, with optional `front_setback`.
`Hardware.pull` can specify `fixing_count` (one or two), optional measured
`hole_spacing`, and `bolt_hardware_id`. Missing product measurements stay unknown.
`Part.finished_thickness` is optional and must be positive and no greater than
raw `thickness` in saved physical-work snapshots. An absent value retains the
legacy physical fingerprint; a present value participates in physical identity.


## Wall-opening ownership (project v12; cabinet format remains v8)

Doors, windows and pass-throughs remain room-coordinate `Room.obstacles`. Optional
`wall_face: {"run_id": "…", "row": 0}` records which wall/island face owns
and edits the opening, including its plane-only reservation. New elevation-created openings always receive that owner.
Only wall-opening kinds support ownership, the referenced run must belong to the
same room, and row 1 requires an island. Stable obstacle IDs and measured room
coordinates, depth, sill and clearance retain their existing meanings.

`placement::raw_obstacle_in_run` is the owner-aware body projection shared by
screen/printed elevations, selection and the editor. Direct edit/move operations
reject the wrong owner before mutation. `placement::obstacle_affects_face` supplies
one reservation-scope rule to layout/gaps, fabrication, opening-clearance, reorder
and crown checks: an assigned opening with exactly zero depth in its OWNER's local
coordinates and zero clearance reserves only its owning face. This avoids invisible
window reserves on a new co-located elevation and works at every quarter turn
(a rotated plane can have positive world depth and zero world width). Unassigned
obstacles, measured positive depth and explicit clearance retain room-spatial
intersection behavior. A foreign measured volume is drawn as a named, noneditable
Room clearance reserve; its opening can be edited on its owning wall. Other
room-spatial rules, including cross-run cabinet collisions, are unchanged.
Ownership does not move an opening when wall room placement is edited.

Project v11 is frozen as `schema/project-v11.schema.json`; original v1–v11 input
is validated before migration. Missing ownership remains `None` and is omitted on
serialization. Loading changes no ownership, coordinates or legacy source basis.
Before adding a wall/island, the GUI attributes an unowned opening only if exactly
one existing face in the active room contains its complete measured body. Other
rooms and ambiguous openings remain unchanged. The editor's explicit Keep on this
wall only action attributes an unowned opening without moving its geometry; a
subsequent measured edit also records the selected face. Assignment participates
in ordinary revision/Undo/source-basis tracking.

Scoped project exports omit owned openings whose owner run is outside the scope;
clearing ownership would falsely display the opening on an unrelated wall. Unowned
legacy obstacles remain spatial room records. Retained operating-clearance checks
lose references/verification for omitted openings, matching deletion semantics.
Full-project physical checks and original measurements remain unchanged.


## Shared small-top heights and refrigerator spacing (project v13 / cabinet v9)

Optional exact `top_box_height` on Project, Room and Cabinet resolves cabinet →
room → project → square-door calculation. The persisted `square_top_doors` name is
retained as the managed small-top membership marker for compatibility; a configured
height intentionally permits rectangular wood/glass doors. It does not identify
ordinary equal-split upper stacks, which remain unaffected. The resolver is shared
by stack creation, synchronization, persisted validation and fabrication checks.
Managed stacks stay out of the generic proportional upper resizer, so preparation
cannot overwrite their chosen top height. Existing top `height_locked` represents
the derived-top policy; lower-height/position/width/depth locks remain constraints.

`upper_layout::set_top_box_height` produces one candidate. Cabinet scope changes a
local override; Room scope updates that room default and clears local top overrides
there; Project scope updates the project default and clears room/local exceptions
throughout the project. These explicit Apply operations therefore align existing
and future managed tops. Editing defaults through Room settings affects inheriting
boxes; blank removes that level. A local reset resumes room/project/fallback sizing.
All dimensions are positive and must leave room for the chosen Shaker frame and
normal lower box. Same-column width/depth/position, crown allowance and ceiling
remain coherent. Session previews own acceptance, work review and Undo.

`FridgeLink.gap_above_opening` is a nonnegative exact length, omitted at zero. It is
ADDITIONAL to the clear opening, whose dimensions already include any recorded
manufacturer body/clearance requirements. Do not add `opening.clearance_top` again.
The shared linked-upper geometry is:

- mount = opening.mount_height + opening.height + gap_above_opening;
- top = top_height.unwrap_or(effective ceiling) − ceiling_allowance − crown height;
- automatic box height = top − mount; manual height keeps the accepted/entered box height.

`top_height` still means top alignment elevation, not box height. The everyday
inspector exposes extra gap and box height; editing box height selects manual mode.
Restoring automatic mode sizes the box under the top reference. Invalid gaps,
insufficient space, position locks or manual boxes above that reference reject the
whole candidate. Standalone export snapshots actual accepted dimensions and clears
external stack, height-inheritance and refrigerator policies.

Project v12 and cabinet v8 are frozen before these additions. Missing top defaults/
overrides, omitted zero gap and omitted legacy room-position participation keep
old geometry and canonical source basis unchanged on load. No new joinery or
manufacturer clearance rule is introduced.

## Independent elevations (project v14)

Every run is an independent wall/island elevation. Room grouping combines reports;
it does not establish shared physical placement. `placement::same_elevation` matches
run identity only, retaining interactions between opposing faces of the same island.
Installed envelopes, trim and operating reserves use local run ends, effective ceiling
and their own assigned records. Different runs never collide or consume each other's
available space. No room-positioning mode, repair button or insertion rebase exists.

Project v13 is frozen. Loading validates the original version first, consumes the
retired `Run.room_positioned` field, and returns the current version; v14 and later saves omit/reject that field.
This deliberately replaces both true and false/absent placement behavior in older
projects. Cabinet v9's portable contract is unchanged. Existing run x/y/rotation and
all obstacle coordinates are retained to transform older opening measurements, not
to infer relationships between walls. The old plan API is labeled Legacy coordinate
schematic and does not claim measured installation placement.

`Obstacle.wall_face` can now assign any site-record kind (including plumbing), with
same-room run and valid face references. Explicit ownership constrains only that
run; actual depth/clearance can still affect the other face of the same island.
A pure geometry-only projector supplies candidate attribution and explicit assignment;
there is no ownership/projection recursion. An unassigned record is inferred only
when exactly one run/face fits. Zero/multiple candidates remain unchanged, get a
provisional ownership issue and remain visible in Room settings for explicit
assignment. Assignment preserves x/y/z/width/depth/height/clearance exactly. New-run
creation pins all uniquely attributable older site records before adding another
potential candidate. Ambiguous records are never assigned arbitrarily.

The authorized breaking change may change old source/requirement fingerprints,
especially for explicitly serialized false flags. Preserve original physical-progress,
build-history and handoff evidence without rewriting old fingerprints as current.
Use normal freshness comparisons and recorded part dimensions to explain changes.
All Add routes still validate the complete candidate before closing/selecting it;
local failures keep entered measurements and visible Add/Cancel feedback.

## Miscellaneous room elements (project v15)

Project v14 is frozen in `schema/project-v14.schema.json`. Version 15 adds
`television`, `fireplace` and `custom_element` to the historical `ApplianceKind`
enum and stores them in the wall/island `appliance_openings` collection. Their
explicit type survives renaming. They use the same exact width/height/depth,
horizontal offset, bottom above floor, stable identity, occupied envelope and
checked placement lifecycle as other openings. These are visual planning elements,
not cabinets. They create no automatic parts, hardware or purchase quantity, do not
bridge countertops, cannot own linked refrigerator uppers and do not acquire
appliance-model verification warnings. Fireplace artwork does not establish heat,
venting or combustible clearances; include applicable requirements in the reserved
envelope. Explicit existing zones remain normal placement reservations.

Older projects validate against their original schema before migrating to the current version.
No element is inferred from a saved name, no existing front is resized and no wall
length changes on load. Standalone cabinet v9 stays unchanged because room elements
are outside its serialized data. Older application builds reject v15 documents;
keep original saved copies when moving between versions.

New sink presets set the top false front's **visible front height** to six inches;
this does not mean a six-inch clear opening. Existing saved heights (including
automatic/null) remain unchanged. New walls copy their owning room width once and
continue to inherit the room ceiling unless overridden. The room width/depth
shortcuts copy a measurement into a selected wall; walls remain independent.

## Mirrors (project v16)

Project v15 is frozen in `schema/project-v15.schema.json`. Version 16 adds `mirror`
to the historical opening kind enum and existing Misc category. A mirror uses an
editable rectangular width/height/depth, left offset and bottom above floor; the
initial example is 24×36×1 inches with its bottom at 40 inches. Its overall envelope
reserves space. Shared mirror edge/glass/reflection artwork is illustrative and
retains the same size/position when renamed or reopened. The element creates no
frame, glass-cut, mounting, cabinet, hardware or purchase requirements. It remains
outside appliance-only checks, countertop spans and linked-upper eligibility.
Existing v15 files migrate without changing their dimensions/IDs or adding objects.
Standalone cabinet v9 remains unchanged. Older builds reject v16 files.

## Full-height drawer and door units (project v17)

Project v16 is frozen. Optional `BuiltInGroup.full_height` stores only the shared
initial drawer-front height (`drawer_front_height`). Exactly one column contains
a drawers-only floor Base followed by one or more ordinary Upper boxes. Counts
come from actual fronts/modules, and individual `Front.height` values remain the
visible-height truth. Every upper has exactly one Door or DoorPair front. Competing
bookcase, appliance or small-top links and shelves inside the drawer bank are rejected.
Absence of this marker preserves all older generic built-ins without reinterpretation.

The drawer-box carcass height is the sum of its visible front heights, plus
`frame_width × (drawer_count + 1)`, minus `2 × overlay × drawer_count`. Installed
height adds the group's one kick plate. Geometry-only preparation resolves that
managed lower height before ordinary built-in resizing divides the remainder among
upper boxes. Ceiling, explicit overall height, fitting space, trim and crown retain
existing group semantics. Each physical upper has independent side/top/bottom/frame
parts; no one-piece Tall carcass or bookcase rules are substituted.

Changing counts preserves surviving IDs and ordinary front/shelf settings. New
drawers use the stored default; changing the shared front height explicitly resets
individual values. Door-count changes share space among unlocked boxes; ordinary
ceiling/height changes preserve existing proportions and locks. Standard conservative
hinge counts follow managed box heights; explicit higher counts remain preserved.
Moving/duplicating/deleting any member acts on the entire assembly. Copies receive
new group/box/section/front/shelf identities and their own kick plate, without
transferring installation approval. Existing Session progress review protects started
parts from silent removal or resizing.

The group remains provisional until its stack installation is checked with a source.
This feature supplies measurable boxes, not a new verified fastening method. Whole
projects preserve the complete unit; standalone cabinet v9 exports one physical box
with a detachment note. Partial report scopes drop assembly intent without resizing
their retained physical parts. Older application builds reject project v17 files.

## Laundry appliances (project v18)

Project v17 is frozen in `schema/project-v17.schema.json`. Version 18 adds `washer`
and `dryer` to the existing opening kind enum. The editable starting examples are
27 inches wide × 39 high × 30 deep, at floor level. Those are planning placeholders,
not product/clearance specifications. Existing body/model/source/verification and
service-zone fields apply unchanged, including required plumbing or vent reserves
entered from the selected product's instructions. Shared native/print art identifies
the two kinds. Neither gets linked refrigerator-upper eligibility, inferred cabinets,
parts or countertop bridging. Older files migrate without changing dimensions or
identities; standalone cabinet v9 is unchanged. Older builds reject project v18.

## Matching island rows and preview work

New `Run::new(Island)` uses zero fitting allowance; walls retain their half-inch
starting allowance. Old saved values are retained. Explicit Copy/Align back actions
map body offsets as `back.offset = length - front.offset - width`, so front/back
physical positions agree. Copy renews physical IDs and independent kick plates,
swaps left/right side treatments/scribes and clears copied installation approval.
The action explicitly clears a legacy wall-fitting allowance, with a visible UI note;
unequal end fillers and unsupported group/support links block rather than being
erased. Align requires matching cabinet width/count sets and never resizes cases.

Ordinary Session previews still prepare, calculate geometry/readiness, compute
physical-work impacts and validate accepted changes. They no longer optimize cuts
or estimate whole-project purchases. Explicit `preview_purchase_comparison` retains
that optional comparison; Shopping/Plans keep their existing report calculations.
Transient insertion caches are keyed by Session identity/revision, exact input and
surrounding design; multi-box drafts also key every placement/configuration input.
They store a prepared Design and validation result. Acceptance retains ordinary
Session validation; changing inputs, source revision or reopened Session invalidates
the cache. These caches never persist to project JSON.

## Optional plywood family catalog (project v19 / cabinet v10)

`plywood_families` is an optional array on both document kinds; absence means an
empty catalog. Each family has a stable `id`, a `name`, and `variants`, an array of
`{ "nominal_thickness": "3/4", "material_id": "ply34" }` entries. Optional
`appearance: { "color": "#76543B" }` retains illustrative presentation metadata for native elevations. Color is an opaque string, not a material or species identifier.
Family appearance metadata is excluded from fabrication fingerprints; physical
variant mappings remain included. Color-only edits do not stale workshop handoffs.

Nominal keys use exact Length semantics: 3/4 in, 0.75 in and 19.05 mm are the same
key and cannot appear twice in one family. Keys must be positive and reference
existing sheet materials. The physical material may measure 23/32 in for a nominal
3/4 in requirement. Family IDs follow the existing unique entity identity rules.
Empty or partial variant lists are allowed; no missing variant, supplier, price,
nominal size or species is inferred. Free-form material nominal labels are untouched.

This catalog does not select materials or change construction fallback behavior.
Session candidate validation protects references and catalog edits participate in
Cancel/Apply/Undo/Redo. Portable cabinets carry the catalog alongside physical
materials; imports reuse equal definitions and remap conflicting material and family
IDs together. Project v18 and cabinet v9 schemas are frozen; older input validates
against its original schema before upgrading with an empty family catalog.


## Project plywood defaults (project v20 / cabinet v11)

Optional `plywood_defaults` contains `general` (a family ID) and `roles` (a sparse
map of `case`, `back`, `drawer`, `drawer_bottom`, `drawer_panel`, `door_panel` to
family IDs). A role selection overrides general; absence inherits the construction
assignment. Explicit role choices remain explicit even when equal to general.
Non-material profile settings, hardwood frames and edge treatments are unchanged.

The shared construction view matches an optional construction nominal requirement
to an exact family variant key. DIY 2026 explicitly requires 3/4 case and drawer
sides, 1/4 back and door/drawer front panels, and 1/2 drawer bottoms (see
CONSTRUCTION.md). Legacy profiles instead retain the nominal requirement of each
assigned fallback material, including customized case/back assignments. Only a
complete positive measurement in the existing exact Length notation is recognized
in that material's `nominal` metadata (for example `3/4 in`, `1/4`, or `18 mm`).
Unknown nominal metadata remains unresolved when a family is selected; without a
selection, the existing physical assignment remains unchanged. Product names,
selected variant labels and actual thickness never supply missing requirement
keys. Actual thickness controls resolved geometry while outside dimensions remain
fixed.

A missing family reference is invalid. An existing family missing a required
variant is provisional: no other family or physical product is substituted.
The shared thickness view distinguishes resolved physical thickness from an
illustrative reference. Missing variants retain the profile product's actual
thickness for illustration where available, then the nominal requirement if
known; neither becomes selected stock. Unresolved parts have zero physical
thickness and the affected cabinet has no ready production or machining. Totals
remain incomplete. Applied-panel placement uses known physical thickness only
(zero extension while unresolved). Part dimensions and generated collision
volumes track their material dependencies: placeholder-dependent failures in
plinth supports, shelves and measured sink collisions remain provisional, while
independent invalid dimensions, measured sink-to-sink overlap and resolved
impossible fits still reject Apply. Bookcase normalization preserves shelf
geometry when physical thickness is unavailable; known shelf overlaps remain
errors.

Standalone exports capture effective selections in the clone's `plywood_context`,
a role map containing `{ "family_id": "..." }` or `{ "material_id": "..." }`.
This retains unresolved families and construction fallbacks across destination
default changes. Catalogs travel with the clone and conflicting references are
remapped together. Explicit platforms take captured plywood choices from their actual owning
cabinet while retaining the span's independent construction profile, geometry and
physical identities. Later default changes preserve those independent settings.
Export never pins the accepted project. Ordinary cabinets omit
this field and continue to inherit. When importing an older or no-selection
template, omitted roles are captured from its embedded construction assignments
before destination defaults apply. Project v19 and cabinet v10 schemas are frozen;
older documents validate against their original schemas before migration.


## Version 21 cabinet-type plywood defaults

The optional sparse `plywood_type_defaults` object maps `base`, `upper`,
`full_height`, and `bookcase` to the same general/roles selections as
`plywood_defaults`. Missing roles inherit that type's general choice, then the
project role/general choice, then the embedded construction assignment. Explicit
cabinet context takes precedence; hardwood frames remain independent. Sink and
drawer/door base recipes share the base type. Linked bookcases and full-height
stacks resolve their logical owner before the physical module kind; a supporting
base remains independent.

The shared construction view exposes the selected source. Session previews count
changed effective plywood and shielded type changes per logical owner, counting
multi-box assemblies once; partial exceptions can be both affected and exceptions.
Reset removes selections without pinning inherited values. Project v20 is frozen
and rejects type selections; older files migrate to v21 without adding selections
or changing physical-work records.


## Individual cabinet plywood selections (project v22 / cabinet v12)

The current project/cabinet schemas accept the optional sparse cabinet field
`plywood_general_id` (a family ID). Absent fields preserve existing inheritance;
reset omits the field again. `plywood_context` remains the per-role selection map.
Resolution is owner role, owner general, legacy member context, type role/general,
project role/general, then the component's construction assignment. Each component
retains its own profile and nominal thickness requirements. Hardwood frames and
edge treatment remain independent.

`Session::preview_replace_cabinet_plywood` replaces the whole selection: it clears
role pins and sets general, or clears both for Use default. The role operation
changes only the named role; role Use default follows general/inheritance. Explicit
choices equal to their parents remain explicit. Both operations target the logical
construction root and clear corresponding obsolete member pins. Generated modules
inherit root choices without copied pins; supporting bases remain independent.
Explicit platform spans retain their profile, geometry and IDs while using owner
choices. Preview/apply and design history retain physical-work facts under ADR 0001.

Project v21 and cabinet v11 are frozen byte-for-byte in their versioned schemas.
Inputs validate against their original version before migration to v22/v12; those
older contracts reject `plywood_general_id`. Migration leaves absent general and
role selections absent. General selections are valid only on logical construction
roots, including standalone cabinets, never on non-root bookcase or full-height
modules. Portable member role context remains valid for compatibility.

## Illustrative material appearance (project v23 / cabinet v13)

Physical materials optionally carry `appearance: { "color": "#76543B" }`.
Native elevations resolve a valid material color, then the family actually selected
for that role, then a shared wood fallback. Direct references never search family
membership. Invalid or absent colors remain loadable and render safely. Hardwood
is independent of plywood; applied panels honor their explicit material.
The catalog color fields are illustrative, not exact finish matches; blank removes
the optional metadata. Apply accepts edits, Cancel discards them.

Appearance is excluded from fabrication evidence and does not affect measurements,
parts, readiness, work progress, approvals or purchasing history. Fabrication PDF
elevations retain monochrome drawing geometry. Previous schemas remain frozen.

## Optional finish intent (project v24 / cabinet v14)

Project `finish_panels` optionally stores `enabled`, a `material` PlywoodChoice
(`{"family_id":"…"}` or `{"material_id":"…"}`), and exact nonnegative
`trim_allowance`. Cabinet `finish_panels` stores `faces` (left/right/back) and
`base_faces` (front/left/right/back), each using `auto`, `cover`, or
`leave_uncovered`; omitted faces default to Auto. An optional cabinet `material`
is an exception. Optional `enabled` and `trim_allowance` capture portable source
context and otherwise inherit the project selection. Independent base intent
belongs to its cabinet, not to rebuilt platform spans.

This version stores intent only: neither enabled nor Auto starts fabrication,
changes geometry, or replaces legacy Surfaces. Absent intent stays absent and
preserves embedded materials, profiles and physical history. Loading seeds no
finish catalog or prices. Unknown families/materials, direct non-sheet materials,
invalid modes/faces and negative trim are rejected; missing family variants,
offers and prices remain valid incomplete purchasing setup.

Portable export fills inherited context on the exported clone without pinning the
source project. Missing material, enablement and trim inherit from the logical
construction owner before the project; face/base intent remains with the exported
physical member. Absent source project settings capture explicit disabled
enablement unless the cabinet or its logical owner carries an explicit value, so
an enabled destination cannot opt the imported cabinet in. Import remaps catalog references
through the existing merge and preserves destination defaults and unrelated
cabinets. Duplication retains intent
with the new cabinet and independent base without copying physical work.
Project v23 and cabinet v13 schemas are frozen; original-version validation still
precedes migration. Supported inputs are project v1–v24 and cabinet v1–v14.
