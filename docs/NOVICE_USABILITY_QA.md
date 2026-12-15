# First-time-user usability audit

2026-11-27 · original application baseline `c43e060` · Linux native eframe app

**2026-11-28 follow-up:** All six findings were addressed in TICKET-037. The
original observations below remain as reproduction evidence; implementation and
retesting results are recorded at the end.

## Assessment

The visual designer is appealing and the three destinations are understandable.
The app still assumes too much knowledge of its setup and validation model. A
newcomer can get cabinets onto a wall, but can encounter contradictory fit advice,
inconsistent dragging and checks without a clear route to resolution. These are
focused interaction problems; this audit does not recommend another redesign or
adding features.

This was a developer-operated exploratory pass simulating an inexperienced user,
not a study with independent novice participants. Actions were chosen from native
screenshots, without widget IDs or looking up the intended workflow first. Source
and captured JSON were inspected afterward to confirm causes. The audit includes
wrong turns, missed menu targets, changing a choice, deleting and undoing.

## What was exercised

- **1000×700:** genuinely empty project; Plans and Shopping before design; Room
  measurements; enter `10 ft`; add and resize a wall; choose/add/resize cabinets;
  change fronts; duplicate until full; fill the suggested remaining space; inspect
  checks; Undo; keyboard Delete; replace an opening with a dishwasher; swap it with
  a cabinet; add/move an upper; cabinet guides; cut list and missing parts;
  inspection/edit return; Shopping/review/prices; file menu; Preview; wall settings.
- **1600×1000:** reopen the captured project as an isolated scratch design; repeat
  quick versus incremental upper dragging; compare Shopping and its price-review
  action at the larger size.
- 92 action commands at the smaller size and 12 at the larger size produced **106
  captures**, including initial states. Commands include pointer moves, typing,
  scrolling and keys, rather than 104 separate user tasks.
- Temporary state directories isolated automatic recovery from the user's files.
  Both native audit processes exited normally. The real OS save picker, recovery
  decisions, PDF layout, Windows and a physical build were not tested this round.

## Findings, in recommended order

### 1. High — “Fits” can lead directly to “outside the room”

**Reproduce:** fresh project → Room measurements → width `10 ft` → Add wall →
change its default 144-inch length to `10 ft` → add three 30-inch bases → click the
remaining lower opening → choose a three-drawer cabinet. The app sizes it to
29½ inches, labels that the maximum width that fits and enables **Add here**.
After adding, Project checks reports that its envelope extends beyond room bounds.

The captured project confirms room width 120, wall length 120, wall X 12 and the
last cabinet at offset 90 with width 29½. Its right edge is therefore 131½ inches
in room coordinates. Wall position is behind **Wall settings → Name & fitting →
Room position (advanced)**. The beginner only sees a cabinet inside the drawn wall.
The calculation layer does flag/block that cabinet; this finding is contradictory
setup/fit guidance, not evidence that it silently releases a valid cut list.

**Change:** align ordinary wall creation and fit feedback with the room constraint.
Explain an invalid placement before offering a green fitting result, with a direct
correction. Do not solve this by suppressing the room-boundary check.

Evidence: 1000 `030` (offer), `032` (error), `092` (hidden Room X).

### 2. High — a quick first drag movement can lose the cabinet

**Reproduce at 1600:** from capture `000`, press inside the upper at (569,422),
move directly to (693,422), release. The cabinet does not move (`003`). Repeat
from the same point with moves through (594,422), (635,422), then (693,422): it
moves and snaps above the base (`008`). The same quick/incremental difference
was observed at 1000 (`051–066`).

Source confirmation: `src/ui/elevation_view.rs` chooses the drag source using the
current pointer hit on `drag_started()`. If the first movement is outside the
original cabinet, no cabinet source is captured. A smooth scripted drag staying
inside the source on its first movement misses this problem.

**Change:** capture the source from the press origin, retaining existing snapping,
swap and cancellation behavior. Add an actual-input regression whose first move
leaves the source rectangle, alongside the existing gradual-drag case.

### 3. High — Shopping's content gets crowded out at the supported small size

At 1000×700, the fixed title, scope, summary, warning and unresolved pull-bolt card
occupy almost 600 pixels. The actual list scrolls through roughly **100 pixels**.
After scrolling, one hardware row is visible with its group heading above the
viewport (`082–083`). Opening Review items consumes another fixed region; clicking
its Add price produced no visible price field (`077–078`).

At 1600×1000 the same screen has enough room for several rows, and Review → Add
price visibly opens and scrolls to the appropriate field (`009–011`). This is a
small-window failure, not a universally nonfunctional price button.

**Change:** let summaries/checks scroll with the content or collapse them as the
list becomes the active task. Keep only compact essential context fixed. The
selected price field and a useful portion of the list must remain reachable at
1000×700, including with review open.

### 4. Medium — adding a cabinet starts with configuration instead of choices

**Add cabinet** initially shows fitting arithmetic, a fitting-allowance button,
room doors/windows and a disabled Add here. Cabinet choices are behind another
**Choose what goes here** button. That popup changes position between top and
lower-right contexts, causing a missed click in this exploration (`011–013`,
`026–030`, `037–040`). The eventual preview is colored rectangles rather than
the illustrated cabinet front the user is choosing.

**Change:** show the cabinet/appliance cards immediately, followed by width and a
stable preview. Retain useful automatic sizing and disclose fitting explanations
when needed. A cabinet-add action should make cabinet choices the obvious first
step.

The adjacent setup has a similar ordering issue: **Room measurements** opens a
panel with organization controls first; room measurements require scrolling at
1000×700 (`004–007`). Open that action at the measurements it promises.

### 5. Medium — checks identify trouble but do not reliably lead to its fix

The first default cabinet immediately gives four project checks, led by prototype
attachment language (`016–017`). With three cabinets and an appliance there are
18. Design-fit problems, build confirmations and optional price entries compete
for attention.

A concrete dead end: Cut list → Review before cutting → missing adjustable shelf
→ Inspect part. Inspection says “resolve related issues before cutting” without
the specific shelf reason or its remedy. Show details displays whole-project
checks starting with the dishwasher. Edit controlling cabinet inputs opens the
ordinary upper editor, without taking the user to a shelf setting (`070–075`).
Shopping review starts with missing prices before construction problems (`077`).

**Change:** lead with the selected item's reason and a direct relevant action.
Separate design corrections, required before-building decisions and optional cost
completion. Preserve real readiness restrictions and incomplete-total notices.

### 6. Medium — generated names stop matching the cabinet

Changing **Fronts: 3 drawers** to **Drawer above doors** changes the artwork but
leaves the name **Three-drawer cabinet**. Duplicates become “Three-drawer cabinet
copy” and “copy copy”; Plans/cut rows carry those misleading names (`022–024`,
`070`). This weakens identification precisely when the user leaves the designer.

**Change:** update automatically generated names with the selected layout while
preserving deliberate user names. Give duplicates a short, distinct identity.

## What worked well

- The Design / Plans / Shopping destinations made sense without reading a manual.
- Cabinet and appliance cards, once found, communicate their choices clearly.
- `10 ft` input converts correctly to 120 inches.
- Fixed Duplicate/Delete buttons are easy to find. Keyboard Delete removes the
  selected cabinet and preserves its opening; Undo restores the previous state.
- Swapping a 24-inch dishwasher with a 30-inch base worked with a gradual drag.
- Clicking the space above bases offers uppers; upper artwork and bottom pulls are
  clear. Preview removes editing clutter and has an obvious Back to design action.
- Shopping explicitly names the whole-project scope and shows sheets and board
  feet separately. The table's material and Used for columns help.
- The unsaved-file menu clearly says Save will ask for a filename/folder and
  explains what Save As does. No additional recovery claim is made from that menu.
- Missing cut parts and incomplete buying totals are explicitly disclosed.

## Evidence and next pass

Native PNGs and exact matching project snapshots are retained locally under
`output/ui/novice/1000/` and `output/ui/novice/1600/` (ignored generated output).
The original scratch runs are `/tmp/sawdraft-novice-1000` and
`/tmp/sawdraft-novice-1600`. Capture numbers above refer to `explore-NNN.png` and
`explore-NNN.cabinet.json` in the named size directory.

No production behavior changed in this audit. The native developer harness gained
an interactive coordinate mode so future exploratory passes need not depend on
known widget IDs. Its GUI build, formatting and strict example Clippy passed.
The previously recorded full application suite was not rerun for this tool/docs-only
change. These were open findings at the end of the original audit; see the implementation follow-up below.

After focused fixes, repeat the same beginner goal from an empty project: measure
one wall, add several cabinets and an appliance, rearrange, delete/refill, inspect
one cabinet, understand what cannot yet be cut, then read quantities to buy. Judge
success by whether each screen explains the next action, not just whether the
operation can be completed by someone who already knows its controls.


## Implementation and repeat testing — 2026-11-28 (TICKET-037)

All six original findings were addressed without changing project/cabinet schemas,
joinery recipes or purchasing arithmetic.

| Finding | Implemented behavior | Repeat evidence |
| --- | --- | --- |
| Room versus wall fit | One installed-envelope predicate is used by layout and engine. New GUI walls start at X=0 and their default length respects a shorter measured room. An invalid existing placement disables addition and offers a wall-position/room-dimensions dialog. Loaded walls are never silently moved. | Input regression recreates the rejected 120-inch room with X=12, then explicitly corrects X=0. Fresh native 1000 captures 001–017 measure/add/fill 120 inches without the former placement error. |
| Quick drag | Cabinet, appliance and opening sources are hit-tested at the press origin, rather than where the first movement lands. | Native 1000 captures 028–030 swap the dishwasher with a wider cabinet; 036–038 move the upper to 24 inches. Native 1600 001–003 repeats the upper move. Input regression verifies quick dragging and undo at both sizes. |
| Shopping viewport | Only the title/actions stay fixed. Scope, summaries, checks, supplies and BOM share one scrolling body. Expanded price rows retain their scroll target until visible after layout settles. | Native 1000 047 shows several complete rows; 048–050 edits a price; 052 shows $340 from four sheets at the synthetic $85 price; 053–054 checks Review → Add price after scroll settles. Native 1600 004–007 checks list/price visibility. |
| Finding cabinet choices | Cards appear immediately in the insertion dialog. Change reopens the inline grid instead of a relocating popup. Real cabinet-face art is used in the preview, with room for its caption. Detailed fitting arithmetic is collapsed. Room dimensions precede organization controls. | Native 1000 001, 005–006 and 031–032; final preview checks at both sizes in return-and-preview 006–007. Other layouts retains bookcases, reserved space and the existing double-vanity preset. |
| Understanding checks | Part inspection explains the relevant cabinet/part issue. An excluded shelf leads directly to its support product and drilling parameters. Shopping groups required checks by cabinet/item and places optional prices separately. Project check actions distinguish design corrections from decisions before building. | Native 1000 042–044, 052; native 1600 009–012. The support editor does not manufacture verified inputs or release the shelf merely by opening it. |
| Matching names | Insertion and the editor share the five ordinary front recipes and generated names. Changing fronts updates recognized default names. Duplicates receive available short numbered suffixes. Other user labels are retained. | Native 1000 010–014; operation tests exercise all layout pairs, duplicates/collisions, custom names, save/reload and undo. |

The second exploratory walkthrough found **one additional issue**: leaving part
inspection for Design could retain a calculated-part selection and show an empty
ordinary inspector. Returning to the elevation now selects that part's owning
cabinet. This was verified with actual input and final native captures at both
sizes: `return-and-preview/{1000,1600}/explore-005.png`. The corresponding saved
project snapshots equal their initial snapshots exactly.

The larger follow-up loads the project actually created during the smaller fresh
walkthrough; it is not a separately fabricated showcase. There are 55 captures in
the 1000 walkthrough and 15 in the 1600 follow-up, plus 8 final return/preview
captures per size. Exploratory actions include misses and wrong turns; these counts
are screen states, not independent user participants or successful task counts.
Matching PNG/JSON evidence is retained locally under:

- `output/ui/novice-fixed/walkthrough/{1000,1600}/`
- `output/ui/novice-fixed/return-and-preview/{1000,1600}/`

An initial retest exposed a deep price row whose scroll target was consumed before
layout settled; retaining it until visible fixed that regression. Visual inspection
also caught a preview caption crossing the cabinet image; caption space is now
reserved. Old rotation fixtures were given explicit adequate room dimensions,
rather than weakening the shared room-bound rule. The legacy vanity regression
still passes through its actual Other layouts route.

The architect reviewed the shared geometry/name boundaries and found no remaining
blocker. The names helper guards unsupported multi-section inputs. An unavoidable
compatibility limit remains: a manually entered name exactly matching a generated
label/suffix is treated as generated during a later layout change; no persistent
automatic-name flag or file migration was added.

`make verify` is the final check: formatting, strict all-target/all-feature Clippy,
**384 all-feature tests**, **257 headless tests**, and optimized release build.
The release's native launch/elevation capture is checked separately. This is Linux
software/visual testing with isolated recovery state, not independent human
usability validation, Windows testing, an OS save-picker exercise, a PDF redesign,
or a physical construction test. Real hardware and installation checks still
require the user's product/site information.
