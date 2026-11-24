# Workshop completion verification

Developer verification for TICKET-009 through TICKET-012, 2026-11-23. This used developer fixtures, real egui/native interactions and rendered documents. No physical cabinet build or independent beginner/shop-floor user study was performed.

## Automated checks

The complete all-features suite passes 176 tests. Strict all-target Clippy, formatting, all-features GUI build and no-default-features compilation pass. Project-operation tests cover independent board-foot arithmetic; quantity/package/finite-offer reconciliation; partial receipts and production; original work/history; undo; handoff changes; native-format migration and round trips; import defaults; scoped identities/evidence; reserve geometry and fitting. Independent Standards and Spec reviews cleared their findings and focused follow-ups through implementation commit 8c5a5fc.

Worked examples include ten 1.5 × 30 inch blanks from 1-inch rough stock: 3.125 BF, 3.75 BF with 20% allowance, USD 30 at USD 8/BF. Six required sheets with two available and three pending leave one to order and four not yet available; receiving one changes available/pending to three/two while preserving the one-sheet additional order. A 120-inch run minus a half-inch total RIGHT fitting reserve and two 3/4-inch ends leaves 118 inches for bodies.

## Native interactions

Actual PNG dimensions were checked: 1600×1000 and 1000×700. Design, Materials, Workshop Cutting/Assembly and Progress were exercised, including cabinet/component inspection and return. Real input entered existing supply, an order and a partial receipt, recorded physical cutting, established a handoff, resized a started cabinet, reviewed/applied its impact and observed changed instructions while old work remained recorded. Headless testing used isolated X11 displays and temporary state; host Wayland was unset for reliable virtual-display startup. A scroll-harness timeout was corrected to use actual clipped viewports; the completed receipt-to-Workshop route was then captured successfully.

Native evidence is under /tmp/cabinet-persona-qa: overview-1000, overview-1600, facts-1000 and work-1000. Tests additionally verify removed-work correction without a handoff and that opening a valid material catalog leaves the entire design/revision unchanged.

## Paper acceptance

The ordinary sample packet is output/pdf/completion-sample/workshop-revision-4.pdf; its named cabinet subset is under output/pdf/completion-scoped. The representative packet has 29 pages: three Cut-schedule pages, complete maps with same/paired keys, two shared method pages and three Build pages for each of the three cabinets. Every physical label remains traceable; exact technical CSVs accompany the packet. Exhaustive technical output was disabled.

The developer located B01 Kitchen drawers and its 30 × 34 1/2 × 24 inch dimensions, found its independent kick-plate parts, and read its carcass and individual drawer requirements without opening a CSV. B01-P01/P02 specify a bottom-edge rabbet 3/4 inch high and 1/2 inch deep in 3/4-inch sides; the rear groove starts 3/4 inch from the rear datum, is 1/4 inch wide/deep, and runs 30 1/2 inches. Actual wood-removal sections accompany those values.

The 27-inch clear drawer opening is 685.8 mm; the selected 42 mm inside-width deduction yields 643.8 mm. The sheet carries individual opening/front/box sizes, 533 mm drawer length, 13 mm bottom-groove datum and the selected notch/hook/slide measurements. Drawer-only sheets omit hinge instructions; the upper retains unresolved mounting/installation checks. Jig/template operations are explained as recipes rather than misleading zero-depth drilling dimensions. Approximate displays are marked; source dimensions stay exact.

Rendered checks covered Design/elevation and width reconciliation, Buy quantities and confirmation context, grouped grain-aware cuts, dense maps and paired keys, shared methods, ordinary cabinet continuations, joint/drawer sections and provisional upper details. Long-name regressions check actual title bounds and preserve revision/snapshot metadata even with a 500-character project name. The final full-suite run also caught a clipped standalone purchasing-basis label. Both scoped export APIs now prioritize that label, and the Buy body carries the complete scope kind/name/ID with width-aware wrapping. Long-scope regressions check both identity retention and independent Helvetica wide-character bounds. The full 176-test suite and build/lint checks were rerun successfully after this correction. Latest regenerated full/scoped packets remain 29/18 pages; Design, Buy, Cut and ordinary cabinet continuation PNGs were inspected again. No executable cut sequence, interactive Plan or exploded view was reinstated.

## Review corrections

Independent reviews caught and cleared loss of supplier offers when compatible stock was pooled; deletion of a referenced neighbor; spurious evidence changes in cabinet scopes; implicit purchasing-default import conflicts; and loss of revision text with long project names. Supplier offers now stay separate from supply confirmations, owned/offcut stock is not a new offer, insufficient finite supply remains explicit, and scope views retain original site context.
