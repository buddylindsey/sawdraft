# Issue 89 native and rendered-document acceptance

These are required implementation checks, **not evidence already collected**.
The automated tests in `finish_assembly_presentation.rs` inspect GUI painter
output/input and shared scenes; they do not constitute actual native screenshots.

Use the accepted fixture from that test (one upper, two independent bases, long
names, distinct case/hardwood/finish materials). Reuse the real eframe/Glow audit
pattern described in the coordinator's `native-evidence.md`. Run the native app
at **1000×700 and 1600×1000** and inspect the actual saved images.

1. In Design, compare 0 and 1/4 inch case insets with actual 1/4 inch side skins.
   Zero inset extends each outer stile 1/4 inch; final width is 30 1/2 inches.
   Quarter inch inset needs no extension; final width remains 30 inches. Inner
   stile edges, openings and cabinet positions stay fixed. Check both edges,
   selected/unselected cabinets, and Preview. Preview hides labels/selection.
   Cabinet skins and kick skins occupy their separate heights; do not fill the
   recessed space or depict a hidden rear cap as frontal material.
2. In Plans select the grouped left/right finish row. Both full face aliases
   match captured cut Parts and both members highlight. Read **Cut blank
   24 1/4 in × 30 1/4 in**, **Trim to 24 in × 30 in**, actual 1/4 inch stock,
   material and vertical grain/no rotation without ambiguous duplicate captions.
   Inspect the compact top/back companion: the rear cap meets both returns with
   square joints and no fabricated gap, overlapping wood or added fastening.
3. Visit both bases' Kick plate sections. All four aliases remain with their own
   cabinet owner. Front/back cap the side-return ends, grain runs horizontally,
   and diagrams distinguish front, back and left/right returns. For this fixture
   the finished recess is 4 inches, caps are 4 × 30 1/2 inches and returns
   4 × 20 1/4 inches. Confirm long material/owner names retain full hover access,
   the printer and navigation remain usable, and narrow layout scrolls deliberately.
4. Capture project JSON/revision, calculated Parts/quantities and physical progress
   before/after selecting rows, changing views, scrolling and opening/closing
   menus. Compare for equality. Browsing must not accept new project changes.
5. Export the same captured report's existing workshop guide and render the
   affected pages. Inspect placement/corner drawings, full owner/face aliases,
   raw/final dimensions and grain at readable scale. Cross-check cut/part labels
   and totals against the captured Parts. Do not expand this child into #92's
   paper-wrapper redesign.

Record actual native screenshot paths and rendered PDF pages with findings in
`docs/SIMPLE_DESIGN_QA.md` during implementation. Use outputs outside
`.factory-out`, for example `output/ui/issue-89/1000x700` and `1600x1000`.
If native execution is unavailable, report the exact attempted build/run command
and output paths to the coordinator; do not claim headless checks as visual QA.

Relevant retained regressions: `finish_side_fitting`, `finish_back_fitting`,
`finish_kick_fitting`, `finish_kick_edges`, `plans_ui`, `wood_appearance` and
`report_sources`. The factory owns the required unchanged repository gates.
