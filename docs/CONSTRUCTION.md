# Construction contract

This application generates one coordinated set of assemblies, openings, parts and hardware uses from the saved project. A construction profile is a versioned recipe, not structural certification. Keep the embedded revision when reopening a project.

## Measurements and reference planes

All dimensional calculations use exact rational inches. Manufacturer metric inputs are converted using exactly 25.4 mm/inch. Fractions shown on screen are presentation, not permission to round a hardware allowance.

Cabinet local coordinates are X to the right, Y from rear toward the front, and Z upward. The rear carcass plane is Y=0. Cabinet depth ends at the face-frame front plane; projecting fronts extend farther. Parts carry two axes corresponding to finished width and finished length; thickness follows the remaining axis. Machining coordinates refer to the stated face and its noted reference edges.

Base, sink and tall cabinet height includes the platform. Subtract platform height once to obtain carcass height. Upper cabinet height is its carcass height, and mount_height is the elevation of its bottom. Front arrays run top to bottom. Section.width is clear frame opening width; unspecified sections equally share the remaining clear width after frame members. Front.height is the assembled visible front height; its opening is that height minus twice overlay. Automatic fronts share the available height after all horizontal frame members. This preserves equal visible fronts and real rails.

Raw blanks add the profile edge allowance to each edge, leaving finished size separately recorded. Milling thickness is the measured material thickness. Grain follows the part's length unless its material permits rotation. An edge-band material selection needs a defined physical edge treatment; it must not be interpreted as an unrecorded enlargement.

## Reference base and fronts

The separately obtained *Standard Cabinet Plans* reference informed the separate leveled platform, open-top base, bottom rabbets, grooved back, braces, face frame and self-built fronts. That reference PDF is not redistributed with SawDraft and is not needed to build or run the app. Its stock sizes are nominal examples. The engine adapts side depth to the accepted frame-front reference plane and uses actual material thickness in joints.

Sides extend the full carcass height. Bottom blanks include the engagement into both side rabbets. Frame stiles extend full height; frame rails butt between stiles. Intermediate section stiles coordinate with full-height partitions. Shelves span their actual supporting case/partition faces rather than stopping at the narrower face-frame opening. Fixed shelves require positive attachment to those supports.

Shaker rails include two tenon engagements. Panel blanks include groove engagement; the selected material and tongue thickness must fit the groove. The engine supports stable sheet panels, not automatic solid-wood movement design. Confirm test joints before production.

The source drawer-width conflict is resolved by the selected slide, not by retaining two incompatible cut lists. The source's 33-inch opening produces 30 1/8 inches from its printed formula and 31 3/8 inches in its table; neither becomes the exact manufacturer-based oracle.

## Selected slide

[Blum TANDEM brochure v15, 2025](https://d2.blum.com/services/BEC003/tdmbmn_ep_dok_bus_$sen-us_$aof_$v15.pdf), pp14–15, defines the 563H5330B profile. The engine uses 42 mm inside-width deduction, 533 mm drawer length, 557–599 mm cabinet interior depth with rear brackets, 14 mm bottom clearance, 7 mm top clearance and 13 mm bottom recess. The newer 7 mm clearance supersedes the older installation sheet's 6 mm.

Inside drawer width equals opening minus 42 mm; outside width adds two measured sides. For butt joints between full-length sides, front/back length equals inside width. At a 33-inch opening this is exactly 3981/127 inches; with 5/8-inch sides, outside width is 16559/508 inches. Bottom blanks add groove engagement in both directions.

[Blum installation sheet v4](https://d2.blum.com/services/BEC003/tdm563h_ma_dok_bus_$sen-us_$aof_$v4.pdf), p2, requires template T65.1600.01 for hook and locking-device drilling. Rear hook bores are 6 mm diameter by 10 mm deep; rear notches provide at least 35 mm width and 13 mm height. Template notes accompany those operations; do not freehand the locking-device angle from a rounded drawing. Runner fixing locations and rear-bracket screws must follow the selected hardware document.

Each slide profile declares its own accessory requirements. Generic/custom profiles do not silently inherit Blum locks and brackets. Hardware quantities are physical pieces; purchasing converts them to the catalog's packages.

## Selected hinge

[Blum concealed hinges v18, 2025](https://d2.blum.com/services/BEC003/concealedhinges_ep_dok_bus_$sen-us_$aof_$v18.pdf), pp69,90, identifies screw-on wraparound 38N355B.08 for 1/2-inch overlay. Cup diameter is 35 mm, depth 11 mm, edge-to-center distance 20.5 mm and fixing spacing 45 mm with 9.5 mm offset. Maximum door thickness is 3/4 inch.

Hinge count remains explicit per door. The engine's conservative height screening uses 40/60/80/100-inch bands; these are application policy rather than exact load ratings read from a graph. Actual door weight still needs checking against the maker's guide. For this selected COMPACT profile, outer hinge spacing must exceed door width. Square top doors therefore remain provisional with this product. `require_spacing_wider_than_door` defaults to true; an alternative verified product may explicitly use another applicability rule only with manufacturer evidence. Positive, non-overlapping cup positions and ordinary overlay/thickness/count checks remain required. No alternative production hinge approval is supplied by the square-door test fixture. The 9/32-inch minimum reveal for a 3/4-inch square-edge door is hinge-side obstruction clearance; it must not automatically replace the paired-door center gap.

## Upper and tall assemblies

[Ana White wall carcass](https://ana-white.com/woodworking-projects/wall-kitchen-cabinet-basic-carcass-plan) supplies an enclosed top/bottom box, inset hanging cleat, fixed or adjustable shelves and fastening to wall studs. The plan permits changing cabinet height. Its carcass is narrower than its face frame, a separate construction choice from applied end panels or scribe stock. The [45-inch example](https://www.ana-white.com/woodworking-projects/45-wall-kitchen-cabinet) provides explicit full-depth top/bottom parts and hanging support. Neither supplies universal maximum spans or certified loads.

[Woodshop Diaries pantry](https://www.woodshopdiaries.com/how-to-build-a-basic-pantry-cabinet/) supplies an 84-inch example with explicit side-panel adjustment up to 96 inches, top/middle/bottom panels, back supports, face frame and wall-stud fastening. The engine uses a fixed middle panel when no fixed shelf is specified. Its separate platform adapts the source's integral toe construction; it is not an identical copy. Neither unsupported cabinet height nor arbitrary load capacity is certified by stretching this recipe.

Site substrate, studs, fastener schedule, shelf loads and installation remain to be confirmed. Generic shelf pins have no verified drilling profile, and a selected pull needs its actual hole spacing. Report those missing details clearly.

## Sinks, placement and readiness

Sink outside size is planning information. Ready fit additionally requires manufacturer minimum cabinet width, bowl envelope/drop, mounting clearance, verified installation source, support where applicable, and plumbing reserve zones. Basin and plumbing zones are checked against partitions, rails, braces, shelves and rectangular drawer parts. When actual bowl width/front-to-back/drop are missing, the outside-size fallback is a planning envelope: possible conflicts remain provisional, not confirmed measured clashes. Explicit measured basin and plumbing conflicts remain errors. Both cases exclude affected cabinet parts until resolved. Defined sink supports enter the same material list.

A front marked apron remains provisional until a sink-specific frame/removable-rail detail is supported; a plausible elevation is not sufficient evidence. Sink supports do not acquire a load rating from their dimensions.

Cabinet, applied-panel and front envelopes are checked against room bounds, obstacles and other runs. Run fit includes end panels, fillers and fitting allowance. Each base/sink/tall cabinet has its own independent kick-plate/plinth assembly, stable parts and settings. Adjacent cabinets never merge their bases; deleting one leaves its gap and neighboring bases unchanged. Cardinal run rotations and two opposing island rows are supported.

Invalid or insufficient hardware information excludes the affected moving assembly while independent cabinets remain calculable. Physical conflicts and incomplete sink construction exclude that cabinet's affected parts. Missing prices remain a purchasing issue, distinct from dimensional readiness. Reports must preserve all exclusions and revision/profile identifiers.

## Tall pullouts and glass top doors

The one-drawer trash preset uses an ordinary self-built drawer box with six-inch tray sides by default, behind one tall attached front. Box height/depth remain separate from front height. Confirm actual containers, loaded weight, slide capacity and anti-racking/front fastening; the application does not infer these from the elevation or add a commercial waste kit.

Two-piece uppers are two real boxes. The small top has square individual door leaves calculated from actual face-frame width, overlay and paired-door gap; its outside box is not necessarily square. The lower upper fills the remaining envelope. Wood infill uses the existing Shaker recipe. Glass infill removes the wooden center panel and counts supplier-sized inserts separately. Frame stock remains provisional until suitable joinery, retention, glass thickness/final cut size and hinge suitability are confirmed. The groove/panel dimensions for a wood panel are not a glass-cutting instruction.

Primary product/workflow sources and the limits of their applicability are recorded in [planning-additions QA](PLANNING_ADDITIONS_QA.md). Countertops and faucet graphics are context only: no unverified countertop parts, faucet holes, purchased faucets or plumbing machining are generated.


## Appliance planning envelopes

Common appliance choices reserve real positive-size opening volumes at their explicit bottom heights. They do not construct or price appliances, create hidden cutouts, or certify installations. Dishwasher, ice machine and cooler previews may bridge a visual top when floor mounted; raised appliances never generate countertop material or false top spans. Existing fridge-upper links remain refrigerator-specific.

The cooktop's initial one-inch surface strip is a visual-planning envelope, not its actual below-counter body. Entering a penetrating body/service zone remains a collision with the cabinet; resolving that requires a supported installation/opening detail, rather than a blanket cooktop exemption. Hood position is likewise editable planning context, with no invented universal cooking-surface clearance. Product dimensions, cutout, body, supports, ventilation and electrical/gas/service clearances must come from the selected models' installation documents. See [appliance QA](APPLIANCES_QA.md) for the manufacturer sources and practical checks.

## Open bookcases

Bookcases reuse enclosed upper/tall box construction, real section shelves, backs, face frames and the existing independent plinth. They do not add a new joinery recipe or load rating. An above-base case begins at base installed height plus the run's external top thickness, with no second plinth. Floor cases have one plinth below their first box. A 108-inch ceiling over a 35-inch base and 1-inch top gives a 72-inch bookcase; at 96 inches it gives 60 inches.

Bookcase boxes omit the pantry recipe's implicit fixed middle shelf: every configurable shelf is explicit, and stacked boxes retain their structural top/bottom panels. The persisted `omit_tall_middle_shelf` physical setting survives a standalone export without adding an unrequested part. A detached Tall box with that setting remains provisional until its structural/installation method is established in an appropriate assembly.

Initial box heights are limited to the lesser of 84 inches (application handling policy), compatible case stock after trim/raw allowance, and cutting panel limits. That is a stock/handling decision, not a structural certification. A later change may need deliberate splitting. Stacked-box joints, cap/base support, wall anchoring, fasteners, loads and installation need a recorded source and explicit confirmation; generic adjustable shelf pins remain provisional without actual machining data. No product dimensions or new physical clearance rules were inferred from the mockup.

## Crown style planning

Crown style families draw on [WindsorONE's flat-stock/Craftsman guide](https://windsorone.com/back-of-the-board/interior-molding-styles-guide/), [American Woodmark's modern molding stacks](https://woodmarkcabinetry.com/products/organization-and-accents/decorative-accessories), and [Diamond's cove crown](https://www.diamondcabinets.com/products/embellishments/cove-crown-moulding). These support the visual families, not a verified walnut stock recipe. The three original schematic profiles are not reproductions of a product's exact knife section. The 4-inch installed height and 1-inch projection are editable application planning defaults.

No selected square flat-stock buildup, angled/cove product, backing arrangement, fastening, compound-miter setup, load or installation method is inferred. All three therefore remain provisional trim requirements, separate from calculable box parts. Estimated coverage sums front long-span planning coverage and exposed side returns once, fitted to measured run ends and neighboring cabinet envelopes. It excludes scarf/miter waste, supplier piece-length rounding and site fitting. Confirm an actual product/detail before treating this as a buying or cutting instruction. Crown changes which case height fits under the accepted ceiling and thus legitimately changes case parts; source identities and original physical work remain protected by the existing change-preview workflow.
