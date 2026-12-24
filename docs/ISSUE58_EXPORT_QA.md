# Issue 58 export verification

Verified on 2026-12-24 using the locked Session -> ReportSource export fixtures.
The three independent 40 x 80 blanks retain three physical sheets and $130;
an unknown third price retains that known subtotal and complete sheet quantities.
Held requirements retain distinct Case 3/4 and Back 1/4 provenance without
relabeling the known 23/32 walnut case stock.

## Corrected implementation checks (factory continuation)

The engine and exporter share `engine::own_stock_role`. Export descriptions
prepare scoped nominal labels once, then keep an immutable per-part index;
CSV summaries and detailed rows share the same index. An ambiguous captured
own-stock match uses a generic unresolved label instead of choosing a requirement.

- All four locked tests passed with the portable PDF text-command seam:
  `cargo test --locked --all-features --test mixed_material_exports -- --nocapture`.
- `cargo test --locked --all-features --lib many_parts_share_prepared_scoped_labels`:
  passed; 4,096 parts share two prepared labels and scope changes remove numbering.
- `cargo test --locked --all-features --test export_plinth_provenance`: passed;
  explicit plinth stock retains its captured Case 1/2 requirement independently
  of the cabinet's Case 3/4 requirement.
- Final `make verify`: passed (exit 0), including formatting, all-target/all-feature
  Clippy with warnings denied, 884 all-feature tests, 514 headless tests, and
  `cargo build --locked --release` (optimized build completed in 2m 22s).
  Existing ignored subprocess helper tests remain unchanged (18 all-feature,
  8 headless). All four locked tests and both added checks pass in this final run.
- `git diff --check`: passed.

Focused logs: `/tmp/issue58-corrected-focused.log`,
`/tmp/issue58-preparation.log`, `/tmp/issue58-plinth.log`.
Final repository checks: `/tmp/issue58-final-verify.log`.
The added tests initially had fixture setup mistakes (empty legacy run, a missing
local length helper, and an expected string missing the `in` unit); these were
corrected. These were deterministic test-authoring mistakes.

An earlier `make verify` overlapped recompilation for the final CSV index-sharing
change. Its `recent_project_removal` subprocess restart checks failed at line 193
with ENOENT while trying to launch `current_exe()` after the executable was
replaced by the rebuild. This was a verification orchestration error, not an
export regression. `/tmp/issue58-corrected-verify.log` retains those failures;
use the final pass after compilation, `/tmp/issue58-final-verify.log`, for final
source evidence. No tests were weakened or skipped.

## Fresh visual inspection after adapter correction

Rendered complete, unknown-price, held/provenance and independent packets using
Poppler `pdftoppm -png -scale-to 1200`. All generated pages and a manifest are
retained outside `.factory-out` in `/tmp/issue58-review-corrected`.
Inspected complete/unknown-price/held/independent shopping covers, complete and
held legends, all three complete cut maps, known/unknown cabinet box pages,
known/unknown machining schedules, both Not released appendix pages, and the
detailed buying page with its qualified TOTAL TO BUY label.
Catalog names, wrapped long names, scoped totals, aliases, nominal requirements,
exact known actual thickness and unresolved status are readable without clipping
or overlapping rows/footers. The compact long name is intentionally truncated;
the legend contains its full text. No native UI was changed or screenshot-tested.

The earlier render evidence below remains available for comparison.

## Visual inspection

Rendered the final published PDFs with Poppler `pdftoppm -png -scale-to 1600`.
PNG evidence and a manifest are in `/tmp/issue58-review-final`, outside
`.factory-out`. Visually inspected:

- Complete, unknown-price, held, and independent-scope shopping covers: readable quantities and $130 totals; unknown price says known/incomplete without qualifying the three-sheet quantity; held totals say known.
- Complete and held Materials used legends: descriptive nominal keys, full wrapped long catalog name, exact 23/32 actual thickness, separate Case/Back requirements, unresolved actual stock, and retained hardwood rough/finished thickness.
- All three complete cut maps: readable 40 x 80 sizes, physical aliases, exact thicknesses and bounded long heading.
- Known-case and unknown-case cabinet box pages and a held frame page: separate 3/4 case and 1/4 back labels; readable dimensions, aliases and DO NOT CUT/HOLD warnings.
- Known and unknown machining schedules, including continuation: known 23/32 remains exact; unknown thickness reads Unresolved; all held rows carry illustrative/do-not-machine warnings and captured dependencies.
- Both Not released appendix pages: repeated headers, wrapped dependencies, readable aliases, no row/footer overlap.
- Detailed buying summary: TOTAL TO BUY is qualified as known quantities/INCOMPLETE and wraps within the page.

No clipping or overlapping content was observed on these inspected pages.
Compact labels intentionally shorten long catalog names; the legend retains
the full values. Native UI screenshots were not taken; this change only edits
export formatting, not native controls or layouts.
