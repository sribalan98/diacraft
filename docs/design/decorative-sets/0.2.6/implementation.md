# Decorative sets 0.2.6: how DiaCraft builds them

DiaCraft draws every design of the 0.2.6 boards as editable shapes or cells, rebuilt in Rust from the written recipes of
[`MANIFEST.md`](MANIFEST.md). This page says where the code is, what DiaCraft chose where a recipe says nothing, and where a
drawing differs from its board.

## Rules for every set

- **Origin.** The boards are DiaCraft's own AI-assisted concepts, made with a built-in image generator on 2026-11-28 from the
  project's text prompts. No picture of a board is in the program. Nothing is traced from another product, and the reference app
  was never taken apart.
- **Licence.** Every design is MIT OR Apache-2.0, to the extent rights apply, as the rest of DiaCraft.
- **One row per design.** [`ATTRIBUTION.md`](../../../../ATTRIBUTION.md) names each design's board and place, the code that draws
  it, its licence and its use.
- **The recipe wins.** The written recipe is the target for geometry, strokes and inks. The board cells were resized for
  display. Where a recipe leaves a value open, the picture decides, and the code holds the value chosen.
- **Inks.** The shared inks are paper `#EFE9DC`, ink `#0B0B0C`, teal `#007A8C`, mist `#C3DCD6` and rust `#AE6549`. Several ink
  lists name an ochre that no geometry uses, so no design draws it. The theme colour sets have inks of their own.

## Page backgrounds and borders

- **Code:** `crates/engine/src/draw/decor/backgrounds.rs` (24 backgrounds) and `borders.rs` (24 borders with their titles).
- **Use:** the Design tab's Backgrounds and Borders & Titles galleries, and the commands `page.design_background` and
  `page.design_border`.
- **Units:** shares of the page's width and height, and units of a 400 by 300 logical page,
  `U = MIN(PageWidth/400, PageHeight/300)`.
- **Strokes:** those the recipe states. A frame the recipe calls only "thin" is the 2-unit perimeter the board shows. A thin or
  fine inner rule with no width is 1 unit.
- **Titles:** letters of 13 units on a paper length, in ink on a light plate and in paper on a dark one.

| Design | Recipe (followed) | Picture |
|---|---|---|
| Brackish Lintel | a 2-unit rust rule, 74 % of the width | a thicker rust bar |
| Jetty Teeth | six narrow teeth | five teeth |
| Basalt Steps | three steps of 14 % width, at 12, 24 and 36 % of the height | steps about 22 % wide each |
| Dockside Seal | the disc in the middle of the foot, the nameplate beside it | the disc left of the middle |
| Salt Ladder | ticks 11 % of the height apart | ticks about 15 % apart |

## Org chart style families

- **Code:** `crates/engine/src/stencil/families/drawn/orgchart/families.rs`, one constant per family. The families are cells on DiaCraft's own
  position shapes.
- **Use:** the Org Chart tab's Change Style gallery and the command `orgchart.change_style`.
- **Units:** the recipe's nominal card of 84 by 34 units, and 34 by 42.5 for Reed Post's tall card. One unit of a card is the
  smaller of its width over the nominal width and its height over the nominal height.
- **No reference.** No specification of the reference app's org chart styles exists, so whether these choices match it is
  unknown.

| Design | Recipe or ruling | What the code does |
|---|---|---|
| Reed Post | a tall card (the board draws wide cards) | A card as wide as it is high or wider becomes four wide to five high: its height times 1.25, its width the old height, its pin kept. |
| Estuary Pair | a cream photo disk in a teal quarter; the board adds a thin dark card edge | A shape holds one line colour, so the disk is a paper ring of that line as wide as its radius; the card has no edge. |
| Reed Post | no outline stated; the board shows a thin teal one | A teal outline of 1 unit. |
| Pebble Ledge, Salt Pillar | no outline stated; the boards show thin dark ones | An ink outline of 1 unit. |
| Kelp Clip | "thin teal outline" | 1 unit. |
| Weathered Sail | "pale trapezoid" | Paper, the upper corners 10 units in; the side connection points move to the middle of the slanted sides. |
| Ink Lantern | "a single teal side tick" | A stroke of 3 units at 7.5 units from the left, 8 units in from the top and the bottom. |
| All | 11 px live name and role text | The name and the title are at most 8.25 pt (11 px at 96 to the inch), fitted down to 5 pt where a card's text does not fit its block. A size the person set stays, and the default gives the sizes back. |
| Reed Post | a 3 px teal spine and left-aligned text on a tall card | The words run from 4 units from the left, 1 clear of the spine, to 1 unit from the right. |
| All | a 1.5 px orthogonal ink bus | The chart's connectors take an ink line of 1.5 card units (about 2.3 pt), square corners and no arrowheads. |

## Callouts

- **Code:** `crates/engine/src/stencil/families/drawn/callout/decor.rs`. Each of the 18 designs has a function that draws its paints and a
  constant, the same name in capitals, that holds its board place, the free end of its leader and its text block.
- **Use:** the Callout gallery and the styles of `callout.insert`.
- **Units:** the recipe's annotation box of 160 by 90 pixels, a pixel being 1/96 inch times the page's drawing units to an inch.
  W and H are its width and height; x runs right and y up.
- **Strokes:** contours of 2 pixels and leaders of 1.5 where the recipe names no width. A rule the recipe calls thin or fine, or
  gives no width, is 1 pixel. An anchor dot has a radius of 4 pixels.
- **Paints:** no shadow, no gradient and no theme colour. The recipe's "cream" is paper and its "black" is ink. Text is ink, or
  teal where the row lists no ink (Tern Whisper, Quay Elbow, Shell Murmur), or paper on a dark body (Tide Pennant, Ink Spur).
- **Shapes:** a design of one paint is one shape that holds its words. A design of more paints is a group of one member per
  paint, with a member on top that holds the words.

| Design | Recipe (followed) | Picture or choice |
|---|---|---|
| Quay Elbow | a two-segment leader with an open tip | the picture has three segments |
| Every design with a dot or ring | an anchor of 4 px radius, unless the recipe states another | several pictures show larger dots |
| Mooring Tag | a pentagon | the picture's left point is cut short |
| Bay Aperture | contours of 2 px | the picture's ring is heavier than its note |
| Lantern Pin, Net Float | text in the badge, 8 px from its contour | long words wrap past the badge: these suit short labels |

## Containers

- **Code:** `crates/engine/src/stencil/families/drawn/container/designs.rs`, one function per design.
- **Use:** the Insert tab's Container gallery and the Container Format tab's Container Styles gallery, through `container.add`
  and `container.style`. One recipe draws the container, its gallery tile and its renderings.
- **Units:** 1/72 inch on paper, on a container of 240 by 130 units with its heading along the top. A stroke the recipe does not
  state is the boards' default: a 2-unit outer keyline and 1-unit subdivisions.
- **Headings at the side:** Quarry Lane, Reed Sleeve and Harbor Hinge carry their heading in the side device, written up the box.
- **Fixed lengths** a recipe does not state come from the picture, and shrink in a container whose shorter side is under 130
  units. Harbor Hinge's rivets sit at 88 % and 12 % up the stripe, nearer its ends than the picture's, so that a title fits
  between them.

| Design | The code | The picture |
|---|---|---|
| Every design | a nominal box of 240 by 130 units | boxes about 2.0 wide for 1 high |
| Marsh Header | an 18 % header (the recipe) | about 19 % |
| Folio Tab | a 32 % tab, 20 % high | a tab about 34 % wide and 17 % high |
| Quarry Lane | a 20 % label column | about 21 % |
| Pier Posts | rails of 1 unit, flush with the posts | posts a little past the rails |
| Dune Pocket | a 42 % tab, 20 % high | a tab about 17 % high |
| Sounding Bay | a header a quarter high (the recipe) | about 32 % |
| Elm Ledger | a 1-unit underline 20 % down | a heavier underline about 26 % down |
| Tern Nest | the header divider 20 % down | about 27 % down |
| Coil Frame | a 1-unit header rule 20 % down; the inner arc concentric with the corner | a heavier rule about 27 % down; a larger inner arc |
| Silt Terrace | the bay from the middle, 20 % high | the bay from about 51 %, about 16 % high |
| Polder Rail | rails and end caps of 2 units | rails about twice as heavy |

## Data graphics

- **Code:** `crates/engine/src/draw/data_graphic/styles/recipes.rs` (the recipes), `crates/engine/src/draw/data_graphic/build.rs` (how a part becomes a
  shape), and `crates/engine/src/draw/data_graphic.rs` with `crates/engine/src/draw/data_graphic/follows.rs` (what a graphic follows). Every graphic
  also holds an undrawn `field` rectangle that keeps its box.
- **Use:** the Data tab's Data Graphics gallery and the command `data_graphic.apply`.
- **Units:** 1/96 inch on paper, so a 2-unit keyline is 1.5 pt. A linear sample is 120 × 32 units and a radial one 48 × 48. Ink
  Reservoir is linear and upright, 32 × 120. Shingle Stack takes 48 × 48, so that its two columns of five blocks keep the board's
  proportions.
- **What a graphic follows:** Estuary Gauge, Ink Reservoir, Tidal Orbit and Harbor Dial follow a number, and Sail Tag shows the
  text of its field. The other eleven show the values of their boards.
- **Strokes:** those the recipe gives; otherwise 2 units for an outline and 1.5 for a mark, a baseline, a text stroke, Current
  Split's thin frame and the outlines of Shingle Stack's small blocks. Quill Tally, Kelp Spark, Harbor Dial's needle, the poles
  and the baselines have flat ends.
- **Inks:** a design draws only inks of its recipe row, and several rows list inks that none of its shapes needs.
- **Gallery values:** the four that draw a number show the recipe's values: Estuary Gauge 65 %, Ink Reservoir 60 %, Tidal Orbit
  72 %, and Harbor Dial 68 %, at the angle the board shows. The notch of Estuary Gauge is a fixed mark at 80 % of the track.

The clean specifications say how a data bar draws a value and that a text callout shows one. Nothing fixes how the other eleven
would read data:

1. **Unit counts** (Reef Beads, Shingle Stack, Mica Meter, Quill Tally): how many units a value fills, and how a value between
   two whole units rounds.
2. **Several values** (Salt Horizon, Current Split, Kelp Spark): which fields give the bars, segments and points, and how they
   scale.
3. **States** (Lantern States, Cove Signal, Sedge Flags, Pearl Steps): the rules that pick a state, and which wins when two hold.

## Embellishments

- **Code:** `crates/engine/src/stencil/families/drawn/embellishments.rs` holds the first 18 figures. Its `board_three` and `board_four` modules
  hold the rest, with their paint order and search words. The inks and weights are in `looks`, and `paint` puts the cells on each
  shape. The nine perimeter frames are shaped in `crates/engine/src/stencil/families/drawn/embellishments/frames.rs`.
- **Use:** the 41 masters of the built-in Embellishments stencil (More Shapes, General), through `stencil.open`,
  `stencil.search` and `shape.drop`. This stencil is not the theme's embellishment level of Design, Variants.
- **Units:** a figure is written in the units of its own frame, the measure of its board glyph, at 48 units per inch. It becomes
  shares of the shape's `Width` and `Height`.
- **Strokes:** flat ends, mitred joins, no rounding, solid lines. A dropped master sets its line weight once as a paper length,
  so resizing it leaves the weight as it is.
- **Inks:** literal colours, so a theme leaves them.
- **One shape or a group:** a single shape where one fill and one line are enough and the shape holds at most eight sections.
  The other 28 are groups with members that can be edited apart. Kelp Frond splits its leaves and stem to keep each within the
  limit.
- **Size:** every master fits its measured box. The code holds each box, drop angle, protection and control.

| Ornament | Recipe and picture | What the program draws |
|---|---|---|
| All | strokes of 1 to 3 units; the board shows most lines thinner, above all Drift Knot, the Folio Seal ticks and the Shell Fan rays | the recipe's widths |
| All | several ink lists name mist and ochre; no figure of the first two boards uses them | the inks the figures show |
| Tide Spandrel | three arcs; the picture also draws the two straight edges that close them | the arcs and the two edges |
| Salt Stitch | a straight divider; the picture breaks the rule where the stitches stand | two rules and the stitches between them |
| Reed Rosette | six diamond petals; four of the picture's are parallelograms | the picture's six outlines |
| Copper Wake | two sine arcs | two elliptical arcs a wave, fitted to the picture |
| Paper Burr | the middle cut out as a paper disk | a star and a disk filled with paper, which shows the paper on any page |

**Limits.**

- Paper Burr and Nacre Clasp drop as turned groups. `.diacraft`, VSDX and `.odg` keep their angles; an `.odg` writes the members
  turned and keeps the group's turn in DiaCraft's document file.
- An `.odg` save writes rectangle stand-ins for Folio Wick, Quill Comma's wedge and Marsh Pod's shell, and keeps their cubic
  outlines in DiaCraft's data.
- A group ornament's text is its group's own, and an `.odg` save keeps it.
- The files have not been opened in the reference app, LibreOffice Draw or draw.io.

## Theme colour sets

- **Code:** the colours are rows of `RECIPES` in `crates/engine/src/theme/color_sets.rs`. Each landscape is a constant of
  `crates/ui-egui/src/ribbon/color_set_art.rs`, rebuilt by hand as flat polygons and ellipses in the set's own inks.
- **Use:** `theme.list` lists the 24 sets, `theme.color_set` gives one to pages and `theme.preview` shows it on the page. The
  Design tab's Variants gallery, Colors menu, draws each with its name, landscape, accents and text and background pairs.
- **Origin:** the names, hex values and motifs come from the release's art handoff. Each set's ten colours are the printed values
  of its strip.

A theme part has twelve colour slots, and a strip has ten colours:

| Slot of the theme part | Colour of the strip |
|---|---|
| `accent1` to `accent6` | the six accents, in the strip's order |
| `dk1` (`THEMEVAL("Dark")`, the text of a shape) | text on light |
| `lt1` (`THEMEVAL("Light")`) | light background |
| `dk2` (the seventh variant colour) | dark background |
| `lt2` | text on dark |
| the theme's background (`vt:bkgnd`, `THEMEVAL("BackgroundColor")`) | light background |
| `hlink`, `folHlink` | the two accents with the highest contrast against the light background, the link first; a tie goes by accent order |

## Connector line ends and dash styles

- **Code:** the geometry of the 30 line ends is `END_DESIGNS` in `crates/engine/src/formatting/line_styles/designs.rs`. A design becomes a
  hidden master of a drawing through `crates/engine/src/formatting/line_styles/build.rs`. The 20 dash arrays, caps and stand-in patterns are `DASH_STYLES` in
  `crates/render/src/painting/line/dash_styles.rs`.
- **Use:** line ends through `shape.format` `begin_marker` and `end_marker` (Home > Line > Arrows), dash styles through
  `shape.format` `dash_style` (Home > Line > Decorative Dashes).

| Design | Choice where the recipe left a value out |
|---|---|
| Barbed Tern | height 18, read from the board |
| Pier Gate | cap thickness 4, read from the board; the shorter cap sits at the end point |
| Firth Crowfoot | prong length 24 |
| Quill Barb | barb width 3, read from the board |
| Needle Twin | chevron width 2, the shaft's width |
| Shell Crescent | centre dot radius 3, read from the board |
| Bracken Fan | leaf length 24, end width 6, read from the board |
| Stair Beak | the shaft meets the middle of the lowest step |
| Furled Sail | the straight edge toward the shaft, the lower edge 5 below it, read from the board |
| Cutwater Tip | arm width 3 and disk radius 3, read from the board |
| Paper centres | left open, so the page behind shows through on any page colour |

## Template thumbnail frame

The picture of each template in the `File` > `New` gallery and on its detail page is the Quayside Folio frame: a 400 by 300
sheet with a diagram in its middle window. DiaCraft draws it as vector shapes and scales it to the picture. The code is in
`crates/ui-egui/src`: `template_art.rs` (`furniture` and one function per subject) and the frame's inks in `theme.rs`
(`theme::folio`).

| Subject | Board cell | Templates that show it |
|---|---|---|
| `flowchart`: a step, a decision and the two steps it leads to | R1 C1 | Flowchart templates with no other subject (Basic Flowchart, BPMN Diagram) |
| `swimlanes`: three lanes with a header column and five joined steps | R1 C2 | Cross-Functional Flowchart |
| `network`: a hub with five devices on straight spokes | R1 C3 | Basic Network Diagram, Cloud Architecture Diagram |
| `org_chart`: seven cards in three levels on a square-cornered bus | R2 C1 | Organization Chart |
| `floor_plan`: four rooms with double walls and four door swings | R2 C2 | Floor Plan and related plans |
| `timeline`: an axis with five milestones and blank labels | R2 C3 | Timeline and Gantt Chart |

`template_art::subject_for` picks the subject by the template's id. A template with none of the six shows its category's plain
picture: two boxes joined to a third, in the first accents of its theme, or in the frame's mist and teal.

How the drawing differs from the board:

- Coordinates come from the recipe and the board's proportions, evened where the board is nearly symmetric. Each diagram fits in
  the middle of its window, within 94 % of its width and 82 % of its height.
- Outlines and connectors are 1.5 units wide on the sheet, and lane separators 1.
- Line widths scale with the picture, but no line is thinner than one screen pixel, so the ink stays visible on a gallery tile of
  128 by 96 points. Corner rounding is rounded to whole points.
- The frame is the same for every template, whatever its page's shape or theme. The detail page states the page's size in words.
