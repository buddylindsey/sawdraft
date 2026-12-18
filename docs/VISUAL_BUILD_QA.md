# Visual cut pieces and cabinet kits

2026-12-15 · TICKET-062 · Linux native eframe and rendered PDF evidence.

## What changed

The ordinary workshop packet now pairs pictured raw blanks with labeled front and
side assembly views. Each card gives quantity, raw width/length, material,
thickness, grain and every physical key. Different finished sizes remain explicit.
Compatible patterns share a drawing; held instances never share a ready card.
Source names remain on cards and paper labels, and full machining data stays in
its reference. Construction rules, part geometry and saved-project schema did not
change.

The export folder contains four printouts:

- `workshop-revision-N.pdf`: buying summary, cabinet piles, visual pieces and assembly locations.
- `cut-maps-revision-N.pdf`: physical sheet/board layouts, existing grain and placement data.
- `part-labels-revision-N.pdf`: twelve cut-out labels per page, grouped by cabinet,
  including its independently generated kick-plate pieces.
- `machining-reference-revision-N.pdf`: exact operations, faces/reference edges,
  hardware, joint details, assembly methods and unquantified workshop supplies.

Paper labels include full keys such as B01-P03, raw size, material/thickness,
room/wall and project revision. Copy the key to a sticky note or cut and tape the
paper label onto the piece. Keys are whole-project aliases for that revision, not
permanent identities: redesigning/reordering can require comparing and relabeling
already-cut work. Shared physical pieces print once and use the owner's key even
in a consumer-only export. Their cut cards prefer the owner when it is included.
Held pieces remain visible in the guide but do not get ready-to-cut paper labels.

The native cut list adds the same pictured blank and visible ready-piece keys to
its existing material/thickness/rip-width groups. Cabinet guides use labeled
assembly leaders for selected members. Raw cut rows and pictures respect the
selected inch/mm units. The UI caches its allocation index; PDF generation builds
an index per document instead of scanning every placement for every piece.

## Checks

- Worked raw **23 x 34** blank versus finished **23 x 33** assembly: rectangle ratio,
  actual finished geometry and unchanged source data. Metric picture labels are
  independently checked at **584.20 x 863.60 mm**.
- Quantity-three source with one mapped and two held units, separate bulk stock,
  and provisional construction: exact aliases/dispositions in PDF and appended
  CSV columns; no held pieces on paper labels.
- Consumer before owner, whole-project and consumer-only exports: shared pieces
  appear once, with whole-project aliases and owner location, and label pages
  follow cabinet order rather than interspersed source generation order.
- Eighty-five physical instances: no aliases lost through card/label pagination.
- Existing exact machining, hardware mounting values, procurement scopes, CSV
  quantities, independent cut-demand accounting and kerf replay remain covered.
- Native unit switching, material filtering, review and scope totals preserve
  project/design data. The full suite caught an initial unit-selection regression;
  production formatting was fixed rather than weakening that test.

Full `make verify` passes: **569 all-feature tests, 344 headless tests**, formatting,
strict all-target/all-feature Clippy and the optimized release build. A final
spacing-only adjustment was additionally checked with build-packet and cutting-UI
tests, formatting/lint, rebuilt debug app and native screenshots.

## Native and paper inspection

Six final scripted native runs pass: `early-release`, `cutting`, `plans-simple` at
1000x700 and 1600x1000. They produced **78 captures / 98 input attempts / 98
receipts**, under ignored `output/ui/visual-pieces-approved/`. A final two-size
spacing run adds 26 captures / 36 received inputs under
`output/ui/visual-pieces-spacing/`. The early-release assertions now require a
pictured blank on the cut screen. Inspected actual cut rows, selected base/upper
assembly views, metric sizes, material grouping, held review and export flow.
This is evidence for these workflows, not a claim that every app control was tested.

Rendered both the complete two-base guide and scoped upper guide, plus every
paper-label page. Inspected page contacts and enlarged representative pages for
card bounds, dimensions, names, assembly leaders, labels and held separation.
The two-base sample has **22 main-guide pages and 8 optional label pages**; the
prior main guide had 28 pages. Maps and machining are separate additional PDFs,
so 22 is not the total number of pages across all printouts. The upper example
has 23 source pieces, with two provisional shelves held and omitted from its
21 printable labels. Artifacts are under ignored `output/pdf/visual-approved/`
and `output/pdf/visual-upper/`.

## Limits

No physical cut/assembly, printer calibration, commercial adhesive-template fit,
Windows test or global nesting-optimality claim. The guide shows calculated
orthographic assembly locations; it does not invent exploded joints or substitute
for exact machining instructions. Its raw blank rectangles are not machining
patterns or full-size templates. Provisional construction and unknown prices
remain explicit. The earlier silent linked-bookcase load-normalization blocker
in [alpha readiness QA](ALPHA_READINESS_QA.md) is outside this pass and remains open.
No user project files were edited; nothing was committed, pushed or released.


## TICKET-063: Simplified printed rows (2026-12-15)

This follow-up supersedes the tinted-card/callout presentation above. The main
workshop PDF now uses three plain rows per page: raw board outline/dimensions,
name/count/nominal material and physical keys beside it, and a small highlighted
position view. There are no crossing leader lines, yellow boxes, per-piece grain
notes or generic machining-operation counts. The view with the largest physical
projected area of the selected parts supplies the position thumbnail; it uses
existing calculated projections and is named Front, Right or Top. It does not
introduce exploded offsets or substitute for a dimensioned machining drawing.

An opening material legend records selected materials and actual thicknesses.
Rows use nominal names such as 3/4 plywood and 4/4 hardwood. Duplicate nominal
names are numbered so different selected materials remain distinguishable.
Actual thickness and calculated cut geometry are unchanged. Finished-size or
planing exceptions and held status remain visible. Rows limit source/key groups
so these exceptions fit without crowding. Shared-only reference pages paginate
keys without cutting another set. The detailed machining/map PDFs, CSV, printable
labels and native GUI are unchanged by this follow-up.

The material-legend regression independently checks two different nominal
3/4-inch plywoods at actual 23/32 inch, 4/4 hardwood, preserved 23 x 34 raw versus
23 x 33 finished dimensions, exact source immutability and all physical keys.
Existing scope, held-instance, 85-instance pagination, construction and purchasing
tests pass. Full verification: 570 all-feature / 345 headless tests, strict lint,
format and release build; debug application rebuilt. The final pagination edit
also passes the 34 focused export/construction/purchasing tests. No new native
walkthrough was needed for this PDF-only change.

Rendered and inspected base/upper packets, their material legends and part rows,
including held shelves and planing exceptions. Updated samples are under ignored
`output/pdf/visual-simple/` (23 main-guide pages, including the new legend) and
`output/pdf/visual-simple-upper/` (10 pages). Earlier samples remain available for
comparison. This is a clarity change, not a claim to have reduced total printing.
No user project edits, commit, push or release.


## TICKET-064: Matching cuts and dimensioned frame kits (2026-12-15)

The main guide now merges equal raw cuts even when their machining operations
differ. It retains material, role/orientation, grain, finished-size and allocation
boundaries, all source keys and exact per-piece machining in the reference. The
sample's top-front/back braces share one two-piece row. Repeated names share a
key line, and long groups paginate rather than losing physical instances.

Rails and stiles for compatible drawer/door fronts now share a dimensioned frame
picture. Up to three matching fronts share one kit, with separate rail/stile
counts, material and left/right/top/bottom physical-key lists. The drawing uses
calculated origins and finished geometry; eligibility requires raw sizes already
equal to those finished sizes. Trimming/planing allowances, nonmatching members,
nonstandard/missing frame members and mixed ready/held or allocation status fall
back to ordinary pictured rows. Frame labels refer to cut sizes, including rail
tenons. The visible clear span is not substituted for rail length.

Ordinary blanks also use adjacent tick-ended dimensions. Long lines break around
the number; short spans put the text outside. The frame helper is PDF-only under
`src/export/visual/frame.rs`; native scenes, construction, optimizer, CSV and
paper labels are unchanged. Exact machining remains in its reference.

Worked regressions cover two matching 22-1/2 x 4 brace blanks with different
machining, preserving the unique back groove. A 24 x 12 frame checks 2-1/4 x 12
stiles and 2-1/4 x 21 rails: the rails include two 3/4-inch tenons, rather than the
19-1/2-inch visible span. Allowance, planing and mixed-held variations retain
individual rows and every key. Source snapshots remain unchanged.

Full make verify passes: 572 all-feature / 347 headless tests, format, strict lint
and release build. After the final fallback guards, 36 focused packet/report/
construction/purchasing tests and strict lint pass; debug application rebuilt.
Rendered and inspected grouped brace, frame and ordinary-cut pages in both sample
packets, including three matching drawer fronts, paired doors, a 6-inch-high
front with narrower rails and tall upper doors. The latest exports are
byte-identical to the inspected PDFs. Artifacts: `output/pdf/visual-merged/`
(19 main-guide pages, previously 23) and `output/pdf/visual-merged-upper/`
(10 pages). No new native walkthrough for this PDF-only change. No user files,
commit, push or release; earlier file-normalization blocker remains separate.


## TICKET-065: Whole-house packet density (2026-12-15)

Cabinet sections now flow through shared pages using a private PDF page writer.
Frame kits and their panels can share a page; ordinary rows can fit four to a
page. Existing type sizes are retained. Finished-size exceptions and longer
frame-key lists receive extra height. Cabinet boundaries, location headings,
source keys, readiness and exact machining references remain explicit.

Identical check messages appear once in a closing table with only their affected
cabinet aliases. Held-part listings group identical part names/reasons while
retaining every held physical key. Per-piece held markings remain in the guide.
Shared consumers continue to reference the owner's pieces without another cut.

Before/after main-guide page counts:

| Export | Before | After |
| --- | ---: | ---: |
| Two-base sample | 19 | 15 |
| Upper sample | 10 | 8 |
| House-Main copy: 97 cabinets, revision 505 | 734 | 404 |

The house guide has 330 fewer pages (45% reduction). Build drawings decrease from
560 to 377 pages, held listings from 68 to 9, and checks from 97 to 9. Its cover,
buying and material-legend sections remain 5, 3 and 1 pages. These counts describe
the main workshop guide only, not total printing of the companion cut maps,
labels and machining reference.

Compared the old debug export against a rebuilt export of an isolated copy of
`/home/buddy/Documents/House-Main.cabinet.json`. All 2,971 expected physical keys
remain in the main PDF; its held appendix contains exactly the 1,009 held keys.
Every exported CSV is byte-identical, and the original project SHA-256 is unchanged.
Checks/results are under ignored `output/pdf/density-after-house/density-checks.json`;
the prior export is under `output/pdf/density-before-house/`.

Rendered and inspected all sample pages and 21 representative house pages covering
covers, buying, materials, held rows, base/upper/stacked/bookcase diagrams, mixed
sections, frame kits and the checks appendix. Automated text-bound and overlap
checks across all 404 house pages found no out-of-page or overlapping words.
This is representative visual inspection, not manual inspection of every house
page. Samples are in `output/pdf/visual-dense/` and `output/pdf/visual-dense-upper/`.

New project-operation regressions cover repeated-message scope and flowing
sections while retaining every physical key. Full `make verify` passes: 574
all-feature tests, 349 headless tests, formatting, strict lint and release build.
No new native walkthrough was needed for this PDF-only change. No physical build
validation is claimed; existing provisional construction remains provisional.
The earlier file-normalization blocker remains separate. No user project edits,
commit, push or release.

## TICKET-066: Approved assembled workshop guide (2026-12-15)

Implemented the approved concept in the production exporter. Shopping uses the
native atlas, categorized rows, explicit units, sheet/board-foot totals, prices
and an upfront held-piece count. Cabinet/held/check reference listings follow the
build pages. Assembled face/door/drawer frames carry cut dimensions, charcoal keys
on walnut, and enlarged source-derived tenon profiles. Equal braces use one blank
with separate top/rear placement views. Matching panels and spacers stay with their
frame kit. No construction recipe, saved identifier or source measurement changed.

The shared AliasMap now names case sides, face-frame members/dividers, braces,
mounting rails, shelves, toe-kicks and numbered drawer/door members. Drawer box and
front numbers agree. Unknown/custom parts retain unique fallback keys. Role and
exact native-key boundaries guard classification; descriptions do not select a
recipe. Architect consultation confirmed the presentation-only boundary and the
need to reconcile old paper keys using native ids. Native assembly-label wrapping
and paper-label spacing accommodate the longer names.

Regressions cover source immutability, semantic-family numbering, uniqueness,
reordered/renamed sources, custom-role fallback, scopes/shared ownership, quantity
instances and held exclusions. Worked rail example: 21-inch blank, 3/4-inch end
engagement, 3/16-inch cheek cut on each face of 3/4-inch stock gives a 3/8-inch
thick tongue and 19-1/2 inches between shoulders. Missing/custom-offset joints do
not receive a fabricated centered-tenon drawing. Allowance, planing and mixed-held
fallbacks retain their original measurements and identities.

Final main-guide page counts: two-base sample **17**, upper **10**, isolated house
copy **443** (97 cabinets). These are larger than T065's 15/8/404 because they add
assembled face frames, explicit joinery details, illustrated buying rows and full
mnemonic keys. The house's first build page moves from page 19 to page 5; detailed
reference listings no longer precede the build drawings. This change prioritizes
the approved readable layout rather than claiming another reduction in total paper.

House verification preserves all **2,971** unique physical keys and the same
**1,009** held keys. Released paper labels contain each of the remaining **1,962**
keys exactly once. All 18 exported CSVs have identical source data/quantities/costs
and dispositions after excluding only presentation-label columns; aliases.csv
retains the same native identities and instances. The original House-Main SHA-256
is unchanged. Results: `output/pdf/approved-house/verification.json`.

Rendered every base/upper guide page and inspected 23 representative house pages:
buying, narrow base, braces, face frames, drawers, refrigerator upper, glass/wood
stacked upper, tall/held assemblies and closing checks. Inspected a released-label
page with the longest common keys. Automated checks find no out-of-page or
intersecting words across all 443 house guide pages, 164 paper-label pages and
142 cut-map pages, plus both sample guides. Coincident source projections show one
readable locator while preserving every member's full key beneath the drawing.
Artifacts: `output/pdf/approved-base/`, `approved-upper/`, `approved-house/`.

Isolated native Plans and Cut List scripts pass at 1000x700 and 1600x1000: 64
attempted/received actions, 44 captures. Inspected Plans and Cut List captures at
both sizes for longer keys, assembly labels and controls. Initial sandbox runs
could not connect to the temporary X display; rerunning the same isolated checks
with display access passed. Evidence: `output/ui/approved-packet/results.json`.

No physical-build validation is claimed. Existing provisional construction remains
held; the earlier file-normalization blocker remains separate. No user project
edits, commit, push or release.

Final `make verify` passes: **575 all-feature tests / 350 headless tests**,
formatting, strict clippy and release build. `git diff --check` also passes.


## TICKET-067: Wall elevation introduction pages (2026-12-15)

The main guide now introduces each wall/island immediately before its first
cabinet build page. Each page shows room/wall names, wall width/ceiling, the actual
scoped elevation with shared cabinet aliases and the upcoming build keys. Island
front and back elevations share one page. Editing gaps and measurement clutter
are removed; cabinets, fronts, shelves, appliances, openings and crown use the
existing calculated scene. Scoped exports keep their existing cabinet scope and
whole-project aliases. Empty walls without build sheets do not receive dividers.

The real-house copy gains exactly 12 introductions: 443 → 455 pages. Every existing
page's drawing/text content is unchanged after normalizing only its page number.
All 18 CSVs are byte-identical to the T066 export, and the original House-Main hash
is unchanged. The base sample is 18 pages and scoped upper 11. Comparison evidence:
`output/pdf/wall-house/verification.json`; two-page extracted preview:
`output/pdf/wall-house/elevation-preview.pdf`.

Rendered and inspected all 12 house introduction pages, including narrow cabinets,
stacked glass/wood uppers, appliances/windows, bookcases, tall cabinets, mirrors,
TV/fireplace, laundry and both island faces. Also inspected base-only and scoped
upper samples. Automated checks find no text outside page bounds or intersecting
words across the 455-page house guide and both samples. A project-operation test
checks exact insertion order, repeated room/wall names with distinct ids, empty
walls, both island faces, scoped aliases and source immutability.

Full make verify passes: 576 all-feature / 351 headless tests, formatting, strict
lint and release build. Final report regressions (8 tests), lint and diff whitespace
checks also pass after the singular-cabinet caption correction. No native walkthrough
was needed: this is an isolated PDF presentation change with no native control or
shared scene behavior changes. Future angled 3D views are recorded as F-002;
none are generated yet. No user files edited, commit, push or release.
