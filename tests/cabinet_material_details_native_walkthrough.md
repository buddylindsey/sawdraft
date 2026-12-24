# Issue #60 native acceptance and retained coverage

Status: not executed by the test-writing agent. The Rust tests use actual egui
pointer/keyboard events and accepted Session state. They are not screenshots of
native windows. New widget observation keys are documented in
`tests/cabinet_material_details.rs`; no new domain API is needed.

After implementation, inspect the native app at **1000×700** and **1600×1000**.
Retain screenshots outside `.factory-out` before retries and record actual
results and paths in `docs/SIMPLE_DESIGN_QA.md`.

1. Open a compatible older project with absent plywood choices. Select a cabinet
   in the elevation. Details shows its effective plywood and source without
   requiring material setup. Customize/Use default are compact and reachable;
   role choices are optional. Check long family/material names, keyboard focus,
   dropdown scrolling, visible Apply/Cancel, and readable provenance at both
   sizes. Distinguish whole replacement (clears role exceptions) from a role
   edit (refines general). Hardwood controls remain independently accessible.
2. Select a stacked bookcase, including through a member/shelf selection. Change
   only its back, then change its bookcase default: case/shelves follow the
   default while the back stays custom. Reset only the back. General replacement
   and whole Use default clear imported pins. Regenerate extra modules and
   confirm they use the root choice. Customize a bookcase on a base and confirm
   the base remains a distinct target. Inspect source labels per role; a custom
   back must not label the whole box Custom. Drawer sides/bottoms and door/drawer
   panels remain separately selectable even if grouped visually.
3. Mark a case side cut/assembled, customize its plywood and inspect the existing
   old/new physical-work review. Cancel and retry/accept; Undo/Redo must preserve
   progress, handoff, stock history and physical IDs. Also try a different actual
   thickness: outside dimensions stay fixed and fit errors appear before Apply.
4. From Details follow missing family+nominal variant, material sheet-offer and
   exact stock-ID price links. Complete each repair in the existing editor and
   return to Details. Navigation alone must create no records. Unknown nominal
   explains the missing fact and allows another choice rather than guessing.
   Confirm missing price remains unknown, not zero/free.
5. Keep a selection draft open while a catalog repair is accepted; Apply must
   rebase the selection on current state and preserve the repair. Cancel must
   preserve accepted repairs and abandon only the selection. Repeated browsing,
   dropdown opening, scrolling and repaints must not pin materials or accept
   edits. Verify diagnostics come through report jobs/cache and do not launch
   synchronous cutting calculations on every Details repaint.

Run the five focused commands in `.factory-out/test_plan.json`, then retain
existing regression coverage in `cabinet_plywood_overrides`,
`cabinet_plywood_edges`, `project_material_settings`, `plywood_catalog_editor`,
`plywood_buying_diagnostics`, `plywood_buying_scopes`, `bookcase_ui`, and
`automatic_project_save_ui`. Run `make test-headless` and `make build` on final
source and report real results. Factory format, lint, all-feature and final CI
gates still apply. Compile and test sequentially when sharing a target directory.
