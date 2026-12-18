# Shopping illustrations

`supplies-atlas.png` is embedded artwork generated with the built-in `image_gen` tool for TICKET-021. It is a 4-column × 3-row transparent atlas, sampled through texture UVs by `src/ui/shopping_art.rs`. The original generated file is retained at `/home/buddy/.codex/generated_images/01a1ffed-909d-79a0-9236-d88e5708854b/exec-da58feea-331a-4ce2-bcb3-e9bc7cd0edb9.png`. No external runtime image service or network request is needed.

Tiles, row-major: plywood stack; hardwood boards; concealed hinge; drawer slides; cabinet pull; screws; shelf supports; glass; walnut swatch; pale plywood swatch; poplar swatch; MDF swatch. Material names provide approximate swatch cues; unknown material types receive a category illustration. Hardware kinds select category icons. These are illustrations, not product photos, species verification, finish choices or dimensional evidence. The actual saved material/product names, stock sizes and SKUs remain authoritative. No material-selection capability or purchasing arithmetic is derived from image pixels. The approved Shopping reference is `docs/design/shopping-concept.png`.

## Generation prompt

Use case: productivity-visual / UI asset sprite sheet.
Create ONE transparent PNG sprite atlas for a polished DIY cabinet shopping app. Landscape 4:3 canvas, EXACTLY FOUR equal-width columns and THREE equal-height rows, 12 tiles in a strict regular grid. Each tile is square. Fully transparent background, no grid lines, NO TEXT, NO letters, NO numbers, NO labels, NO tile frames. Every object centered in its own cell, contained well inside its cell with 15% transparent padding; absolutely no crossing between cells. Consistent softly realistic illustrated product icons, warm natural wood, brushed silver hardware, bold clean readable silhouette and fine dark outlines, very subtle contact shadow on transparency. Match tasteful high fidelity desktop UI woodworking supplies illustrations, clear even at 40 pixels.
Row 1, from left to right: (1) small tidy stack of three pale plywood sheets showing layered edges in a gentle isometric perspective; (2) two warm walnut hardwood boards stacked slightly offset, end grain visible; (3) single familiar brushed-silver concealed cabinet cup hinge shown open, its circular cup and mounting plate recognizable; (4) pair of telescopic brushed-silver drawer slides, long horizontal low-profile rails angled slightly, show ball-bearing detail simply.
Row 2 left to right: (5) single dark bronze horizontal cabinet bar pull, two mounting posts, long and easy to recognize; (6) three simple silver wood screws together; (7) four small silver shelf-support pins together; (8) small square pale blue-gray translucent glass pane with dark thin edge and restrained reflected highlight.
Row 3 left to right: four front-on rounded rectangular material swatches, each fills 75% width and 65% height of its own cell, comparable scale, no 3D boards: (9) rich medium-dark walnut with real brown wood grain; (10) pale creamy birch plywood with subtle grain; (11) pale slightly yellow-green poplar hardwood with quiet grain; (12) neutral warm tan MDF with fine uniform fiber texture, NO decorative wood grain.
Assets are illustrative category/material cues, no logos or branding. Make the top eight icons individually distinct and avoid tiny fussy details. Keep exact cell order and spacing.


## Headless PDF thumbnails

`pdf-tiles.rgb` contains the same twelve atlas cells, in row-major order, each
resized to 48 × 48 pixels and composited over white, RGB bytes without headers
(12 × 48 × 48 × 3 = 82,944 bytes). `src/export/visual/shopping.rs` embeds these in
PDF inline images, so headless exports need no GUI/image decoder dependency.
They retain the atlas provenance and illustrative-only limitations above.
To regenerate using Pillow: crop each cell at `width/4` × `height/3`, resize to
48 × 48 with LANCZOS, alpha-composite over opaque white, convert to RGB, and
concatenate each cell's `tobytes()` in row-major order.
