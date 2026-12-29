# Construction contract

This is the authority for new DIY 2026 profiles. A construction profile is a versioned recipe, not structural certification. Existing embedded profiles remain unchanged until deliberately upgraded through cabinet preview. All calculations use exact rational inches; manufacturer millimeters convert exactly at 25.4 mm/in. Display rounding never changes a hardware allowance.

## Measurement conventions

Cabinet coordinates are X right, Y rear-to-front, Z bottom-to-top; rear plane is Y=0. Depth ends at face-frame front; doors/fronts project. Base, sink and tall height includes independent platform; upper height is carcass height and `mount_height` its bottom elevation. New case material is nominal 3/4 plywood configured as 23/32-inch planning thickness: measure each sheet and use actual thickness for joints, grooves and slide fit. Raw stock remains nominal/rough for buying; optional `finished_thickness` records planned finish thickness (9.35 mm for a 3/4-inch frame, 1/4-inch centered panel and 3 mm drawer-front gap). Planing volume uses finished thickness, while raw buying uses raw stock thickness. Raw blanks add edge allowance on all edges; finished dimensions are separate. Front arrays run top-to-bottom; section width is clear frame opening; visible front height, clear opening and drawer-box height differ. Height-aware front sizing accounts for rails and allows per-front overrides.

## Fitted independent kick coverings

Explicit front/left/right/back coverings follow [issue #81](https://github.com/buddylindsey/sawdraft/issues/81), [issue #84](https://github.com/buddylindsey/sawdraft/issues/84), and parent #76 decisions 5–7. They are nonstructural finish parts for each independent base, using the owner's resolved finish stock actual thickness. Automatic activation is handled separately. These are fitting rules, not a fastening or load-capacity specification.

Keep the finished rear plane R=0 and front plane F=B−S, where B is saved base depth and S is saved setback. Let TF/TB be selected front/back cap thicknesses (zero when absent), and C the structural rail thickness. Front cap occupies Y=[F−TF,F]; back cap occupies Y=[0,TB]. Side returns span Y=[TB,F−TF], so their fitted length is F−TF−TB. Both caps cover the ends of selected returns and span the base width plus selected return thicknesses. The rear rail starts at TB, the front rail at F−TF−C, and cross supports start at TB+C with length F−TF−TB−2C, which must be positive. Derive these positions without changing saved depth or setback; cabinet box geometry stays unchanged.

Without a back cap, B=24¼, S=4, TF=¼ and C=¾ retain the original 20-inch returns and 18½-inch supports. With B=24, S=4, TF=TB=¼ and C=¾, the fixed outer planes are 20 inches apart: returns are 19½ inches, rear rail starts at ¼ inch, and supports start at 1 inch with an 18-inch length. The finished front recess remains 4 inches. Resolve missing finish variants before cutting; nominal thickness alone is not fit evidence.

Finish blanks add the effective trim allowance once on each edge, with grain along the installed horizontal span. Stable base/face identities preserve started-work review when those dimensions or materials change. Installed base volumes constrain fit only at base height; raw blank allowances do not consume installation space.

## Approved DIY 2026 recipe

### Base and sink cases

Use measured nominal 3/4 plywood. Sides are full carcass height. Bottom fits between sides, flush underneath, glued and pocket-screwed from underneath; width is case width minus twice actual side thickness. No bottom rabbet. Each cabinet has its own recessed, independently leveled plinth.

Capture nominal 1/4 plywood back in nominal 1/4-deep grooves, set back by the actual case-material thickness (23/32-inch planning default); fit grooves to actual back thickness. Use four nominal 3/4-by-4-inch braces: front and rear flat top strips plus upper and lower vertical mounting rails BEHIND the captured back. Rail ends glue and pocket-screw to case sides. Keep rails behind the back without intersections. Sink boxes get no automatic exemption: verify bowl/plumbing fit, braces and supports.

### Uppers

Enclosed uppers have full-height sides and full 3/4-inch top/bottom between sides, glued and pocket-screwed. Capture the back in four-edge grooves fitted to actual thickness. Two 3/4-by-4-inch mounting rails are behind the back. Mount through back and rails into verified studs/blocking. Substrate, screw product, count and length are site-specific. Adjustable 3/4 shelves need verified support details for production loads.

### Face frames and fronts

Walnut face frames are 3/4 thick by 1 1/2 wide. Full-height stiles; rails butt between them. Glue/pocket-screw frame joints, then glue and concealed-pocket-screw frame to case. Set screws and jig for measured stock; no universal hole spacing/screw schedule.

Walnut Shaker fronts use 3/4-thick frames, 2 1/4-inch stiles/default rails, floating nominal 1/4 walnut-plywood centers, and glued stub tenons. The 3/8-inch tenon is a conservative configurable recipe default, not a manufacturer or historical standard. Panel-fit allowance defaults to 1/16 inch TOTAL across width and height, centered and configurable. Dry-fit actual panel/finish; do not glue panel grooves. This sheet-panel recipe does not design solid-wood movement. Height-aware drawer rails default to 1 1/2 inches through 6-inch visible fronts, then one quarter of visible height capped at 2 1/4 inches; overrides remain.

### Drawer boxes and slides

Drawer sides/ends use measured nominal 3/4 plywood; bottom uses nominal 1/2 plywood. Full-length sides; front/back ends butt between them, glued and brad-nailed. Capture bottom in actual-thickness grooves. Confirm actual drawer-side thickness against selected slide; nominal 3/4 is not automatically 19 mm.

New profile default: [Blum TANDEM 563F5330B brochure v15](https://d2.blum.com/services/BEC003/tdmbmn_ep_dok_bus_$sen-us_$aof_$v15.pdf), pp.16–17, and [F installation v3](https://d2.blum.com/BEC003/tdm563f_ma_dok_bus_$sen-us_$aof_$v3.pdf), pp.2–3. Inside width = opening minus 49 mm. Side range is 16–19 mm; measure stock. Rules: 533 mm length, 3 mm front setback, 7 mm top clearance, 14 mm bottom clearance, 13 mm bottom recess. Rear hook bore 6 mm diameter by 10 mm deep; notch 35 by 13 mm. Use physical T65.1600.01 template for hook/locking-device references and angles; never freehand X coordinates from rounded drawings. Follow maker runner/bracket fixing instructions.

Legacy [Blum TANDEM 563H5330B brochure v15](https://d2.blum.com/services/BEC003/tdmbmn_ep_dok_bus_$sen-us_$aof_$v15.pdf), pp.14–15, remains distinct: 42 mm width deduction, 533 mm length, 557–599 mm interior depth with rear brackets, 7 mm top, 14 mm bottom, 13 mm recess, older 16 mm max side thickness. Never merge 563F and 563H allowances.

[Accuride 3634EC-22 instructions](https://www.accuride.com/media/amasty/amfile/attach/eb56617574c60ac8f96ef125ffd073c2.pdf), pp.1–3, specify 22-inch member and recommended outside width = opening minus 1 9/16. This is a soft-close side mount, without undermount machining. Installation remains provisional: face-frame backing, rear/depth margin, front setback, screw substrate and actual clearances are unspecified. Its 1/4-inch top/bottom reserves are planning values only. Other slide profiles do not inherit its or Blum's rules/accessories.

### Pull attachment prototype

Prototype attachment is pull bolts alone through drawer box, fitted walnut spacer and recessed plywood center into handle; no separate frame screws. Spacer is a real part filling measured gap; plane finished thickness to fit and retain raw-stock thickness. Bolt allowance is named but unresolved: two per pull, one per knob; actual product, hole spacing, thread and length unknown. No grade, length or drilling pattern is inferred. Bench-test retention/alignment before approving installation. Cuttable front stock cannot be marked installation assembled. Glue, stock-appropriate pocket screws, drawer brad nails and visible-pocket plugs are separate named checklist consumables without invented counts/spacing.

## Worked measurements

These examples use zero case insets and no blank-edge allowance. Changing actual
stock thickness changes the coordinated sizes; nominal labels are not inputs.

| Example | Independent result |
| --- | --- |
| 36-inch base, 30 1/2-inch case height, actual 3/4-inch sides, 24-inch depth to frame front | Side panels 23 1/4 × 30 1/2; bottom 34 1/2 × 23 1/4, flush underneath |
| Same base, 1/4-inch back and 1/4-inch groove engagement | Back 35 × 29 1/2; width = 36 − 2×3/4 + 2×1/4; height = 30 1/2 − 2×3/4 + 2×1/4 |
| Same base, rear setback 3/4 | Back occupies Y=3/4 to 1; vertical rails occupy Y=0 to 3/4, behind the back. The groove remains within the 4-inch rear top strip. |
| 36-inch upper, 54-inch case height, 12-inch depth, actual 3/4 case/frame and 1/4 back | Top/bottom 34 1/2 × 11 1/4; back 35 × 53; two mounting rails 34 1/2 × 4 |
| 33-inch clear drawer opening, F runner and actual 23/32-inch walls | Inside = 838.2 − 49 = 789.2 mm; outside = 789.2 + 2×18.25625 = 825.7125 mm |
| 34 × 6-inch visible drawer front, 2 1/4-inch stiles, 1 1/2-inch rails, 3/8 tenons and 1/16 total fit | Floating panel blank 30 3/16 × 3 11/16. Panel origin is centered with 1/32 allowance at each edge. |
| 3/4 frame, centered 1/4 panel, box front 3 mm behind front-frame rear plane | Fitted spacer thickness = (19.05 − 6.35)/2 + 3 = 9.35 mm; plane from 3/4 walnut. Bolts/drilling and attachment stability still need a physical prototype. |

The approved base requires enough depth for two nonoverlapping 4-inch top strips.
The complete rear groove must fit in its strip: rear setback plus actual back
thickness cannot exceed 4 inches. Impossible customized geometry is an error and
cannot release the affected case stock.

## Readiness and unresolved scope

Readiness is per affected assembly. Missing price is purchasing-only; unresolved hardware/fit must not falsely certify its operation or block unrelated ready carcass stock. Keep exclusions and profile revisions in reports. Sink outside size is planning only; ready fit requires maker cabinet minimum, measured bowl envelope/drop, mounting clearance/source, support where needed and plumbing reserves. Outside-size fallback conflicts are provisional envelopes; explicit measured conflicts are errors. Apron fronts remain provisional without sink-specific rail detail. Supports gain no load rating from dimensions.

Selected [Blum COMPACT BLUMOTION 38N355B.08](https://d2.blum.com/services/BEC003/concealedhinges_ep_dok_bus_$sen-us_$aof_$v18.pdf), pp.69,90: 35 mm cup, 11 mm depth, 20.5 mm edge-to-center, 45 mm fixing spacing with 9.5 mm offset, maximum 3/4-inch door. Counts are explicit; application height bands are screening policy, not maker load ratings. Check actual door weight. This product requires outer hinge spacing wider than door width; square top doors remain provisional. Synthetic test fixtures are not product approval.

Tall/bookcase/stacked-box joinery, glass-frame joinery/retention, crown buildup/fastening, wall substrate/screw schedule, shelf loads and appliance installation remain unresolved as applicable. Do not infer new joinery, structural capacity, certified hanging counts, spans or clearances. Bookcases do not gain a newly approved joinery recipe. Glass insert size/retention is supplier-specific; wood panel size is not glass cutting instruction. Crown visuals are planning only; appliance envelopes are not installation approval. See [planning-additions QA](PLANNING_ADDITIONS_QA.md) and [appliance QA](APPLIANCES_QA.md).

## Provenance and legacy compatibility

The user selected the captured-back method informed by their local *Standard Cabinet Plans* PDF. The PDF is not redistributed, quoted, or required to build/run SawDraft. SawDraft uses independent dimensions/calculations and copies no paid prose or illustrations. Cited sources support only the product facts/example workflows stated, not universal safety/load claims.

Existing saved `house-face-frame-v1` snapshots and other embedded profiles retain their old recipe, material/SKU, dimensions, part identities, progress and evidence. Their open-top/rabbeted base and old drawer settings are compatibility behavior, not the new standard. DIY 2026 adoption uses cabinet-level preview with changed dimensions and started-part impacts; Cancel leaves the project unchanged; Apply is undoable/redoable. Preserve selected materials, prices and SKUs. Missing legacy recipe fields mean legacy; opening/migrating never silently upgrades construction.

## Placement and additional feature limits

Cabinet, panel and front envelopes are checked against room bounds, obstacles and other runs. Run fit includes end panels, fillers and fitting allowance. Each base/sink/tall cabinet retains its independent plinth; adjoining cabinets do not merge bases. Invalid hardware excludes the affected moving assembly while independent cabinets remain calculable.

One-drawer trash presets use ordinary drawer boxes with six-inch tray sides by default; verify actual containers, load and attachment. Two-piece uppers are two real boxes. Glass inserts are supplier-sized and their frame joinery/retention remains provisional. These features do not add a commercial waste kit, glass cutting instructions or installation approval.

## Appliance planning envelopes

Common appliance choices reserve real positive-size opening volumes at their explicit bottom heights. They do not construct or price appliances, create hidden cutouts, or certify installations. Dishwasher, ice machine and cooler previews may bridge a visual top when floor mounted; raised appliances never generate countertop material or false top spans. Existing fridge-upper links remain refrigerator-specific.

The cooktop's initial one-inch surface strip is a visual-planning envelope, not its actual below-counter body. Entering a penetrating body/service zone remains a collision with the cabinet; resolving that requires a supported installation/opening detail, rather than a blanket cooktop exemption. Hood position is likewise editable planning context, with no invented universal cooking-surface clearance. Product dimensions, cutout, body, supports, ventilation and electrical/gas/service clearances must come from the selected models' installation documents. See [appliance QA](APPLIANCES_QA.md) for the manufacturer sources and practical checks.

## Bookcases and stacked boxes

Bookcase and stacked-box joinery, support, fastening, wall anchoring, loads and installation remain unresolved. Existing features may show dimensions and retain explicit shelves, groups and physical settings; this does not approve a new joinery recipe or certify a standalone Tall box. Application stock/handling limits are not structural limits. No product dimensions or clearance rules are inferred from mockups.

## Crown style planning

Crown style families draw on [WindsorONE's flat-stock/Craftsman guide](https://windsorone.com/back-of-the-board/interior-molding-styles-guide/), [American Woodmark's modern molding stacks](https://woodmarkcabinetry.com/products/organization-and-accents/decorative-accessories), and [Diamond's cove crown](https://www.diamondcabinets.com/products/embellishments/cove-crown-moulding). These support the visual families, not a verified walnut stock recipe. The three original schematic profiles are not reproductions of a product's exact knife section. The 4-inch installed height and 1-inch projection are editable application planning defaults.

No selected square flat-stock buildup, angled/cove product, backing arrangement, fastening, compound-miter setup, load or installation method is inferred. All three therefore remain provisional trim requirements, separate from calculable box parts. Estimated coverage sums front long-span planning coverage and exposed side returns once, fitted to measured run ends and neighboring cabinet envelopes. It excludes scarf/miter waste, supplier piece-length rounding and site fitting. Confirm an actual product/detail before treating this as a buying or cutting instruction. Crown changes which case height fits under the accepted ceiling and thus legitimately changes case parts; source identities and original physical work remain protected by the existing change-preview workflow.


## Reduced horizontal rails on shallow drawer fronts

New-project profiles use height-aware drawer rails: 1 1/2 inches through a 6-inch
visible front, then one quarter of visible front height, capped at the profile's
standard front frame width. With 2 1/4-inch stiles, the worked sequence is 6-inch
front / 1 1/2-inch rails / 3-inch exposed panel; 8-inch front / 2-inch rails /
4-inch exposed panel; 9-inch front / 2 1/4-inch rails / 4 1/2-inch exposed panel.
Existing saved house-profile snapshots retain their 2 5/8-inch full width. New DIY
2026 profiles use the agreed 2 1/4-inch width; opening a saved file never replaces it.

Commercial proportion reference: [Decore Shaker 831P drawer front](https://www.decore.com/products/doors-and-drawer-fronts/shaker-831-cabinet-doors/shaker-831-5-piece),
accessed 2026-11-27, specifies 2 1/4-inch stiles, 1 1/2-inch rails and a 6-inch
minimum front height. This supports the shallow-front proportion only. The
height curve is SawDraft's configurable design default, not that manufacturer's
joinery instructions. All existing groove/tenon and panel-thickness checks remain.

Choose **Drawer sizes & style → Top & bottom rails** in the cabinet sidebar,
or use the same selector for an individual drawer. Auto follows the saved profile;
a fixed selection holds its width when height changes; Full width matches the
vertical stiles. Old profiles keep full-width Auto until deliberately changed.
Customize construction also exposes standard front frame width and the
height-aware default for this cabinet.

The resolver in `model.rs` owns the proportion rule. Construction parts, both
shared printed elevation paths and the native walnut face painter consume it.
Rail rip width, top position, tenon width and panel height/origin follow the
horizontal width. Rail length and panel width still follow stile width and groove
engagement. Rail-width edits change the affected rails/panels only; box, slide, door and
face-frame sizes remain independent. The approved recipe above governs the other
construction decisions.
