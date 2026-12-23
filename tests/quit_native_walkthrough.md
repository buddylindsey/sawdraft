# Issue 35 native follow-up

The automated cases in `quit_safe_saving.rs` run real `eframe::App::update`
with egui pointer, keyboard and root viewport Close events. Both DesktopApp
and direct DesignerApp are exercised at 1000×700 and 1600×1000 in isolated
processes. They observe both CancelClose and Close output, including the
implicit permission to exit when a native request is not cancelled. No new
production API is required. The existing private typed Quit action is currently
entered by native-close handling; there is no separate public Quit command
in the current Project menu.

These are not window-manager walkthroughs. Native inspection remains required
after implementation, at **each** size, for both normal desktop and direct/demo
launches:

1. Open a named 36-inch fixture, type 42 in Width without Enter, and immediately
   use the operating system's window-close control. Reopen the primary and check
   exactly 42 inches. There must be no routine Save/Discard confirmation.
2. Hold an automatic publication in a debug/injected-storage launch, then close
   the real window repeatedly. Move/resize or repaint the window while waiting.
   Verify it remains responsive and retains ownership until the latest write
   completes; completion closes it once.
3. Enter `1/`, close the real window, and inspect Fix it and Keep previous.
   Check focus, correction to 42, cancellation, and cut-part proposal review.
4. Fail a write, close the real window, and inspect Couldn't save, Try again and
   Save a copy somewhere else. Retry may finish Quit; successful copy rescue
   must keep editing the copy. Close an edited demo, cancel naming, then repeat
   and name it. Cancellation must preserve the editor.

Record screenshots, platform/window manager, launch commands and observed file
values in the implementation's QA evidence. This tests-first stage has **not**
run or passed that native walkthrough. The harness cannot certify OS titlebar
integration, macOS application-menu Quit, Windows shutdown delivery, or native
file-chooser focus/layout. Validate supported platform Quit routes on that
platform; do not infer them from Linux egui events. Headless CLI exit behavior
is outside the GUI change and must remain unchanged.
