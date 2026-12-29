# Issue 91 native acceptance walkthrough

Status: required implementation evidence; not performed by the test writer.
The headless actual-input tests establish behavior, not native usability.
Use the fixtures and observation contract in `cabinet_finish_coverage.rs`.
Reuse the native eframe/Glow input/screenshot pattern in
`examples/cabinet_material_details_audit.rs`; do not substitute headless text
or egui shapes for screenshots.

Run at both **1000x700** and **1600x1000**. Save screenshots outside
`.factory-out`, for example `output/ui/issue-91/<size>/`, and record actual
commands, fixture identity, screenshots inspected and observed actions in
`docs/SIMPLE_DESIGN_QA.md` during implementation.

1. Open an already-enabled file. Select the long-named upper. Open the face
   controls and scroll to all three cabinet faces and Apply/Cancel. Check
   Auto/Cover/Leave uncovered and the separate effective result are legible;
   full names remain accessible and no horizontal clipping hides a choice.
   Verify an upper has no kick controls.
2. On matching touching neighbors choose Cover for a hidden side. Inspect the
   effective draft result and the real fit error; applying must not change the
   accepted project. Cancel, move the neighbor through Position input, choose
   Cover and Leave uncovered on distinct faces, apply and move it again.
   Verify explicit modes persist; return both to Auto and restore contact.
3. Select each real independent base owner, then the physical member of a
   multi-box bookcase. Inspect cabinet Back separately from kick Back and all
   four kick faces. Edit each face. Check absent-span and disabled-base
   selections have no invented kick controls. A member face edit must not edit
   the root, adjacent modules or independent support.
4. Inspect the 1/8-inch wall-spare fixture: a 1/4-inch right skin cannot fit.
   Capture the error and visible reachable Apply/Cancel actions. Mark a left
   finish skin cut, remove its coverage and inspect the existing physical-work
   review, including the affected named part and its recorded quantity. Cancel,
   repeat and accept, then undo/redo. Confirm accepted modes and progress.
5. Repeat edits and autosave, reopen the file, and inspect stored modes plus
   effective parts. Repeated selection, scrolling, opening and cancelling must
   leave accepted project, saved bytes and part identities unchanged. Check
   responsiveness during these actions and navigate Plans/Shopping to confirm
   current accepted parts are used.

The current test-writer run cannot exercise these new native controls because
Cabinet Details does not yet provide the coverage editor. No native or PDF
inspection is claimed. Issue 91 changes controls; existing drawing/report
regressions remain required, and any document-layout change needs rendered
inspection under the repository's existing rules.
