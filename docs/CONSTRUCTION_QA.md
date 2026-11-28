# Approved DIY construction QA

TICKET-033 implements the construction decisions consolidated in [CONSTRUCTION.md](CONSTRUCTION.md). TICKET-032's shallow-front rail policy remains in effect. New project/cabinet contracts are v11/v8; frozen v10/v7 and earlier schemas remain available. Existing missing recipe fields mean legacy, with unchanged physical fingerprints when no finished thickness is specified.

## Numerical and lifecycle checks

`tests/construction_standard.rs` uses current defaults and independently worked dimensions: a 36-inch case with actual 3/4-inch sides has a 34 1/2-inch bottom; two 4-inch mounting rails sit behind the back. F drawer widths use 49 mm deduction, measured 19 mm walls fit, and 19.05 mm walls do not. A 6-inch drawer front has a 3 11/16-inch panel blank and 9.35 mm fitted spacer with the selected frame/panel/setback. Raw stock and finished thickness remain distinct. Side-mount outside width is opening minus 1 9/16 inches, without undermount machining.

Session checks cover explicit adoption, catalog conflicts without overwritten prices/products, started-stock impacts, undo/redo, save/reopen, standalone export, prototype assembly rejection without mutation, and invalid saved finished thickness. Pull/knob selection determines two/one pending bolts, while an unselected handle invents no count. Modified F geometry does not inherit verified readiness.

Historical numerical test fixtures explicitly use `legacy_project`/`legacy_demo_project`, retaining their original expected dimensions. Current beginner workflow tests and the new construction tests use current defaults. Actual-input UI tests cover slide switching and upgrade Preview/Cancel/Apply/Undo at both supported sizes.

## Native and PDF inspection (2026-11-27)

Built the actual native binary and `layout_visual_audit` example, then ran its `construction` mode at **1600×1000** and **1000×700**, under Xvfb/software OpenGL. Each run captured 13 states: Design, base case, frame, drawers, fronts, scrolled parts, upper case, Shopping, requirements, side-mount selection and three upgrade states. The audit asserts the selected recipe/slide result. Captures and matching project snapshots are in `/tmp/sawdraft-build-1600` and `/tmp/sawdraft-build-1000` for this session. Inspected the changed native presentation, including narrow-window scrolling and accessible confirmation buttons.

Exported the captured current project with `sawdraft --export` to `/tmp/sawdraft-build-packet`. Rendered buying pages 4–5 and build pages 18–24 with Poppler and inspected the changed buying, carcass, upper and front tables. The spacer has raw T=3/4 and a separate **Plane to T 9.35 mm finished** instruction. Pending bolts and unquantified glue/pocket screws/brads/plugs remain outside purchase-ready cost totals. The packet's source is labeled example prices; it is not a supplier quote. No paid reference PDF is included.

Reproduce native checks after building:

```sh
xvfb-run -a -s '-screen 0 1600x1000x24' env -u WAYLAND_DISPLAY LIBGL_ALWAYS_SOFTWARE=1 \
  target/debug/examples/layout_visual_audit 1600 1000 output/ui/construction/1600 construction
```

Repeat at 1000×700. Export a captured `.cabinet.json` with the CLI and render the resulting PDF to inspect its actual pages.

## Limits

These are software checks, not a physical cabinet build. Pull-bolt-only front attachment remains a prototype; actual handle/thread/bolt length/hole spacing and a retention/alignment trial are required. Accuride member/width facts are recorded, but face-frame backing, depth margin and fixing details remain provisional. Wall mounting, shelf supports, glass, bookcase/stack joinery and trim details are not newly approved by this work. Actual plywood must be measured before final fit/cuts.

## Automated verification

Final checks passed: 355 all-feature tests, 244 headless tests, `cargo fmt --all -- --check`, strict all-target/all-feature Clippy, and optimized all-feature release build. The independent Standards/Spec review result is recorded with the ticket completion after review.
