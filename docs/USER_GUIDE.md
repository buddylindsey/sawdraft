# Cabinet Designer user guide

Cabinet Designer is an offline Linux application for planning straight cabinet runs and islands, inspecting self-built rectangular cabinet parts, and producing workshop documents. A saved project contains the whole house and its embedded construction, material and hardware inputs. No account is required.

## First design

1. Start with `cargo run --release`, or add `--demo` to explore example dimensions and prices.
2. In **Design**, choose **Space > Add room** when needed. Open **Space > Room measurements** to enter the ceiling and room measurements. The Navigator provides the same room/run controls on larger screens.
3. Choose **Space > Add straight run** or **Add island**, then **Run measurements** to set its usable length and fitting allowances.
4. Click the empty area in the elevation, or **Add** when the run has one available area. With multiple areas, select the one you want in the drawing or **Choose empty space**. The shared dialog shows its exact target, width and placement preview.
5. Choose a cabinet or appliance, check the suggested fitting width, and adjust dimensions before **Add here**. Use **Uppers** for an upper-area target. Tall cabinets, labeled undercounter appliances and reserved empty spaces are available. **More layouts** retains the double-vanity proposal. Cancel/Escape leaves the accepted design unchanged.
6. Select the whole cabinet to edit its size, position and drawers/doors. A second click can select a component. Fitting, construction, hardware and kick-plate details are expandable. **Delete cabinet** leaves its space and neighboring positions intact.
7. Review **Materials** for the named scope's purchasing estimate; **Workshop** for cabinet sizes, cuts and assembly references; **Progress** for unresolved checks and recorded work. The compact bottom **Show checks** control opens actionable issues.

Measurements accept whole inches (`24`), fractions (`3/4`), mixed fractions (`24 1/2`), decimal inches and explicit `in`, `ft`, or `mm`. The application preserves exact rational inches, including manufacturer millimeter conversions. Display rounding and reopening do not round saved inputs. Automatic drawer/front inputs are distinguished from missing source information.

## Finding your way around

The four destinations match four tasks; one person can use all of them without accounts or roles:

- **Design:** arrange a measured run visually in elevation. The compact room/run chooser, optional Navigator and contextual Inspector keep space for the drawing. In a narrow window the Inspector is an explicitly closable floating pane. **Space** opens room/run measurements or adds an area.
- **Materials:** review the selected target's purchases, materials/prices and incomplete requirements. Project/room/run/cabinet targets are chosen directly here. **Purchase scope and cost allocation** contains the secondary share-of-house comparison; it is not a second order. Hardwood currently retains measured stock estimates; board-foot-only purchasing is a separate pending refinement.
- **Workshop:** start with cabinet count and the available named size/status schedule, then switch between **Cutting** and **Assembly**. Cutting retains grouped blanks, maps and unreleased parts. Assembly exposes current steps, parts and recorded part-group status with explicit cabinet/part inspection. Compact illustrated construction cards are a separate pending refinement.
- **Progress:** view current design checks, estimate completeness and recorded Planned/Cut/Assembled part groups separately. Project-specific stock confirmations, orders/receipts and expanded partial-production/handoff tracking are not yet recorded; catalog offerings or exported documents do not imply purchased or completed work.

Selecting an object changes its editing context without choosing a new report target. A missing report target stays visibly missing until you choose a replacement. **Inspect cabinet/part** opens the front/side/section/detail drawing; **Back to task** restores the originating task and drawing camera. The Inspector identifies a selected component's parent cabinet. Closed cabinet fit does not by itself verify door/handle operating or installation clearance; follow unresolved construction/site checks.

The inspection toolbar exposes **Front**, **Back**, **Left**, **Right**, **Top**, **Bottom** and **Section**. Parts retain the same physical identities as cutting and exports. Open **Edit drawer and door arrangement** for sections/fronts; construction, hardware, finished surfaces, kick plates and alignment remain in their relevant disclosures. Derived cut sizes are not independently editable.

Toggle **Dimensions**, scroll to zoom, middle-drag to pan, and use **Fit view** to reset the camera. Drag cabinets along their run with snapping; Shift bypasses snapping. Numeric positions remain available. **Duplicate** creates new physical identities. Reorder/fitting controls are under fitting and advanced arrangement, with previews where required.

**Save**, **Undo** and **Redo** stay prominent. **File** contains New/Open, Save As, Import JSON, source JSON and PDF/CSV export. **Settings > Project settings** opens materials, hardware and construction defaults; the Inspector can be closed after editing.

## Runs, uppers and islands

A run contains independently positioned cabinets. Fixed widths stay fixed during fitting. Clear **Keep width fixed when fitting** and enter minimum/maximum widths for cabinets that may resize. **Preview fit to run** proposes widths and positions after fillers, applied panels and fitting clearance. Apply or cancel the concrete proposal.

Upper height uses ceiling minus desired finished counter height, upper gap and ceiling allowance. For a 108-inch ceiling, a 36-inch reference and 18-inch gap, the envelope is 54 inches before allowance. **Automatically follow ceiling / installation references** persists that intent: ceiling or run-reference changes update every upper column. **Fill upper height from ceiling** reenables automatic sizing. **Split uppers into two stacked boxes** creates one column with two distinct identities and stack order. A 54-inch upper becomes 27 + 27; an original shelf at 32 inches becomes a shelf 5 inches above the top box's bottom. A shelf at the split is replaced by the boxes' boundary panels. Later automatic resizing preserves each box's height share, translates cumulative mounts and scales local shelf positions. Use **Switch run to manual upper heights** before typing independent heights. Check shelves, mounting and construction readiness for both boxes.

An island can have a finished back or opposing storage. **Add opposing storage row** duplicates face 1 with new identities on face 2. Assign cabinets to either face, set the row gap, and inspect face-specific elevations. Left, right and back surface controls select finished carcass or applied plain/decorative panels. Applied material participates in parts, fit and purchases.

Countertop thickness is an external height reference. The app does not design countertop outlines, overhangs, fabrication templates or purchases.

## Fronts, shelves and sinks

Sections are ordinary side-by-side rectangular compartments. Section width means its clear frame opening; automatic sections share remaining clear width after frame members and explicit openings. Fronts are ordered top to bottom. Front height controls the visible assembled front. Empty heights share remaining space; openings, rails and drawer boxes follow construction and hardware rules.

Add/remove ordinary drawers, single/paired doors, false fronts and apron presentations in the section editor. Drawer depth/height overrides affect the wooden box separately from its front. Select cabinet hardware or a supported front override. Fixed shelves generate joint details; adjustable shelves generate pin locations. Edit shelf elevation/depth and inspect sections for clashes.

For sinks enter manufacturer model/source, outside dimensions, the separate minimum-cabinet requirement, bowl width, front-to-back dimension, bowl drop, centers, clearance and installation verification. Missing bowl/minimum data prevents a proposal from pretending that outside width establishes fit. Multiple basins and plumbing reservation zones are supported. Basin details expose support material, member width, actual thickness, elevation and manufacturer installation notes. Apron basins additionally expose opening width/height and whether the supplied instructions omit the front stretcher. Check the supplied verification controls only after consulting the actual manufacturer/site instructions. Plumbing reservations remain editable in those details. Visual fit is not a structural load rating.

The double-vanity preset creates sink base, center drawers, sink base. A shared carcass can use multiple sections and sinks through source JSON. Rectangular drawers remain subject to basin, plumbing, frame, partition and shelf interference checks. U-shaped/cutout drawers are outside the model.

## Materials, hardware, cutting and cost

Open **Settings > Project settings** or **Materials > Edit materials & prices** for material actual thickness, purchase thickness/allowance, stock dimensions, available quantities, existing/offcut state, prices and hardware package sizes. An unchecked **Price entered** is unknown; entered zero is explicit zero. Prices are manually entered estimates. Hardware identity, revision, rules, source and accessories are embedded in the project. The hardware catalog exposes editable shelf-support products and their bore diameter/depth and front/rear offsets. Select a verified support product at project or cabinet scope. Cabinet construction details also expose site-specified mounting-fastener quantity. Shared and overridden construction settings expose carcass insets; cabinet scribe extensions are separate layout allowances.

Project hardware defaults are explicit saved inputs for slides, hinges, handles/knobs and shelf supports. New cabinets inherit those defaults, so changing a project default updates their assignments and derived dimensions. Cabinet and front overrides retain their chosen product IDs. For handles and shelf supports, **Use inherited default** is distinct from **No hardware**: the latter explicitly suppresses that hardware even when a project default exists.

**File > Source JSON** exposes complete source inputs, including construction overrides, hardware rules/accessories, sink supports and stock catalogs. It validates and previews changes. Custom profiles remain within the documented supported rule model.

**Cutting Plan** shows feasible sheet/board allocations, part labels, orientation, owned stock, raw-blank yield, leftovers and numbered map-label legends. It respects material/thickness identity, grain, rotation, kerf, trims, availability and manageable-panel limits. The chosen feasible plan is not a claim of global optimality. Review every exclusion and constraint.

**Purchases** separates requirements, rounded whole-stock/package purchases, owned quantities, leftovers, consumed value, known purchase totals and missing prices. Compatible needs round together at project scope. Cabinet/run/room allocations share those purchases; do not round each allocation independently and sum it as another shopping list. Hardwood finished volume differs from purchase basis; one board foot is 144 cubic inches and purchase allowances remain separate.

## Saving, importing, progress and exporting

**Save** or Ctrl+S writes an editable `.cabinet.json` project. **Save As** saves a separate path. Open, New and close prompt for unsaved edits. Deliberate saves retain a previous-save backup. Recovery snapshots operate separately about every 30 seconds while the interface is rendering. Opening a saved project offers recovery for review instead of silently replacing the deliberate save.

**Import JSON** accepts standalone cabinets or generated updates to the same project. Select a destination room/run, paste or read JSON, then validate and preview. Cabinet identities renew and conflicting embedded settings resolve through the common import operation. Use **Open** for a different whole-house project. Cancel preserves the original.

Record cut and assembled quantities explicitly in **Workshop → Assembly**. Assembled quantities are included in cut; status labels are separate from Record work and correction actions. Ready dimensions are required before recording cut/assembled work. Edits to started parts preview old/new dimensions, material, changed machining or removal. The project retains prior physical details. Undo/redo changes the design while retaining physical history; it does not undo a real cut.

The contextual target selector in Materials, Workshop or Progress chooses project, room, run, cabinet or built-in export scope; it names the complete target and is not recaptured by inspecting another object. Scoped exports retain the original revision's physical part identities and geometry. Each cabinet export includes only that cabinet's independent kick plate, plus applicable shared panels; neighboring kick plates remain separate. A scoped export is an independently rounded job and can need different whole-sheet/package purchases; the Purchases scope rows instead allocate the complete project's shared purchases.

**File > Export PDF + CSV** writes printable plans and cut, hardware, purchase and cost tables to a chosen directory. Labels preserve revision and part identities. Native saving remains separate from reports. Review provisional/excluded items and incomplete estimates before cutting or buying.

## Supported boundaries

The first release models independent straight runs, single/opposing-row islands, face-frame construction inputs, rectangular self-built wooden drawers, ordinary doors/fronts and supported profiles. It does not include corner construction, arbitrary geometry/joinery, plumbing-shaped drawers, CNC output, countertop design, structural certification, cloud accounts or automatic pricing. Custom inputs can remain provisional when verified construction, hardware or site information is missing.


### Layout refinements

Use Design to select a measured run and an available gap. Add appliance opening reserves space for a range, dishwasher, ice machine, refrigerator or other appliance. Preset dimensions are placeholders: enter the selected model's actual clear opening and supplied clearance evidence. Select a refrigerator to preview an upper above it or add real enclosure panels. Advanced reservations describe service and door-swing space.

Delete cabinet is beside its name. Deleting leaves a gap and preserves every neighbor's position and independent kick plate. Close gap and Fit run are explicit previewed actions. Snap is visible in Design; hold Shift while dragging to bypass it. Align left/center/right uses a selected reference cabinet or opening.

Click a drawer front, or its drawer button in the cabinet panel, to inspect front, opening, box and usable dimensions, slide rules and associated parts. Lock visible front height or clear opening height; Equalize clears drawer-height locks in that section.

Materials, Workshop and Progress share an explicit named report target. Choose a different target directly; unrelated inspection preserves it. Standalone shopping plan calculates whole stock and packages for that scope. Share of combined project purchases displays allocation only; it is not a list of whole sheets to buy. Expand a purchase to inspect contributing parts and cutting maps. Exports default to concise front/section build sheets; detailed part/machining pages are optional.

### Everyday editing and smaller screens

Length edits commit on Enter or when leaving an edited field. A rejected measurement restores the accepted value and shows the attempted value and reason beside the field. The saved project and cutting calculations retain accepted values. Undo, Redo and changing selection clear obsolete field drafts. Save processes the field commit before saving; rejected text is not saved as geometry.

Use Navigator and Inspector in Design to open or collapse panels. Navigator starts collapsed below 1200 pixels, where the Inspector is a closable floating pane. Other destinations hide design navigation and initially close the Inspector; explicit inspection/settings can open it. Selection is retained. Add appliances through the shared Add dialog for the chosen empty area. Existing room obstacles are retained separately and do not establish refrigerator-upper links.

The selected floor cabinet's Kick plate section is in Details. It shows an existing inherited base even before customization. Customize saves independent settings; neighboring bases keep their physical dimensions and identities. Saved snapshots are distinguished from live run defaults. Reset to current run defaults updates only that cabinet's base. Built-in base height is controlled from its group while each bottom module keeps its own assembly.

Inches/Millimeters changes presentation only, without changing project revision or exact construction dimensions. Inch display keeps ordinary fractions through 1/64; other values use three decimals. Metric display uses two decimals. The approximation mark (≈) identifies a display rounding; hover over an input or open the drawer's technical details for exact values. Merely focusing an input does not replace an exact value with its rounded display. Printed drawing approximations use ~; exact cut and machining dimensions remain in the CSV output. Never substitute a rounded drawing label for a fabrication dimension or a manufacturer rule.

Shopping leads with physical sheets, boards, or hardware packages to buy. Expand usage/details for existing stock, consumption, leftovers and purchase contributors. Buy for this scope recalculates whole purchases for the named scope; Share of house purchases is an allocation of the combined project plan. An unavailable or incomplete estimate identifies missing prices or excluded parts. A zero known subtotal does not mean a zero-cost build.

Review lists use Fix, Verify and Note, ordered by urgency and named object. Repeated messages are consolidated; technical details retain the affected identities. Missing manufacturer or mounting evidence remains provisional.


### Add something in a selected empty area

In Design, click an empty area in the drawing (or use Choose empty space and Add). The shared Add dialog opens. Choose a cabinet, appliance, or Reserved empty space; enter width and position from the start of the run. The fit message describes that selected area only. Add here adds the item without moving its neighbors. If it does not fit, adjust the fields or select another area; the app will not put it somewhere else. Cancel leaves the design unchanged.

Reserved empty space is intentional clearance, not wood or an appliance purchase. After adding, select it to edit or remove the reservation. Real appliance starting sizes are planning defaults; supply the selected model's required opening and evidence afterward. Upper-area selection offers upper cabinets or reservations; floor appliances belong in floor-level empty areas. Advanced arrangement retains explicit cabinet-fill suggestions and closing space; it does not run automatically.


## Taking a plan to the shop

Open **Materials**. The top summary tells you remaining physical sheets and bulk board feet to buy, with optional measured boards separate. Material cards reconcile gross requirements against checked existing supply, receipts and pending orders. The active scope and revision apply to all these quantities. An incomplete estimate covers supported mapped or scheduled work; review missing prices and unreleased parts before ordering for the whole job. Package quantities already include spare pieces.

In **Workshop → Cutting**, start with **Blanks by size**. Work through one material and thickness, then one rip width at a time. Raw sizes are before machining; a separate finished size appears when needed. **Sheet & board maps** shows stock sizes in groups with numbered blanks and label legends. **Not released** explains quantities that cannot yet be cut. Unused area includes usable remnants, trim and kerf; it is not all scrap.

Export the scope to get a PDF in Design, Buy, Cut and Build order: named schedule/elevations, supply and remaining purchases, grouped blanks/maps and cabinet construction chunks. **purchases.csv** and **cut-list-grouped.csv** accompany the technical references; the latter retains exact dimensions and stable identities. The packing engine compares twelve feasible strategies and keeps the better plan under its configured objective. It is a practical heuristic, not a guarantee of the best possible nesting.

The report includes early cabinet names and front elevations with room/run/face context and cabinet dimensions, so you can identify the design before using the grouped parts. Executable cutting sequences have been removed from the app and report export.


## Fitting cabinets into remaining space

Select an empty area to choose exactly where an item belongs, or use **Add** when only one area is available. The same dialog offers cabinets, appliances and reserved space with dimensions and a preview before committing. A 30-inch opening suggests a 30-inch cabinet rather than placing a larger preset elsewhere. The fitting suggestion accounts for panels and scribes. Edit width/position or use the suggested maximum, then **Add here**. Cancel/Escape leaves the design untouched. With multiple areas and no selected target, the app asks you to choose an area. An unavailable upper/lower band does not select an unrelated gap. Upper presets retain mounting height, shelves and ceiling envelope when narrowed.

In Elevation, the first click inside a different cabinet or upper selects the whole cabinet and opens Details. Click a front, sink or part within the active cabinet to inspect that component. Both clicks keep Elevation and your zoom/pan. Inspect cabinet/part opens all side and part views; Back to task returns to the originating view and restores its camera/panels.

For below-counter equipment, choose **Undercounter refrigerator** or **Undercounter appliance (custom label)** from Add here. Edit the label and clear width, height and depth before adding; a label such as Beverage fridge, Ice maker or Wine cooler can describe the actual equipment. These are real appliance openings, with unverified planning dimensions until model/clearance evidence is supplied; plain Reserved empty space remains a separate choice. Full-height refrigerator upper-link actions do not apply to these generic undercounter openings.

## Confirming supply and recording the build

In **Materials**, choose the buying scope deliberately. The heading identifies the whole project, room, run or cabinet. The main purchase total and sheet/board-foot totals are the remaining order estimate, with whole selling packages included. Material cards retain the gross requirement, confirmed availability, pending orders and physical shortage separately. `Record / correct supply` stores cumulative checked existing supply, ordered total and received total, with a reference/date. Receipts are part of orders; do not also add them to existing supply. Catalog stock is a planning option until checked for this job. Independently bought scopes keep separate confirmations.

New projects buy hardwood by board feet. Enter rough thickness, milling allowance and price per board foot in Materials & prices. Board shapes are optional. Workshop still lists every ready hardwood blank by material, thickness, rip width, length and grain. Bulk volume confirms estimated buying coverage; it cannot prove individual boards are wide/long enough. Existing projects keep their measured-board mode until you change it.

**Workshop** starts with named cabinet sizes and actual recorded state. In Assembly, choose a cabinet and use its construction chunks, measurements and drawings. Record cut and assembled quantities explicitly; assembled pieces are included in cut. A quantity of one never completes a two-piece part group. Broad actions show their affected cabinet/run. Corrections are explicit. Changed started parts retain their original dimensions; review them before superseding their old basis for replacements.

**Progress** shows independent design, material and production summaries. Recording a workshop basis snapshots current instructions and unresolved checks; it does not certify missing site information. A later design/hardware/clearance change is highlighted while original orders, receipts and physical work remain recorded. Receipts and progress alone do not stale geometry. Design Undo does not undo real cuts or deliveries.

In Design, expand **Run width** to see body widths, applied panels, installed scribe reservations, fillers, the total right fitting reserve and remaining space. Shared reservations count once. For example: 120 in minus 1/2 in total right reserve minus two 3/4 in ends leaves 118 in for bodies. In a cabinet inspector, **Operating clearance** records a supported end/front reserve, opening/pull requirements and applicable manufacturer/site evidence. Fitting when closed does not prove doors or drawers open; old/missing evidence stays unverified. Raw extra scribe/milling stock is distinct from installed width.

The normal packet reads **Design → Buy → Cut → Build**. Its short cabinet and physical-part labels stay consistent across a whole-project or scoped export. `aliases.csv` resolves labels to native identities. `purchases.csv` and `procurement-summary.csv` contain the same current requirement/confirmation/remaining-purchase reconciliation. `purchase-plan-reference.csv`, stock-allocation and cost-allocation data are secondary planning references, not additional orders. Exact technical dimensions remain in CSV; marked approximations never change stored geometry. The exhaustive technical appendix is optional. Exporting never records supply, production or a handoff.

Compatible stock requirements share one supply confirmation, while supplier offers retain their own prices, package sizes and finite availability. Owned stock/offcuts are never treated as new buying offers. Remaining orders list each selected offer; an unmet quantity stays explicit and the full estimate remains incomplete. `purchase-offers.csv` provides the matching per-offer breakdown. Scoped packets retain full-site width and clearance context while buying/building only the named target. Deleting a referenced neighbor preserves the surviving cabinet and asks for renewed site verification.

Whole-project Workshop Assembly also retains named original work from removed parts, even without a recorded handoff. Review its original dimensions and use explicit quantity corrections; removed parts cannot be silently recorded as current replacement work.
