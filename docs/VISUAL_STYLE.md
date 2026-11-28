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

The inspector shows a cabinet preview beside its main measurements, then fronts and optional detail disclosures. Keep Duplicate/Delete visible at its bottom. Use the same control shapes, typography and color roles for windows, appliances and future objects.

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

Measured orthographic assembly views and supported joint cross-sections lead the selected guide. Sage-topped paper cards hold local parts and relevant instructions together, side by side on wide windows and stacked on smaller ones. Use dark readable outlines and shop-readable exact fraction/metric measurements. Approximate material colors and thumbnails are illustrative. All geometry and machining come from calculated parts; never use the concept bitmap as a dimensioned drawing. Opaque views may hide members, so retain every physical part key in the adjacent schedule and intentional part inspection. Kick plates include a top view to show their independent support layout. Part drawings, hardware references and construction checks remain accessible without a production checklist. Joinery revisions are a later construction decision, not a styling change.


## Cut list

Keep the Plans shell, named scope and green printer action; the cutting heading is Cut your parts. Use a sage illustrated summary for blanks on physical maps, schedule-only hardwood and mapped sheets/boards. These counts are allocations, not purchasing totals. Amber announces excluded quantities or cutting checks once, with a direct review action. The material selector filters content while full-scope totals remain explicitly named. Keep the selector/view controls above the scrolling content; let summaries scroll away so small windows can show full maps.

Cut sizes uses outlined paper tables with sage column headers and alternating warm rows, grouped by material/thickness/rip width. Reserve real column widths and left-align headings with their values. Quantity and raw dimensions lead, with grain/orientation and different finished sizes kept visible. Parts & maps provides source members, stable per-instance keys and layout links. Reuse the existing supplies atlas for sheet/hardwood cues; illustrations never select a material.

Physical map cards show actual proportions, stock width/length, a grain/length arrow, strong blank outlines and material-colored fills. Sage means a planned reusable remnant; it does not add inventory. Use the full part key where it fits and a local number otherwise, always backed by the matching legend and hover/inspection. Wide windows put a bounded scrolling legend beside the drawing; small windows use a labeled disclosure. Keep mapped versus bulk schedule-only versus excluded instances distinct. Human sheet/board numbers are local to the current report, with the original map reference on hover. Preserve exact optimizer output and the existing PDF/CSV export composition.

## Open bookcases

The [approved bookcase concept](design/bookcase-concept.png) extends the same walnut and green visual language. Recessed walnut backs and actual shelf thicknesses expose the open interior. Draw the accepted geometry, including separate box seams and one floor plinth; do not add decorative books or fictional shelves. First select the whole assembly, then a shelf. Outline all case modules for whole-bookcase selection; use the same green selection for a selected shelf. One contextual header/Close action and fixed Duplicate/Delete actions keep the small-window inspector usable.

## Crown / top finish

The [approved three-profile study](design/crown-styles-concept.png) extends walnut Shaker fronts with restrained square stepped, angled and soft cove top finishes. The selector includes a clear None option and small original vector profile previews. Share the same style-band geometry between the selector, native elevation and printed elevation; the profile drawing is illustrative, not a milling template. Render above the actual case, inside its top/ceiling envelope. Horizontal walnut grain and restrained contour/shadow lines distinguish steps, a planar angled face and a concave cove. Crown click selection returns the owning upper/bookcase editor. Keep height/projection in that contextual editor, retain ordinary scrolling and fixed Duplicate/Delete actions at both supported sizes, and leave Preview free of editing annotations.

Shopping shows provisional crown trim in a warm outlined section with named style, cabinet and estimated linear feet. Existing buying totals remain explicit about exclusions. Do not represent a profile as plain sheet stock or give a fabricated price/machining instruction.

## Everyday usability cleanup

Use two stable Design toolbar rows: room/wall selection with Room setup and Materials & hardware, then wall length, ceiling, Add cabinet, Add opening and Wall settings. The cabinet name is one editable heading. Keep one set of dimensions/actions, direct Drawer sizes & style, View all sides & parts, Position, Construction & hardware and Custom layout sections. Occasional additions belong last under Add above this cabinet. Short collapsed kick-plate headings keep the inspector width stable; status and inheritance explanations belong inside. Never nest the complete old cabinet editor in this inspector.

The insertion chooser groups small illustrative wood/appliance tiles under Cabinets, Appliances and Bookcase / space. Explain the right-end fitting allowance adjacent to available width, and call a fill-to-maximum action Fill this space. Material settings use their own focused window, separate from Enter prices; show actual material names and assignments and the preview-color distinction. Review headings describe build decisions while retaining full evidence/exclusion explanations. Native cutting uses the selected display units and an explicit approximation/precision note without rounding calculated geometry.


Deeper editors follow the same compact inspector in Design and all-side inspection. Keep fixed whole-cabinet Duplicate/Delete actions, a clear Back to task path and named part references/materials. Wall fit is a short band/free-width summary with Fitting settings; the former gap-management form is retired. Group wall settings by measurement purpose. Custom fronts/shelves use type/position headings and readable Remove actions, with explicit measurement datums. Use object and material names in selected controls; a single available construction method is a label, with Customize construction available. Keep source JSON in explicit Advanced tools and label global checks as project-wide. Small appliance labels truncate on one line rather than splitting words into fragments.


## Room organization

Use Room for the physical room and Wall/Island for its independently edited elevations. Show the area kind beside its name, keep direct + Wall/+ Island actions visible, and list the room's areas together before its measurements in Room settings. Retain full names on hover when a selected label is shortened. Report scope uses the same everyday labels; internal Run IDs and saved names are preserved.


## Recovery choices

Keep recovery as one compact comparison: why it appeared, saved filename/project,
automatic copy and useful change highlights. Place the decision buttons and short
keep/delete explanations outside bounded scrolling content. Exact internal paths
and additional differences belong in disclosures. Do not imply that a crash was
detected or that an automatic copy is necessarily newer or preferable.
