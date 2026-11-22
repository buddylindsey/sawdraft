# Native specifications and AI handoff

## Two document kinds

Cabinet Designer v1 uses readable JSON:

- A whole-house document has format "cabinet-designer" and format_version 1.
- A reusable cabinet document has format "cabinet-designer-cabinet" and format_version 1.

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

For example: "Create another 30-inch base with three equal-height drawers, using this example's materials and slides. Keep its construction profile; use null front heights for equal automatic sizing. Return a complete cabinet-designer-cabinet v1 document."

An AI can emit supported parameters, not arbitrary executable formulas or new machining operations. First-release drawers are ordinary self-built rectangular boxes; custom shapes and different drawer construction systems are deferred.

## Lengths and reference planes

Length fields are strings, not bare JSON numbers. Accepted input includes 36 in, 34 1/2 in, 3/4, 533 mm and 8 ft. Inches are the default when a unit is omitted. Decimal input has at most six decimal places. Zero-denominator, malformed and out-of-range inputs are rejected.

Canonical saved lengths are exact reduced fractions in inches. Manufacturer millimeters convert exactly (25.4 mm = 1 inch); a displayed rounded dimension is not used to recalculate parts. Advanced specifications may enter metric hardware values directly. Drawing coordinates alone use floating point.

Axes for cabinet-local construction are X left-to-right, Y rear-to-front and Z bottom-to-top. Part.axes identifies the width and length directions; thickness follows the remaining axis. Drawings and machining notes identify their reference face/edge.

Cabinet width is the face-frame assembly width. Depth is rear to the face-frame front, excluding projecting doors/drawer fronts. Installed base height includes the separate platform; its carcass height does not. Upper mount_height is the assembly's height above the floor. Run placement and rotation position it in a room.

Section.width is the CLEAR opening width, not its share of the outside cabinet width. Null section widths share the remaining opening space after face-frame stiles and explicit sections.

Front.height is the assembled VISIBLE front height. Null front heights share the remaining layout space, accounting for rails and overlays. Opening height and drawer-box height are derived; they are not the same measurement. Drawer front, drawer box and slides are distinct items.

Sink center_x/center_y and plumbing/support zones use the cabinet-local references documented by the construction engine. Supply actual product and installation data rather than inferring it from an outside width.

## Identities and embedding

Every source entity has a stable unique id. References identify actual material, stock, hardware and profile definitions. Duplicate ids and missing references are errors.

Standalone imports create new cabinet/section/front/sink identities. Identical existing definitions can be reused. A conflicting same-id material/hardware/profile is imported under a new identity and references are reconciled; it must not overwrite the original project's settings.

Whole-project imports must identify the currently edited house and show a proposed change preview. Use Open to inspect an unrelated house document. This prevents an AI-generated cabinet from silently replacing another project.

Part identities are derived deterministically by the supported construction engine. Progress, labels, drawings and cutting plans refer to those identities.

## Construction and hardware profiles

Profiles snapshot the supported construction parameters and manufacturer rules used by a project. Editing a global example or installing a later application must not silently reinterpret an existing project's embedded settings.

The initial face-frame construction starts from the supplied plans. The selected slide profile is the 2025 Blum TANDEM 563H5330B rules, and the initial hinge profile is COMPACT BLUMOTION 38N355B.08. See CONSTRUCTION.md for exact sources, machining references and limitations.

The original cabinet PDF contains conflicting drawer measurements. Its worked dimensions are not substitutes for the selected hardware's actual inside-width and clearance rules.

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

Save/Ctrl+S deliberately writes the editable project. Save As writes an alternative file. Atomic replacement and five previous-save backup copies protect the last saved state. A separate recovery file records unsaved work.

Newer/unknown document versions are rejected with an explanation; the original file is not rewritten. Version 1 is the first shipped format, so there are no fabricated legacy migrations. Future versions need explicit migrations and regression examples before they may replace v1 data.

Keep native project files in addition to shop reports. Reports carry source project/revision identifiers so old printed cutting plans remain identifiable.
