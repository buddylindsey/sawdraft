# Approved DIY construction QA

## Phone review of current upper instructions — 2026-12-05

Rebuilt the native audit example and captured the existing DIY recipe using a
synthetic 36-inch-wide, 54-inch-high upper, 12 inches to the face-frame front.
The user requested actual screenshots to continue reviewing development by phone.
No cabinet construction or user project was changed.

`construction` passes at 1000×700 and 1600×1000 (26 captures / 44 click receipts).
The focused `upper-instructions` walkthrough also passes at both sizes (10 captures /
16 click receipts), including box overview, scrolled parts/steps, face frame, doors
and hardware. Inspected the wide/narrow box pages and wide hardware page. Evidence:
ignored `output/ui/upper-instructions-review/` and
`output/ui/upper-instructions-details/`. The independently worked base/upper
between-side-panel and mounting-rail test in `construction_standard` passes.

Review findings, not yet corrected: the box instructions compress top/bottom/back
assembly without a clear last-side/back insertion sequence; the upper's separate
installation step is not exposed by an enabled guide section; Hardware lists
duplicate hinge and shelf-pin rows rather than combined totals; grouped mirrored
sides and mounting rails inherit one member's name. On the small screen substantial
scrolling separates diagrams, parts and instructions. These screenshots represent
the current app, not a redesigned instruction page or a physical build validation.

TICKET-033 implements the construction decisions consolidated in [CONSTRUCTION.md](CONSTRUCTION.md). TICKET-032's shallow-front rail policy remains in effect. New project/cabinet contracts are v11/v8; frozen v10/v7 and earlier schemas remain available. Existing missing recipe fields mean legacy, with unchanged physical fingerprints when no finished thickness is specified.

## Numerical and lifecycle checks

`tests/construction_standard.rs` uses current defaults and independently worked dimensions: a 36-inch case with actual 3/4-inch sides has a 34 1/2-inch bottom; two 4-inch mounting rails sit behind the back. F drawer widths use 49 mm deduction, measured 19 mm walls fit, and 19.05 mm walls do not. A 6-inch drawer front has a 3 11/16-inch panel blank and 9.35 mm fitted spacer with the selected frame/panel/setback. Raw stock and finished thickness remain distinct. Side-mount outside width is opening minus 1 9/16 inches, without undermount machining.

Session checks cover explicit adoption, catalog conflicts without overwritten prices/products, started-stock impacts, undo/redo, save/reopen, standalone export, prototype assembly rejection without mutation, invalid saved finished thickness, exact drawer-front identities when IDs share prefixes, and rejection of back grooves outside rear-brace stock. The exact 3 3/4 + 1/4 = 4-inch groove boundary remains valid. Pull/knob selection determines two/one pending bolts, while an unselected handle invents no count. Modified F geometry does not inherit verified readiness.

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

Final checks passed: 356 all-feature tests, 245 headless tests, `cargo fmt --all -- --check`, strict all-target/all-feature Clippy, and optimized all-feature release build. The independent Standards/Spec review result is recorded with the ticket completion after review.


## Standards

Independent review against `ae2647c3de07b75825b8cd686b74408ec4d549f2` found one concrete side-mount explanation mismatch; corrected in `0db8696`. Focused follow-ups through `fab8de0` report **no unresolved actionable Standards findings**. Advisory ownership points were recorded: pending-fastener classification shares one prose constant, and explicit adoption reuses the existing application remapper rather than duplicating import compatibility logic. These are bounded maintainability observations, not correctness or documented-standard failures.

## Spec

Independent review of TICKET-032/033 found an invalid customized back-groove extent could be released. `dbc2e4e` validates the complete groove and prevents overlapping flat top braces; its independent focused regression passed. Follow-up `60ca918` prevents similarly named door IDs from receiving the drawer prototype restriction; its independent regression also passed. **No remaining actionable Spec findings or confirmed scope creep.**

The coordinator also verified the upper-top pocket joint appears in calculated machining (`4878d46`). Physical prototype/site/product limitations remain explicit and are not treated as completed construction tests.


Final packet follow-up `fab8de0` replaces zero-valued undermount fields in side-mount summaries and includes front-scoped prototype/backing checks on the cabinet's own checklist. Both independent reviewers found no concrete issue in that follow-up. Exported the final reviewed release for both F and side-mount fixtures and inspected rendered summary/checklist/upper-joint pages under `/tmp/sawdraft-build-packet-final` and `/tmp/sawdraft-side-packet-final`. Final `make verify` passed with 356 all-feature and 245 headless tests, strict lint, formatting and release build; the rebuilt release also passed native elevation launch/snapshot. No physical prototype was represented as complete.
