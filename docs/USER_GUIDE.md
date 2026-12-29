# SawDraft

Design your cabinet runs visually, get illustrated building plans, and see what to buy. The everyday tabs are **Design**, **Plans** and **Shopping**. No production handoff, order or progress setup is needed to use them.

Open and recent-project choices submit valid active input and automatically save
the current design before opening the selected file. Incomplete input offers
**Fix it** or **Keep previous value**. A save failure keeps the design open with
**Try again** and **Save a copy…**; a successful rescue stays in the new copy.
An edited unnamed project needs a name through **Save As** before leaving.
A failed or cancelled Open keeps the current design and Undo history; valid edits
already saved remain saved. Repeated Save with unchanged contents
preserves distinct previous-save backups instead of filling history with
duplicates. Saving through a file link updates the target file and keeps the link;
the current file location then identifies that physical file.

**Project** contains New, Open, Save As, Project settings and a recent-project list. Recent projects show the saved project name and filename; hover for the full path. Clicking one follows the same automatic-save and ownership checks as Open. The list remembers up to 12 files locally, outside your cabinet JSON.

**Project → New project** saves valid current work, then asks for the new project’s name and folder using the same form as Welcome. The new file must be created successfully before its empty editor opens with fresh Undo history. Cancel keeps the current design; a blank name, existing file or creation failure keeps the entered fields for correction and retry. Only successful creation remembers the folder. Edited unnamed/demo work asks for its own saved filename first, separately from the new empty project.

When launched from Welcome, **Project → Close project** submits valid active input and waits for saving before returning to Welcome in the same window. Incomplete input and proposed changes must be resolved first; save failure keeps the editor open. An edited unnamed project asks for a filename, and cancelling keeps it open. A successful Save a copy rescue keeps you editing the new copy; choose Close project again when ready. Reopening a closed project starts a fresh Undo/Redo history. Direct-file and demo launches keep their standalone editor and do not offer Close project.

Closing the application window submits active input and waits for all outstanding saves before exiting, including in direct-file and demo launches. Normal success needs no save confirmation. Invalid input or a proposed change must be resolved first; a failed save keeps the window open for retry or saving a copy. Edited unnamed/demo work requires a filename, and cancelling keeps it open. Successful copy rescue clears the Quit request and leaves you editing the new copy; close again when ready.

You can run several SawDraft windows for different projects. Each file can be
edited in only one window at a time. If it is already open, choose **Cancel** to
keep your current project, or **Open separate copy…** and choose a different file
name. The copy contains the last saved snapshot; unsaved changes in the other
window are not included. Closing the owning project releases the file, including
after an application crash.

## Design the space

A **room** contains one or more **walls and islands**. For example, Kitchen can contain Sink wall, Range wall and Kitchen island; Library can contain three named walls. Choose **Room**, then the named **Wall** or **Island** beside it to change elevations. The room dropdown shows how many walls and islands belong to each room.

Use **Room → + New room** to create additional rooms. The room list scrolls while **+ New room** stays visible beneath it.

Use **+ Wall**, or its adjacent arrow → **Add island**, above the elevation to add one to the selected room. New areas receive distinct names such as Wall 1 and Wall 2. Rename them under **Wall settings → Name & fitting** or **Island settings → Name & fitting**. Every wall and island is an independent elevation, including in older projects. Cabinets and openings on a different wall cannot reserve space here; the two faces of one island still belong to that same island. Existing project names are preserved. The internal/save-file term for either kind is still `run`.

**Room settings** opens the room editor directly. Its **Walls & islands in this room** list shows the complete room organization; click an item to open its elevation, or add another wall/island there. Use **Room → New room** to add another room. Set room width, depth and default ceiling above that list. Enter the selected **Wall length** or **Island length** and **Ceiling height** above the elevation. A local 8-foot ceiling leaves other walls unchanged. Walls remain independent elevations; this does not automatically connect corners.

New walls start at the room width and inherit its default ceiling. In the selected
wall's settings, **Set this wall’s length from the room** offers **Room width**
and **Room depth**, each with its measurement. Clicking either copies that length
into this wall once; it does not link walls or change the room. You can enter any measured wall
length. These are starting sizes: changing a room does not resize existing walls.
Islands keep their own independent dimensions.


Plans and Shopping let you choose the whole project, one room, one named wall/island or one cabinet. Choosing Kitchen includes all its walls and islands. Choosing Sink wall includes only that wall.

Click **Add cabinet**, or click an empty area in the elevation. Choose an illustrated item under Cabinets, Appliances or Bookcase / space, enter its width, and add it. The fitting equation explains the right-end allowance; Change fitting allowance returns to the wall settings. Fill this space uses the maximum available width, not a standard cabinet size. You can edit the width first. A partial fill leaves the rest clickable. The target is the opening you selected; an invalid or stale target never redirects the cabinet into a different gap. Upper empty areas offer upper cabinets. Island faces use their own row.

Click a cabinet to select the whole cabinet. Its small editor shows width, height, depth and front arrangement. Repeated clicks keep that basic editor. **Drawer sizes** exposes individual front/box dimensions. **Position** contains wall offsets and clearances; **Construction & hardware** chooses the named building method and hardware; **Custom layout** edits doors, drawers and shelves. **View all sides & parts** opens detailed inspection and has a return action. Less frequent bookcase, cooktop and top-cabinet additions are under **Add above this cabinet**.

To change a base cabinet without rebuilding its space, select it and use
**Replace cabinet layout** beneath its dimensions. Choose 3 drawers, 2 drawers,
one trash pullout, drawer above doors, or doors only. Width, height, depth and
position stay the same; Plans and Shopping update for the new drawers/doors.
Undo restores the previous layout. If affected parts are already marked cut or
assembled, review the change before applying it. This selector is for a cabinet
with one full-width section; detailed multi-section arrangements use Custom layout.

**Duplicate** is beside Delete at the bottom of a cabinet’s editor. To work with
several cabinets, click one and **Ctrl+click** others (**⌘+click** on Mac). Clicking
again with the modifier removes a cabinet from the selection. All selected cabinets
have green outlines, and the editor lists their names and sizes. **Duplicate
selected** makes exact-size copies in available gaps on this wall/island face;
if every copy cannot fit, no copies are added. **Delete selected** leaves the empty
spaces. Each batch is one Undo step. Started work still requires the normal review.
Copies keep their own base settings, including no kick plate, and require fresh
sink/site installation checks.

Click one cabinet normally to return to its individual editor and drag behavior,
or use **Clear selection** / Escape. Preview preserves the selection while hiding
its editing controls. Changing destination, wall/room or island face clears the
multiple selection. Ordinary bases, sink cabinets, tall cabinets and independent
uppers support batch actions. Bookcases, supporting bases, built-in modules, upper
stacks and refrigerator-linked uppers keep their individual assembly workflows;
a mixed unsupported batch is refused in full. Ctrl+click selects whole cabinets,
not drawer parts or appliance/door/window records. Moving several cabinets together
is not part of this selection feature.

Drag a cabinet or appliance horizontally to move it into free space or swap it with a neighbor. A dishwasher and cabinet can exchange places even when their widths differ. Outlines preview all affected positions. Nearby installed edges attract within 16 screen pixels; edge/center alignment to other references uses a closer range. Applied panels and reserved clearances are included, so a required gap stays a gap. Hold Shift to bypass snapping. Reordering keeps dimensions, identities and independent kick plates. Reserved spaces, measured wall openings, locked/grouped cabinets and linked refrigerator assemblies remain protected. Automatic fitting keeps appliance positions fixed. Invalid drops leave the accepted design unchanged. Undo/Redo restore accepted design edits.

**Delete** stays at the bottom of the selected-cabinet editor. You can also select the whole cabinet and press **Delete** or **Backspace**, including with the editor closed. These shortcuts do not remove a cabinet while typing in a field, using a dialog or viewing Preview. Deleting leaves the space and neighboring offsets unchanged. Click that opening to put something else there. Adjacent free areas merge naturally; intentional reserved spaces remain explicit objects until you change/delete them.

Use **Add opening → Appliance…** for a dishwasher, refrigerator, upright freezer, range/stove, hood/vent, cooktop, wall oven, microwave, wine/beverage cooler, ice machine or custom appliance. Choose the type, set its size, position from the run start and **Bottom above floor**, then review the preview and fit message. This works even when all lower cabinet space is occupied. Selecting a base offers **Add cooktop above cabinet**; selecting a range offers **Add hood above range**. Click any appliance to edit its measurements. Duplicate and Delete stay at the bottom of its editor. Duplicate keeps its exact size and height, and places a copy in the first fitting space; Undo restores the change. A refrigerator copy does not copy its linked upper. Confirm installation details again for the new location. The clicked-space chooser has one Appliances list: Bases includes floor appliances, cooktops and wall ovens; Uppers includes range hoods/vents and microwaves. Both offer a custom appliance. There is no second More appliances list.

The cooktop is a thin surface preview with knobs. Its actual body, counter cutout, support and clearances need the selected product's details; a wall oven or microwave similarly needs an appropriate planned installation opening. Adding one does not automatically hollow out a cabinet, create ductwork or price/buy the appliance. Preset heights and dimensions are starting examples. Enter your product data in **Appliance details & clearances** before relying on installation fit.

For two-piece uppers, select either box and find **Small top cabinet height**.
Set **Box height**, then **Apply to room** or **Apply to project** to line up wood
and glass tops across that scope, including future additions. These actions replace
narrower height overrides. Different cabinet widths can make the doors rectangular;
the chosen box height remains the same. **Use room / project height** clears a local
exception. Room settings → Small top cabinet defaults also lets you edit or clear
inherited defaults. Lower boxes fill the remaining height beneath the top and crown.

For an upper above a refrigerator or upright freezer, click **+ Cabinet above fridge/freezer** in the empty area directly above that appliance. The app adds an upper matching its opening width and the height available to the ceiling allowance, then opens its editor. Width and depth remain editable. You can also select the appliance and use **Add cabinet above refrigerator** or **Add cabinet above upright freezer**. The target returns after Undo and disappears once linked; Preview hides it. The cabinet follows the refrigerator opening's top, so include the selected appliance's installation space in that opening's dimensions.

Windows, doors and pass-throughs added in Design stay on the wall or island face
where you add them. Creating another wall starts with no copied openings. Returning
to the original wall brings its openings back. An older unassigned record is shown
on one elevation only when its wall is unambiguous. Otherwise Room settings shows
**Site records needing a wall**. Choose the intended wall in the toolbar, open Room
settings, select the record, then **Assign to this wall**. Assignment preserves its
measured coordinates, dimensions and clearance. Undo reverses it.

Select the cabinet above a refrigerator to edit its **Height** and **Extra gap above
clear fridge opening** directly. The extra gap lifts it above the already-sized
appliance opening. With **Fit height to top alignment** checked, its box shrinks to
leave that space and retain the top reference. Editing Height selects manual sizing;
recheck the visible gap/top placement. Required manufacturer clearance belongs in
the appliance opening, so the extra gap does not count it twice.

If Add cannot accept a cabinet, its measurements stay in the dialog and the reason
appears beside Add/Cancel. Checks use that wall's available width, ceiling, cabinets,
appliances and assigned openings. Separate walls do not collide.

The **Add opening** menu adds a room door, **Pass-through doorway**, window, appliance or reserved space. Use Pass-through doorway for an open pantry entrance or a doorway without a door leaf. It starts at the floor; set its width, height and position. Select it to edit/delete it, or drag it horizontally like a room door. It reserves the opening for cabinet-fit checks while leaving space above the header usable. Its drawn jamb/header is schematic and adds no framing or trim purchases. Doors/windows have width, height and horizontal position; windows also have height above the floor. Select and drag/edit them directly. Their actual vertical extent matters: a base may fit below a raised window. Enter real casing/clearance information where it is known; a drawn door does not automatically verify its swing.

Click **Preview** above the elevation for a clean view: measurements, object labels, empty-space markers, selection outlines and editing panels disappear. **Back to design** restores the tools and selection. Fit, +/−, mouse-wheel zoom and middle-drag pan still work; clicking/dragging cabinets or pressing Delete does not edit them in Preview. This view changes no project data or printed plans.

Use Fit and +/− to frame the elevation. The mouse wheel zooms and middle-drag pans. The editor can be closed on a smaller screen. Opening details or switching tabs preserves the design selection and camera context. The optional project navigator is under the project menu's Advanced tools.

Walnut texture is appearance only; it does not replace your chosen material/species, prices or construction profiles. New fronts use the supported Shaker construction. Existing projects keep their source geometry and profiles.

## New layout choices

### Islands

Choose the arrow beside **+ Wall → Add island** in the room toolbar. An island has two opposing sides:
**Front** and **Back**. The view buttons are always visible above its drawing:
**Front**, **Back**, **Top down**, **Left end** and **Right end**.

Use Front/Back to drag and rearrange cabinets on that side. Top down shows both
rows together; the back row is mirrored because you look at its elevation from
the opposite direction. Double lines mark the front-facing edges. Click a cabinet
or appliance to edit it, or click **+** in either row's empty space to add there.
The selected side also controls the toolbar's Add action. Top/end views support
selection and Details editing; return to Front/Back for dragging. Ctrl/⌘+click
selection stays on one side at a time.

**Bases / Overhead** chooses the top-view height band. **Island settings → Name &
fitting → Space between cabinet backs** sets the actual spacing between the
floor-level rows. It can be zero; installation/service requirements still need
your product/site measurements. Copy front cabinets to back is available only
when front cabinets exist and the back is empty. A matching existing back offers
Align back to front; other layouts remain independently editable. Each copied
cabinet receives its own independent kick plate.

Top/end drawings show installed cabinet/appliance envelopes. W/D include projecting
fronts and applied panels, so they can differ from the cabinet's depth-to-frame
field. End views show the nearer cabinets and calculated kick-plate pieces;
farther cabinets can be hidden. Box labels exclude kick-plate height, while the
overall height guide includes it. Empty end views do not invent dimensions.
The countertop is hidden in these views; its overhang/shape is not specified.
Preview hides measurements and editing targets. Views alone do not change the
saved design, purchases or building parts.

**Add cabinet** includes **Two-drawer cabinet** and **One-drawer trash pullout**. The trash version has one tall attached front and a shallow self-built tray; use **Drawer sizes** to change the box height or depth independently of the front. Verify your bins, slide load and front attachment before building.

In the Uppers band choose a **Two-piece upper** with a wood or glass top. You can also select an ordinary upper and choose **Add small top cabinet**. The two boxes are independently built; each top door is square. Select either box to edit the shared stack width, or drag the stack into free space. Use **Glass door fronts** on the top box to switch infill. Deleting one box leaves the other in place. Small square doors need a suitable hinge profile: the current Blum COMPACT selection does not support their hinge spacing, so the affected fronts/hinges remain clearly provisional. Glass final sizing and retention are also supplier-confirmed, and inserts appear separately in Shopping.

For a sink cabinet, enter the sink width/front-to-back dimensions or choose **Round** and enter diameter before adding. **Use … cabinet** applies a provisional sizing suggestion; the manufacturer's minimum cabinet and actual bowl clearance still control. Choose one/two faucets. New kitchen sinks start with a tall-neck symbol; other rooms use the compact symbol. **+ Add sink** adds another sink in the same cabinet, before insertion or later in the editor. One sink starts at the horizontal center; two in a 60-inch cabinet start at 15 and 45 inches from the left. Three start at the centers of three equal-width intervals; this adds no partitions. Default arrangements follow cabinet width/count edits. Expand each numbered sink to change its dimensions or remove it. **Placement & sizing** holds the center position, bowl and manufacturer inputs. Custom centers stay put; **Space evenly** restores the default spacing. New sinks reuse the previous sink’s product dimensions and faucet choice, with fresh placement verification and no copied plumbing/support records. Changing sink shape clears previous bowl/support details and requires the new sink's data before fabrication.

**Wall settings → Countertop look…** (or **Island settings**) controls visibility, thickness and color. New runs default to a gray one-inch top; existing saved thicknesses are preserved. The graphic follows actual cabinet tops and adjacent undercounter appliances. Countertop purchasing and fabrication stay with your external supplier. Existing cabinet heights remain fixed when you change this appearance/reference thickness.

## Open bookcases

Choose **Add cabinet → Open bookcase**, or select a base and choose **Add bookcase above**. Floor-standing cases include one independent plinth. An above-base case starts on the actual base plus the run's top thickness, matches its width by default, and follows it when moved. Turn off **Match base width** to narrow it. Choose **Fill to ceiling** or **Set height**; floor-standing height includes the plinth, while above-base height measures only the bookcase.

Set shelf count, use **Space evenly**, or click the bookcase and then a shelf to edit its exact height and fixed/adjustable support. Shelf heights measure up from the bottom of the bookcase box, excluding the plinth or supporting base. Real top/bottom panels at stacked-box seams are additional structural panels, not adjustable shelves. Whole-bookcase selection outlines all its boxes; drag any box to move the assembly. A linked bookcase moves its supporting base too. Delete removes the bookcase only; deleting its base removes the dependent bookcase in the same undoable change. Duplicate copies the whole assembly, including a linked base.

Tall bookcases use real stacked boxes chosen against usable stock and panel handling limits. After changing height or stock, **Split modules** deliberately divides them further; ordinary edits retain existing boxes and identities. Confirm module joints, anchoring, loads and installation through **Source & construction checks**. Adjustable pins still need a suitable hardware/drilling profile. Planning previews do not approve construction. Plans and buying/cutting reports use the actual boxes and shelves with the existing readiness rules.

## Crown / top finish

Select a bookcase or upper cabinet and use **Crown / top finish** in Details. Choose **None**, **Square stepped cap**, **Angled Shaker crown** or **Soft cove crown**; small profile pictures help compare them. This also works above refrigerators and on a two-piece upper. Selecting a lower box edits the crown of the complete stack, not an extra trim piece between boxes.

Installed height and face projection are editable. The initial 4-inch height and 1-inch projection are planning defaults. Automatic uppers leave this height above their actual boxes and below the ceiling; bookcase overall height includes crown. A 54-inch mounting height beneath a 108-inch ceiling leaves a 50-inch box plus 4-inch crown. Existing locked/manual boxes must fit or be resized before adding crown. Rejected crown changes show a reason beside the crown controls. Choose None to restore the available automatic box height. Changing a started box follows the ordinary physical-work preview and undo workflow.

Crown appears in the actual elevation, Preview and printed elevation. Shopping has a separate **Crown trim · specify before buying** section with estimated front/exposed-return coverage. Adjacent matching trim has no double-counted internal returns; measured run boundaries use fitted ends. These are style families, not selected router knives or stock products. Choose a matching profile/species, backing and installation, then allow for miters, available lengths and waste. Crown remains an explicit provisional requirement in Plans and **crown-requirements.csv**; its cost and fabricated pieces are excluded from ready cut parts and priced totals. The cabinet boxes remain calculable.

## Plans

Choose the project, room, run or cabinet scope, then use **Cabinet guides** or **Cut list**. The cabinet chooser shows its short label, name and walnut identifying preview. Installed height includes its independent kick plate; box height is separate. Depth ends at the face-frame front, with door/drawer fronts projecting beyond it. Upper guides show their mounting height above the floor.

Choose a **Build section** on the left: kick plate, cabinet box, face frame, drawer boxes, doors/fronts or hardware. Absent sections are disabled. **Cut these parts** lists quantities, raw cut sizes, actual thickness, material and grain. When the raw blank includes trim allowance, its finished size is also shown. Matching pieces share a row; every physical part key remains listed.

Select a cut-table row to see **Machine the selected part** and its position in **Where it fits**. The green pieces match the selected row; outlines show the rest of the assembly. Wide windows put this diagram beside the cut table. Kick plates also show their supports from above. Joint measurements give the named working face, reference corner and recorded width/length/depth. Machining drawings use finished edges after trimming allowances. Manufacturer dimensions that do not have exact ordinary fractions remain metric. Jig/template instructions and edge/end operations retain their method notes rather than showing fictional face cuts.

**Joint method & part notes** and **Assembly method & notes** hold the longer explanations. Part keys match the cut list and printed packet. **Inspect all details** opens the selected part; **Part drawings & all machining** retains complete references. **All sides & details** opens the cabinet inspector, with **Back to task** returning to the guide. **Edit in Design** returns to the selected cabinet. Construction/installation checks and any previously recorded physical work remain below the guide. Reading and selecting parts do not record work as complete.

The **Cut list** has **Batch cut list**, **Sheet layouts** and **Needs attention**. Totals distinguish pieces on layouts, hardwood pieces to cut from your boards, and actual sheets/boards. They cover the named scope; Shopping tells you what to buy. Filtering a material changes the rows and layouts, not the scope totals.

Batch cut list groups matching raw sizes by material and thickness, with ten groups per page. Each row leads with count and W × L. Expand **Labels & cutting details** for full sticky-note labels, grain, any different finished size and links to the sheet containing those pieces. Pieces excluded from cutting are not given ready-piece labels. Bulk hardwood remains in the cut list even without measured board layouts.

Sheet layouts shows one sheet or measured board at a time. Use Previous/Next or the selector to change it. Rectangles represent actual cut pieces; their labels match cabinet plans. The clickable legend lists full names and dimensions. A grain arrow, stock dimensions, area used and optional reusable leftovers describe the layout. This is a layout, not a saw sequence. **Needs attention** explains excluded pieces in small pages with links to inspect the part or correct cabinet/stock settings. **Review** clears a material filter so it cannot hide unresolved work.

## Shopping

Shopping uses the full window, with a small representative elevation and the full named buying scope. The selector chooses the whole project, room, run or cabinet; selecting another cabinet in Design does not silently change your buying scope. Large totals show sheets, hardwood board feet and a complete estimate or clearly labeled known subtotal. **Before you buy → Review items** separates missing prices from unresolved requirements and supplier checks. Excluded requirements keep totals incomplete.

The grouped table reads **Buy**, **Material / specification**, **Used for** and **Estimated cost**. Quantity comes first, with real units, stock sizes and product names/SKUs. Illustrated plywood, hardwood, hardware and glass icons and approximate wood-color swatches help identify categories; the item text controls what to buy. Open a row or its chevron to see required/available/pending quantities, package rounding and price fields. A package price is explicitly labeled per package, including pairs/sets where applicable. **Enter prices** opens the compact price list. **Project → Project settings** brings together General, Materials, Hardware, Construction and Saw & stock. Shopping also links to the relevant material settings. Edit one material or catalog item at a time through the named detail views. The walnut preview is illustrative; actual buying materials are the saved names and assignments shown here. Enter a price and press Enter or leave the field; blank means unknown, zero means free, and invalid input keeps the accepted price. Undo/Redo and saving use the normal project operations.

Hardwood defaults to species/rough thickness and board feet, with the configured allowance included once. You do not need to invent board widths or lengths. Select stock wide/long enough for the listed largest blanks. Optional measured boards retain exact layouts when actual stock is known. Plywood uses real sheet sizes and optimized layouts, rather than area division.

Saved checked supply and pending orders continue to affect remaining purchases correctly. A short reconciliation appears when those facts exist. **Use supplies I already have…** lets you enter checked quantities in sheets, board feet or the named hardware unit. Those quantities reduce purchases without replacing recorded orders or receipts. Historical order editing and cost allocation remain under **Project → Advanced tools → Order records & cost allocation**. Generic workshop consumables are omitted from the shopping list; project-specific hardware remains. Prices show currency symbols where supported. Required, Available for project, Pending, Physical shortage and Still to order retain separate meanings. Pending deliveries are not material already available for building.

**Export PDF & lists…** uses the same scope and calculation as the visible list. It retains the existing scoped PDF packet and shopping CSV export.

## Measurements, saving and checks

Enter lengths such as `30`, `34 1/2 in`, `533 mm` or `8 ft`. Edit a field and press Enter or leave it to apply. Rejected input keeps accepted geometry intact and explains the problem beside the field. Merely opening or focusing a rounded display never changes the stored exact dimension. Display units are under **Project → Project settings → General**, alongside the project name and currency.

Accepted changes to a named project save automatically on a one-second check. The project title shows Saving…, Saved, or Couldn't save. Failed saves retain your work; use Try again or Save a copy… to choose another destination. A successful rescue does not require saving the failed original; it clears a pending Close/Quit and keeps you editing the copy. A cancelled or failed rescue leaves your work open with retry available. **Ctrl+S** (⌘S on macOS) also writes the current project file. The first save asks for a name and folder, using your project name as the suggestion. Later saves update that same file. **Project → Save As…** publishes the accepted design to the chosen file, then announces **Now editing** with its filename and folder. Later edits and Undo/Redo save to that copy; the embedded project name stays unchanged. Cancel or failure keeps the original active and your work open. The chooser starts in the current file's folder with its filename. Ctrl+Shift+S (⇧⌘S on macOS) also opens Save As. Autosaved changes already exist in the original: to preserve an earlier original, use Save As **before experimenting**. Save As does not restore an earlier version.

Open **Project** to see the actual **File** and **Folder**, or choose **Copy file location**. The project title can differ from the filename. **Open project** starts in the current file's folder. Keep the editable project file as well as exported plans and shopping packets.

Valid measurements still being typed are submitted before Ctrl+S and Save As. Save As waits for invalid input to be fixed or explicitly reverted to the previous value, and for proposed changes to be reviewed. Rejected or unapplied text is never written as design data: ordinary Save saves the accepted design and states that those inputs were not included.

Open and recent-project choices use the selected saved project file. Existing recovery copies are not discovered, offered or substituted automatically. A missing, corrupt or unreadable file shows an error and leaves your current design (or Welcome) intact. Commands that still show **Save & continue / Discard / Keep editing** retain that protection for unsaved work.

Untitled/demo work has no automatic recovery copy; use Save As to choose its primary file. Named projects save accepted changes to that primary file automatically. Existing recovery files and backups are retained; ordinary opening does not restore, overwrite or delete them. To preserve a separate design before experimenting, use Save As first.

Atomic replacement and previous-save backups remain in place. Older supported files migrate in memory; opening does not rewrite them. AI cabinet imports and source JSON remain under Advanced tools.

Expand **Show checks** for affected-object fit, construction, hardware and installation details. A closed fit does not establish door/drawer operating clearance or mounting/sink support. Site/product evidence remains necessary where indicated. Parts dimensioned and installation verified are different facts. No universal wall gap is assumed.

Historical supply, partial cuts, assemblies and handoffs remain preserved. **Recorded supply & work** in the project menu's Advanced tools exposes retained management context. Design edits and Undo do not undo physical work; explicit corrections retain the original basis. This is optional when planning a new house.

## Supported scope

Straight runs, islands, supported bases/uppers/tall modules, sinks, self-built rectangular drawers and existing construction/hardware profiles remain available. Countertop design, corners, CNC, 3D, arbitrary joinery and structural certification are outside this workflow. Missing construction/site information stays provisional.

Native cut sizes and maps follow the selected inches/mm display. ≈ marks a presentation approximation: inch fractions are exact where supported, other inches show three decimals, and mm shows two decimals. Calculations, saved lengths and exports retain their existing exact data; confirm any approximation before marking a cut.


## Finding the deeper settings

The **Project** menu contains **Project settings…**, recent files and explicit Advanced tools. **Project checks** always covers the whole project, even while a single wall is selected.

**Wall fit** summarizes free width for the selected Bases/Uppers band and retains the detailed width breakdown. Use **Fitting settings** for fillers and the right-end fitting allowance; click the elevation's empty areas to add objects. **Wall settings** groups fitting, counter/upper heights, default independent kick plates and advanced room placement. Upper-height explanations use that wall's local ceiling override when set.

**View all sides & parts** uses the same cabinet editor as Design. **Back to task** restores your previous workspace. Custom layout names fronts by type and position; Remove front removes only that front. A visible front height and the opening behind it are alternate sizing references. Shelf underside heights measure from the cabinet-box bottom, excluding the kick plate. Sink mounting, apron, supports and plumbing records are under **Sink installation details**.

Sink installation checks follow the current measurements and installation records. Changing relevant bowl, plumbing, support or cabinet-interior inputs clears affected checkboxes while retaining the entered facts. Check the updated instructions and deliberately check them again. Preview cabinet size for sinks remains a suggestion, with the same Apply/Cancel review and fit checks.

If a review becomes outdated after the project or recorded work changes, Cancel it and generate a fresh review. Applying an outdated review is disabled; the accepted design and recorded work remain intact.


## Approved DIY construction

New projects use walnut Shaker fronts, pocket-screwed case/face-frame joints,
measured nominal 3/4-inch case and drawer stock, captured backs, and 1/2-inch
drawer bottoms. Measure plywood before final cuts: the default 23/32-inch planning
thickness fits the selected Blum 563F drawer rules; exact 3/4-inch (19.05 mm) walls
exceed that runner's 19 mm limit.

An older saved cabinet retains its original recipe. Select a base, sink or upper,
open **Construction & hardware**, and choose **Preview approved DIY build method**.
Review changed parts and any started work, then Apply or Cancel. Undo restores the
prior design. Existing catalog products and prices are retained.

Select drawer slides in that panel or an individual drawer's details. The
Accuride side-mount alternative resizes the box but remains provisional until its
face-frame installation is specified. Drawer-front pull bolts alone are a
prototype attachment: Plans includes a fitted spacer, and Shopping lists pending
bolts separately. Choose the actual handle/bolts and physically test the attachment
before building them all. See [Construction](CONSTRUCTION.md) for the full recipe
and unresolved details.


## Contextual controls

For an ordinary upper using automatic wall sizing, **Edit this cabinet’s height**
keeps that upper’s height independent. **Use automatic height** restores its fit to
the wall’s upper envelope. Other uppers keep their own settings. Square-door stacks
and refrigerator-linked uppers retain their specific sizing rules.

**Add opening → Reserved empty space** starts a reservation directly. In Add to
this space, room doors/windows/pass-throughs are under **Other layouts** and extra
appliance types are under **Appliances**. Existing neighbors stay in place when
you add to a gap.

In **Sink installation details**, **+ Plumbing reservation** starts an incomplete
record for measured size and position; zero sizes do not verify installation.
Position labels refer to the box’s left/rear/bottom. **Remove plumbing reservation**
removes that record alone. Opening-clearance checks also have a remove action;
Undo restores either record.

Ctrl+Z while typing is text undo. Outside text fields it undoes a design change;
the toolbar Undo/Redo buttons show when design history is available. Advanced JSON
validation errors appear inside their editing dialog and leave the accepted design
unchanged.


## Find and clean up catalog entries

**Project → Project settings → Materials → Choose materials** keeps project and
base, upper, full-height and bookcase plywood defaults together. Choose a general
family in one of the five rows. **Part choices…** opens only that row’s optional
part-role editor; Inherit uses the next broader choice.
Each row shows the effective family and its source. The inline summary counts
logical cabinets affected and custom exceptions; a partly customized cabinet can
appear in both counts. **Apply plywood defaults** accepts the buffered choices;
Cancel discards them. Routine choices apply directly, while changes to started
physical work retain the existing review. Hardwood/frame choices stay separate.
Construction recipe fallback materials remain under **Construction** when family
defaults are configured.

Cabinet **Details → Plywood** shows the effective material and its source.
**Customize** opens a buffered choice for the whole cabinet; **Part choices…**
separates boxes, backs, drawer sides/bottoms and door/drawer panels. A whole
selection replaces existing part exceptions; a part choice refines the general
selection. Choose **Inherit** for a part to clear only that exception.
**Use default**, then **Apply**, clears all plywood exceptions, including imported
material pins. Cancel leaves accepted choices unchanged. A selected bookcase
module edits its whole logical bookcase, including future regenerated modules;
its supporting base and hardwood remain separate. Started physical work still
requires the existing review. Catalog repairs accepted while a choice is open
are preserved when that choice is applied or cancelled.

Scroll below the basic cabinet controls for materials. The Details summary
identifies **Boxes / shelves** specifically. In Customize,
**Whole plywood** shows the logical cabinet's general choice. A part's **Inherit**
means it follows that general choice or the defaults; its effective material and
source appear underneath. Explicit imported part selections remain visible,
including **Custom: …** for direct material pins. Browsing does not convert them.

Missing-setup links open the exact family/nominal variant, material's stock editor,
or offer price. Opening a repair does not apply pending choices or create records.
After a repair, pending defaults are combined with the latest accepted project.
Unknown nominal requirements need a corrected construction specification or another
selection; the app does not guess a thickness.

**Edit material details** selects one material for its name, actual thickness,
purchase thickness, milling allowance and hardwood buying mode. Board-foot buying
needs no board shapes.

The same **Edit material details** page also organizes **Plywood families &
thickness variants**. Choose a family or use **+ Plywood family**, name it, and
add each thickness variant explicitly. Select an existing physical sheet material
for deliberate sharing, or use **Create sheet material…** for a distinct identity.
Give the new sheet an explicit name, grain direction and purchase allowance, then
enter the exact nominal requirement (for example `3/4 in`) and its measured actual
thickness (`23/32 in`, exactly `18.25625 mm`). Bare values are inches; `mm` is
accepted. No species, thinner variants, project default, supplier or price is
inferred or required. Apply creates the new sheet and variant together; cancelled,
removed or invalid drafts create nothing. Existing materials and offers are unchanged.
After **Apply family**, use a variant's **Sheet sizes & prices…** button to open
its buying offers. You can return to this button even when no setup problem is
reported. Physical materials remain editable in Material details below.

The offer editor shows the selected material and actual thickness. **+ Sheet
offer** adds another size for that same physical material; all cabinets using it
share those offers. Enter Width, Length, selling unit and any package quantity.
Leave **Price entered** unchecked for an unknown price, or check it and enter an
amount in the displayed project currency. An explicit zero is a known zero price.
**Apply offers** accepts the draft. **Cancel offer edits**, Done, or closing the
settings window discards unapplied offer changes. Switching to Saw settings and
back retains the draft; Saw settings itself still applies changes as you edit.
If an edited offer changed elsewhere, cancel and reopen it to review the latest
accepted values. Buying quantities still come from the existing cut layouts;
missing prices leave the total cost incomplete.

**Apply family** submits the draft through the ordinary project review and automatic
saving. **Cancel family edits**, choosing another family, or closing settings
discards that family's unapplied draft. Actual thickness belongs to the selected
physical material, so a change affects every use of that material; existing
started-work review still applies. Equivalent nominal keys such as `3/4 in` and
`19.05 mm` cannot both identify variants in the same family. Correct the inline
message and Apply again. Missing variants stay missing. Hardwood choices and buying
modes remain independent. Family Apply/Cancel stay below the scrolling form;
family and sheet/hardwood color edits use the swatch picker or optional #RRGGBB
text and require their Apply action. Cancel preserves the accepted appearance.
Edge banding has no separate rendered wood color control. Other material details
continue to apply as you edit. Family Apply preserves those
accepted measurements when the family's actual-thickness field is untouched. If
both editors change the same thickness, the family draft reports a conflict;
cancel and reselect the family to review the accepted measurement before retrying.


**Hardware → Choose hardware** sets the project's slides, hinges, handles and shelf
supports. **Product catalog** has a searchable product list beside one selected
editor. Search by name, SKU or type, then select a product for its specifications,
drilling rules and package price. **Saw & stock → Stock & offcuts** uses the same
layout for supplier sizes and owned offcuts. **Saw settings** and **Construction**
have direct forms. These views use ordinary selection rather than nested expanding
sections. **Clear search** restores the list. Added entries select their own editor.

The selected entry offers **Remove unused product…** or **Remove unused supplier
offer…**. The app checks the current accepted project before opening a review.
Apply removes the entry; Cancel leaves it in place, and Undo restores a removal.
Items required by the design, construction/default settings, other products,
cutting maps or buying list are protected. Owned stock/offcuts and entries matching
recorded supply or purchases are protected too. The explanation appears beside the
action. This cleanup does not delete purchasing or building history. In the
general catalog, correct unfinished measurements before requesting removal.
In a variant's buffered offer editor, removing an unused offer stays in the draft
until **Apply offers**. Cancel restores it. Removing that offer discards its own
unfinished measurements; errors on surviving offers still need correction.


For a cabinet linked above a fridge, **Above floor** and **Extra gap above clear
fridge opening** edit the same positioning rule. For example, over a 72-inch clear
opening, a 6-inch extra gap puts the cabinet bottom at 78 inches. With automatic fit
and a 108-inch ceiling (no crown/trim allowance), its height becomes 30 inches. You
can instead set Height to 30 and Above floor to 78 directly; that keeps a manual box
height. Changes that put it below the opening, through the ceiling or move a locked
position are rejected with the accepted measurements retained.

### TVs, fireplaces and other room elements

Choose **Add opening → Misc elements → TV / Fireplace / Mirror / Custom element**.
Enter width, height, depth, position from the wall start and **Bottom above floor**.
A TV starts in the upper area; a fireplace starts at the floor. Both can be raised
or lowered to any fitting position. Custom element lets you name and size anything
else. You can also click empty space and use **Other layouts → Misc elements**.

Select the element to edit its measurements, drag it horizontally, Duplicate or
Delete it. Undo/Redo and saved projects retain it. These elements reserve their
actual envelopes and appear in elevations; they add no cabinet parts or purchase
quantities. Include the actual fireplace manufacturer's heat, venting and
combustible-clearance requirements in its reserved size before building nearby.

New sink cabinets start with a six-inch-high false drawer front above the doors.
Existing saved/custom sink fronts stay at their previous height. Select an older sink and choose **Use standard 6-inch front** to update it explicitly; Undo restores its previous size.

The **Other layouts → Double vanity** shortcut adds two sink
cabinets with a drawer cabinet between them, as one Undo step, and keeps you in
elevation. Its current recipe uses three 36-inch cabinets, so it needs 108 inches
of free width plus fitting space. For a smaller vanity, add and size the individual
sink/drawer cabinets. If the batch cannot fit, nothing is added and the Add dialog
shows the reason. Missing sink-model/build details remain in Project checks; adding
these new cabinets does not force the global proposed-change review.

### Mirrors

Use **Add opening → Misc elements → Mirror**, or click empty space and choose
**Other layouts → Misc elements → Mirror**. Enter the overall Width, Height,
Depth, position from the wall start and Bottom above floor. Mirrors start at
24 inches wide × 36 inches high, with their bottom 40 inches above the floor.

Drag a mirror left/right to position it, or select it to enter exact measurements
and height. Duplicate creates another at the same size/height; Delete and Undo/Redo
work normally. Mirrors appear above vanities in the elevation and Preview and
remain in saved projects. They are rectangular planning objects; their artwork
does not add frame, glass or mounting purchases to the cabinet shopping list.

### Build a full-height cabinet

Click empty floor space → **Cabinets → Full-height drawers + doors**. Set width
and depth, choose **Fill to ceiling** or an overall height, then use the minus/plus
buttons for the drawer count and number of door boxes above them. Enter the visible
height of each drawer front. Add creates one drawer cabinet and separate door cabinets;
the door boxes initially divide the remaining height equally. The overall height
includes the independent kick plate.

Select any box to edit the unit. **Set all front heights** resets the drawers to one
height; **Individual drawer heights** changes them separately, numbered from the
bottom. The lower box grows/shrinks to accommodate them, and the door boxes above
use the remaining space. **Box sizes & build views** shows the dimensions of each
physical box and opens its all-side/part inspection. Plans and materials use those
real boxes. **Position & fitting** sets horizontal offset, kick-plate height and
space below the ceiling. Crown uses the existing top-finish choices.

Drag any box horizontally to move the whole unit. Duplicate/Delete also act on the
whole unit, with Undo/Redo. Save/reopen preserves individual drawer sizes. Impossible
combinations stay uncommitted and show an explanation. Stack installation details
retain the existing construction/source checks; no new fastening method is inferred.
A standalone cabinet export contains the selected physical box; save the project
to retain the entire unit. This is a focused cabinet builder; no grid editor is added.

### Easier two-sided islands

Lay out the front, then click **Copy front to back** beside the island view controls.
The back copies cabinet sizes and physical positions; choose **Back** to edit it
independently or **Top down** to compare both rows. There is no need to add the
same cabinets again through the top view.

For an existing back with matching cabinet widths/count, **Align back to front**
corrects its positions without resizing or replacing cabinets. New islands have no
wall-fitting allowance. If an older island still has one, the copy/align control
explains that matching ends clears it; existing sizes stay unchanged. Unequal end
fillers, back appliances/reservations and supported/built-in assemblies need their
own arrangement controls. Undo restores both cabinets and any allowance adjustment.

### Washer and dryer

Use **Add opening → Appliance… → Washer / Dryer**, or choose them under
**Appliances** after clicking empty space. Edit width, height, depth, position and
bottom above floor; ordinary Duplicate/Delete/Undo and save/open apply. The initial
27×39×30-inch examples are editable placeholders. Enter the selected model and
required service/vent/plumbing clearances in Details before relying on installation
fit. Their artwork adds no automatic cabinet or countertop purchases.

Add dialogs now reuse unchanged previews. Cutting optimization and purchasing
calculations run through Cut list/Shopping or an explicit purchase comparison instead
of every Add-dialog redraw. Design geometry and acceptance checks remain active.


### Project files and compact navigation

New projects and Save As suggestions use `.cabinet`. Contents remain readable
JSON. Existing `.cabinet.json` and `.json` project files still open; autosave
continues using their existing path. Use Save As to make a `.cabinet` copy.
The Project menu and recent-project list show short names and the containing
folder. Hover to see the full path, or use Copy file location.

The Debian package registers the project file type and SawDraft's Open With
handler. It preserves existing desktop default-app choices. The Windows portable
ZIP uses the normal Open With chooser; select the extracted `sawdraft.exe`.
Both `sawdraft "House.cabinet"` and `sawdraft --project "House.cabinet"` open a file.

### Upper with microwave opening

Choose Add cabinet → Upper area → Upper with microwave opening. This is a real
upper cabinet with doors above an open lower compartment, a fixed divider above
that compartment, and the ordinary cabinet bottom below it. It does not add a
separate appliance that overlaps the cabinet.

Set the cabinet width, height, depth and Clear opening height before adding it.
The starting 20-inch depth and 17-inch opening are editable planning examples,
not a microwave manufacturer's installation specification. In Details, Lower
open compartment changes the aperture and its divider together. The height is
the clear opening through the face frame, not the distance from the plywood
floor. Changing total height leaves this opening fixed and changes the doors
above; automatic upper sizing also preserves the aligned divider.

Confirm that your microwave allows this installation, and provide its required
ventilation, trim-kit, electrical and support details before building. The app
does not verify those appliance requirements or add electrical/vent cutouts.
The standard cabinet parts, divider and doors appear in Plans and Shopping.
Advanced Custom layout edits can turn this into another arrangement; the compact
opening editor is available only while the doors/opening/divider remain aligned.
