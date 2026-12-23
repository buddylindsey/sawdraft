# Issue #37 implementation verification

These are pending native checks, not evidence of a completed audit. Run the changed
application at **1000x700** and **1600x1000** in both the Welcome-hosted editor and
standalone editor where supported. Retain screenshots and results in implementation
QA evidence. The integration test exercises production update/input and painted
text; it does not prove native clipping, contrast, tooltip readability or OS chooser
behavior.

1. Open Kitchen, type width 42 without Enter, and use Project > Save As and
   Ctrl+Shift+S separately. Choose Kitchen alternate in a different, long-named
   folder. Confirm successful publication precedes nonblocking **Now editing**
   feedback identifying the actual filename and folder; the embedded project name
   stays unchanged. No added confirmation step. Edit again and use Undo/Redo;
   inspect both files independently. Find the current full filename/folder through
   Project after ordinary status updates replace the success message.
2. Inspect help beside/on Save As. It explains that autosaved changes already exist
   in the original and preserving an earlier original requires Save As **before**
   experimenting. Check long paths and the menu/tooltip at both sizes.
3. Cancel the chooser, choose an unavailable destination, and choose a destination
   owned by another editor. No success announcement or identity switch. Work,
   Undo and source ownership remain; retry works after correcting the destination.
   Check explicit overwrite protection and source/destination aliases.
4. Fail the original save during Close project and window Quit. Cancel a rescue,
   fail its destination, then successfully Save a copy elsewhere. Retry remains
   available on failure. The latest accepted snapshot reaches the copy without an
   original save. Success announces the copy and clears Close/Quit, keeping the
   editor open. Inspect failure/help/success text and action clipping at both sizes.
5. Update docs/USER_GUIDE.md's save section to describe the actual Project menu
   and keyboard commands. Remove obsolete Save-button/overflow directions and
   explain autosave versus Save As preservation. Documentation wording is reviewed,
   not pinned by brittle source-text assertions.

Retain existing regressions (do not replace them with feedback-only checks):

- tests/save_as_active_input.rs: buffered inputs, cancellation, physical-part review.
- tests/save_as_submission_routes.rs: shortcut validation and other editor inputs.
- tests/pending_transition_save_as.rs: Fix it/Keep previous/Cancel and reserved alias.
- tests/pending_project_transitions.rs: proposals, old completions, retry/rescue.
- tests/transition_destination_failure.rs: explicit destination retry, repair guards.
- tests/automatic_project_save.rs and tests/project_workflow.rs: underlying
  transactional publication, old bindings, Undo/work facts and preservation.
- tests/close_project_gate.rs, tests/quit_safe_saving.rs, tests/quit_after_save_as.rs:
  actual Close/Quit, rescue and retained worker ownership.
