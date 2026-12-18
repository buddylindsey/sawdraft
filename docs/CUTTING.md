# Cutting, purchasing and workshop export

The headless API is the same one used by the desktop: calculate a Design, call cutting::optimize, estimate::estimate, then export::export_all. Every report carries the project ID and revision. Saving the editable native JSON is separate from exporting reports.

## Cutting

This is a bounded deterministic guillotine heuristic, described as a chosen feasible plan, not a global optimum. It compares twelve passes: longest-dimension, area and width orderings; first-fit or best-fit placement across legal orientations; and rip-first or crosscut-first extraction. Width-order passes also explore larger stock. The original pass remains candidate zero and wins ties. No alternative may worsen the original excluded quantity for any individual part.

Coverage takes priority, then the optional low-cost preference ranks known whole-package stock purchase cash ahead of unknown cash and lower known cash ahead of higher. Other comparisons use physical new-purchased area (including package contents), selected area, piece count and cut count, in that order. Without low-cost preference, physical purchased area is the first purchasing objective. Area across materials is a deterministic proxy, not a monetary equivalence. The cash objective covers stock purchases; it does not claim to minimize the separately estimated milling reserve or total job cost. Alternative passes score marginal package cash while opening stock. Prices missing from all candidates stay unknown, never free.

Each pass reuses compatible open free rectangles, then considers unopened stock, giving existing inventory/offcuts priority when opening new pieces. The stock/offcut compatibility and availability rules below apply identically to every pass. This remains a small portfolio, not exhaustive nesting or a guarantee that the best possible stock selection was explored.

Each cut includes the complete source rectangle, its ordinal, axis, kerf-start coordinate, line endpoints and instruction. Coordinates use inches from the stock's lower-left reference; width is X, length is Y. Rip lines run along Y and crosscuts along X. Kerf occupies the positive side of its coordinate. A kerf may extend beyond an outer edge when removing a very narrow last sliver; no positive remainder is then retained. Trim is removed from all four edges; use zero or trim at least as large as the kerf. Leading trim kerf lies inside the discarded trim.

Raw stock is broken down with straight crosscuts/rips to the configured manageable panel bounds before final blank extraction. The original raw stock and breakdown remainders may exceed those handling dimensions; final blank extraction panels and all produced blanks respect the bounds. Breakdown cuts themselves necessarily begin with the larger purchased sheet. Use the emitted source-panel dimensions to plan stock handling.

An isolated strip is ripped to raw width, then crosscut to raw length. The two remainders are retained separately; subsequent cuts never cross another part. There are no concealed non-guillotine nesting operations. Material IDs and actual sheet thickness must match. Optional measured-board allocation also checks width, length and rough thickness; an area or board-foot total alone cannot establish exact board feasibility. Bulk hardwood instead retains every ready blank in a schedule without inventing board geometry. No resawing, lamination, finger-jointing or combining narrow boards to synthesize a wide blank is assumed.

Grain-sensitive parts run along stock length. A 90-degree rotation is permitted only when the part allows rotation and its grain is Any. Each Offcut stock record denotes one physical object, regardless of any larger available count. A zero count is unavailable; absent offcut count means one. Other stock's absent count means an unlimited catalog offering; a supplied count caps allocation. Generated leftovers are planned remainders and do not become saved physical inventory simply by calculating or exporting.

Provisional parts, unsupported construction, bad dimensions, incompatible thickness, unavailable stock and oversize blanks are explicitly excluded with quantities and reasons. A partial stock plan is never a complete project cut list. parts-ready.csv includes fully released ready part groups (mapped or bulk schedule-only); cut-layouts.csv enumerates actual allocated instances, including any ready portion of a partially excluded quantity.

## Purchasing and money

Stock purchase counts come from the feasible stock plan. Whole-stock and hardware-package rounding happens once for the whole project. Cabinet, run and room costs allocate those shared purchases by each scope's share of the stock's raw part area, or hardware usage. Integer rounding residue goes to the last scope, preserving totals. Sub-scope rows are allocations, not separate shopping lists; do not purchase or round them again.

HardwareUse.quantity counts the configured product's logical unit. A slide product sold as a pair needs one pair per drawer, not two individual runners. A set likewise counts one configured set. package_quantity is the number of those logical units in one priced purchase. For example six pins in four-pin packages require two packages; three drawer-slide pairs require three pairs. Engine-resolved accessories are separate HardwareUse entries; the estimator does not expand them again.

Prices use integer currency cents. Each/pair/set/package stock uses whole package purchases. Board-foot and linear-foot stock uses the selected physical boards and their measured rough volume or length. PurchaseLine.billed_quantity is the quantity charged in its named pricing unit; purchase_quantity is the integer package count (or selected physical board count for volume/length pricing). Required parts/material consumption, physical selected stock, package surplus, reusable remnants and cash purchases are separate concepts.

Existing stock has zero cash purchase cost. Its consumed-material cost uses its catalog replacement valuation, when supplied. An absent valuation remains unknown even when cash spend is zero. Missing new prices give unknown totals; an explicit zero price is known. known_purchase_cents is a subtotal of known ready purchases, never a substitute for purchase_total_cents. Any provisional/excluded part, unresolved hardware or blocking design issue makes the whole-job purchase total unknown, even if every selected ready item has a price.

Hardwood finished board feet uses finished width x finished length x actual finished thickness / 144. Rough required board feet uses raw blank area and max(rough thickness, actual thickness). Selected stock board feet uses the actual chosen boards. The adjustable percentage creates a rough purchasing target. If selected boards, their cutting waste, and already purchased package spare boards cover that target, nothing is added. Otherwise a separately labeled estimated board-foot reserve covers only the difference; this is not a claimed exact set of additional boards. Its price is estimated from the lowest known compatible catalog price per rough board foot. Sheet cutting waste is never multiplied into purchases a second time. MaterialConsumption.selected_stock_board_feet measures allocated boards; estimated_purchase_board_feet measures the total rough supply target including existing boards, purchased package surplus and estimated reserve. It is not exclusively new-purchase volume. The workshop summary splits these quantities explicitly.

## Shop handoff

The GUI and PDF consume the shared, nonpersisted workshop summary. Start with total physical sheets to buy and bulk hardwood board feet; optional measured-board counts remain separate, then sheet-goods/lumber/hardware sections by material, actual stock thickness and stock dimensions. Existing inventory and estimated additional milling reserve are separate. Package contents are included in purchase totals even when some pieces have no cutting map yet. Missing prices or unreleased blanks keep the full-job estimate incomplete.

Cutting plans have separate Cut sizes, Sheet & board maps, and Not released tabs. The material selector filters content without changing full-scope allocation totals. Totals scroll with the content so small windows can show a whole stock drawing. The blank schedule groups actual blank material/thickness, then raw rip width and length. Mapped and ready bulk schedule-only quantities are shown separately; partial or provisional demand remains in Not released. Differing grain/rotation or finished-size requirements stay separate even when raw sizes match. Stock maps are grouped by material, stock thickness and stock dimensions; each physical plan's steps remain in order. Unused area includes reusable remnants as well as trim/kerf and is not all scrap.

The PDF opens with the buying summary, named cabinet front-view overview and named run elevations. The grouped raw blank schedule follows, then stock batch dividers, maps and their part-label/remnant legends. Cabinet inspection/assembly references follow. Executable sequence pages and the sequence CSV are no longer part of the handoff. Readable dimensions marked ~ are approximations; exact fabrication values remain in the grouped and existing technical CSVs.

### Fabrication measurement display

Native Plans and Cut List use the same fabrication formatter for raw blanks, finished sizes, diagrams, and ordinary machining dimensions. Inch mode keeps exact common fractions through 1/64; values that do not make a clear inch fraction use an exact terminating metric value when possible, otherwise an explicitly approximate metric value. Millimeter mode uses exact metric values where they terminate and marks non-terminating conversions with ~. Manufacturer-critical hardware dimensions remain in millimeters in either display mode. Exported shop packets have no display-unit setting and retain the inch-first policy; metric values remain explicit when inch fractions are not practical. Display choices do not change source geometry, optimizer inputs, or rational CSV values.

## Export tables

All CSVs use UTF-8 with RFC-style quoting (commas, quotes, newlines), CRLF row endings, and project_id/revision columns. Inch lengths retain the exact readable measurement string, prices are currency cents, and unknown prices are the literal unknown.

- shop-summary.csv: purchase totals plus material/stock breakdown, physical new/owned pieces, new/owned hardwood board feet, and separate estimated reserve. Hardware units remain explicitly named.
- cut-list-grouped.csv: exact raw/finished dimensions ordered by material/thickness/rip width; allocated and unreleased quantities are separate rows with stable part labels, cabinets and map references.
- parts-all.csv: every raw/finished part group, source scope, status and assembly step.
- parts-ready.csv: fully allocated ready part groups only.
- labels.csv: one label per physical design part instance, with readiness.
- purchases.csv: globally rounded material/hardware purchases, existing stock, billed quantity, valuation and cash costs.
- materials.csv: ready/provisional area and finished/rough/selected/estimated hardwood volumes.
- hardware.csv: resolved product uses and readiness, with purpose/cabinet.
- costs.csv: project total and allocated room/run/cabinet purchase costs.
- cut-layouts.csv: each stock allocation, part instance, rectangle and rotation.
- leftovers.csv: planned reusable stock rectangles, not current physical inventory.
- exclusions.csv: unallocated part quantities and reasons.
- issues.csv: design, cutting and cost report issues.

The normal landscape PDF follows Design, Buy, Cut and Build: a named cabinet schedule, run elevations/width reconciliation, project-supply reconciliation, grouped raw blanks, maps with their keys, and compact cabinet-specific construction chunks with actual joint/drawer details. Short aliases resolve each physical instance in aliases.csv. Exhaustive side/individual-part/check pages are optional. All dimensions derive from the same model as the GUI. Drawings are explanations, not full-size templates; unsupported work remains provisional. Purchase/receipt/build facts are snapshots and exporting never records them.

Run `cargo test --lib export::tests::workshop` for physical guillotine replay, kerf/trim/grain/rotation checks, stock/offcut limits, thickness and lumber width, package/stock reconciliation, missing versus zero prices, hardwood volume distinctions, CSV quoting, revision identity and provisional export regression coverage.

Each complete packet is published in a unique revision subfolder and export returns its final paths. SawDraft preserves older packets and unrelated files in the chosen destination. The internal cutting plan retains full cuts for feasibility/replay validation. See [report ownership and publication](REPORTS.md) for the publication and recovery contract.

## Bulk purchasing and project supply (v3)

New projects buy hardwood by rough board feet. The gross target is sum(raw width × raw length × max(actual, rough thickness) × quantity / 144), with the selected allowance applied once. Ten 1.5 × 30 inch blanks from 1-inch rough stock require 3.125 BF raw, or 3.75 BF including 20%; at USD 8/BF the estimate is USD 30 before confirmed project supply. Minimum usable blank width/length remains visible; volume is not proof of board shape. Legacy projects migrate to explicit measured-board mode.

`CutPlan.schedule_only` and grouped scheduled rows retain ready bulk demand without exact boards. Only actual physical placements enter maps. Differing raw/finished sizes, machining, grain and rotation remain distinct. There is no executable cutting sequence.

The primary `purchases.csv` / `procurement-summary.csv` use Required, Available, Pending, physical shortage, Still to order and surplus from one project-specific reconciliation. Available is checked existing supply plus received orders; pending is ordered minus received. Confirmations replace planned owned credit rather than adding it again. Whole package rounding happens after the remaining logical shortage, with physical coverage/spares visible. A two-pair slide package is not two independently priced slide pairs. `purchase-plan-reference.csv` and `stock-allocation-reference.csv` retain secondary allocation evidence, not additional orders. Unknown price stays unknown; entered zero is known.

## Crown planning requirements

`crown-requirements.csv` and the normal Buy/Build checks name provisional crown styles, installed height/projection and estimated front/return coverage. Crown is excluded from ready rectangular cut parts, sheet/board allocations and priced purchase totals until a stock/construction specification exists. Ordinary cabinet parts use the actual reduced case height beneath the crown. No compound miter, router profile or molding-stock optimization is generated by the style selector.
