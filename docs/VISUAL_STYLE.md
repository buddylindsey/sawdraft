# SawDraft visual style

The approved walnut Shaker concept in [the reference image](design/simple-cabinet-designer-walnut-shaker.png) sets the direction. The implemented Design screen is the baseline for new elements: warm surfaces, tactile cabinet fronts, strong readable outlines and clear green actions. Preserve the simple Design → Plans → Shopping journey.

## Shared appearance

[src/ui/appearance.rs](../src/ui/appearance.rs) owns the native palette, text families and density. Reuse its tokens and helpers when adding controls or drawing elements; extend that module when a shared role is missing. Keep a new element consistent with its neighbors before introducing a new visual treatment.

| Role | Treatment |
| --- | --- |
| Canvas and panels | Warm `PAPER`; quiet whitespace and restrained dividers |
| Fields and buttons | Light `CONTROL`, `BORDER` outline, gently rounded corners |
| Headings and dimensions | Dark `INK`, actual bundled bold type |
| Main action and active tab | Solid `GREEN`, white text |
| Selection | Strong green outline plus the selected object's name and editor |
| Secondary action | Light surface and outline; green when related to creation/duplication |
| Destructive action | `RED` text/border with a pale red surface and a direct label |
| Cabinet faces | Restrained walnut texture and dimensional Shaker rails/panels |
| Window | Warm light frame, soft `GLASS`, dark outer contour; green when selected |
| Pass-through doorway | Empty paper interior, jamb/header outlines, strong outer contour; green when selected; no leaf, handle or glazing |

Green communicates action/selection. Construction readiness uses the existing explicit issue messages; a pretty cabinet does not indicate verified fabrication or installation.

## Hierarchy and density

Design gives most space to the elevation. Keep the labeled Room → Wall/Island navigation, contextual wall/island length, ceiling and Add actions above it. Use prominent bold titles and dimensions, ordinary readable labels, and smaller muted helper text. Primary actions and tabs have generous click targets; secondary settings belong in the contextual editor or a disclosure.

The inspector shows a cabinet preview beside its main measurements, then fronts and optional detail disclosures. Keep Duplicate/Delete visible at its bottom. For ordinary drawer/door cabinets, label the front-recipe selector Replace cabinet layout beneath the dimensions and state that width, height, depth and position are retained; keep all five choices readable in the popup. Use the same control shapes, typography and color roles for windows, appliances and future objects.

Plans, Shopping, dialogs and detailed forms use the compact variant of the same appearance. Shopping uses grouped BOM tables with named items, explicit buying units, use notes and optional detail panels. Favor named sections and useful totals over decorative cards. Keep the three main destinations stable.

## Elevation drawings

Render actual editable geometry. Cabinet width, front proportions, window location and free openings come from the accepted project. Texture, highlights and schematic frame widths are visual finishes; they must not create parts, change material selections or imply a measured casing/clearance.

Upper-door pulls sit near the lower edge; their drawn placement is schematic and does not specify drilling. Center width labels on their guide spans, separate colliding labels into rows and keep the run length/ceiling labels inside the canvas. Label each identical horizontal span once, including an upper over a refrigerator. Keep the wall-height caption left of its guide so it cannot cross window dimensions. The ceiling caption may move horizontally or use another lane to avoid the total-width caption.

Use `DRAWING_STROKE` for strong object contours and `SELECTED_STROKE` for selection. Window frame, sill and reflected light stay inside the measured opening. Appliance silhouettes use restrained metal/glass, recognizable controls and their real opening envelopes. `src/drawing/appliance_art.rs` owns shared schematic face details for screen and printed elevations; the native adapter adds metal shading and readable labels. Cooktops are thin edges with knobs and a caption above the strip. Thin pointer targets may be expanded without changing measured geometry. Hoods show a chimney/canopy within their full installation envelope. Keep fit/error feedback and Add/Cancel visible beneath scrolling forms, and bound long elevation titles so controls remain separate. Countertops use the selected run color/thickness and actual cabinet tops. Sink/faucet symbols remain schematic; the sink editor provides a small measured top view. Its existing four-pane schematic is illustrative; the software does not yet specify window products or frame construction. Keep free space, appliances, wall openings and cabinets visually distinct.

Retain readable names, dimensions and selection cues when the window is small. Shorten long labels visually and preserve access to full values. Printed fabrication drawings remain clean, dimensioned and readable in monochrome; walnut texture and glass shading are Design presentation.

Preview is a quiet presentation state of the same elevation: no dimensions, captions, add-space markers, selection highlights or editing panels. Keep Fit/zoom/pan and one clear green Back to design action available. Preserve the underlying design, selection and editing preferences; printed plans retain their measurement detail.

## Checking a change

Compare the actual native application with the approved reference and the current Design baseline. Inspect both 1600×1000 and 1000×700, including long names, selected/unselected objects and open editors. Primary actions must fit, details must scroll deliberately, and labels must not collide. Exercise any affected selection/editing workflow; rendering alone must leave the project, revision and quantities unchanged. Record actual screenshots and checks in [SIMPLE_DESIGN_QA.md](SIMPLE_DESIGN_QA.md).


## Shopping

The approved [Shopping concept](design/shopping-concept.png) sets the visual target. Use the shared `SAGE` summary/table header fill, warm `ROW` tint, `AMBER` review banner and `AMBER_INK` caution text from `appearance.rs`. Keep bold quantities first, actual material/product specifications, concise use notes and aligned costs. The printer action is solid green; category illustrations and approximate material swatches are embedded in `assets/shopping/supplies-atlas.png` and selected centrally by `shopping_art.rs`. [Asset provenance and prompt](../assets/shopping/README.md) define their illustrative role. Icons and color never change saved material choices or substitute for an item name/SKU. A future wood-selection surface is separate from these cues.

Shopping has a full-width list, actual representative elevation, a single named scope selector with a readable full scope path, and sheet/board-foot/cost totals. Retain plain missing-price versus unresolved-requirement feedback. Row/chevron expansion carries purchase explanations and price editing; the default surface has no inherited cabinet construction editor or production dashboard. The compact Enter prices window follows the same palette and explicit selling-unit labels. Keep the default three-tab journey and preserve Design context on return.


## Plans

The approved [Plans concept](design/plans-concept.png) supplies the composition: a strong Build your cabinets heading, Cabinet guides / Cut list, explicit scope and green printer action. A warm identifying strip shows the actual Shaker front and separates installed, box, kick-plate and frame-front dimensions. Keep the guide full width without inherited properties. Six stable section positions use original small wood/hardware vector icons, sage selection and green outline; absent assemblies are disabled.

Cabinet guides lead with cut quantity, raw size, material/thickness and grain. A selected table row connects to machining and assembly: green identifies all matching selected pieces; quieter outlines retain the other members. On wide windows the assembly view sits beside the table; narrow windows stack it after machining. Use a compact identifying strip with actions beside the chooser. Keep table material names bounded with full hover text and preserve every physical part alias.

Machining uses exact stored operations and finished-edge references after any blank allowance is trimmed. Show face/reference/size/depth next to the part drawing; supported case/drawer groove close-ups remain direct. Do not turn jig instructions, edge grooves, both-end tongues or unmodeled hole patterns into invented face cuts. Keep exact metric dimensions when an ordinary inch fraction cannot express them. Longer method notes are secondary. Part inspection, unresolved checks and saved physical work remain accessible. Joinery revisions are separate construction decisions; the interactive guide and existing printed packet share the calculated parts and sheet classification.


## Printed build kit

The ordinary workshop PDF opens with an illustrated categorized shopping list:
sheets, hardwood board feet, measured boards and named hardware. Show explicit
purchase units, cost completeness and held-piece counts. Use the existing shopping
atlas as illustrative category/material cues. Put exhaustive cabinet indexes,
buying checks, exact material details and held lists after the cabinet drawings.

Build pages use warm wood, sage section bands and charcoal dimensions/labels.
Do not put green lettering over walnut. Compatible rails and stiles share an
assembled frame drawing with cut dimensions alongside it; keep the matching panels
and spacers nearby. Full labels identify left/right/top/bottom members, and equal
frames share counts. For supported centered tongues, show a dimensioned side
profile with both tenon lengths, tongue thickness and between-shoulder length.
A conventional break shortens long rail drawings so their ends remain readable.
Derive tongue thickness from finished stock minus the two recorded cheek cuts;
never infer a joint from appearance or assign a default to unknown machining.
Face-frame joints retain their separate recorded method.

Matching braces share a dimensioned flat blank and separate top/rear placement
views. Other cuts pair a dimensioned blank with a quiet assembled position view.
Use direct labels where they fit, never crossing leaders. When parts coincide in
projection, retain one readable locator and every physical key below the drawing.
Nominal stock names (3/4 plywood, 1/4 plywood, 4/4 hardwood) stay concise; distinguish
multiple materials sharing a name. Exact actual stock details remain in the legend
and machining reference. Nominal naming never changes a calculated dimension.

All dimensions and placements come from source geometry. Rail cut lengths include
tenons; they are not the visible span between stiles. Retain separate cuts when
parts need trimming/planing, unequal counterparts or mixed readiness/allocation.
Matching blanks may share a row despite different machining only while every key
and its complete machining recipe remain available in the reference. Preserve
handedness, grain and shared ownership. Shared pieces are cut once under their
owner; consumers reference those same keys. Held pieces remain explicit and are
excluded from released paper labels.

Introduce each wall or island with one elevation page immediately before its
first cabinet guide. Name the room/wall, show the actual scoped layout with the
same cabinet aliases, and list the upcoming build keys. Show both island faces on
that one page. Reuse the shared elevation geometry, including appliances and
openings; remove editing gaps and dimension clutter. Use readable paper badges
for cabinet keys. An empty wall without build sheets gets no divider. Angled 3D
views are a separate future feature, not part of the current export.

Flow subassemblies, frame kits and plain cutting rows through shared pages within
each cabinet. Keep cabinet boundaries, room/wall identification and section
headings, with readable type sizes rather than shrinking text to pack more in.
Allow extra height for finished-size exceptions and longer frame-key lists.
Consolidate identical checks into one closing table with affected cabinet aliases;
group held-part reasons with all affected physical keys. Never merge away a
readiness difference or imply that held pieces are released for cutting.

Export four clearly named printouts: the main workshop guide, cut maps, paper part
labels, and the exact machining reference. The latter retains grooves, depths,
reference edges, hardware and assembly methods. Paper labels are cut-out sheets,
not a promise of alignment with commercial adhesive stock. Include raw dimensions,
material/thickness, cabinet key, room/wall and revision. Full labels such as B01-CL (case left), B01-FF-SL (face-frame left stile),
B01-DF1-SL (drawer front 1, left stile), B01-DB1-L (drawer box 1, left side),
B01-DO1-RT (door 1, top rail), B01-SH1 (shelf 1) and B01-BTF (top front brace)
come from one whole-project AliasMap shared by the app and every export. Drawers
and doors number in project front order; drawer boxes/fronts share their number.
Unknown/custom parts retain unique Pnn fallback labels. These are revision-bound
presentation labels, not persistent IDs. Old Pnn paper labels must be reconciled
against the native-id mapping in aliases.csv before mixing packets.
After design changes, compare or relabel already-cut pieces.

## Cut list

Keep the Plans shell, named scope and green printer action. Use **Batch cut list**, **Sheet layouts** and **Needs attention**. Plain totals distinguish cut pieces from stock quantities. Amber announces excluded quantities once, with a review action. Material filtering never changes the scope totals.

Batch rows lead with count, raw W × L, actual thickness/material and short part names. Bound the list to ten size groups per page. Full physical labels, grain, finishing dimensions and map links belong under Labels & cutting details. Excluded pieces use eight groups per page with direct inspection/correction links. Preserve exact measurements and whole-project part aliases across scopes.

Render one selected stock map only, using previous/next and a named selector. Actual geometry, full keys or local numbers with a matching legend, grain arrow, dimensions and leftovers remain available. Use a shorter diagram at minimum window height so its outline fits; the legend can scroll or expand. Cached display data must be owned, keyed by accepted session/revision/scope, and must never reference borrowed data inside itself.

## Open bookcases

The [approved bookcase concept](design/bookcase-concept.png) extends the same walnut and green visual language. Recessed walnut backs and actual shelf thicknesses expose the open interior. Draw the accepted geometry, including separate box seams and one floor plinth; do not add decorative books or fictional shelves. First select the whole assembly, then a shelf. Outline all case modules for whole-bookcase selection; use the same green selection for a selected shelf. One contextual header/Close action and fixed Duplicate/Delete actions keep the small-window inspector usable.

## Crown / top finish

The [approved three-profile study](design/crown-styles-concept.png) extends walnut Shaker fronts with restrained square stepped, angled and soft cove top finishes. The selector includes a clear None option and small original vector profile previews. Share the same style-band geometry between the selector, native elevation and printed elevation; the profile drawing is illustrative, not a milling template. Render above the actual case, inside its top/ceiling envelope. Horizontal walnut grain and restrained contour/shadow lines distinguish steps, a planar angled face and a concave cove. Crown click selection returns the owning upper/bookcase editor. Keep height/projection in that contextual editor, retain ordinary scrolling and fixed Duplicate/Delete actions at both supported sizes, and leave Preview free of editing annotations.

Shopping shows provisional crown trim in a warm outlined section with named style, cabinet and estimated linear feet. Existing buying totals remain explicit about exclusions. Do not represent a profile as plain sheet stock or give a fabricated price/machining instruction.

## Everyday usability cleanup

Use two stable Design toolbar rows: room/wall selection with Room settings and + Wall/Island dropdown, then wall length, ceiling, Add cabinet, Add opening and Wall settings. The cabinet name is one editable heading. Keep one set of dimensions/actions, direct Drawer sizes & style, View all sides & parts, Position, Construction & hardware and Custom layout sections. Occasional additions belong last under Add above this cabinet. Short collapsed kick-plate headings keep the inspector width stable; status and inheritance explanations belong inside. Never nest the complete old cabinet editor in this inspector.

The insertion chooser groups small illustrative wood/appliance tiles under Cabinets, Appliances and Other layouts. Explain the right-end fitting allowance adjacent to available width, and call a fill-to-maximum action Fill this space. Material settings use their own focused window, separate from Enter prices; show actual material names and assignments and the preview-color distinction. Review headings describe build decisions while retaining full evidence/exclusion explanations. Native cutting uses the selected display units and an explicit approximation/precision note without rounding calculated geometry.


Deeper editors follow the same compact inspector in Design and all-side inspection. Keep fixed whole-cabinet Duplicate/Delete actions, a clear Back to task path and named part references/materials. Wall fit is a short band/free-width summary with Fitting settings; the former gap-management form is retired. Group wall settings by measurement purpose. Custom fronts/shelves use type/position headings and readable Remove actions, with explicit measurement datums. Use object and material names in selected controls; a single available construction method is a label, with Customize construction available. Keep source JSON in explicit Advanced tools and label global checks as project-wide. Small appliance labels truncate on one line rather than splitting words into fragments.


## Room organization

Use Room for the physical room and Wall/Island for its independently edited elevations. Show the area kind beside its name, keep direct + Wall/+ Island actions visible, and show room measurements first, followed by the room's named areas in Room settings. Retain full names on hover when a selected label is shortened. Report scope uses the same everyday labels; internal Run IDs and saved names are preserved.


## Recovery choices

Keep recovery as one compact comparison: why it appeared, saved filename/project,
automatic copy and useful change highlights. Place the decision buttons and short
keep/delete explanations outside bounded scrolling content. Exact internal paths
and additional differences belong in disclosures. Do not imply that a crash was
detected or that an automatic copy is necessarily newer or preferable.


## First-time-user follow-through

Insertion shows cabinet/appliance cards inline immediately. A chosen item replaces
that grid with its real cabinet-face preview and dimensions; Change reopens the
same inline grid. Keep the width, Add/Cancel and a short available-space summary
clear. Detailed fitting arithmetic is a disclosure. Reserve caption space above
preview artwork.

Shopping keeps the title/actions fixed and scrolls the scope, summary, readiness
review, supplies and BOM together. An open price row stays targeted until its
fields are in view after expansion. Required checks are grouped by cabinet/item;
optional cost completion is separate. Part inspection leads with that part's
reason for exclusion and the relevant settings action. These presentation choices
do not mark unverified construction as ready or include missing items in totals.


## Control relevance and feedback

Keep one basic editor for the selected object; disclosures add specialized inputs
instead of repeating name/size/delete fields. Show hardware and sizing locks only
where they apply. A disabled action needs a visible reason or hover explanation;
remove Customize/Reset actions when there is nothing to customize/reset. Pair
repeatable installation records with a scoped remove action and preserve Undo.
Menu actions that open a dialog/destination must close their originating menu,
including actions inside disclosures. Show validation failures beside the action
that needs correction. Label export actions for the files actually produced.
See [the control audit](CONTROL_AUDIT.md) for the inventory and retained shortcuts.


Catalog lists use one searchable list of compact, individually expandable entries,
with counts and Clear search. Truncate long entry headings within the list width
and retain the full name on hover. A focused product route opens that product
without requiring search. Newly created entries reveal the editable name; blocked
removal reveals its explanation. Catalog cleanup uses the shared Session preview
and guards rather than erasing references in the GUI.

When the elevation canvas is narrower than 850 logical pixels, give its named
heading a separate line above the view/check controls. Preserve the single
Room → Wall/Island navigation row at the supported minimum window size. The
selected area's name takes priority over repeating a Wall/Island prefix in its
selector; menus and settings still identify its kind.


## Multiple cabinet selection

Ctrl/⌘+click toggles whole cabinets in the active elevation. Outline every selected
cabinet with shared GREEN/SELECTED_STROKE. A compact selected-count heading and
named size cards replace individual dimensional editors while several are selected;
clicking a name returns to that cabinet. Keep Duplicate selected (green), Delete
selected (destructive) and Clear selection visible at the inspector bottom. Place
batch errors inside this panel, beginning with whether anything changed. Preview
hides these controls and outlines but retains the transient selection. Do not imply
bulk parameter editing or group dragging through this panel.


## Upper height and insertion feedback

Managed small-top height stays contextual to a selected two-piece upper: one exact
Box height, its inheritance source, compact green-outline Apply to room/project
buttons and a local reset when applicable. Wood and glass fronts use identical box
height geometry; retain actual width and front proportions. Refrigerator uppers show
editable box height, automatic fit and the separately labeled extra opening gap.
Optional shared defaults remain below room organization in Room settings.

Keep Add/Cancel and placement rejection feedback outside insertion-form scrolling.
Retain entered measurements and explain the local constraint. Every wall/island is
independent; there are no room-positioning modes, toggles or separate-elevation repair
buttons. Do not depict legacy coordinates as a measured floor-plan arrangement.
Older ambiguous site records remain discoverable in Room settings with a direct
assignment action and exact retained measurements. Linked-fridge Above floor and
extra-gap fields reflect the same accepted geometry, with no ineffective independent
mount, height-lock or island-face input.


The Room menu keeps **+ New room** in a visible footer below a bounded scrolling
room list. Reset popup sizing/scroll when the room collection changes, so a formerly
short menu cannot clip newly added choices/actions. Close the popup after selection
or creation. Retain the selected new room and its settings; Undoing room creation
returns navigation to an existing room.

## Island views

Keep Front, Back, Top down, Left end and Right end visible above the island canvas.
These are island-local views, independent of legacy room coordinates. Walls keep
their elevation workflow. Use the same green active controls, warm wood footprints,
muted blue appliances/sinks, quiet empty-space targets and strong outlines.

Top down shows mirrored opposing rows, double front-edge strokes, actual installed
envelopes, a nominal length and measured occupied depth. State that W/D include
fronts/panels. Keep short dimension labels readable inside narrow footprints, with
full hover values. Place the between-backs annotation above the rows, away from
small physical gaps. Overhead measures the visible overhead objects, not phantom
empty-row guides. Empty areas are placement targets, never fabricated stock.

End views use far-to-near ordering, actual depth/height, and calculated independent
kick-plate parts. Do not invent a solid plinth or decorative end panel. A selected
object opens its existing Details editor; Front/Back remains the drag surface.
Preview removes text, dimensions, reserved-space guides and editing targets.

## Miscellaneous elements

Keep TVs, fireplaces and custom room objects together under Misc elements in Add
opening and Other layouts. Reuse the compact add dialog and fixed Add/Cancel/error
actions with plain Width, Height, Depth and Bottom above floor labels. Their
contextual editor has the usual Duplicate/Delete actions without appliance-only
installation fields. TV uses a dark bezel and blue-gray screen; fireplace uses a
muted surround/firebox and small schematic amber flames; Custom element uses a
quiet crossed envelope. Shared vector art follows the persisted type and measured
envelope on screen and print. It does not add fabricated parts or specify products.
Room width/depth shortcuts stay beside Measured wall length in Wall settings.

Mirrors use the same Misc controls and selection treatment, with a quiet silver
edge, pale glass and two inset reflection bands. Keep all artwork inside the
measured rectangle and share it between native and printed elevation scenes.
The border is schematic; it does not specify or fabricate a frame or glass insert.

## Full-height cabinet builder

The Cabinets chooser includes Full-height drawers + doors. Reuse walnut Shaker
faces and exact box seams; outline all members in green when the assembly is selected.
Do not draw a countertop between its drawer bank and door boxes. The compact Add
form and unit editor lead with overall size, then drawers below and door boxes above.
Simple minus/count/plus steppers change counts. Keep one shared visible-front height
and a disclosure for individual bottom-numbered drawers. Box sizes & build views
provides physical-module inspection. Retain fixed Duplicate/Delete, deliberate
scrolling at minimum width and existing installation/ceiling/crown controls. Avoid
painting the group name over the ceiling guide; the inspector identifies the unit.

## Island copy and laundry

Keep Copy front to back / Align back to front adjacent to the visible island views,
with a plain reason when unavailable. Back matches front is a quiet disabled state;
never copy duplicate rows on repeated clicks. Explain any legacy wall-fitting change
before the action. Preserve named Front/Back/Top down views and actual dimensions.
Washer/dryer faces use shared inset controls, a round glazed door, and distinct
washer detergent drawer/dryer vents. Sizes and required installation reserves remain
editable data, separate from these illustrative details.


## Expandable options

Show a disclosure only when it has applicable controls or actual records. Avoid
one-choice wrappers: offer the double-vanity recipe directly in Other layouts.
Add above is contextual to bases/independent uppers; per-front hardware requires
a drawer or door; alignment targets share the selected island face. Keep rare
fitting/site/construction settings secondary to everyday sizes and position.
Opening an inspector section immediately reveals its first controls in its own
scroll area; closing does not initiate a reveal. Empty Plans progress/checks, map
remnants and purchasing notes do not create extra sections. Preserve real progress,
source details and exact machining references behind their purposeful controls.

## Project settings window

Keep General / Materials / Hardware / Construction / Saw & stock as stable task tabs. The
Materials landing view groups project and broad-type plywood families with role
choices, effective values and source labels; Hardware starts with the four project-default product choices.
Use plain Choose materials / Edit material details, Choose hardware / Product
catalog and Saw settings / Stock & offcuts navigation above the scrolling body.
These settings views have no accordion sections.

Material details edits one selected material, with actual versus purchase thickness
and bulk board-foot buying explicit. Multiple build methods use one named selector;
only that method's shared assignments/parameters are shown. Product and stock
catalogs use a warm searchable list beside one selected editor, green selection,
full-name hover text and the existing guarded Remove actions. Preserve the focused
shelf-product route and all manufacturer/source/package fields. Keep the centered
window body bounded and stable between pages, with a visible green Done action
outside its scrolling content. Browsing and selection never change saved data.


## DIY project navigation and assembled previews

Use a stable Project menu, with the project title separate (beneath SawDraft on
small windows). Keep the three destinations and Save unobstructed. Recent files
form a bounded list with project name, filename and full-path hover. All global
choices live in Project settings; Room and Wall settings stay contextual.
The arrow beside + Wall offers Add island, using a painted triangle rather than a
font-dependent glyph.

Native Plans assembly previews retain fixed assembled bounds when selection
changes. Highlight matching parts, including obscured members, without leader
lines or external label gutters. Put full keys beside the view and retain measured
machining detail. Shopping omits generic workshop supplies; checked existing
supply has a focused quantity screen. Historical orders remain in Advanced tools.
Use the shared currency formatter for normal shopping and printed prices.


## Plywood catalog definitions

Keep family setup in Materials → Edit material details above the existing physical
material editor. Use bounded named selectors with full names on hover, explicit
nominal and actual thickness fields, and scrolling variant rows. Family Apply/Cancel
and inline validation sit below the scroll viewport. Reserve footer space at the
minimum window size. Optional illustrative color fields use #RRGGBB (blank restores the default). Family Apply/Cancel and material Apply color/Cancel color edits buffer these presentation changes. Native elevations use role-specific colors with shared grain; hardwood remains independent of plywood. These swatches are not exact finish matches and never imply construction readiness.


Plywood defaults lead with five compact general rows visible together at 1000×700.
Each Part choices action reveals only its selected scope and scrolls to that editor.
Keep setup diagnostics below the core choices, bound names with full hover text,
and omit zero-count categories from the green Apply footer.
Plywood defaults use sparse buffered choices with inline logical-owner affected/custom
counts and fixed Apply/Cancel actions. Keep recipe fallbacks under Construction when
families govern plywood; hardwood frames remain independently selectable. Family
variants can create a distinct physical sheet draft with explicit name, nominal/actual
thickness, grain and allowance. No stock or price is inferred. Use the shared opaque
RGB picker beside optional hex text for family, sheet and hardwood appearance;
keep Apply/Cancel visible and omit edging appearance controls.

Cabinet Details has a compact plywood summary with the effective family/material
and source, Customize and buffered Use default. Optional part choices retain
separate drawer sides/bottoms and door/drawer panels. Use the shared compact form
spacing inside this editor, a bounded family selector with full-name hover, and
per-role provenance so a custom back does not imply a custom box. Keep the
existing Details scroll and fixed cabinet actions. Whole replacement clears part
exceptions; explain this beside the draft. Repair links are scoped to the selected
logical owner and open the existing catalog or stock editor.
Label the summary Boxes / shelves. Whole plywood shows the root general choice;
part selectors show explicit role choices, or Inherit when following a general
choice, with effective material/source below. Imported root/member material pins
use a display-only Custom material label and retain an explicit Inherit action.
Keep ordinary cabinet identity, dimensions, Replace cabinet layout and Drawer
sizes & style ahead of the plywood editor. Composite and component editors retain
their basic controls first. The compact Boxes / shelves summary includes the
material name on one bounded line. An unknown nominal specification gets a short
warning above the basic controls; detailed repair actions stay with materials.


Accepted plywood variants have a repeatable Sheet sizes & prices action; disabled
variants explain that Apply family is needed first. Reuse the stock editor with
an exact physical-material filter, named material/actual-thickness context and
+ Sheet offer. Keep contextual Apply offers/Cancel offer edits outside scrolling
content, with project currency and explicit unknown versus zero prices. This
editor buffers offer edits; its footer must say so only while that editor is
visible. Saw settings retains its ordinary immediate-edit wording and space.
Done or window close discards the offer draft. Existing stock-removal guards
remain in force, and removing an offer must not leave hidden input errors.


## Compact project navigation and microwave upper

Project menu/recent rows use short names and the containing folder. Long filename
labels truncate; recent rows wrap to retain their identifying details. Full paths
remain available on hover and through Copy file location.
Room-dimension shortcuts explicitly describe a one-time change to this wall's
length. The microwave-upper tile shows doors above a dark open compartment.
Elevation and plans draw actual cabinet panels, face framing and the divider;
no appliance illustration implies a verified microwave fit.
