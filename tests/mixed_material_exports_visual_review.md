# Issue 58 export acceptance and visual review

Run the four cases in `mixed_material_exports.rs`. They inspect the exporter's
uncompressed PDF text commands without external tools, exercise public exports
from Session/ReportSource, and print their retained `/tmp/issue58-*` packet
directories. Poppler is used separately for rendered-page QA below; it is not
a dependency of the automated tests. No Design is edited to manufacture
expected output. The panel calculations are independent: a 40 x 80 blank fits
inside 47 1/2 x 95 1/2 usable stock, with ample 1/8 kerf clearance; two such
blanks cannot fit one sheet. Three incompatible material/thickness groups each
require one sheet. $50 + $80 + $0 = $130; an unknown third price keeps three
sheets and $130 known, with incomplete cost.

## Baseline inspection (test-writing phase, 2026-12-24)

Rendered with Poppler at 1200 pixels on the long edge and inspected these PNGs
in `/tmp/issue58-visual`:

- `complete-1-1.png`: three shopping groups, explicit $0, exact actual 23/32,
  and wrapped long catalog name are readable without overlap.
- `complete-5-5.png`: full material names and thicknesses fit; short drawing
  names wrongly collapse birch and walnut into `3/4 plywood (1)/(2)`.
- `map-2.png`, `long-map.png`: distinct material maps retain 40 x 80 dimensions,
  actual stock thickness and X00-P02/P03 aliases. Long heading is bounded.
- `held-case.png`: U01-CL/CR/CB/CT/CBACK remain readable and marked DO NOT CUT,
  but known walnut loses its identity and the back says Missing material.
- `held-back.png`: the held cabinet's frame page remains legible and marked HOLD.
- `held-machining.png`: unknown case/back stock is incorrectly printed as
  `Unknown material; T 0` and needs explicit held/provisional marking near the
  machining rows.

These are baseline observations, not approval of the future implementation.
The four new tests intentionally remain red. Existing report_sources (5),
packet_contract (6), material_specific_requirements (4), and
plywood_buying_diagnostics (6) tests passed.

## Implementation acceptance inspection still required

Re-run the tests with `--nocapture`, render the emitted PDFs using
`pdftoppm -png -scale-to 1600`, and inspect the updated shopping cover, Materials
used legend, all three cut maps, known-case and unknown-case build pages,
machining reference, and Not released appendix. Check compact descriptive
nominal labels, separate exact actual dimensions, explicit held state, full long
names retained in legends/continuations, readable aliases, and no clipping or
row/footer overlap. Inspect both complete and unknown-price covers: the latter
must retain $130 known while the three-sheet quantity remains complete. Held
covers and detailed TOTAL TO BUY summaries must qualify omitted requirements;
the independent Controlled wall scope remains complete. Do not use text
extraction alone to certify layout. Preserve rendered evidence outside
`.factory-out` before retries. Run `make verify` after implementation; these
intentional failing tests prevent a green full test suite at this stage.
