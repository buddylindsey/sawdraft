# SawDraft

Design your cabinet runs visually, get illustrated building plans, and see what to buy. The everyday tabs are **Design**, **Plans** and **Shopping**. No production handoff, order or progress setup is needed to use them.

## Design the space

A **room** contains one or more **walls and islands**. For example, Kitchen can contain Sink wall, Range wall and Kitchen island; Library can contain three named walls. Choose **Room**, then the named **Wall** or **Island** beside it to change elevations. The room dropdown shows how many walls and islands belong to each room.

Use **+ Wall** or **+ Island** above the elevation to add one to the selected room. New areas receive distinct names such as Wall 1 and Wall 2. Rename them under **Wall settings → Name & fitting** or **Island settings → Name & fitting**. Existing project names are preserved. The internal/save-file term for either kind is still `run`.

**Room settings** opens the room editor directly. Its **Walls & islands in this room** list shows the complete room organization; click an item to open its elevation, or add another wall/island there. Use **Room → New room** to add another room. Set room width, depth and default ceiling below that list. Enter the selected **Wall length** or **Island length** and **Ceiling height** above the elevation. A local 8-foot ceiling leaves other walls unchanged. Walls remain independent elevations; this does not automatically connect corners.

Plans and Shopping let you choose the whole project, one room, one named wall/island or one cabinet. Choosing Kitchen includes all its walls and islands. Choosing Sink wall includes only that wall.

Click **Add cabinet**, or click an empty area in the elevation. Choose an illustrated item under Cabinets, Appliances or Bookcase / space, enter its width, and add it. The fitting equation explains the right-end allowance; Change fitting allowance returns to the wall settings. Fill this space uses the maximum available width, not a standard cabinet size. You can edit the width first. A partial fill leaves the rest clickable. The target is the opening you selected; an invalid or stale target never redirects the cabinet into a different gap. Upper empty areas offer upper cabinets. Island faces use their own row.

Click a cabinet to select the whole cabinet. Its small editor shows width, height, depth and front arrangement. Repeated clicks keep that basic editor. **Drawer sizes** exposes individual front/box dimensions. **Position** contains wall offsets and clearances; **Construction & hardware** chooses the named building method and hardware; **Custom layout** edits doors, drawers and shelves. **View all sides & parts** opens detailed inspection and has a return action. Less frequent bookcase, cooktop and top-cabinet additions are under **Add above this cabinet**.

Drag a cabinet or appliance horizontally to move it into free space or swap it with a neighbor. A dishwasher and cabinet can exchange places even when their widths differ. Outlines preview all affected positions. Nearby installed edges attract within 16 screen pixels; edge/center alignment to other references uses a closer range. Applied panels and reserved clearances are included, so a required gap stays a gap. Hold Shift to bypass snapping. Reordering keeps dimensions, identities and independent kick plates. Reserved spaces, measured wall openings, locked/grouped cabinets and linked refrigerator assemblies remain protected. Automatic fitting keeps appliance positions fixed. Invalid drops leave the accepted design unchanged. Undo/Redo restore accepted design edits.

**Delete** stays at the bottom of the selected-cabinet editor. You can also select the whole cabinet and press **Delete** or **Backspace**, including with the editor closed. These shortcuts do not remove a cabinet while typing in a field, using a dialog or viewing Preview. Deleting leaves the space and neighboring offsets unchanged. Click that opening to put something else there. Adjacent free areas merge naturally; intentional reserved spaces remain explicit objects until you change/delete them.

Use **Add opening → Appliance…** for a dishwasher, refrigerator, upright freezer, range/stove, hood/vent, cooktop, wall oven, microwave, wine/beverage cooler, ice machine or custom appliance. Choose the type, set its size, position from the run start and **Bottom above floor**, then review the preview and fit message. This works even when all lower cabinet space is occupied. Selecting a base offers **Add cooktop above cabinet**; selecting a range offers **Add hood above range**. Click any appliance to edit its measurements or delete it; Undo restores the change. Freezer/cooler options also appear in a clicked floor gap's ordinary picker.

The cooktop is a thin surface preview with knobs. Its actual body, counter cutout, support and clearances need the selected product's details; a wall oven or microwave similarly needs an appropriate planned installation opening. Adding one does not automatically hollow out a cabinet, create ductwork or price/buy the appliance. Preset heights and dimensions are starting examples. Enter your product data in **Appliance details & clearances** before relying on installation fit.

For a refrigerator upper, click **+ Cabinet above fridge** in the empty area directly above the refrigerator. The app adds an upper matching its opening width and the height available to the ceiling allowance, then opens its editor. Width and depth remain editable. You can also select the refrigerator and use **Add cabinet above refrigerator**. The target returns after Undo and disappears once linked; Preview hides it. The cabinet follows the refrigerator opening's top, so include the selected appliance's installation space in that opening's dimensions.

The **Add opening** menu adds a room door, **Pass-through doorway**, window, appliance or reserved space. Use Pass-through doorway for an open pantry entrance or a doorway without a door leaf. It starts at the floor; set its width, height and position. Select it to edit/delete it, or drag it horizontally like a room door. It reserves the opening for cabinet-fit checks while leaving space above the header usable. Its drawn jamb/header is schematic and adds no framing or trim purchases. Doors/windows have width, height and horizontal position; windows also have height above the floor. Select and drag/edit them directly. Their actual vertical extent matters: a base may fit below a raised window. Enter real casing/clearance information where it is known; a drawn door does not automatically verify its swing.

Click **Preview** above the elevation for a clean view: measurements, object labels, empty-space markers, selection outlines and editing panels disappear. **Back to design** restores the tools and selection. Fit, +/−, mouse-wheel zoom and middle-drag pan still work; clicking/dragging cabinets or pressing Delete does not edit them in Preview. This view changes no project data or printed plans.

Use Fit and +/− to frame the elevation. The mouse wheel zooms and middle-drag pans. The editor can be closed on a smaller screen. Opening details or switching tabs preserves the design selection and camera context. The optional project navigator is under the project menu's Advanced tools.

Walnut texture is appearance only; it does not replace your chosen material/species, prices or construction profiles. New fronts use the supported Shaker construction. Existing projects keep their source geometry and profiles.

## New layout choices

**Add cabinet** includes **Two-drawer cabinet** and **One-drawer trash pullout**. The trash version has one tall attached front and a shallow self-built tray; use **Drawer sizes** to change the box height or depth independently of the front. Verify your bins, slide load and front attachment before building.

In the Uppers band choose a **Two-piece upper** with a wood or glass top. You can also select an ordinary upper and choose **Add small top cabinet**. The two boxes are independently built; each top door is square. Select either box to edit the shared stack width, or drag the stack into free space. Use **Glass door fronts** on the top box to switch infill. Deleting one box leaves the other in place. Small square doors need a suitable hinge profile: the current Blum COMPACT selection does not support their hinge spacing, so the affected fronts/hinges remain clearly provisional. Glass final sizing and retention are also supplier-confirmed, and inserts appear separately in Shopping.

For a sink cabinet, enter the sink width/front-to-back dimensions or choose **Round** and enter diameter before adding. **Use … cabinet** applies a provisional sizing suggestion; the manufacturer's minimum cabinet and actual bowl clearance still control. Choose one/two faucets. New kitchen sinks start with a tall-neck symbol; other rooms use the compact symbol. **+ Add sink** adds another sink in the same cabinet, before insertion or later in the editor. One sink starts at the horizontal center; two in a 60-inch cabinet start at 15 and 45 inches from the left. Three start at the centers of three equal-width intervals; this adds no partitions. Default arrangements follow cabinet width/count edits. Expand each numbered sink to change its dimensions or remove it. **Placement & sizing** holds the center position, bowl and manufacturer inputs. Custom centers stay put; **Space evenly** restores the default spacing. New sinks reuse the previous sink’s product dimensions and faucet choice, with fresh placement verification and no copied plumbing/support records. Changing sink shape clears previous bowl/support details and requires the new sink's data before fabrication.

The run's **… → Countertop look** controls visibility, thickness and color. New runs default to a gray one-inch top; existing saved thicknesses are preserved. The graphic follows actual cabinet tops and adjacent undercounter appliances. Countertop purchasing and fabrication stay with your external supplier. Existing cabinet heights remain fixed when you change this appearance/reference thickness.

## Open bookcases

Choose **Add cabinet → Open bookcase**, or select a base and choose **Add bookcase above**. Floor-standing cases include one independent plinth. An above-base case starts on the actual base plus the run's top thickness, matches its width by default, and follows it when moved. Turn off **Match base width** to narrow it. Choose **Fill to ceiling** or **Set height**; floor-standing height includes the plinth, while above-base height measures only the bookcase.

Set shelf count, use **Space evenly**, or click the bookcase and then a shelf to edit its exact height and fixed/adjustable support. Shelf heights measure up from the bottom of the bookcase box, excluding the plinth or supporting base. Real top/bottom panels at stacked-box seams are additional structural panels, not adjustable shelves. Whole-bookcase selection outlines all its boxes; drag any box to move the assembly. A linked bookcase moves its supporting base too. Delete removes the bookcase only; deleting its base removes the dependent bookcase in the same undoable change. Duplicate copies the whole assembly, including a linked base.

Tall bookcases use real stacked boxes chosen against usable stock and panel handling limits. After changing height or stock, **Split modules** deliberately divides them further; ordinary edits retain existing boxes and identities. Confirm module joints, anchoring, loads and installation through **Source & construction checks**. Adjustable pins still need a suitable hardware/drilling profile. Planning previews do not approve construction. Plans and buying/cutting reports use the actual boxes and shelves with the existing readiness rules.

## Crown / top finish

Select a bookcase or upper cabinet and use **Crown / top finish** in Details. Choose **None**, **Square stepped cap**, **Angled Shaker crown** or **Soft cove crown**; small profile pictures help compare them. This also works above refrigerators and on a two-piece upper. Selecting a lower box edits the crown of the complete stack, not an extra trim piece between boxes.

Installed height and face projection are editable. The initial 4-inch height and 1-inch projection are planning defaults. Automatic uppers leave this height above their actual boxes and below the ceiling; bookcase overall height includes crown. A 54-inch mounting height beneath a 108-inch ceiling leaves a 50-inch box plus 4-inch crown. Existing locked/manual boxes must fit or be resized before adding crown. Choose None to restore the available automatic box height. Changing a started box follows the ordinary physical-work preview and undo workflow.

Crown appears in the actual elevation, Preview and printed elevation. Shopping has a separate **Crown trim · specify before buying** section with estimated front/exposed-return coverage. Adjacent matching trim has no double-counted internal returns; measured run boundaries use fitted ends. These are style families, not selected router knives or stock products. Choose a matching profile/species, backing and installation, then allow for miters, available lengths and waste. Crown remains an explicit provisional requirement in Plans and **crown-requirements.csv**; its cost and fabricated pieces are excluded from ready cut parts and priced totals. The cabinet boxes remain calculable.

## Plans

Choose the project, room, run or cabinet scope, then use **Cabinet guides** or **Cut list**. The cabinet chooser shows its short label, name and walnut identifying preview. Installed height includes its independent kick plate; box height is separate. Depth ends at the face-frame front, with door/drawer fronts projecting beyond it. Upper guides show their mounting height above the floor.

Choose a **Build section** on the left: kick plate, cabinet box, face frame, drawer boxes, doors/fronts or hardware. Absent sections are disabled. The selected guide brings its actual measured assembly views, supported joint close-ups, parts/materials/grain and relevant assembly steps together. Kick plates include a top view of their supports. Section navigation does not record work as complete. Dimensions use exact ordinary fractions or shop-readable metric values for hardware-derived sizes.

Part keys match the cut list and printed packet. Click a part name for detailed inspection, or expand **Part drawings & all machining** for its complete measured references. **All sides & details** opens the cabinet inspector, with **Back to task** returning to this guide. **Edit in Design** returns to the selected cabinet. Construction and installation checks remain below the guide; the named/versioned current recipe still controls the parts. Joinery choices have not been changed by the visual redesign.

The **Cut list** has **Cut sizes**, **Sheet & board maps** and **Not released**. Its illustrated totals separate mapped blanks, bulk-hardwood blanks and physical stock layouts; use Shopping for actual buying totals. The material selector filters the tables/maps while the summary continues to describe the whole selected scope. Totals scroll with the content so a small window can show an entire sheet map.

Cut sizes groups raw blanks by material, thickness and rip width, with quantity, raw W × L, grain/orientation, any different finished size and the source cabinet together. Expand **Parts & maps** for individual part keys and direct sheet/board links. Excluded instances are kept out of mapped keys. Hardwood bought by board feet still has a complete ready blank schedule; a mixed owned-board/bulk requirement names each kind separately.

Maps preserve the calculated geometry. Part keys or local numbers match the clickable legend, a green arrow indicates stock length/grain, and sage areas are planned reusable leftovers. Width/length and cut-part area yield are stated; unused area includes remnants, trim and kerf. A map is a layout rather than a saw sequence. Exact board maps require real measured boards; a bulk-only material has an explicit no-map explanation. **Review before cutting** opens all unresolved work, clearing a material filter so it cannot hide the problem. Missing parts explains unsupported work; attractive diagrams do not resolve missing construction facts.

**Print / export plans** writes the named-scope PDF and CSV references. The ordinary packet reads Design, Buy, Cut, Build. It includes compact cabinet chunks and actual joint/drawer dimensions; exhaustive technical output remains optional. Printed fabrication drawings use clear outlines, not walnut textures. The optimizer uses feasible grain-aware strategies; it does not promise a global optimum or an executable saw sequence.

## Shopping

Shopping uses the full window, with a small representative elevation and the full named buying scope. The selector chooses the whole project, room, run or cabinet; selecting another cabinet in Design does not silently change your buying scope. Large totals show sheets, hardwood board feet and a complete estimate or clearly labeled known subtotal. **Before you buy → Review items** separates missing prices from unresolved requirements and supplier checks. Excluded requirements keep totals incomplete.

The grouped table reads **Buy**, **Material / specification**, **Used for** and **Estimated cost**. Quantity comes first, with real units, stock sizes and product names/SKUs. Illustrated plywood, hardwood, hardware and glass icons and approximate wood-color swatches help identify categories; the item text controls what to buy. Open a row or its chevron to see required/available/pending quantities, package rounding and price fields. A package price is explicitly labeled per package, including pairs/sets where applicable. **Enter prices** opens the compact price list. **Materials & hardware**, visible in Design and Shopping, opens focused tabs for material names/thicknesses, hardware, shared construction assignments and saw/stock settings. The walnut preview is illustrative; actual buying materials are the saved names and assignments shown here. Enter a price and press Enter or leave the field; blank means unknown, zero means free, and invalid input keeps the accepted price. Undo/Redo and saving use the normal project operations.

Hardwood defaults to species/rough thickness and board feet, with the configured allowance included once. You do not need to invent board widths or lengths. Select stock wide/long enough for the listed largest blanks. Optional measured boards retain exact layouts when actual stock is known. Plywood uses real sheet sizes and optimized layouts, rather than area division.

Saved checked supply and pending orders continue to affect remaining purchases correctly. A short reconciliation appears when those facts exist. **Advanced purchasing & recorded supply** contains the previous detailed supply and allocation tools; fresh planning projects can simply use the ordinary totals. Required, Available for project, Pending, Physical shortage and Still to order retain separate meanings. Pending deliveries are not material already available for building.

**Print / export shopping list** uses the same scope and calculation as the visible list. It retains the existing scoped PDF packet and shopping CSV export.

## Measurements, saving and checks

Enter lengths such as `30`, `34 1/2 in`, `533 mm` or `8 ft`. Edit a field and press Enter or leave it to apply. Rejected input keeps accepted geometry intact and explains the problem beside the field. Merely opening or focusing a rounded display never changes the stored exact dimension. Display units are in the project menu.

**Save / Ctrl+S** writes the current project file. The first save asks for a name and folder, using your project name as the suggestion. Later saves update that same file. **Save As**, under **… beside Save** or the project-name menu, creates another file and makes it current; the original stays where it was. The chooser starts in the current file's folder with its filename. Ctrl+Shift+S also opens Save As.

Open **… beside Save** to see the actual **File** and **Folder**, or choose **Copy file location**. The project title can differ from the filename. **Open project** starts in the current file's folder. Keep the editable project file as well as exported plans and shopping packets.

Valid measurements still being typed are submitted before Ctrl+S. Rejected or unapplied text is never written as design data: ordinary Save saves the accepted design and states that those inputs were not included. **Save & continue** requires you to correct or confirm marked inputs first; **Keep editing** returns to them.

Recovery copies are written periodically while there are unsaved changes. They protect work but do not replace choosing a project file with Save. **Open automatic copy** opens that version directly as unsaved work. The prompt identifies both versions and lists change highlights; it appears when opening a project whose automatic copy contains different design or recorded-work information. A revision-number-only difference does not trigger it. Your saved file is unchanged until Save; use Save As to keep both alternatives. **Use saved file** discards that checkpoint so it will not keep prompting. **Decide later** preserves it for later; use Save As to protect new work while the retained copy stays untouched. New starts a fresh project. Saving or explicitly discarding changes retires an observed checkpoint only after the file operation succeeds. Changed, unrelated or unreadable recovery data is kept with an explanation.

Atomic replacement and previous-save backups remain in place. Older supported files migrate in memory; opening does not rewrite them. AI cabinet imports and source JSON remain under Advanced tools.

Expand **Show checks** for affected-object fit, construction, hardware and installation details. A closed fit does not establish door/drawer operating clearance or mounting/sink support. Site/product evidence remains necessary where indicated. Parts dimensioned and installation verified are different facts. No universal wall gap is assumed.

Historical supply, partial cuts, assemblies and handoffs remain preserved. **Recorded supply & work** in the project menu's Advanced tools exposes retained management context. Design edits and Undo do not undo physical work; explicit corrections retain the original basis. This is optional when planning a new house.

## Supported scope

Straight runs, islands, supported bases/uppers/tall modules, sinks, self-built rectangular drawers and existing construction/hardware profiles remain available. Countertop design, corners, CNC, 3D, arbitrary joinery and structural certification are outside this workflow. Missing construction/site information stays provisional.

Native cut sizes and maps follow the selected inches/mm display. ≈ marks a presentation approximation: inch fractions are exact where supported, other inches show three decimals, and mm shows two decimals. Calculations, saved lengths and exports retain their existing exact data; confirm any approximation before marking a cut.


## Finding the deeper settings

The project-name menu (beside SawDraft) contains **Project name & currency…** and explicit Advanced tools. **Project checks** always covers the whole project, even while a single wall is selected.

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
