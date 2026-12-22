# DiaCraft decorative sets for 0.2.6: reference boards

The original selection of 21 boards includes collection A for page backgrounds and for borders and titles. Two further embellishment boards bring the collection to 23 labelled sheets, each a 1600 × 1000 px RGB PNG. Twenty-two sheets describe 224 designs. The remaining sheet shows the Quayside Folio thumbnail frame on six example subjects.

The boards are a design reference. The program does not read them, and no build or test needs them. This manifest records where they came from and the drawing recipe of each design. It records no implementation: a recipe is a target for vector geometry and theme values in the program. [ATTRIBUTION.md](../../../../ATTRIBUTION.md) gives the code path of each built design, and [implementation.md](implementation.md) says how each set was built.

## Collection

| Group | Designs | Boards |
|---|---|---|
| Page backgrounds | 24 backgrounds | [folio-a-01](page-backgrounds/folio-a-01.png) (12) · [folio-a-02](page-backgrounds/folio-a-02.png) (12) |
| Borders and titles | 24 frames | [folio-a-01](borders-and-titles/folio-a-01.png) (12) · [folio-a-02](borders-and-titles/folio-a-02.png) (12) |
| Org chart style families | 12 families | [families](org-chart-families/families.png) (12) |
| Callout styles | 18 callouts | [callouts-01](callouts/callouts-01.png) (9) · [callouts-02](callouts/callouts-02.png) (9) |
| Container styles | 15 containers | [containers-01](containers/containers-01.png) (8) · [containers-02](containers/containers-02.png) (7) |
| Data graphic styles | 16 data graphics | [data-01](data-graphics/data-01.png) (8) · [data-02](data-graphics/data-02.png) (8) |
| Embellishments | 41 ornaments | [ornaments-01](embellishments/ornaments-01.png) (9) · [ornaments-02](embellishments/ornaments-02.png) (9) · [embellishments-03](embellishments/embellishments-03.png) (12) · [embellishments-04](embellishments/embellishments-04.png) (11) |
| Theme colour sets | 24 palettes | [palettes-01](theme-colours/palettes-01.png) (12) · [palettes-02](theme-colours/palettes-02.png) (12) |
| Connector line ends and styles | 30 markers and 20 dash patterns | [markers-01](connector-styles/markers-01.png) (12) · [markers-02](connector-styles/markers-02.png) (9) · [markers-03](connector-styles/markers-03.png) (9) · [dashes-01](connector-styles/dashes-01.png) (11) · [dashes-02](connector-styles/dashes-02.png) (9) |
| Template thumbnail frames | One frame with six examples | [quayside-folio](template-frames/quayside-folio.png) (6) |

The number after a board is the designs it shows. Some final sheets use part of the last row. The thumbnail sheet places six full-size frames across two rows.

## Where the boards came from

The generator originals of these 23 boards came from built-in ImageGen on 2026-11-28. The tool supplied no model version. The generator received text only: no reference image was supplied with any prompt.

DiaCraft's own material was reviewed for colour and form: [the branding notes](../../../branding.md), the icon master, cover and splash under `assets/branding/`, and the organization chart, swimlane and simple flowchart samples under `site/assets/hashed/`. The first page-background board was rendered and visually inspected before the remaining images were generated.

Each board here is a labelled sheet. A Python script cut every cell from the generator original and placed the cells on the sheet. Captions, hex values and dash arrays were rendered with Pillow 12.3.0, in Liberation Serif and DejaVu Sans and Sans Mono, rasterized into the picture; no font file is part of this folder. What the script did to a cell depends on the group:

- Page backgrounds, and borders and titles: it cropped each cell and resized it into its place.
- Org chart, callout, container, data graphic, embellishment and line-end boards: it mapped each cell to the six shared inks and centred the drawing in its place.
- Theme colour boards: it mapped each scene to the palette's colours and drew the swatch strips and hex values.
- Line style boards: it drew the dash lines from the arrays. Only the two end nodes come from the original.
- The thumbnail board: it drew the frame around six cropped diagrams.

Neither the generator originals nor the script is in this repository. The script only lays out these specimen sheets; it is not part of the program and does not generate the product's geometry. [Generator prompts](#generator-prompts) gives the prompts word for word.

## Reading the recipes

Each recipe row gives one design's concept origin: its board and its cell, `R` for the row and `C` for the column, counted from the top left. The geometry column is the recipe's wording. The inks column lists the colours it names, the target palette for rebuilding the raster specimen.

The percentages and pixel sizes belong to the logical page or field in the notes above each table, not to the pixels of the board. A board cell pictures a design and may have another shape: a background cell is 354 × 220 px, and its logical page is 400 × 300. The stated proportions and nominal strokes are the implementation targets.

The shared inks are paper `#EFE9DC`, ink `#0B0B0C`, teal `#007A8C`, mist `#C3DCD6`, rust `#AE6549` and ochre `#CCA252`.

## Page backgrounds

Page decoration clips to a 400 × 300 logical page. Percentages use page width W and height H. Leave the centre free. Use a 2 px line wherever the individual recipe omits width. Flat fills have no outline unless specified.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [folio-a-01](page-backgrounds/folio-a-01.png) | R1 C1 | Brackish Lintel | Teal top band 5% H plus a rust 74% W rule, 2% H below it. | `#EFE9DC` `#007A8C` `#AE6549` `#C3DCD6` `#CCA252` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R1 C2 | Inkwell Bank | Black and teal vertical strips, each 6% W, separated by a 1% paper gap at the left edge. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R1 C3 | Shallow Sound | Mist lower 18% H with a 2 px teal top edge. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R1 C4 | Opposite Shores | Teal and rust clipped right triangles at opposite corners, legs 36% W. | `#EFE9DC` `#AE6549` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R2 C1 | Mica Fold | Clipped rust diamond at upper right, 2 px parallel teal chevron set 8 px out. | `#EFE9DC` `#AE6549` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R2 C2 | Double Swell | Two overlapping low cubic wave fills, teal in front and mist behind, below 28% H. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R2 C3 | Ripple Reach | Three concentric 2 px teal quarter-circle arcs centered at lower left with radii 24%, 35%, 46% W. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R2 C4 | Nested Quay | Two nested 1.5 px teal rectangles at 3% and 6% inset. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R3 C1 | Sounding Grid | 1 px grid at 7% W pitch across the bottom half fading in opacity toward its top. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R3 C2 | Reed Dots | Grid of five columns of teal dots, radius 0.7% W, 6% W pitch in the left 28% W. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R3 C3 | Estuary Wash | Full-page horizontal gradient from mist at left to paper at right. | `#C3DCD6` `#EFE9DC` |
| [folio-a-01](page-backgrounds/folio-a-01.png) | R3 C4 | Basalt Steps | Three adjacent teal rectangular steps, each 14% W wide with heights 12%, 24% and 36% H, bottom-right aligned. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R1 C1 | Tern Cut | Two shallow ink chevrons in the upper left, 3 px lines, span 18% W. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R1 C2 | Slipway Rise | A broad mist diagonal polygon rises from lower left to 34% H at right, bordered by teal 2 px. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R1 C3 | Folio Seam | An inner paper panel on mist ground, with a straight dark teal 2 px vertical seam 10% from left. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R1 C4 | Shoal Window | A single oversized mist ring clipped to the top-right corner, outer radius 32% W and width 5% W. | `#EFE9DC` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R2 C1 | Spindle Rain | Four groups of three 1.5 px teal diagonal lines near the upper edge. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R2 C2 | Reef Shelf | A short teal header block occupying top-left 32% W and 8% H with a thin ink rule continuing to right. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R2 C3 | Salt Ladder | Five horizontal teal 2 px ticks down the left edge at 11% H intervals with increasing lengths. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R2 C4 | Silt Halo | A soft radial mist-to-paper gradient biased to the upper right. | `#EFE9DC` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R3 C1 | Jetty Teeth | Six narrow dark teal rectangles hang from the upper right edge in a diminishing series. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R3 C2 | Firth Fan | Three adjacent triangular rays, mist, teal and paper, radiating inward from bottom right. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R3 C3 | Pebble Slope | A diagonal drift of five mist disks growing from radius 1% to 5% W in the lower left. | `#EFE9DC` `#C3DCD6` |
| [folio-a-02](page-backgrounds/folio-a-02.png) | R3 C4 | Tidal Fold | Two overlapping angled ribbons of teal and rust cut off at upper right. | `#EFE9DC` `#007A8C` `#AE6549` `#C3DCD6` |

## Borders and titles

Start with a 400 × 300 logical page. Inset the perimeter by 6% of the shorter edge. Reserve a 20–28 px band for the title and 8 px of horizontal text padding. Use a 2 px perimeter and 1 px inner rules unless specified. Place live title text inside the blank plate, with ink on light fills or paper on dark fills.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [folio-a-01](borders-and-titles/folio-a-01.png) | R1 C1 | Harbor Docket | 2 px ink inset frame with a wide teal rectangular title plate interrupting the top-left edge. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R1 C2 | Folded Current | Inset 2 px teal rule with a paper ribbon across its top center, triangular dark folded ends. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R1 C3 | Reed Ledger | 1 px ink frame with a 6 px teal left spine and a mist title cell at the foot. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R1 C4 | Beacon Notch | Ink octagonal cut-corner frame with a rust rectangle centered in the bottom edge. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R2 C1 | Mooring Plate | Thin teal frame with a rounded teal cartouche at top center and two paper circular rivets. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R2 C2 | Slipcase Rule | Two inset rectangular 1 px rules with a horizontal paper knockout reserved for a title at top right. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R2 C3 | Narrows Tab | Single 2 px teal frame with one stepped file tab rising from upper-left quarter. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R2 C4 | Sextant Corners | Four detached 3 px L corners plus pair of teal thin rules bracketing a bottom-center title slot. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R3 C1 | Mudflat Ribbon | Ink outer 1.5 px frame with broad mist header ribbon and a swallowtail cut at its right end. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R3 C2 | Tapered Quill | 1.5 px ink rectangular frame with a horizontal rust pointed banner through the lower-left edge. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R3 C3 | Pond Gate | 2 px teal frame split at top center, with two facing round caps and an unfilled title window. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-01](borders-and-titles/folio-a-01.png) | R3 C4 | Cairn Margin | Four ink L-corners around a centered raised teal outline title tab across the upper margin; 3 px corners and 2 px tab. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R1 C1 | Ferry Ticket | Frame with semicircle ticket notches at side midpoints, 2 px teal, horizontal top title band in mist. | `#EFE9DC` `#C3DCD6` `#007A8C` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R1 C2 | Sea Glass Rail | Two tall 3 px vertical teal rails joined by thin ink top and bottom rules; floating mist title panel near top. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` `#CCA252` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R1 C3 | Tidal Index | 1 px ink frame, teal title tab attached to the upper-right third with clipped inner corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R1 C4 | Dockside Seal | 1 px teal frame with a centered bottom teal disk and narrow rectangular teal nameplate beside it. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R2 C1 | Bamboo Bend | 2 px teal radius-12 frame interrupted by straight rust title bar at top left. | `#EFE9DC` `#AE6549` `#007A8C` `#C3DCD6` `#CCA252` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R2 C2 | Cliff Register | A 2 px stepped upper-left corner around an inset cream title field and a plain frame on other three edges. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R2 C3 | Ink Moor | 2 px ink frame anchored by a filled ink rectangle at lower right for reversed title. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#AE6549` `#CCA252` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R2 C4 | Loam Saddle | 1 px dark frame with a rust trapezoid straddling the top edge at center. | `#EFE9DC` `#AE6549` `#0B0B0C` `#CCA252` `#C3DCD6` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R3 C1 | Needle Bay | Broken 2 px teal frame with a small diamond finial on each side of a top-center title gap. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R3 C2 | Harbor Sill | A 5 px ink bottom sill with a mist title cell centered directly above, plus a 1 px outer rectangular frame. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R3 C3 | Salt Cartouche | Rounded teal inset border, with a horizontal outlined capsule crossing the top edge. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [folio-a-02](borders-and-titles/folio-a-02.png) | R3 C4 | Paper Anchorage | 2 px ink frame interrupted by teal side brackets enclosing a title slot at bottom center. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#007A8C` `#AE6549` `#CCA252` |

## Org chart style families

Use nominal 84 × 34 nodes with 8 px horizontal padding and 11 px live name/role text. A pair of horizontal strokes on each card locates the two text baselines. Connect the five cards across three levels with a 1.5 px orthogonal ink bus. A single 18 px disk, square or diamond inside a card reserves a portrait slot where listed.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [families](org-chart-families/families.png) | R1 C1 | Tide Ledger | Square paper cards with 2 px ink edges, a 4 px teal header stripe and centered text strokes; no photo. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [families](org-chart-families/families.png) | R1 C2 | Shell Locket | Rounded paper cards outlined 2 px teal, circular photo placeholder on left, two short text strokes to its right. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R1 C3 | Reed Post | Tall mist rectangles with 3 px teal left spine and left aligned text, no photo. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R1 C4 | Folio Stack | Paper rectangular cards with a rust backing sheet offset down-right 4 px, 1.5 px ink outline, centered text, no photo. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [families](org-chart-families/families.png) | R2 C1 | Harbor Caps | Teal pill nodes with centered paper text strokes, no photo; dark thin square elbow connectors. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R2 C2 | Pebble Ledge | Cream cards with rounded upper corners, dark 3 px baseline, small square photo at left, right text. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [families](org-chart-families/families.png) | R2 C3 | Kelp Clip | Chamfered upper-right corner on mist node; thin teal outline, left aligned text and no photo. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R2 C4 | Ink Lantern | Dark ink rectangles form nodes; centered cream lines and a single teal side tick; no photo. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#007A8C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R3 C1 | Estuary Pair | Split horizontal paper card, solid teal left quarter holding a cream circular photo, text on the right. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [families](org-chart-families/families.png) | R3 C2 | Weathered Sail | A 2 px rust outline on pale trapezoid cards with centered text strokes, no photo. | `#EFE9DC` `#AE6549` `#CCA252` `#0B0B0C` `#C3DCD6` |
| [families](org-chart-families/families.png) | R3 C3 | Quay Badge | Wide pale capsule with a small outlined diamond photo slot at left and text strokes to its right. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [families](org-chart-families/families.png) | R3 C4 | Salt Pillar | Rectangular paper cards with two thin teal bottom rules, left text strokes and a small right circular photo. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` `#CCA252` |

## Callout styles

Start with a 160 × 90 logical annotation. Where not specified, use 2 px contours, 1.5 px leaders and a solid 4 px radius anchor. Keep text 8 px from the contour. A guide stroke locates live annotation text.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [callouts-01](callouts/callouts-01.png) | R1 C1 | Tern Whisper | Paper 2 px teal rectangle with a triangular tail on the bottom left. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [callouts-01](callouts/callouts-01.png) | R1 C2 | Pebble Reply | Mist capsule speech bubble with a rounded lower-right hook, 2 px ink outline. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [callouts-01](callouts/callouts-01.png) | R1 C3 | Reed Leader | A single elbow leader ends at a teal circular anchor, with two thin horizontal ink rules at the opposite end. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` `#CCA252` |
| [callouts-01](callouts/callouts-01.png) | R2 C1 | Salt Bracket | Left vertical ink bracket 3 px with a rust midpoint dot and two short horizontal guide rules extending right. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [callouts-01](callouts/callouts-01.png) | R2 C2 | Folded Husk | A cream note rectangle with 2 px ink stroke and small folded rust triangular top-right corner. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [callouts-01](callouts/callouts-01.png) | R2 C3 | Lantern Pin | Teal hexagonal badge with a central cream circle, on a thin vertical stem with a dot. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` |
| [callouts-01](callouts/callouts-01.png) | R3 C1 | Quay Elbow | Paper square with a 2 px dark teal orthogonal two-segment leader extending to lower right, open circle at tip. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [callouts-01](callouts/callouts-01.png) | R3 C2 | Shell Murmur | Paper ellipse outlined 2 px teal with three shrinking bubble circles toward the lower right. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [callouts-01](callouts/callouts-01.png) | R3 C3 | Tide Pennant | A swallowtail teal pennant attached to a thin black mast with a round foot. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [callouts-02](callouts/callouts-02.png) | R1 C1 | Ink Spur | Near-black paper-cut speech rectangle with triangular side spur and two fine cream strokes. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [callouts-02](callouts/callouts-02.png) | R1 C2 | Mooring Tag | Mist luggage-tag pentagon with a teal circular hole and short curved 2 px tether. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#007A8C` `#AE6549` `#CCA252` |
| [callouts-02](callouts/callouts-02.png) | R1 C3 | Split Sprig | One teal forked leader dividing into two rust dot anchors, with a horizontal rule for text. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [callouts-02](callouts/callouts-02.png) | R2 C1 | Bay Aperture | An open teal circular ring attached diagonally to a floating cream note rectangle. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` `#CCA252` |
| [callouts-02](callouts/callouts-02.png) | R2 C2 | Net Float | A rust outlined diamond badge, cream center, suspended from a two-segment black leader. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [callouts-02](callouts/callouts-02.png) | R2 C3 | Pearl Slip | A paper capsule with a single teal roundel at left end and two fine black guide strokes. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [callouts-02](callouts/callouts-02.png) | R3 C1 | Crease Flag | Two overlapping rectangular rust and cream note flags with clipped upper corners and 1.5 px black keyline. | `#EFE9DC` `#AE6549` `#0B0B0C` `#CCA252` `#C3DCD6` |
| [callouts-02](callouts/callouts-02.png) | R3 C2 | Marsh Post | An upright teal pin, small circular head and right-facing rectangular note attached flush near top. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [callouts-02](callouts/callouts-02.png) | R3 C3 | Cove Brace | A 3 px teal right square brace, short leader to an ink dot, two thin rules to its left. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` `#CCA252` |

## Container styles

Use a nominal 240 × 130 container with 10 px content padding. Default to a 2 px outer keyline, 1 px subdivisions and 20% H header height. Context nodes and links in the examples represent enclosed content.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [containers-01](containers/containers-01.png) | R1 C1 | Marsh Header | Cream 2 px ink rectangle with a full-width teal 18% H header. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [containers-01](containers/containers-01.png) | R1 C2 | Folio Tab | Thin teal frame, top-left raised rectangular tab 32% W, paper interior. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [containers-01](containers/containers-01.png) | R1 C3 | Quarry Lane | Dark 2 px outline divided by two horizontal 1 px lane rules with mist left labels column. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` `#007A8C` |
| [containers-01](containers/containers-01.png) | R2 C1 | Reed Sleeve | Broad 12% W teal strip on left edge of otherwise fine ink frame with rounded right corners. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` `#CCA252` |
| [containers-01](containers/containers-01.png) | R2 C2 | Lacuna Rim | A 2 px teal pill-shaped frame with slim 1 px horizontal header separator. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` `#CCA252` |
| [containers-01](containers/containers-01.png) | R2 C3 | Sail Canopy | Trapezoidal rust top band above a rectangular 2 px ink frame, no inner divisions. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [containers-01](containers/containers-01.png) | R3 C1 | Pier Posts | Heavy teal 5 px left and right posts joined by a fine top and bottom line, light mist header. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#CCA252` `#AE6549` |
| [containers-01](containers/containers-01.png) | R3 C2 | Dune Pocket | Cream square envelope-like frame with diagonally clipped lower-right corner and mist top tab. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [containers-02](containers/containers-02.png) | R1 C1 | Sounding Bay | A wide mist top quarter and two thin teal vertical partitions below it, ink frame. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` `#007A8C` `#CCA252` |
| [containers-02](containers/containers-02.png) | R1 C2 | Elm Ledger | White paper frame with a teal header underline and three short rust index ticks at top left. | `#EFE9DC` `#0B0B0C` `#007A8C` `#AE6549` `#C3DCD6` `#CCA252` |
| [containers-02](containers/containers-02.png) | R1 C3 | Harbor Hinge | Left tall teal hinge stripe with two paper rivet circles, thin ink rectangular container. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [containers-02](containers/containers-02.png) | R2 C1 | Tern Nest | Two nested radius-10 rectangles, 3 px mist outside and 1.5 px teal inside, open header band. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` |
| [containers-02](containers/containers-02.png) | R2 C2 | Coil Frame | Rounded rectangle with top-right corner replaced by two concentric quarter circle arcs and a teal header rule. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` `#CCA252` |
| [containers-02](containers/containers-02.png) | R2 C3 | Silt Terrace | A stepped upper edge with a raised dark teal right header bay above a thin ink body. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [containers-02](containers/containers-02.png) | R3 C1 | Polder Rail | Two open parallel dark teal horizontal rails and short endcaps delineating a mist-backed container. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` |

## Data graphic styles

Render linear samples in a 120 × 32 field and radial samples in a 48 × 48 field. Keep 2 px keylines and 1.5 px secondary strokes unless a recipe supplies a width. Bars start from a shared zero baseline. Example values specify the visual state to reproduce.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [data-01](data-graphics/data-01.png) | R1 C1 | Estuary Gauge | One horizontal mist track with teal bar filled to 65%, square ends, small black threshold notch at 80%. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [data-01](data-graphics/data-01.png) | R1 C2 | Reef Beads | Seven evenly spaced outlined circles; first four filled teal, last three left paper, 2 px outlines. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [data-01](data-graphics/data-01.png) | R1 C3 | Ink Reservoir | Vertical slim 2 px ink thermometer with rust bulb, teal level to 60% of its height. | `#EFE9DC` `#AE6549` `#007A8C` `#0B0B0C` `#CCA252` |
| [data-01](data-graphics/data-01.png) | R2 C1 | Lantern States | Three equal round lamps inside a capsule, from left rust, muted ochre and teal, each carrying a unique simple inner mark. | `#EFE9DC` `#AE6549` `#CCA252` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [data-01](data-graphics/data-01.png) | R2 C2 | Salt Horizon | Three horizontal teal bars on shared baseline, lengths 75%, 50%, 30%, no axes. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [data-01](data-graphics/data-01.png) | R2 C3 | Shingle Stack | Ten small rectangles arranged in two columns of five, from bottom six teal, four mist. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [data-01](data-graphics/data-01.png) | R3 C1 | Tidal Orbit | One progress ring with teal 72% clockwise arc and mist remaining track, stroke 10% of diameter. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [data-01](data-graphics/data-01.png) | R3 C2 | Quill Tally | Four vertical strokes and a single diagonal slash crossing all four to signify a group of five, 4 px teal. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [data-02](data-graphics/data-02.png) | R1 C1 | Harbor Dial | Semicircular mist gauge with 4 px ink needle angled to upper right, rust pivot circle. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [data-02](data-graphics/data-02.png) | R1 C2 | Sedge Flags | Three small pennant symbols aligned left to right, increasing pole height, first two teal, last mist. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [data-02](data-graphics/data-02.png) | R1 C3 | Pearl Steps | A rising series of five circles on a subtle baseline, diameters increase from 6 to 22 px, teal fill. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [data-02](data-graphics/data-02.png) | R2 C1 | Kelp Spark | Five-point jagged teal sparkline with one small rust endpoint dot, 3 px stroke. | `#EFE9DC` `#007A8C` `#C3DCD6` `#AE6549` |
| [data-02](data-graphics/data-02.png) | R2 C2 | Sail Tag | Solid teal horizontal pentagonal tag, pointed at right. Two short centered paper strokes mark text placement. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [data-02](data-graphics/data-02.png) | R2 C3 | Cove Signal | Three small triangles oriented up, flat bar and down respectively; teal, dark ink and rust with distinct silhouettes. | `#EFE9DC` `#AE6549` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [data-02](data-graphics/data-02.png) | R3 C1 | Mica Meter | Five equal diamond tiles in a horizontal row, three teal, two hollow with 2 px teal edge. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [data-02](data-graphics/data-02.png) | R3 C2 | Current Split | A horizontal stacked proportion bar with segments 50% teal, 30% mist, 20% rust, inside a thin ink frame. | `#EFE9DC` `#007A8C` `#C3DCD6` `#AE6549` `#0B0B0C` `#CCA252` |

## Embellishments

Use a 48 × 48 logical glyph window for compact ornaments and 100 × 28 for dividers. Preserve aspect ratio. Default to 2 px strokes and solid fill for disks, leaves and blocks.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [ornaments-01](embellishments/ornaments-01.png) | R1 C1 | Tide Spandrel | Three nested teal quarter-circle arcs, with a small dark dot at the inner corner, 2 px outlines. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` |
| [ornaments-01](embellishments/ornaments-01.png) | R1 C2 | Salt Stitch | Straight horizontal ink divider with five pairs of short oblique teal stitch marks in the middle. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [ornaments-01](embellishments/ornaments-01.png) | R1 C3 | Reed Rosette | Six narrow teal diamond petals arranged around a circular paper core with 1 px ink rim. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [ornaments-01](embellishments/ornaments-01.png) | R2 C1 | Ink Weir | Three rising rectangular teeth on a solid teal base with two short black flanking rules. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [ornaments-01](embellishments/ornaments-01.png) | R2 C2 | Tern Flights | Three open chevrons of progressively smaller size pointing to right, 3 px teal strokes. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [ornaments-01](embellishments/ornaments-01.png) | R2 C3 | Pebble Stop | A horizontal thin ink rule interrupted by three centered rust circles with the middle circle larger. | `#EFE9DC` `#AE6549` `#0B0B0C` `#C3DCD6` `#CCA252` |
| [ornaments-01](embellishments/ornaments-01.png) | R3 C1 | Kelp Frond | Geometric frond: an inclined teal stem with four pairs of narrow rhombus leaves. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [ornaments-01](embellishments/ornaments-01.png) | R3 C2 | Folio Seal | Double-ring teal circular stamp with an ink central rhombus and four small edge ticks. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [ornaments-01](embellishments/ornaments-01.png) | R3 C3 | Quay Knuckle | An L corner with a square teal elbow and two parallel rust accent lines at the ends. | `#EFE9DC` `#007A8C` `#AE6549` `#CCA252` `#C3DCD6` |
| [ornaments-02](embellishments/ornaments-02.png) | R1 C1 | Cairn Divider | Three centered filled ink rectangles stack vertically and taper to the top. Two slender vertical teal rails flank the stack. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [ornaments-02](embellishments/ornaments-02.png) | R1 C2 | Shell Fan | Five simple ink rays radiate from a teal semicircular base, clipped by a common arc silhouette. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [ornaments-02](embellishments/ornaments-02.png) | R1 C3 | Ledger Sprout | Fine vertical ink rule branching into two teal diamond leaves at the top. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [ornaments-02](embellishments/ornaments-02.png) | R2 C1 | Drift Knot | A simple open continuous teal square spiral with 2.5 turns, uniform 3 px stroke. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [ornaments-02](embellishments/ornaments-02.png) | R2 C2 | Copper Wake | Two opposing 2 px rust sine arcs meet at a short teal central baseline. | `#EFE9DC` `#AE6549` `#CCA252` `#C3DCD6` `#007A8C` |
| [ornaments-02](embellishments/ornaments-02.png) | R2 C3 | Paper Burr | A small eight-point teal starburst made by crossing two filled squares, center cut out as paper disk. | `#EFE9DC` `#007A8C` `#C3DCD6` |
| [ornaments-02](embellishments/ornaments-02.png) | R3 C1 | Reef Compass | Four elongated teal kite shapes around a small rust center, with shorter diagonal 1 px ticks. | `#EFE9DC` `#007A8C` `#AE6549` `#C3DCD6` `#0B0B0C` |
| [ornaments-02](embellishments/ornaments-02.png) | R3 C2 | Firth Hook | One broad geometric bent right arrow with squared tail and a tiny rust circle at the bend. | `#EFE9DC` `#007A8C` `#AE6549` `#C3DCD6` |
| [ornaments-02](embellishments/ornaments-02.png) | R3 C3 | Silt Chain | A horizontal divider composed of five touching outlined teal lozenges with ink dots at the two ends. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R1 C1 | Nacre Clasp | 100 × 28. Join two teal #007A8C curved ribbons at both tips to outline a 54 × 20 almond. Taper each ribbon from 3 px at its midpoint to zero at the tip. Centre a 9 px rust #AE6549 disk in the opening and extend a 1.5 px ink #0B0B0C horizontal stem from each tip. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R1 C2 | Ledge Arcade | 100 × 28. Cut three evenly spaced upward semicircles of radius 8 from the bottom of a 78 × 21 teal #007A8C rectangle. Use paper #EFE9DC for the cutouts. Cap the top with a 1.5 px ink #0B0B0C rule. | `#EFE9DC` `#007A8C` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R1 C3 | Scree Cascade | 48 × 48. Step four axis-aligned squares down and right, ordering side lengths 14, 10, 7 and 4. Leave a 2 px diagonal gap. Fill the first three teal #007A8C and the last rust #AE6549. Use unoutlined fills. | `#EFE9DC` `#007A8C` `#AE6549` |
| [embellishments-03](embellishments/embellishments-03.png) | R1 C4 | Folio Wick | 48 × 48. Construct a pointed 24 × 36 outer drop from two mirrored curves with a 1.5 px ink #0B0B0C contour. Centre a solid teal #007A8C drop, 13 × 21, in the lower half. Extend a 1.5 px ink stem down from the base. | `#EFE9DC` `#0B0B0C` `#007A8C` |
| [embellishments-03](embellishments/embellishments-03.png) | R2 C1 | Shale Hourglass | 48 × 48. Stack two opposing isosceles triangles, each 24 wide and 14 high, tip to tip. Fill the top triangle teal #007A8C and the lower triangle rust #AE6549. Centre 32 px horizontal ink #0B0B0C rules, 1.5 px thick, above and below. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R2 C2 | Rush Weave | 48 × 48. Arrange nine 9 × 9 squares on an 11 px pitch. Fill the central square rust #AE6549, the four edge-centre squares teal #007A8C and the four corners mist #C3DCD6. Use unoutlined fills and paper #EFE9DC gutters. | `#EFE9DC` `#AE6549` `#007A8C` `#C3DCD6` |
| [embellishments-03](embellishments/embellishments-03.png) | R2 C3 | Cove Transit | 48 × 48. Subtract one upward-offset ellipse from a 34 × 18 teal #007A8C ellipse to leave a shallow crescent with two upward tips. Set a 7 px rust #AE6549 disk over the hollow. Flank the bowl with 1.5 px ink #0B0B0C ticks. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R2 C4 | Polder Ladder | 100 × 28. Place two 68 px ink #0B0B0C rules 10 px apart vertically, staggered horizontally by 12 px. Link them with three vertical teal #007A8C struts at 13 px intervals. Use 2 px strokes and butt caps. | `#EFE9DC` `#0B0B0C` `#007A8C` |
| [embellishments-03](embellishments/embellishments-03.png) | R3 C1 | Flint Suture | 48 × 48. Face two solid teal #007A8C triangles outward on a shared horizontal axis, with 20 px vertical bases separated by a 7 px paper #EFE9DC gutter. Bridge their bases with three horizontal ink #0B0B0C strokes, 1.5 px thick and 5 px apart. | `#EFE9DC` `#007A8C` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R3 C2 | Quill Comma | 48 × 48. Close two cubic curves into a 21 × 30 curved wedge, with a rounded head and a fine turned-back point. Fill teal #007A8C without an outline. Place a solid 4 px ink #0B0B0C dot 3 px beyond the point. | `#EFE9DC` `#007A8C` `#0B0B0C` |
| [embellishments-03](embellishments/embellishments-03.png) | R3 C3 | Pebble Sill | 48 × 48. Make an ink #0B0B0C stepped plinth from a 42 × 4 rectangle, a narrower 30 × 3 rectangle above it, and two 8 × 2 shoulders. Centre three disks directly over it. Fill the 12 px middle disk teal #007A8C and both 7 px outer disks mist #C3DCD6. Use solid fills. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` |
| [embellishments-03](embellishments/embellishments-03.png) | R3 C4 | Reed Shuttle | 100 × 28. Centre two long, narrow teal #007A8C rhombi on horizontal axes at y=4 and y=24, each 68 × 8. Place a wider-angled 26 × 12 rust #AE6549 rhombus at their midpoint. Use unoutlined fills. | `#EFE9DC` `#007A8C` `#AE6549` |
| [embellishments-04](embellishments/embellishments-04.png) | R1 C1 | Rill Meander | 100 × 28. Follow a 4 px teal #007A8C open path through three 11 px-high square pulses, each 12 px wide on an 18 px pitch. Place a 1.5 px ink #0B0B0C horizontal dash just outside each endpoint, with a 1 px paper #EFE9DC gap. | `#EFE9DC` `#007A8C` `#0B0B0C` |
| [embellishments-04](embellishments/embellishments-04.png) | R1 C2 | Marsh Pod | 48 × 48. Rotate a 42 × 14 pointed lens by −42°. Give it a 1.5 px ink #0B0B0C outline around a paper #EFE9DC centre. Set three 6 px rust #AE6549 disks along the long axis and extend a 1.5 px ink stalk at its lower tip. | `#EFE9DC` `#0B0B0C` `#AE6549` |
| [embellishments-04](embellishments/embellishments-04.png) | R1 C3 | Ink Comb | 100 × 28. Draw a 64 × 3 ink #0B0B0C top rail. Hang seven teal #007A8C rectangular teeth, each 3 wide on an 8 px pitch, with lengths 6, 9, 12, 16, 12, 9, 6. Use unoutlined fills. | `#EFE9DC` `#0B0B0C` `#007A8C` |
| [embellishments-04](embellishments/embellishments-04.png) | R1 C4 | Dune Keystone | 48 × 48. Set three trapezoids over a common shallow arch. Use a 14 × 20 central rust #AE6549 keystone, widening at its top, and one inward-tilting teal #007A8C block on either side. Separate adjoining edges with 2 px paper #EFE9DC gutters. | `#EFE9DC` `#AE6549` `#007A8C` |
| [embellishments-04](embellishments/embellishments-04.png) | R2 C1 | Vellum Turn | 48 × 48. Outline a 34 px square in 1.5 px ink #0B0B0C. Inside the top-right corner, draw a 1.5 px ink diagonal from the top edge to the right edge. Put two parallel 1.5 px teal #007A8C diagonals and a solid 10 px-leg rust #AE6549 corner triangle above it. | `#EFE9DC` `#0B0B0C` `#007A8C` `#AE6549` |
| [embellishments-04](embellishments/embellishments-04.png) | R2 C2 | Lichen Mosaic | 48 × 48. Lay out four 15 × 15 paper #EFE9DC tiles in a square with 2 px gutters. Fill one quarter disk of radius 15 in each. In reading order, anchor the disks at the upper-left, lower-right, lower-left and lower-right tile corners. Use teal #007A8C for the first and fourth disks and rust #AE6549 for the others. Use unoutlined fills. | `#EFE9DC` `#007A8C` `#AE6549` |
| [embellishments-04](embellishments/embellishments-04.png) | R2 C3 | Shoal Buoy | 48 × 48. Draw a teal #007A8C oval 32 × 15. Clip two 2 px vertical paper #EFE9DC stripes inside it. Place a 1.5 px ink #0B0B0C mast above its centre with a solid 5 px rust #AE6549 disk at the top. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` |
| [embellishments-04](embellishments/embellishments-04.png) | R2 C4 | Cairn Aperture | 48 × 48. Draw a 34 px-side equilateral triangle in 3 px ink #0B0B0C, breaking both segments 5 px before the lower-right corner. Insert a 7 px teal #007A8C square there with 2 px paper #EFE9DC clearance. | `#EFE9DC` `#0B0B0C` `#007A8C` |
| [embellishments-04](embellishments/embellishments-04.png) | R3 C1 | Wren Tracks | 48 × 48. Make one track with three tapered 9 px teal #007A8C rays at −30°, 0° and 30° around the forward axis. Join them to a 4 px ink #0B0B0C heel at 2 px weight. Repeat once, offset diagonally by 14 px. | `#EFE9DC` `#007A8C` `#0B0B0C` |
| [embellishments-04](embellishments/embellishments-04.png) | R3 C2 | Harbor Spool | 100 × 28. Set two symmetrical outward-flaring solid rust #AE6549 trapezoids, each 18 px wide, 27 px tall at the outer edge and 17 px tall at the inner edge. Centre nine upright teal #007A8C winding strokes, 2 px thick and 20 px tall, on a 4 px pitch between the endcaps. | `#EFE9DC` `#AE6549` `#007A8C` |
| [embellishments-04](embellishments/embellishments-04.png) | R3 C3 | Frost Panes | 48 × 48. Base-align three 9 px-wide ink #0B0B0C rectangular outlines, 1.5 px thick, with 2 px gaps. Use heights 15, 25 and 19. Add a solid 4 px teal #007A8C corner triangle inside each frame, rotating it between panes. | `#EFE9DC` `#0B0B0C` `#007A8C` |

## Theme colour sets

Each strip carries ten exact sRGB values. The upper strip reads Accent 1 through Accent 6. The lower strip reads light background, dark background, text on light, then text on dark. The small geometric landscape previews the palette. Swatch interiors use their printed hex values.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [palettes-01](theme-colours/palettes-01.png) | R1 C1 | Brine Ledger | A tidal pool and three ripples. Hard-edged geometry. Six accents #007A8C, #304F59, #76ACA7, #E3B47D, #B7664E, #77865C. Light background #F4EFE3, dark background #182F34, light-theme text #132A2D and dark-theme text #F7F0DF. | `#007A8C` `#304F59` `#76ACA7` `#E3B47D` `#B7664E` `#77865C` `#F4EFE3` `#182F34` `#132A2D` `#F7F0DF` |
| [palettes-01](theme-colours/palettes-01.png) | R1 C2 | Fennel Bank | Reeds rising from two flat marsh islands. Hard-edged geometry. Six accents #536D46, #93A553, #D7AD54, #A66845, #638489, #344F55. Light background #F3F1DF, dark background #253126, light-theme text #252D20 and dark-theme text #F4F2DF. | `#536D46` `#93A553` `#D7AD54` `#A66845` `#638489` `#344F55` `#F3F1DF` `#253126` `#252D20` `#F4F2DF` |
| [palettes-01](theme-colours/palettes-01.png) | R1 C3 | Copper Flake | A triangular ridge with a low circular sun. Hard-edged geometry. Six accents #A1543B, #CA875A, #D4AC66, #486E72, #8D9990, #5C4450. Light background #F5EADF, dark background #342825, light-theme text #30231F and dark-theme text #FAEDE2. | `#A1543B` `#CA875A` `#D4AC66` `#486E72` `#8D9990` `#5C4450` `#F5EADF` `#342825` `#30231F` `#FAEDE2` |
| [palettes-01](theme-colours/palettes-01.png) | R1 C4 | Rain Quire | Three rain bands over stepped hills. Hard-edged geometry. Six accents #4D638A, #8199AC, #BEBED0, #836286, #C78868, #50665F. Light background #F0EEF2, dark background #27293C, light-theme text #242735 and dark-theme text #F4F1F7. | `#4D638A` `#8199AC` `#BEBED0` `#836286` `#C78868` `#50665F` `#F0EEF2` `#27293C` `#242735` `#F4F1F7` |
| [palettes-01](theme-colours/palettes-01.png) | R2 C1 | Dune Lichen | Overlapping dunes and one disk. Hard-edged geometry. Six accents #857443, #B49D5D, #C47751, #72856C, #487986, #554D42. Light background #F5EEDA, dark background #363228, light-theme text #342D23 and dark-theme text #F8F1DC. | `#857443` `#B49D5D` `#C47751` `#72856C` `#487986` `#554D42` `#F5EEDA` `#363228` `#342D23` `#F8F1DC` |
| [palettes-01](theme-colours/palettes-01.png) | R2 C2 | Cove Amethyst | Angular cove and a purple moon. Hard-edged geometry. Six accents #675381, #9A7B9F, #CB9A94, #639393, #3F7179, #B8A459. Light background #F2EAF0, dark background #30283B, light-theme text #2D2233 and dark-theme text #F9F0F7. | `#675381` `#9A7B9F` `#CB9A94` `#639393` `#3F7179` `#B8A459` `#F2EAF0` `#30283B` `#2D2233` `#F9F0F7` |
| [palettes-01](theme-colours/palettes-01.png) | R2 C3 | Blue Moraine | A blocklike ice ridge above a lake. Hard-edged geometry. Six accents #355A78, #5E8596, #90A79F, #AEA576, #C57D54, #776A80. Light background #E9EFF1, dark background #1F303D, light-theme text #1F2B34 and dark-theme text #F0F5F3. | `#355A78` `#5E8596` `#90A79F` `#AEA576` `#C57D54` `#776A80` `#E9EFF1` `#1F303D` `#1F2B34` `#F0F5F3` |
| [palettes-01](theme-colours/palettes-01.png) | R2 C4 | Willow Ash | Three pointed leaf silhouettes. Hard-edged geometry. Six accents #63715C, #89967A, #AA936D, #BD7051, #596B83, #775D5C. Light background #F0EEE5, dark background #2C332D, light-theme text #2C302A and dark-theme text #F6F2E6. | `#63715C` `#89967A` `#AA936D` `#BD7051` `#596B83` `#775D5C` `#F0EEE5` `#2C332D` `#2C302A` `#F6F2E6` |
| [palettes-01](theme-colours/palettes-01.png) | R3 C1 | Madder Creek | A rose-colored river in two flanking banks. Hard-edged geometry. Six accents #994F58, #C47975, #D4A66A, #647B72, #3E737D, #534B65. Light background #F6ECE4, dark background #38272C, light-theme text #322329 and dark-theme text #FBF0E7. | `#994F58` `#C47975` `#D4A66A` `#647B72` `#3E737D` `#534B65` `#F6ECE4` `#38272C` `#322329` `#FBF0E7` |
| [palettes-01](theme-colours/palettes-01.png) | R3 C2 | Kelp Lantern | A tapered pier with one warm round sun. Hard-edged geometry. Six accents #176C6B, #468F79, #84A66F, #DFAB50, #BA7554, #566181. Light background #EAF0E2, dark background #1D3431, light-theme text #1F2D29 and dark-theme text #F0F6E8. | `#176C6B` `#468F79` `#84A66F` `#DFAB50` `#BA7554` `#566181` `#EAF0E2` `#1D3431` `#1F2D29` `#F0F6E8` |
| [palettes-01](theme-colours/palettes-01.png) | R3 C3 | Shale Page | Three layers of fractured horizontal slate. Hard-edged geometry. Six accents #495667, #75808C, #9EABAA, #CE9F76, #9D6266, #73794F. Light background #F1EFEA, dark background #282E36, light-theme text #252C32 and dark-theme text #F6F3EF. | `#495667` `#75808C` `#9EABAA` `#CE9F76` `#9D6266` `#73794F` `#F1EFEA` `#282E36` `#252C32` `#F6F3EF` |
| [palettes-01](theme-colours/palettes-01.png) | R3 C4 | Saffron Inlet | One ochre wedge of hillside descending to the sea. Hard-edged geometry. Six accents #A46B28, #C79037, #E0B770, #486F74, #668C8C, #7B596D. Light background #F7EEDE, dark background #3B3025, light-theme text #32291F and dark-theme text #FAF3DF. | `#A46B28` `#C79037` `#E0B770` `#486F74` `#668C8C` `#7B596D` `#F7EEDE` `#3B3025` `#32291F` `#FAF3DF` |
| [palettes-02](theme-colours/palettes-02.png) | R1 C1 | Night Reed | A low dark marshland with three reed blades. Hard-edged geometry. Six accents #365856, #5C8074, #91A48A, #D2A357, #9B6566, #5C5D7F. Light background #ECF0E6, dark background #1B2B2B, light-theme text #1F2B29 and dark-theme text #F1F3E7. | `#365856` `#5C8074` `#91A48A` `#D2A357` `#9B6566` `#5C5D7F` `#ECF0E6` `#1B2B2B` `#1F2B29` `#F1F3E7` |
| [palettes-02](theme-colours/palettes-02.png) | R1 C2 | Ice Quill | A triangular shard and two snow shelves. Hard-edged geometry. Six accents #3F7893, #71A1AE, #ABC8C3, #9D83A4, #B67E69, #67718C. Light background #EDF3F2, dark background #21343C, light-theme text #203039 and dark-theme text #F4FAF7. | `#3F7893` `#71A1AE` `#ABC8C3` `#9D83A4` `#B67E69` `#67718C` `#EDF3F2` `#21343C` `#203039` `#F4FAF7` |
| [palettes-02](theme-colours/palettes-02.png) | R1 C3 | Ember Folio | Two ember colored folded parallelograms. Hard-edged geometry. Six accents #9F4D36, #CD6945, #DEA45E, #647457, #3F657A, #795F74. Light background #F6EBDD, dark background #372724, light-theme text #30221E and dark-theme text #F9F0DF. | `#9F4D36` `#CD6945` `#DEA45E` `#647457` `#3F657A` `#795F74` `#F6EBDD` `#372724` `#30221E` `#F9F0DF` |
| [palettes-02](theme-colours/palettes-02.png) | R1 C4 | Sedge Current | Long horizontal river and an island of reeds. Hard-edged geometry. Six accents #527A68, #739B85, #9BB892, #BCA464, #9A694E, #536C83. Light background #ECF0E4, dark background #24362E, light-theme text #233128 and dark-theme text #F3F6E8. | `#527A68` `#739B85` `#9BB892` `#BCA464` `#9A694E` `#536C83` `#ECF0E4` `#24362E` `#233128` `#F3F6E8` |
| [palettes-02](theme-colours/palettes-02.png) | R2 C1 | Gull Indigo | A shallow indigo ridge and two open chevrons in the sky. Hard-edged geometry. Six accents #545E8B, #7A83AC, #A0A5C0, #C18179, #B1A668, #5B8785. Light background #EFEDF4, dark background #292D43, light-theme text #272A3A and dark-theme text #F5F2F8. | `#545E8B` `#7A83AC` `#A0A5C0` `#C18179` `#B1A668` `#5B8785` `#EFEDF4` `#292D43` `#272A3A` `#F5F2F8` |
| [palettes-02](theme-colours/palettes-02.png) | R2 C2 | Ochre Pier | A low pier made of rectangles on three posts. Hard-edged geometry. Six accents #98723E, #C0955D, #D7B786, #497577, #789484, #865E66. Light background #F6F0E2, dark background #382F25, light-theme text #30291F and dark-theme text #FBF3E4. | `#98723E` `#C0955D` `#D7B786` `#497577` `#789484` `#865E66` `#F6F0E2` `#382F25` `#30291F` `#FBF3E4` |
| [palettes-02](theme-colours/palettes-02.png) | R2 C3 | Plum Tidemark | Overlapping plum waves and one circular moon. Hard-edged geometry. Six accents #78516C, #A06D82, #C99A91, #698981, #446B75, #B19E64. Light background #F4EBEE, dark background #362835, light-theme text #30232B and dark-theme text #F9EFF2. | `#78516C` `#A06D82` `#C99A91` `#698981` `#446B75` `#B19E64` `#F4EBEE` `#362835` `#30232B` `#F9EFF2` |
| [palettes-02](theme-colours/palettes-02.png) | R2 C4 | Stone Orchard | Three geometric tree crowns over a slab. Hard-edged geometry. Six accents #616A69, #8D9485, #AAB18C, #A78262, #B46756, #4E7080. Light background #F0EFE6, dark background #2C3333, light-theme text #28302F and dark-theme text #F6F4E8. | `#616A69` `#8D9485` `#AAB18C` `#A78262` `#B46756` `#4E7080` `#F0EFE6` `#2C3333` `#28302F` `#F6F4E8` |
| [palettes-02](theme-colours/palettes-02.png) | R3 C1 | Muslin Harbor | A paper-fold sail above a quiet horizon. Hard-edged geometry. Six accents #837764, #B4A085, #D2B998, #5A8583, #526D8A, #A36756. Light background #F6F0E7, dark background #38342F, light-theme text #302C27 and dark-theme text #FCF6EB. | `#837764` `#B4A085` `#D2B998` `#5A8583` `#526D8A` `#A36756` `#F6F0E7` `#38342F` `#302C27` `#FCF6EB` |
| [palettes-02](theme-colours/palettes-02.png) | R3 C2 | Frost Moss | Two flat mist banks with a moss-covered rock. Hard-edged geometry. Six accents #557F76, #7CA197, #A6BFB1, #8A96AD, #AD796A, #B99F64. Light background #ECF2EC, dark background #263734, light-theme text #22312D and dark-theme text #F3F8F0. | `#557F76` `#7CA197` `#A6BFB1` `#8A96AD` `#AD796A` `#B99F64` `#ECF2EC` `#263734` `#22312D` `#F3F8F0` |
| [palettes-02](theme-colours/palettes-02.png) | R3 C3 | Shell Kiln | A terracotta arc beside a pale disk. Hard-edged geometry. Six accents #A55D52, #C77D67, #DFA48B, #6F8E8B, #435D70, #90805A. Light background #F7EEE5, dark background #3B2A28, light-theme text #352720 and dark-theme text #FBEFE4. | `#A55D52` `#C77D67` `#DFA48B` `#6F8E8B` `#435D70` `#90805A` `#F7EEE5` `#3B2A28` `#352720` `#FBEFE4` |
| [palettes-02](theme-colours/palettes-02.png) | R3 C4 | Lantern Sound | A dark horizon, a tall teal post and one ochre sun. Hard-edged geometry. Six accents #1B7580, #4D969C, #83B9AC, #DAB366, #C78155, #696180. Light background #EDF1E8, dark background #20363B, light-theme text #233034 and dark-theme text #F5F6E9. | `#1B7580` `#4D969C` `#83B9AC` `#DAB366` `#C78155` `#696180` `#EDF1E8` `#20363B` `#233034` `#F5F6E9` |

## Connector line ends and styles

Orient the positive x-axis along the arriving connector and draw the shaft in 2 px ink. Match the shaft attachment point to the marker and rotate with the tangent. Marker dimensions are nominal logical pixels. Dashed arrays alternate on/off run lengths, expressed as multiples of stroke width. The upper specimen joins two nodes at 2 px. The enlarged lower specimen repeats the same array at 3.6 px.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [markers-01](connector-styles/markers-01.png) | R1 C1 | Reed Spear | Narrow filled teal isosceles triangle, length 24 px and height 12 px, shaft meets its flat base. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-01](connector-styles/markers-01.png) | R1 C2 | Silt Delta | Broad ink filled triangle, span 22 px and length 14 px. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [markers-01](connector-styles/markers-01.png) | R1 C3 | Gull Fork | Open two-wing teal chevron, two 16 px arms, 3 px stroke, no fill. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` `#CCA252` |
| [markers-01](connector-styles/markers-01.png) | R1 C4 | Barbed Tern | Concave teal dart with a 6 px notch cut into the tail of a 22 px triangular tip. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` `#CCA252` |
| [markers-01](connector-styles/markers-01.png) | R2 C1 | Mica Seed | Solid teal rhombus, long diagonal 26 px and short diagonal 14 px. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R2 C2 | Kelp Eye | Open ink rhombus, 22 by 15 px, 2 px edge, center paper. | `#EFE9DC` `#0B0B0C` `#AE6549` |
| [markers-01](connector-styles/markers-01.png) | R2 C3 | Salt Pearl | Teal 8 px radius disk just touching the shaft's end. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R2 C4 | Tide Halo | Teal ring, outer radius 9 px and stroke 3 px, paper center. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R3 C1 | Folio Stop | A single 16 by 16 px teal square at the shaft's end. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R3 C2 | Reed Window | An outlined paper 17 px square, ink contour 2 px. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R3 C3 | Pier Gate | Two perpendicular parallel teal caps, heights 20 and 14 px separated by 6 px. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [markers-01](connector-styles/markers-01.png) | R3 C4 | Firth Crowfoot | Three unfilled teal prongs radiate right from one junction at angles minus 28, zero and plus 28 degrees; 2.5 px. | `#EFE9DC` `#007A8C` `#AE6549` `#0B0B0C` `#C3DCD6` |
| [markers-02](connector-styles/markers-02.png) | R1 C1 | Quill Barb | Single rear-swept upper teal barb joins shaft tip, 18 px at 33 degrees. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R1 C2 | Low Skeg | An ink right triangle below the shaft, 19 px long and 9 px deep, base along shaft. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [markers-02](connector-styles/markers-02.png) | R1 C3 | Needle Twin | Two successive open ink arrow chevrons, 12 px long and 16 px tall, 7 px stagger. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R2 C1 | Mooring Pin | Teal circle radius 7 px followed by an ink vertical crossbar 16 px high, 5 px gap. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R2 C2 | Xylem Cross | Two ink diagonal 2.5 px strokes crossing at their midpoint, each 18 px. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R2 C3 | Anchor Tee | One flat perpendicular 3 px teal bar 24 px high at the shaft tip. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R3 C1 | Shell Crescent | Open ink right semicircle of radius 10 px with teal center dot, 2 px stroke. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#AE6549` `#007A8C` |
| [markers-02](connector-styles/markers-02.png) | R3 C2 | Slip Hook | One 2.5 px teal J-shaped hook curving back above the shaft, radius 7 px. | `#EFE9DC` `#0B0B0C` `#007A8C` `#C3DCD6` `#AE6549` |
| [markers-02](connector-styles/markers-02.png) | R3 C3 | Lentil Pair | Two solid teal disks of radii 4 and 8 px, separated by 3 px. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R1 C1 | Cove Socket | Open teal U-shaped squared socket, 16 px tall, 13 px deep, 2.5 px stroke; mouth to the right. | `#EFE9DC` `#0B0B0C` `#007A8C` `#CCA252` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R1 C2 | Bracken Fan | Three narrow filled teal triangular leaves radiating right from one junction. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#CCA252` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R1 C3 | Salt Lantern | Regular ink outline hexagon of radius 10 px with a smaller teal disk at center. | `#EFE9DC` `#0B0B0C` `#007A8C` `#CCA252` `#AE6549` `#C3DCD6` |
| [markers-03](connector-styles/markers-03.png) | R2 C1 | Stair Beak | A solid teal three-step wedge, 22 px long and 16 px high with straight lower edge. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R2 C2 | Twill Knot | Two small open teal diamonds connected tip to tip, each 14 by 10 px, 2 px edge. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R2 C3 | Harbor Cleat | A 16 px black perpendicular endbar with two short outward diagonal arms at the top and bottom. | `#EFE9DC` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [markers-03](connector-styles/markers-03.png) | R3 C1 | Pebble Nest | Two concentric teal ink rings, radii 9 and 5 px, 1.5 px strokes. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R3 C2 | Furled Sail | One filled teal quarter disk at the right endpoint, radius 15 px with horizontal straight bottom edge. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` `#AE6549` |
| [markers-03](connector-styles/markers-03.png) | R3 C3 | Cutwater Tip | A deep open teal V arrow, 22 px long and 18 px high, with a small rust disk at its point. | `#EFE9DC` `#007A8C` `#0B0B0C` `#AE6549` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R1 C1 | Reed Pulse | Repeat alternating painted length and gap [2, 4] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R1 C2 | Dune Track | Repeat alternating painted length and gap [7, 3] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R1 C3 | Harbor Break | Repeat alternating painted length and gap [15, 5] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R1 C4 | Silt Speck | Repeat alternating painted length and gap [1, 8] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R2 C1 | Ink Stitch | Repeat alternating painted length and gap [4, 4] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R2 C2 | Sand Ripple | Repeat alternating painted length and gap [8, 2, 2, 2] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R2 C3 | Rook Cadence | Repeat alternating painted length and gap [12, 3, 2, 3] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R2 C4 | Ferry Wake | Repeat alternating painted length and gap [18, 4, 4, 4] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R3 C1 | Twin Pebble | Repeat alternating painted length and gap [2, 2, 2, 8] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R3 C2 | Narrows Beat | Repeat alternating painted length and gap [10, 2, 6, 2] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-01](connector-styles/dashes-01.png) | R3 C3 | Mica Triplet | Repeat alternating painted length and gap [3, 2, 3, 2, 3, 7] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R1 C1 | Folio Fold | Repeat alternating painted length and gap [14, 3, 3, 3, 3, 3] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R1 C2 | Sedge Braid | Repeat alternating painted length and gap [7, 2, 2, 2, 2, 5] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R1 C3 | Pearl Passage | Repeat alternating painted length and gap [1, 3, 1, 9] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R2 C1 | Tern Rhythm | Repeat alternating painted length and gap [4, 3, 12, 3, 4, 7] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R2 C2 | Barley Step | Repeat alternating painted length and gap [3, 2, 6, 2, 9, 4] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R2 C3 | Ebb Ledger | Repeat alternating painted length and gap [16, 4, 8, 4, 4, 4] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R3 C1 | Pond Echo | Repeat alternating painted length and gap [6, 3, 6, 9] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R3 C2 | Brine Meter | Repeat alternating painted length and gap [20, 4, 2, 4, 2, 4] in units of line width. Use round caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |
| [dashes-02](connector-styles/dashes-02.png) | R3 C3 | Jetty Chain | Repeat alternating painted length and gap [8, 2, 8, 2, 2, 6] in units of line width. Use butt caps, 2 px ink line, phase zero; normalize at bends by carrying the phase through the corner. | `#EFE9DC` `#007A8C` `#0B0B0C` `#C3DCD6` |

## Template thumbnail frames

Quayside Folio is the common 400 × 300 frame for all 86 templates. Use paper #EFE9DC, a 2 px ink #0B0B0C perimeter and a 2 px teal #007A8C rule from (12,33) to (387,33). Add a 1 px ink baseline from (12,284) to (387,284), an upper-right ink L from (366,12) to (385,12) to (385,24), and an upper-left teal rectangle, horizontal link and diamond. Put the diagram in the 358 × 228 content window at (21,47), centered with its own aspect ratio. The example name sits outside the 400 × 300 frame.

| Board | Position | Design | Geometry, fill and line | Inks |
|---|---|---|---|---|
| [quayside-folio](template-frames/quayside-folio.png) | R1 C1 | flowchart | Three rounded rectangles and one diamond with orthogonal connectors and one branch. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` |
| [quayside-folio](template-frames/quayside-folio.png) | R1 C2 | swimlanes | Three horizontal lanes and a narrow mist header column, fine ink separators. Five rounded teal, rust and mist nodes are connected across lanes by orthogonal arrows. | `#EFE9DC` `#C3DCD6` `#0B0B0C` `#007A8C` `#AE6549` `#CCA252` |
| [quayside-folio](template-frames/quayside-folio.png) | R1 C3 | network | A central teal circular hub joins five smaller mist circles with five straight ink spokes; use 1.5 px outlines on all nodes. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` |
| [quayside-folio](template-frames/quayside-folio.png) | R2 C1 | org chart | Three-level tree of seven rectangular cards joined by a 1.5 px orthogonal ink bus. Use teal for the root and leaves, mist for both intermediate cards. | `#EFE9DC` `#007A8C` `#C3DCD6` `#0B0B0C` `#AE6549` `#CCA252` |
| [quayside-folio](template-frames/quayside-folio.png) | R2 C2 | floor plan | An orthogonal four-room floor plan, narrow door openings with quarter-circle swing arcs. | `#EFE9DC` `#0B0B0C` `#C3DCD6` `#007A8C` `#AE6549` `#CCA252` |
| [quayside-folio](template-frames/quayside-folio.png) | R2 C3 | timeline | A horizontal time axis with five bead milestones, alternate short stems and blank label bars. | `#EFE9DC` `#C3DCD6` `#007A8C` `#0B0B0C` `#AE6549` `#CCA252` |

### Frame coordinates

These are the coordinates the sheet script draws the frame with, in pixels of the 400 × 300 frame, y down. They are the specimen's measurements for the frame's painter; the script itself is not part of this repository.

| Element | Coordinates | Paint |
|---|---|---|
| Ground | 400 × 300 | paper fill `#EFE9DC` |
| Outer rectangle | (0, 0) to (399, 299) | ink, 2 px |
| Header rule | (12, 33) to (387, 33) | teal, 2 px |
| Baseline | (12, 284) to (387, 284) | ink, 1 px |
| Corner mark: rounded rectangle | (13, 13) to (32, 24), radius 2 | teal fill |
| Corner mark: link | (32, 19) to (43, 19) | teal, 2 px |
| Corner mark: diamond | (43, 19), (49, 13), (55, 19), (49, 25) | teal fill |
| Upper-right L | (366, 12), (385, 12), (385, 24) | ink, 2 px |
| Content window | 358 × 228 at (21, 47) | each diagram keeps its proportions, centred, within 94% of the window's width and 82% of its height |

## Where a board differs from its recipe

These differences were seen on the boards on 2026-11-28. The recipe rows above are unchanged, and the written recipe controls all five: a design is built to its recipe, not to the picture.

| Board and cell | Design | The recipe says | The board shows |
|---|---|---|---|
| [folio-a-02](page-backgrounds/folio-a-02.png) R3 C1 | Jetty Teeth | Six narrow dark teal rectangles. | Five rectangles. The generation prompt also asks for five. |
| [folio-a-01](page-backgrounds/folio-a-01.png) R3 C4 | Basalt Steps | Three steps, each 14% of the page width. | Three steps, each about 22% of the cell width. The heights agree with the recipe. |
| [folio-a-02](borders-and-titles/folio-a-02.png) R1 C4 | Dockside Seal | A centred bottom disk with a nameplate beside it. | The disk's centre is about 30% across the cell, and the nameplate runs to its right. |
| [families](org-chart-families/families.png) R1 C3 | Reed Post | Tall mist rectangles. | The cards are wider than they are tall. |
| [callouts-01](callouts/callouts-01.png) R3 C1 | Quay Elbow | A two-segment leader. | The leader has three segments: right, down and right. |

Other proportions on the boards are approximate too. The frame note says that Quayside Folio is the frame for all 86 templates. That number comes from the design handoff, and DiaCraft registered 18 templates on 2026-11-28: the frame goes on the templates the gallery's own catalogue lists, whatever their number, with the coordinates above.

## Generator prompts

This section gives each board's prompt word for word, one line where the prompt had a line break.
Where two boards share their first paragraph, it is given once.
Most prompts then list the cells in reading order, each as `Cell N:` and a text.
Where that text is the geometry cell of the recipe row in the same place, word for word, the record names the rows instead of repeating it.

### folio-a-01, page backgrounds

```text
Create an original design specimen sheet of twelve page backgrounds for DiaCraft. Wide 8:5 landscape canvas. This is a regular tightly registered contact sheet: FOUR equal columns and THREE equal rows, each cell a flat, edge-to-edge landscape page. Separate the cells only with extremely fine uniform white gutters. NO outer margin, captions, text, numerals, UI, shadows, outlines around tiles or objects. Each page reserves its middle two thirds for diagram content; keep all decoration spare, graphic and near edges. Hard-edge ink forms suitable for rebuilding from simple vector primitives. Warm cream #efe9dc, near-black #0b0b0c, dark teal #007a8c, sea mist #c3dcd6, muted rust #ae6549. Row 1 left to right: a thin teal lintel across the top with a shorter offset rust rule; two parallel vertical bands at the left edge, one black and one teal; a broad pale mist field at the foot capped by a tiny teal line; two opposing solid right triangles at top-left and bottom-right. Row 2: a diamond fragment clipped into the upper right corner with one parallel keyline; low rolling wave at the foot in teal and sea mist; three concentric thin quarter-circle arcs entering from the lower left; an inset border made from two nested hairline rectangles. Row 3: a fine square grid fading out before the upper half; small regularly spaced teal dots confined to the left quarter; very subtle linear mist-to-cream wash from left to right; three stepped teal rectangles forming a low staircase in the lower right. Every mini-page is an intentional distinct usable design. Precise vector-like shapes. No lettering anywhere. No third-party motifs.
```

### folio-a-02, page backgrounds

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing page backgrounds. Make an edge-to-edge regular grid of EXACTLY 4 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. Decorate the page edges or background only and preserve a clear writing area.
```

Cells 1 to 12: the recipe rows R1 C1 to R3 C4, except:

```text
Cell 9: Five short dark teal rectangles hanging from the upper right edge in a diminishing series.
```

### folio-a-01 and folio-a-02, borders and titles

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing borders and titles. Make an edge-to-edge regular grid of EXACTLY 4 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. Each little page has a full border inset at least 9% from the cell edges, a clearly blank title slot and a generous empty central writing field.
```

folio-a-01. Cells 1 to 12: the recipe rows R1 C1 to R3 C4, except:

```text
Cell 12: Four 3 px near-black short corner bars plus a small stepped teal title block centered at the top.
```

folio-a-02. Cells 1 to 12: the recipe rows R1 C1 to R3 C4.

### families, org chart style families

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing org chart style families. Make an edge-to-edge regular grid of EXACTLY 4 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. EACH cell must show a complete tiny three-level ORGANIZATIONAL TREE, one boss centered at top, two subordinates in the middle row, and one subordinate directly below EACH middle node on the bottom row, for five separate cards per tree. Each tree has thin orthogonal branching connectors. Leave unmistakable space between the three levels. Make each node sufficiently large to recognize its family style. Indicate text placement with one or two short horizontal geometry strokes; any photo placeholder is just an empty geometric outline. Never render human figures. Leave 7% padding inside each cell.
```

Cells 1 to 12: the recipe rows R1 C1 to R3 C4, except:

```text
Cell 4: Paper rectangular cards with one offset backing sheet, 1.5 px ink outline, centered text, no photo.
```

### callouts-01 and callouts-02, callout styles

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing callout styles. Make an edge-to-edge regular grid of EXACTLY 3 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. Center a single isolated generous sample of the specified callout within each cell. Pale paper interior, one readable silhouette and one pointer or attachment. Use no writing, only one or two horizontal blank guide strokes when specified. Leave 10% margin around each design.
```

callouts-01. Cells 1 to 9: the recipe rows R1 C1 to R3 C3.

callouts-02. Cells 1 to 9: the recipe rows R1 C1 to R3 C3.

### containers-01 and containers-02, container styles

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing container styles. Make an edge-to-edge regular grid of EXACTLY 3 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. Each cell contains ONE wide landscape container frame about 75% of cell width and 56% of cell height, with a header area or other perimeter device. All edges and distinction between frame and header must be visibly preserved. Include only two or three small neutral diagram nodes as understated context in its otherwise clear interior. No fake characters. Leave 9% padding.
```

containers-01. Cells 1 to 8: the recipe rows R1 C1 to R3 C2.

Then:

```text
Keep the remaining 1 cells entirely blank cream.
```

containers-02. Cells 1 to 7: the recipe rows R1 C1 to R3 C1.

Then:

```text
Keep the remaining 2 cells entirely blank cream.
```

### data-01 and data-02, data graphic styles

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing data graphic styles. Make an edge-to-edge regular grid of EXACTLY 3 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. Each cell is a single original miniature data graphic for use inside a diagram shape. Center the graphic generously, with ample free space, clear sample values encoded by geometry and a paper background. No text or numerical labels. Badge designs may use blank ink strokes. Leave 10% safe inset.
```

data-01. Cells 1 to 8: the recipe rows R1 C1 to R3 C2.

Then:

```text
Keep the remaining 1 cells entirely blank cream.
```

data-02. Cells 1 to 8: the recipe rows R1 C1 to R3 C2, except:

```text
Cell 5: Teal tag with a triangular notch and two short paper strokes indicating text placement.
```

Then:

```text
Keep the remaining 1 cells entirely blank cream.
```

### ornaments-01 and ornaments-02, embellishments

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing embellishments. Make an edge-to-edge regular grid of EXACTLY 3 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. A restrained printer's specimen. Each cell contains ONE centered isolated ornamental glyph with all strokes visible. Geometric folk print sensibility. Feature strong expressive silhouettes or thin deliberate ornaments. No enclosing card, scenery, symbols from outside sources, or surrounding ornament. Lots of negative space, 14% insets.
```

ornaments-01. Cells 1 to 9: the recipe rows R1 C1 to R3 C3.

ornaments-02. Cells 1 to 9: the recipe rows R1 C1 to R3 C3, except:

```text
Cell 1: Two long thin teal rules flank a central stack of three progressively smaller ink rectangles.
```

### embellishments-03 and embellishments-04, embellishments

The first paragraph of each board:

```text
Original printer's ornaments for DiaCraft, an engraved ink and warm paper diagram editor. Create an immaculate, textless graphic specimen sheet, landscape aspect 8:5. Precisely FOUR equal columns by THREE equal rows. Each equal rectangular cell has a pure flat warm paper #EFE9DC field with a centered SINGLE small isolated flat geometric embellishment, no surrounding frame or extra elements. Between cells use uniform thin white separators. No outer margin. Give every ornament 15 percent breathing room and make each silhouette easily recognizable; crisp solid geometric fills and simple even-weight linework. Palette restricted to near-black ink #0B0B0C, DiaCraft teal #007A8C, muted rust #AE6549, light mist #C3DCD6 and paper #EFE9DC. Only original nature and print geometry. No lettering, numerals, texture, gradients, shading, captions or real-world marks. Read each of these exact motifs left to right, top to bottom:
```

Then embellishments-03:

```text
Row 1, column 1. Two shallow opposing teal arcs taper to the two tips of a horizontal almond. Lay a single rust pearl at the centre. Extend a fine ink rule out from each tip.
Row 1, column 2. A long filled teal bridge slab with three equal semicircular openings cut from the bottom edge and a fine ink cap along the top.
Row 1, column 3. Four solid squares descending in a diagonal from a large teal square at upper left to a small rust square at lower right. Each chip is separate, aligned square to the page.
Row 1, column 4. A vertical pointed-drop outline enclosing a smaller solid teardrop and ending in a short straight black stem beneath it.
Row 2, column 1. One downward teal triangle and one upward rust triangle meet at their tips, capped top and bottom by short dark lines.
Row 2, column 2. A square checker of nine isolated blocks. Four dark teal squares fill the cardinal neighbors around one small rust square at the center, and the four corner squares are pale mist. Clear paper gutters.
Row 2, column 3. A solid teal horizontal crescent like a shallow upturned bowl. Place a small rust disk floating above it. Add two short ink ticks outside the bowl on either side.
Row 2, column 4. Two long ink horizontal lines, staggered so their ends project in opposite directions, joined in their central overlap by three short teal vertical struts.
Row 3, column 1. Two separate flat teal triangular stone fragments facing one another. Join their facing vertical edges with three short horizontal ink stitches.
Row 3, column 2. A bold teal comma-shaped single curled wedge with a pointed taper. One tiny separate ink dot sits just below its point.
Row 3, column 3. A low step-shaped pedestal in solid near-black ink supporting three evenly spaced round tokens: two small mist disks and a larger teal disk in the middle.
Row 3, column 4. A small horizontal rust rhombus sandwiched between two elongated parallel teal spindle shapes, tapered at both ends, one above and one below.
```

Then embellishments-04:

```text
Row 1, column 1. A single horizontal teal square wave with three rectangular raised crests, resting on an interrupted fine near-black rule extended at both ends.
Row 1, column 2. A long diagonal pointed seedpod outline enclosing three separate rust seeds in a diagonal file, with a small short ink stalk at its narrow end.
Row 1, column 3. A wide near-black horizontal spine from which seven teal rectangular teeth hang down, tallest at centre and gradually shorter toward the edges.
Row 1, column 4. A flat rust trapezoidal keystone flanked by two smaller teal sloping blocks. Thin paper gaps radiate between the three stones.
Row 2, column 1. The outline of a square page corner turns into a diagonal fold. Inside the fold sits one small rust triangular wedge and two thin teal parallel diagonal rules.
Row 2, column 2. A compact square composed of four equal smaller square tiles, each bearing a single geometric quarter disk. The arcs rotate successively clockwise. Use two teal and two rust quarters.
Row 2, column 3. A teal horizontal oval float with two vertical paper-colored cut stripes. A short vertical ink line rises from the top, capped by a small rust disk.
Row 2, column 4. A dark thick triangular outline, its lower-right corner intentionally open. A small teal square sits in that opening, separated by two slim gaps.
Row 3, column 1. Two offset three-toed tracks, on a diagonal. Each track consists simply of three tapering teal strokes meeting at a short black heel.
Row 3, column 2. A horizontal rust spindle wound with a central pack of narrow parallel teal vertical lines. Flare its two ends as symmetrical rust trapezoids.
Row 3, column 3. Three unequal upright outlined panes aligned on a single baseline. A teal triangular corner sits in a different corner of each pane. The middle pane is taller.
Row 3, column 4. Empty warm paper.
```

### palettes-01 and palettes-02, theme colour sets

The first paragraph of each board:

```text
Create twelve original tiny sample illustrations for DiaCraft colour palette strips. Deliver only artwork: one flat sheet of FOUR perfectly equal columns by THREE perfectly equal rows, no outer margins and fine white gutters. 8:5 landscape. Each cell is a miniature geometric nature scene using its listed accent inks and a warm light paper sky. Draw with plain circles and flat sharply bounded polygons; the silhouette should read in a wide low crop. Keep the principal composition in the central horizontal band. No text, codes, characters, swatch rectangles, gradients, frames, reflections, photo textures or real-world marks. Specimens in reading order:
```

Then palettes-01:

```text
1. A tidal pool and three ripples. Accent inks #007A8C #304F59 #76ACA7 #E3B47D #B7664E #77865C and sky #F4EFE3.
2. Reeds rising from two flat marsh islands. Accent inks #536D46 #93A553 #D7AD54 #A66845 #638489 #344F55 and sky #F3F1DF.
3. A triangular ridge with a low circular sun. Accent inks #A1543B #CA875A #D4AC66 #486E72 #8D9990 #5C4450 and sky #F5EADF.
4. Three rain bands over stepped hills. Accent inks #4D638A #8199AC #BEBED0 #836286 #C78868 #50665F and sky #F0EEF2.
5. Overlapping dunes and one disk. Accent inks #857443 #B49D5D #C47751 #72856C #487986 #554D42 and sky #F5EEDA.
6. Angular cove and a purple moon. Accent inks #675381 #9A7B9F #CB9A94 #639393 #3F7179 #B8A459 and sky #F2EAF0.
7. A blocklike ice ridge above a lake. Accent inks #355A78 #5E8596 #90A79F #AEA576 #C57D54 #776A80 and sky #E9EFF1.
8. Three pointed leaf silhouettes. Accent inks #63715C #89967A #AA936D #BD7051 #596B83 #775D5C and sky #F0EEE5.
9. A rose-colored river in two flanking banks. Accent inks #994F58 #C47975 #D4A66A #647B72 #3E737D #534B65 and sky #F6ECE4.
10. A tapered pier with one warm round sun. Accent inks #176C6B #468F79 #84A66F #DFAB50 #BA7554 #566181 and sky #EAF0E2.
11. Three layers of fractured horizontal slate. Accent inks #495667 #75808C #9EABAA #CE9F76 #9D6266 #73794F and sky #F1EFEA.
12. One ochre wedge of hillside descending to the sea. Accent inks #A46B28 #C79037 #E0B770 #486F74 #668C8C #7B596D and sky #F7EEDE.
```

Then palettes-02:

```text
1. A low dark marshland with three reed blades. Accent inks #365856 #5C8074 #91A48A #D2A357 #9B6566 #5C5D7F and sky #ECF0E6.
2. A triangular shard and two snow shelves. Accent inks #3F7893 #71A1AE #ABC8C3 #9D83A4 #B67E69 #67718C and sky #EDF3F2.
3. Two ember colored folded parallelograms. Accent inks #9F4D36 #CD6945 #DEA45E #647457 #3F657A #795F74 and sky #F6EBDD.
4. Long horizontal river and an island of reeds. Accent inks #527A68 #739B85 #9BB892 #BCA464 #9A694E #536C83 and sky #ECF0E4.
5. A shallow indigo ridge and two open chevrons in the sky. Accent inks #545E8B #7A83AC #A0A5C0 #C18179 #B1A668 #5B8785 and sky #EFEDF4.
6. A low pier made of rectangles on three posts. Accent inks #98723E #C0955D #D7B786 #497577 #789484 #865E66 and sky #F6F0E2.
7. Overlapping plum waves and one circular moon. Accent inks #78516C #A06D82 #C99A91 #698981 #446B75 #B19E64 and sky #F4EBEE.
8. Three geometric tree crowns over a slab. Accent inks #616A69 #8D9485 #AAB18C #A78262 #B46756 #4E7080 and sky #F0EFE6.
9. A paper-fold sail above a quiet horizon. Accent inks #837764 #B4A085 #D2B998 #5A8583 #526D8A #A36756 and sky #F6F0E7.
10. Two flat mist banks with a moss-covered rock. Accent inks #557F76 #7CA197 #A6BFB1 #8A96AD #AD796A #B99F64 and sky #ECF2EC.
11. A terracotta arc beside a pale disk. Accent inks #A55D52 #C77D67 #DFA48B #6F8E8B #435D70 #90805A and sky #F7EEE5.
12. A dark horizon, a tall teal post and one ochre sun. Accent inks #1B7580 #4D969C #83B9AC #DAB366 #C78155 #696180 and sky #EDF1E8.
```

### markers-01, connector line ends and styles

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing connector line ends. Make an edge-to-edge regular grid of EXACTLY 4 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. In every cell draw ONE horizontal fine ink connector extending from 12% W to 74% W, ending at its RIGHT in the specified endpoint marker. The marker should be enlarged relative to stroke weight so the shape reads clearly. Center vertically. Leave the other end completely plain. No symbols anywhere else in the cell. Use uniform adjoining cells with pale paper backgrounds and thin white grid separators.
```

Cells 1 to 12: the recipe rows R1 C1 to R3 C4.

### markers-02 and markers-03, connector line ends and styles

The first paragraph of each board:

```text
Original graphic design samples for the DiaCraft diagram editor. Produce a precise landscape 8:5 contact sheet showing connector line ends. Make an edge-to-edge regular grid of EXACTLY 3 equal columns by 3 equal rows. Cells are equal rectangles with extremely thin white separator lines, touching canvas edges with no margins. Count carefully in reading order. No captions, letters, numerals, handwriting or pseudo-text anywhere, even on title blocks. Names and captions will be typeset separately. No shadows, texture, logos, decoration outside the designs or surrounding interface. Clear geometric vector-like rendering, immaculate thin lines, solid paper #efe9dc, ink #0b0b0c, teal #007a8c, mist #c3dcd6, rust #ae6549. Each cell is its own landscape specimen. In every cell draw ONE horizontal fine ink connector extending from 12% W to 74% W, ending at its RIGHT in the specified endpoint marker. The marker should be enlarged relative to stroke weight so the shape reads clearly. Center vertically. Leave the other end completely plain. No symbols anywhere else in the cell. Use uniform adjoining cells with pale paper backgrounds and thin white grid separators.
```

markers-02. Cells 1 to 9: the recipe rows R1 C1 to R3 C3, except:

```text
Cell 3: Two successive open arrow chevrons, 12 px long and 16 px tall, 7 px stagger.
```

markers-03. Cells 1 to 9: the recipe rows R1 C1 to R3 C3.

### dashes-01, connector line ends and styles

```text
Draw an original sheet of minimalist diagram endpoints for DiaCraft. Perfect precision grid of 4 columns and 3 rows on an 8:5 landscape canvas with thin white dividers and a flat warm #efe9dc ground. EACH CELL is an independent sample of a pair of filled simple diagram terminal nodes. Draw one small teal circular source node centered at x=13% of its cell and one small dark ink diamond sink node centered at x=87%, both on the horizontal midpoint. Each node is about 10% of the cell's height and sharply bounded. Between nodes leave completely BLANK paper, ready for separately rendered line patterns. No connectors, writing, letters, numerals, other shapes, shadows or textures. Repeat this identical simple unit at each grid position. Keep entire node shapes comfortably inside their own cell. An exact neutral comparison substrate for testing dashed geometric lines.
```

### dashes-02, connector line ends and styles

```text
Draw an original sheet of minimalist diagram endpoints for DiaCraft. Perfect precision grid of 3 columns and 3 rows on an 8:5 landscape canvas with thin white dividers and a flat warm #efe9dc ground. EACH CELL is an independent sample of a pair of filled simple diagram terminal nodes. Draw one small teal circular source node centered at x=13% of its cell and one small dark ink diamond sink node centered at x=87%, both on the horizontal midpoint. Each node is about 10% of the cell's height and sharply bounded. Between nodes leave completely BLANK paper, ready for separately rendered line patterns. No connectors, writing, letters, numerals, other shapes, shadows or textures. Repeat this identical simple unit at each grid position. Keep entire node shapes comfortably inside their own cell. An exact neutral comparison substrate for testing dashed geometric lines.
```

### quayside-folio, template thumbnail frames

```text
Generate one original DiaCraft sheet of six template diagram sketches. Exact 2:1 landscape canvas. THREE equal columns and TWO equal rows. Six separate equal landscapes, no outside margins, 1 px white grid separators. Every cell has a plain warm paper #efe9dc background; every diagram sits in its central 72% with ample identical breathing space. Delicate but very clear flat ink linework, understated teal #007a8c fills, pale sea mist #c3dcd6, one occasional rust #ae6549 accent. The six diagrams are DISTINCT and correctly structured, with crisp orthogonal joins. Row 1 left: simple branching flowchart with three rounded process rectangles and one decision diamond; middle: horizontal three-lane swimlane chart with discrete nodes in the lanes; right: network with five round nodes and a central circular hub. Row 2 left: three-level organizational chart of branching rectangular cards; middle: plan view of four rooms drawn with double-line walls, door openings and quarter-circle door swing arcs; right: a timeline with one long horizontal spine, five circular milestone points, alternating short stems ending in simple solid blocks. NO FRAMES, headers, text, letters, numbers, symbols that resemble writing, signatures, logos, real objects, or shadows. All lettering and frame will be added afterward.
```

## File record

The SHA-256 of each board here, and the size and SHA-256 of the unmodified generator original its sheet was made from (the originals are kept outside the repository).

| Board | Board SHA-256 | Original, pixels | Original SHA-256 |
|---|---|---|---|
| [page-backgrounds/folio-a-01](page-backgrounds/folio-a-01.png) | `8bec6d26b8e94e6cefb6bef92f9d82518c4988559bf51c7d88ee265de2749250` | 1586 × 992 | `5df975c95424811a5779ee63ad6592d073e5ff1eb021d449bd57a445ea32ad6d` |
| [page-backgrounds/folio-a-02](page-backgrounds/folio-a-02.png) | `3d34e69d00dc9c6bb45d18da1194bfb43cb12dd656b636d08f9a5632d3adf333` | 1586 × 992 | `e0e3c884602b680b89228b09cb4ee27770286633be2e5f6fdfe9f54612330530` |
| [borders-and-titles/folio-a-01](borders-and-titles/folio-a-01.png) | `b711445411a49d51efa3506ca60056c77cb92a696633ecf245b782baedf97185` | 1586 × 992 | `0d6ff8dc48839c9783e61db1ce4ed900d844eb8b4f1972e07ed8470a2e00023d` |
| [borders-and-titles/folio-a-02](borders-and-titles/folio-a-02.png) | `ead455ef7c30d1ef7d1fc42b6f408dda8560c62c0ce57a578c034fcf73b91aa4` | 1586 × 992 | `a41153ca6b87de1fad99385ee630fbfa8e63be4d863a772d64b1790ab3062166` |
| [org-chart-families/families](org-chart-families/families.png) | `8fb8345afab338084ecbb4e07f68eb8a79364bdedbbea717bab35fc649dbd442` | 1586 × 992 | `b09988328687b653ec4bf686cd50d12a5e224582e903eeef17cbf10c60ed8b91` |
| [callouts/callouts-01](callouts/callouts-01.png) | `9562b0f2e136ecae9ecf6aaed7a367d3824634e3695b1aad9742c2a618492ca5` | 1586 × 992 | `125f2ae6a1ffac67cd45446dc65f9310e1c996efbddb5ba8564ad8101605eca4` |
| [callouts/callouts-02](callouts/callouts-02.png) | `a9f0155ef0dd6f5cbe13aeb4fd6a27ad7f84e6d85dd1a9e08f29c7ce41b71483` | 1586 × 992 | `5091d44d8bf1e8da52d8457e8d24a86bda2a86008716b66abfb2471896ea48ab` |
| [containers/containers-01](containers/containers-01.png) | `3c5824e4f495f99e706a424714835da6680ed1a6448cde70ae26f858322a42d8` | 1586 × 992 | `697f24b4128d7d7a61c6bf7420f38bc6695cc5b8a1dd64fdfdcae9a7ae11e44d` |
| [containers/containers-02](containers/containers-02.png) | `208156d947161d1a77373dc93b07590387bd8a9a878e0853575a36d342b961c9` | 1586 × 992 | `ffc44d1d75d9903908a7e1eda7ace667cc4ef2575aba4f652ec48ea599811f2b` |
| [data-graphics/data-01](data-graphics/data-01.png) | `eba42643e79ef8e22cee6478345cb86cb86cd7abc01c7ac265ae155531f273b6` | 1586 × 992 | `c7d778786cb3df89bbb349aeea436e7e58322b3fff9adbf69aa9928856d5aa6c` |
| [data-graphics/data-02](data-graphics/data-02.png) | `a7a19c4880678c65a29f6482261a29e5226e643b4418f80479d13c65264fa20c` | 1587 × 991 | `4529a9e97b00b04c5f0d10fc61e995f24b63af9d6d3a4a399b94594fe93c756f` |
| [embellishments/ornaments-01](embellishments/ornaments-01.png) | `38fb9934d19d19f964194077501fa4785b4544ae77f726d38920222dd2d8a8a0` | 1586 × 992 | `7890032aadb91967b353bb342b4910d0b81fae8616ab9c4c76aa1b4d3ad29e2b` |
| [embellishments/ornaments-02](embellishments/ornaments-02.png) | `ef4a36c113df125c0c7b99331820326cdcb61a62e5007f3125bf5df7f0d13a80` | 1586 × 992 | `464d0b52201026fa750148f3c6932f19147d76d925479caebc8f16bca773ac88` |
| [embellishments/embellishments-03](embellishments/embellishments-03.png) | `fc73d9d7681f4d0afa509dc8debd0f794482e2463394e63381e6c95a6ce9671f` | 1586 × 992 | `8f5ddeba66fbef0497f55237d334520df42118cf7ddf952835404e1829a212fd` |
| [embellishments/embellishments-04](embellishments/embellishments-04.png) | `51831dbd2ded07477c7481c3ef199d18aad04c75505b33d532125e55ca9b8b4d` | 1586 × 992 | `a468cece5ecee740752f80fd8669ca35316a20d614a64683806dd190100e2061` |
| [theme-colours/palettes-01](theme-colours/palettes-01.png) | `f67133afea16a2b6619ec4cd8741d36db81688259f7483f69ce3312664b00e0a` | 1586 × 992 | `62a95693039ce782e34111078f44cdfbda93806e191bd54bdc0a2cf124139b7d` |
| [theme-colours/palettes-02](theme-colours/palettes-02.png) | `ddb70ec5079d348cedee570b80f69bdfb882104811ba882978791696c54e5a26` | 1586 × 992 | `9ddf41ad10a4e43de6d795171755b4983ce22f496740e280243e319f3e2d5006` |
| [connector-styles/markers-01](connector-styles/markers-01.png) | `90ae50b059c70b346559e45ff94db2738133ee64f0e9b2e9319c84d40a46e8c6` | 1586 × 992 | `f59296e1b26b8cd3c6e9da56822fe9849f7159effecf55f1633794dbdd6ce86f` |
| [connector-styles/markers-02](connector-styles/markers-02.png) | `bb8fd7f82e69966651cb35d995341c30a5d1f4f329dd88041c97f01f721e57dc` | 1587 × 991 | `bfa9a201f157afec605c4b131cf08fd3908905ce89564788a54e5fefa9f5c208` |
| [connector-styles/markers-03](connector-styles/markers-03.png) | `80a31d7d678b627e347474bba82e0adef533fff7fe19fb8507e4bebe11759068` | 1586 × 992 | `b4c3d15e7d60c5c47196d8f88000ef8f023c42e2a18f50969341a13b49593ced` |
| [connector-styles/dashes-01](connector-styles/dashes-01.png) | `448bff1915bb0423981119cf0c97435ba1f1212beb16e57812472d8cade1f476` | 1586 × 992 | `20f1267bcf2eacf3ba25514beee564fd5103767f063614449a62e6a7bb90f512` |
| [connector-styles/dashes-02](connector-styles/dashes-02.png) | `5a14724bc9bd82d3c94c740f3a0edb787024b21a2cec4c30b8f9a85ce7a7ab0b` | 1586 × 992 | `ecb16376d1e3127e34c1a57e5f4f499ab5f88e4c41b0b8c9f8ae0ee88d49e39d` |
| [template-frames/quayside-folio](template-frames/quayside-folio.png) | `e4a33ae6624e81fe982adb922b26ef1485f86d046a3cf0f9713788d8e0992aa9` | 1774 × 887 | `8f5f5aa047201f60823216de8937efb5961f1ae763ffcf84e626ed6f2a10b845` |
