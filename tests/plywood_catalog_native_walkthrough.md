# Issue #51 native acceptance walkthrough

Status: not executed by the test-writing agent. The integration tests use egui
actual input; they do not substitute for native rendering evidence.

At both 1000×700 and 1600×1000, open Project settings → Materials → Edit material
details in the actual application. Follow docs/VISUAL_STYLE.md and record native
screenshots and observations in docs/SIMPLE_DESIGN_QA.md during implementation.

1. On a profile-based project, create a custom plywood family. Attach a physical
   plywood material to an explicit 3/4 inch nominal requirement and enter 23/32
   inch actual thickness. Leave supplier, price and offers absent; leave the
   project default unset. Apply, allow normal saving, and reopen the file.
   Verify the exact catalog data and unchanged profile assignments. No thinner
   variant, species, nominal size or buying offer should be invented.
2. Enter zero, negative and malformed thicknesses; enter a second nominal key
   of 19.05 mm against the existing 3/4 inch key. Check actionable inline
   validation, readable without clipping. Cancel, reopen, correct and apply.
3. Change the selected family's name and actual thickness, then cancel. Create
   another family and cancel. Browse several existing families and repeatedly
   close/reopen the editor. Verify the accepted file and revision stay intact.
4. Use at least 40 families with long names. Scroll to the last family, use the
   keyboard to edit name and dimensions, and Apply. Check full names remain
   accessible, selection is clear, Tab moves focus usefully, and Apply/Cancel
   remain reachable. Check dropdown scrolling and form scrolling separately.
   Inspect labels, clipping, overlap and contrast against the native baseline.
5. Confirm hardwood controls remain usable and there are no inactive
   color/appearance controls or a competing material catalog.

Retain existing plywood_family_catalog, catalog_cleanup, usability_cleanup_ui
and automatic_project_save_ui regression tests. After implementation run the
repository's make verify and factory Python checks; report actual results.
