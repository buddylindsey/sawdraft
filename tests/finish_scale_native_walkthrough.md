# Issue 93 native acceptance handoff

Status: required implementation-stage checks, not executed by the test writer.
Headless egui input and request counts do not establish native responsiveness.

Use `tests/support/finish_scale.rs::fixture()` as the audit project, via the real
Session/DesignerApp path. It contains exactly 96 physical cabinets, independent
walls, touching and gapped faces, different heights/depths, island opposing rows,
a supported bookcase, long names, an explicit finish exception and recorded cut
work. IDs and serialized data are deterministic. Do not substitute a smaller
project. Reuse the existing native audit pattern and shared CARGO_TARGET_DIR.

At both 1000x700 and 1600x1000:

1. Open the project and inspect the long mixed-owner elevation/Details. Scroll
   the real viewport, check full-name access and applicable cabinet/base controls.
2. Warm Materials plus project and cabinet Shopping scopes. Repeat Materials,
   Details, Plans and Shopping navigation and scope changes. Scroll long lists
   and the scope popup using actual wheel input. Record ReportJobs submission
   deltas; returning to a warmed project basis must add zero whole-project jobs.
3. Open/cancel the finish review and Details face editor repeatedly. Verify
   footer actions stay reachable, no accepted revision/autosave occurs, and cut
   work is preserved. Accept one deliberate face edit and verify its result.
4. Move `scale-0-1` from 42 to 48 inches through the actual layout control.
   The six-inch gap adds exactly the case Right of scale-0-0 and Left of
   scale-0-1, plus the matching two independent-base skins. Each has quantity 1,
   actual thickness 1/4 inch and raw dimensions 1/4 inch larger on each axis.
   The finished width of each 30-inch zero-inset cabinet with both side skins
   is 30 1/2 inches. One acceptance creates one revision and one refresh of the
   current buying basis; browsing the warmed result creates no further refresh.
5. Inspect Plans/Shopping labels, fitted versus raw dimensions, and material,
   sheet, hardwood and cost totals before/after. Export the relevant cabinet
   guides and shopping/cut sheets, render them and inspect actual page images.
   Totals and aliases must agree with the captured source used by the GUI.
6. Record screenshots, actual actions, observed control/scroll behavior and
   deterministic count evidence in docs/SIMPLE_DESIGN_QA.md. State native/PDF
   limitations explicitly. Store evidence outside .factory-out, e.g.
   output/ui/issue-93/{1000x700,1600x1000}.

Retain the existing deterministic blocked-worker regressions, especially
`ui::report_job_tests::replacement_session_and_edit_cannot_install_old_calculation`,
`completed_obsolete_scope_retires_request_and_can_be_requested_again`, and
`blocked_calculation_coalesces_and_frames_and_guide_navigation_continue`.
They cover delayed publication, current-scope/generation guards and responsive
navigation while work is held. The new replacement test additionally checks the
large same-ID/same-revision session and immutable held ReportSource contract.
The unchanged factory gates own full-suite, formatting, lint and build checks.
