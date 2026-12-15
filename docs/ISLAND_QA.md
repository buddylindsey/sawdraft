# Island workflow and projections · 1 December 2026

TICKET-049 adds island-only Front, Back, Top down, Left end and Right end controls.
Top/end views select existing objects and use their ordinary editors; mirrored
empty-space targets route through the same insertion operations. Front/Back remain
the drag/reorder surfaces. No room floor plan, schema, countertop specification or
new fabrication method is introduced.

## Failures and usability corrections

- Front/Back selection was hidden inside Island fit. It is now always visible.
- A new island could inherit the previous island's Back/Top/Overhead editing
  context. New walls/islands now start at Front/Bases with a reset camera.
- An appliance-only front row did not contribute to the opposing row's rear datum.
  Shared placement now includes floor-level appliance openings and enclosure
  extents. Overhead hoods do not push floor cabinets backward.
- Negative space between backs is rejected explicitly.
- Opposite-side cabinet/appliance/enclosure/service volumes on the same island
  now get a shared 3D envelope collision check, including height. Independent walls
  and different islands remain independent; touching boundaries are legal.
- Copying never adds a second row over an existing back. TICKET-056 now offers
  Align back to front when the existing width/count set matches, without adding or
  resizing cases. An empty front still explains why there is nothing to copy.
- Empty end views explain how to start instead of drawing fictional depth/height.
  Overhead gap targets follow the visible row; overhead dimensions measure visible
  objects. Reserved spaces and gap targets disappear in Preview.

Old islands with a deeper appliance/enclosure in the front row may show a corrected
rear-row position. Source cabinet offsets and identities are not rewritten to hide
that calculation correction. Review installation/service clearances as usual.

## Numerical checks

`tests/island_layout.rs` contains eight worked regressions, including:

All dimensions in the table are inches.

| Situation | Expected result |
| --- | --- |
| Island length 96, front cabinet offset 12 / width 30 / depth 24; rear offset 6 / width 24 / depth 18; all applied panels/front thickness ¾; back gap 3 | Front body (12,0), envelope (11¼,−¾,31½,25½). Rear body (66,28½), envelope (65¼,27¾,25½,19½). Clear back gap 3; occupied depth 48. |
| Front appliance depth 30, no front cabinets, gap 3 | Back body starts at 33, rather than 3. |
| Front enclosure depth 28 plus deep overhead hood, gap 3 | Back body starts at 31; the overhead hood does not establish the floor rear plane. |
| Front upper and opposite tall cabinet overlap at the same height | Same-island conflict; moving vertically clear removes it. Separate walls do not acquire that conflict. |
| Top/left/right, changed legacy room transform and JSON round trip | Island-local geometry/mirroring stays consistent; viewing changes no source or calculated parts. |

End kick plates come from calculated physical parts, deduplicated by part ID and
transformed through cabinet origin, mirrored row direction and base elevation.
They are not a filled rectangle invented to close the space under cabinets. End
views draw far-to-near; hidden cabinets remain accessible in Top/Front/Back.

## Actual-input checks

Six island cases in `tests/internal/island_ui.rs` use real egui input at 1000×700
and 1600×1000. They cover toolbar creation, both sides, top/end navigation repeatedly,
nearest-object end selection, Preview/Fit, mirrored gap insertion, appliances,
cabinet/appliance duplicate/delete/retry, both-side swaps, Undo/Redo, guarded
front-to-back copying, keyboard Delete and disk save/reopen. Projection dragging
is rejected with a visible direction to Front/Back. Multi-selection stays on the
one-face contract supported by shared batch operations. Ordinary wall navigation
and source/report inputs remain unchanged by view selection.

The native `islands` walkthrough covers a normal two-sided island, appliance-only
front, empty island, applied panels, overhead cabinets and square/round multiple
sinks. At each supported size it generates 29 accepted-project screenshots and 34
click attempts/receipts. Counts, mirrored ownership and appliance-only anchoring
have separate state assertions. Representative top/end/empty/overhead/sink screens
were visually inspected; a screenshot or receipt alone is not a success assertion.

## Reproduce

```sh
cargo test --locked --test island_layout
cargo test --locked --test usability_cleanup_ui island_workflow
cargo build --locked --all-features --example layout_visual_audit
python3 tools/run_native_audit.py --output output/ui/island-audit-final --modes islands
make verify
```

Evidence is retained in ignored `output/ui/island-audit*` folders. Final automated
verification passed 504 all-feature / 309 headless tests, formatting, strict Clippy
and release build. Native results are recorded in TICKET-049. Linux verification does not
claim Windows/macOS, physical installation approval or new PDF projection exports.

TICKET-056 follow-through: visible Copy/Align beside view controls, new-island zero
fitting default and exact mirrored-offset matching. Legacy half-inch allowances
are cleared only by the explicit action and are explained beforehand; no old file
is rewritten on load. See the latest section in SIMPLE_DESIGN_QA.md for numerical,
native and performance evidence.
