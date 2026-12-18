# DIY simplification — TICKET-068

2026-12-15. This pass implements the walkthrough feedback while keeping project
geometry, construction calculations and saved cabinet format unchanged.

## What changed

- Stable **Project** menu; project title separate from it; recent projects directly
  selectable by name and filename, with a full-path hover. Up to 12 entries live in
  a local preferences file, never inside cabinet JSON. Successful Open/Save updates
  history; failed or cancelled opens retain the current project and its history.
- **Project settings** brings together General (name, currency, units), Materials,
  Hardware, Construction and Saw & stock. The wall toolbar no longer contains a
  global materials button. Room and Wall/Island stay contextual. **+ Wall** is the
  default action; its adjacent arrow offers **Add island**.
- Native Plans use fixed assembled geometry with selected parts highlighted,
  dimensions preserved and full keys beside the view. Selection no longer adds a
  web of leader labels or changes the preview bounds.
- **Batch cut list** shows ten size groups per page, with optional labels and
  cutting details. **Sheet layouts** draws only the selected sheet/board, with
  previous/next and direct selection. **Needs attention** gives paged explanations
  and inspection/settings links. Summary counts explicitly distinguish pieces
  from sheets/boards; material filters do not change named-scope totals.
- Owned cutting display snapshots reuse the existing accepted-report cache and
  guide aliases. They invalidate on session identity, revision and scope; no
  borrowed self-referential report structures or extra whole-project optimizer.
- Shopping omits generic workshop consumables. **Use supplies I already have…**
  edits checked quantities while retaining order/receipt records. Historical
  order editing and allocation remain under Project → Advanced tools. Prices
  show supported currency symbols in ordinary shopping, price inputs and the PDF.

## Verification

The automated checks exercise cache reuse/invalidation after edits, undo, scope
changes and replacement sessions with equal document identity/revision. Physical
counts reconcile mapped + bulk + excluded demand; limited-stock checks verify
that only the selected map is rendered and excluded instances do not receive
ready-piece labels. Assembly selection keeps the same bounds and dimensions.

Recent-file regression covers an initially absent preferences directory, 12-entry
limit, deduplication, unsuccessful opens, unsaved replacement prompts, cancellation,
new documents and successful reopening. Supply editing is exercised with actual
UI button input and Session operations: checked quantity changes, order/receipt
values and source survive save-format round-trip, and explicit correction works.
Physical supply facts remain outside design Undo, as established by ADR 0001.

Native audit: **16 successful walkthroughs**, 1000×700 and 1600×1000, **258 input
attempts and 162 captures**. Modes: diy-cleanup, diy-recents, cutting, plans,
diy-house, catalog, rooms and files. These are scripted workflows and selected
visual inspections, not a claim that every control in the product was tested.
Inspected the project/menu/settings and recent-file flow, small-window navigation,
shopping/existing supplies, assembled cabinet previews, batch pages and real-house
sheet views. Fixed a discovered narrow-toolbar overlap that blocked Shopping.

Artifacts (ignored local output): `output/ui/diy-verified/`. Reproduce using
`cargo build --locked --bin sawdraft --examples`, then:

```sh
python3 tools/run_native_audit.py --modes diy-cleanup diy-recents cutting plans catalog rooms files --widths 1000 1600 --jobs 2 --output output/ui/diy-verified
```

The opt-in `diy-house` mode additionally requires the isolated copy at
`output/pdf/density-house-source/house.cabinet.json`. It never opens the live user
file for writing. The original House-Main SHA-256 remains
`8d05d7b5e4f55a47a66537a00dd5b75f11c39ba14fff9175833212679ae14876`.

## Measured responsiveness

The isolated real house has **97 cabinets** and **93 sheet layouts**. Debug native
UI timing (software-rendered virtual display, two audit processes in parallel):

| Action | 1000×700 median / p95 | 1600×1000 median / p95 |
| --- | --- | --- |
| Cut list entry + scrolling, after initial calculation | 1.77 / 3.45 ms | 3.79 / 5.59 ms |
| Next batch page | 2.12 / 3.97 ms | 4.64 / 5.66 ms |
| Selected sheet | 1.45 / 3.11 ms | 2.07 / 3.96 ms |
| Cabinet guides + scrolling | 10.95 / 13.79 ms | 11.89 / 20.08 ms |

Cold Cut List calculation was **663 / 667 ms**. Timings measure the app's UI update,
not total OS input/display latency. No before/after speedup ratio is claimed; these
measurements establish current behavior on this project. Optimization still runs
when accepted geometry/materials/scope changes. Ordinary scrolling reuses it.

Exported USD, GBP and EUR sample packets; extracted symbols and inspected the GBP
shopping page (`output/pdf/diy-currency-*`). Existing PDF styling is retained.
No source project, schema, construction dimensions or optimizer strategy changed.


Final `make verify` passed: **581 all-feature / 353 headless tests**, formatting,
strict all-target Clippy and optimized release build. Python audit runner syntax
and `git diff --check` pass. Existing uncommitted work was preserved. No commit,
push or release publication was performed.
