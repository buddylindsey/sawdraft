# Native specifications and AI handoff

## Two document kinds

SawDraft uses readable JSON:

- A whole-house document has format "cabinet-designer" and format_version 11.
- A reusable cabinet document has format "cabinet-designer-cabinet" and format_version 8.

SawDraft was previously named Cabinet Designer. The existing format identifiers,
`.cabinet.json` files and unsaved-project recovery location are retained for
compatibility; the product rename does not require converting your projects.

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

## Save and compatibility policy

Save/Ctrl+S deliberately writes the editable project. Save As writes an alternative file. Atomic replacement and five previous-save backup copies protect the last saved state. A separate recovery file records unsaved work. Recovery detection compares parsed project contents, including physical history, ignoring only the root project edit revision; a revision number alone cannot suppress differing work. Session observes the exact checkpoint, so successful save/discard can retire it while changed or unrelated data is preserved. Restore loads the exact snapshot as unsaved work, without design-edit preparation or a schema change.

Newer/unknown document versions are rejected with an explanation; the original file is not rewritten. Version 1 documents are validated using the retained v1 schemas and migrated in memory to version 2. Each floor cabinet receives its own independent kick-plate snapshot using its current dimensions and embedded run/profile settings; old shared run bases are replaced by independent assemblies. Recheck previous cut plans: a shared-base part can change size, and newly independent bases introduce additional part IDs. Build progress/history remain recorded; the source file is not overwritten on Open. Later migrations retain the independent bases; deliberate saves now write the current project version 11. Unknown newer versions are rejected.

Keep native project files in addition to shop reports. Reports carry source project/revision identifiers so old printed cutting plans remain identifiable.

## Version 2 layout intent

Runs persist appliance_openings (range, dishwasher, ice_machine, refrigerator, other), built_ins and optional platform_spans. Openings reserve clear width/depth/height at an offset, row and mount_height, with optional body dimensions, model/source and supplied clearances. Service and door_swing zones are opening-local boxes; enclosure panels use actual material thickness outside the clear opening and have independent verification/source fields. Appliances themselves produce no purchased parts.

A cabinet may carry an above_appliance FridgeLink to a refrigerator on the same run. Auto height uses the clear opening top and a chosen top reference/ceiling allowance, independent of countertop references. Width/depth and dimension/position locks remain explicit.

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
- A small upper with `square_top_doors: true` belongs to a two-box upper stack, order 1 above order 0. The actual door leaf dimensions follow frame width, overlay and paired-door gap. Its exterior height is derived, and the lower box absorbs the rest of the upper envelope. Both boxes share width, depth, horizontal position and row. Use the shared stack-width operation to intentionally change both; implicit changes respect partner locks. Loading validates these invariants without repositioning the saved boxes. Standalone export/duplication detaches the policy and preserves accepted dimensions.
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
