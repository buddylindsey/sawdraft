# Issue #59 native acceptance and retained regressions

Status: not executed by the test-writing agent. The seven Rust acceptance tests
send real pointer/key events through egui and Session at the documented sizes;
they do not replace inspection of the actual native window. New observation keys
are documented at the top of `tests/project_material_settings.rs`.

Run the application at **1000×700** and **1600×1000**, following
`docs/VISUAL_STYLE.md`. Retain actual screenshots outside `.factory-out` before
any retry; record paths and results in `docs/SIMPLE_DESIGN_QA.md`.

1. Open a standard project without seeded family variants. Browse Project settings
   → Materials repeatedly. Check project, base, upper, full-height and bookcase
   choices are together, effective values/provenance are readable, hardwood
   choices remain available, and construction recipes stay under Construction.
   No competing assignment screen or separate Save action should be necessary.
   Opening, scrolling and cancelling must not create records or save a revision.
2. Use fourteen two-module bookcases: twelve inherit, two have matching-parent
   custom choices. Changing the project or bookcase default shows 12 affected / 2
   custom before Apply. Change one custom owner to a back-only direct material
   pin: now 13 affected / 2 custom is correct, since that owner belongs in both
   counts. Expand role controls, reset a role to inheritance, inspect provenance,
   and verify supporting bases and unrelated types retain their own choices.
3. Apply routine choices without a general confirmation dialog. Mark a case side
   cut and assembled, change its material, inspect the existing physical-work
   review, cancel, and retry/accept. Verify progress and handoff records survive.
4. Missing variant opens the exact family and nominal requirement in the working
   family editor. Unknown nominal explains the missing fact and offers another
   selection without inventing a thickness. Missing offer opens the relevant
   material stock context; Add offer uses that physical ID. Price needed opens
   the exact offer and price controls. Navigation alone must not create records.
   Repair and return to Materials: diagnostics refresh, pending sparse selections
   cannot overwrite the repair, and repeated repaints must not rerun optimization.
5. Open the shared standard color picker beside optional hex text for a family,
   sheet and hardwood. Inspect the *open* picker at 1000×700, not just its swatch.
   Choose a color with the pointer, cancel, repeat and Apply. Check hex editing
   still works and browsing never creates appearance metadata. Edging has no
   appearance control, including when a loaded file already has its metadata.
   The footer must explicitly distinguish family/color drafts needing Apply from
   details that apply as edited. Inspect contrast, labels, focus, clipping,
   scrolling, dropdowns, and reachable footer actions at both sizes.
6. From an unseeded standard project, add a Walnut family and create a distinct
   physical sheet: explicit name, nominal 3/4 inch, actual 23/32 inch, grain and
   allowance. Apply, save, reopen. Actual thickness is exactly 18.25625 mm;
   nominal is 19.05 mm. Existing material identities, dimensions and stock must
   be unchanged. Offers and prices are configured separately, and absence must
   remain factual rather than appear free. Cancel a nominal 1/4 / actual 7/32
   material draft, remove a draft variant, and switch a creation draft back to
   select-existing; none may leak abandoned physical materials.

After implementation run the seven focused commands from test_plan.json and
retain these existing regressions: `plywood_catalog_editor`,
`wood_appearance`, `cabinet_type_plywood`, `cabinet_type_plywood_reporting`,
`cabinet_type_plywood_edges`, `cabinet_plywood_overrides`,
`plywood_buying_diagnostics`, `plywood_buying_scopes`, `catalog_cleanup`, and
`automatic_project_save_ui`. Run `make test-headless` and `make build` on final
source and report their actual results. Run builds/tests sequentially when they
share a target directory. Factory format, lint, full all-feature and final CI
checks remain required; this checklist does not claim any of them passed.
