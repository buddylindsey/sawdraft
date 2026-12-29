# Issue 92 PDF and native acceptance

The four tests in `finish_workshop_export.rs` exercise real accepted Session
operations, capture ReportSource, and run the ordinary workshop export. No new
production interface is needed. Poppler `pdftotext` must be installed. The
geometry assertions permit translation/scaling, colors, font and page changes;
they require actual cap/return rectangles with matching owner/face aliases, not
an implementation helper name. They compare the exported artwork and the native
shared `assembly_preview_scene` against independently drawn physical coordinates.
An extra shared-scene mock or a PDF-only geometry calculation does not fulfill
the ticket's architecture boundary even if its appearance matches these checks.

## Worked fixture

One upper plus two independent bases, all 30 inches nominal width, zero case
insets and 24 3/4 inches overall depth. The 3/4 face frame leaves side skins
24 inches deep. Upper height is 30 inches; base overall height 34 includes its
4-inch independent kick, leaving 30-inch-high cabinet skins. Upper and first
base use actual 1/4-inch nominal quarter stock; second base uses measured
3/16-inch nominal quarter stock. Each has long owner/material names, cabinet
left/right/back coverings, and each base has front/left/right/back coverings:
17 physical finish panels (10 quarter-inch, 7 measured).

- Cabinet side raw/final W x L: 24 1/4 x 30 1/4 / 24 x 30.
- Quarter cabinet back: 30 3/4 x 30 1/4 / 30 1/2 x 30.
  Measured back: 30 5/8 x 30 1/4 / 30 3/8 x 30.
- Kick front outer plane: 24 3/4 - 4 = 20 3/4 from rear datum.
  Front and back caps shorten each return by their actual thickness.
- Quarter kick cap: 4 1/4 x 30 3/4 / 4 x 30 1/2.
  Quarter return: 4 1/4 x 20 1/2 / 4 x 20 1/4.
- Measured kick cap: 4 1/4 x 30 5/8 / 4 x 30 3/8.
  Measured return: 4 1/4 x 20 5/8 / 4 x 20 3/8.
- Raw sizes add 1/8 on each edge once. Grain follows the stored length, with
  rotation prohibited. A real cut-progress record on the upper's left skin is
  saved/reopened. Export must preserve it and every cut/buying quantity.

## Required implementation evidence (not yet passed)

Run an individual test with `SAWDRAFT_KEEP_FINISH_PACKET=1` to retain its packet
in the printed `/tmp/finish-workshop-*` directory. Render relevant workshop,
part-label, cut-map and machining-reference PDF pages with Poppler, for example
`pdftoppm -f 5 -l 5 -scale-to 1600 -png PATH/packet.pdf PATH/page`.
Page numbers may change after implementation; locate pages by physical aliases.
Keep durable review artifacts outside `.factory-out`, under the coordinator's
approved output/cache path.

Inspect actual PNGs at readable scale, including monochrome:

1. Cabinet left/right/rear cap view: rear cap touches side rear edges; no gap,
   intersection, raw trim envelope or stretched nominal opening. A top corner
   view must expose the joint; retain useful height/owner context alongside it.
2. Both bases: front AND rear caps meet the returns. Four full owner-specific
   aliases remain available together. The measured-thickness base must not reuse
   the quarter-inch base's dimensions or aliases.
3. Read explicit **Cut blank** and **Trim to**, quantities, selected material,
   nominal versus actual thickness and fixed grain. Match labels/raw sizes with
   cut maps and paper labels and raw/final rows with the batch/build reference.
4. Long supplier/cabinet names: no clipped physical keys, overlapping dimensions,
   captions outside cards/pages or crowded yellow callouts. The automated
   Poppler bounds check does not prove collision-free strokes or legibility.
5. Repeat export from the captured source and a reopened saved project; inspect
   representative pages from both. Tests compare semantic CSVs and extracted
   workshop text instead of metadata bytes, plus project/progress/cuts/estimate.
6. Reuse the existing issue-89 native audit at 1000x700 and 1600x1000 to compare
   actual Plans construction views/captions against paper for this fixture.
   Follow `finish_assembly_presentation_native_walkthrough.md` and the coordinator's
   native-evidence handoff. Record actual native/PDF paths and findings in
   `docs/SIMPLE_DESIGN_QA.md`; do not claim headless assertions as native evidence.

Retain `finish_assembly_presentation`, `finish_back_fitting`,
`finish_kick_fitting`, `finish_kick_edges`, `finish_buying_requirements`, and
`report_sources` regressions. The unchanged factory gates own full-suite checks.
This test-writing task runs only the four listed focused failing commands.

## Baseline evidence actually inspected by the test writer

Generated the pre-implementation fixture packet and rendered workshop pages 5
(upper cabinet skins) and 11 (measured base). Inspected actual PNGs:

- `/tmp/finish-workshop-3b2373e9-f12e-4e84-b9b8-64b7a84f39dd/cabinet-05.png`
- `/tmp/finish-workshop-3b2373e9-f12e-4e84-b9b8-64b7a84f39dd/measured-kick-11.png`

Both use the existing quiet sage layout and retain full face aliases. They show
`Finish:` captions and isolated Front/Right placements, with no top corner view
explaining the cap joints. The measured base prints the worked raw/final sizes,
but has no explicit Cut blank / Trim to captions. These are baseline defect
observations, not implementation acceptance. No new native screenshots or final
PDF visual pass are claimed in this test-writing task. `/tmp` paths are transient;
regenerate with the opt-in environment variable if absent.
