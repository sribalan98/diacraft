# Page commands

<!-- generated: commands page -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `guide.add` | Add Guide | View > Visual Aids |  | page: whole number, the id of the page; orientation: text, optional, vertical or horizontal, with at, for a line guide; at: number, optional, with orientation. It is inches from the page's left edge for a vertical guide, from its bottom edge for a horizontal one; x: number, optional, with y and neither orientation nor at, for a guide point. It is inches from the page's left edge; y: number, optional, with x, inches from the page's bottom edge | edit |
| `guide.delete` | Delete Guide | View > Visual Aids |  | id: whole number, optional, the guide, with no ids; ids: array of whole numbers, optional. Several guides of one page, points and lines, deleted together in one undo step named Delete (all or none), with no id; page: whole number, optional. The id of the page (default: the first page with the guide or guides) | edit |
| `guide.list` | List Guides |  |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `guide.move` | Move Guide | View > Visual Aids |  | id: whole number, the guide; at: number, optional, the place a line guide goes to, in inches; x: number, optional, with y. It is the place a guide point goes to, in inches from the page's left edge; y: number, optional, with x, inches from the bottom edge; ids: array of whole numbers, optional. Several guides of one page moved together by dx and dy in one undo step named Move Objects, with none of id, at, x and y. A guide point moves by both, and a line guide across its own direction only; dx: number, optional, with ids. Inches to the right (a vertical line guide moves by it); dy: number, optional, with ids, inches up (a level line guide moves by it); page: whole number, optional. The id of the page (default: the first page with the guide) | edit |
| `layer.add` | New Layer | Home > Editing > Layers |  | name: text, the layer's name. It is not empty, at most 255 characters, no control character, not another layer's of the page and not one of the five names the OpenDocument format reserves (layout, background, backgroundobjects, controls, measurelines); page: whole number, optional. The id of the page (default: the first page that is not a background); visible: true or false, optional (default true); print: true or false, optional (default true); active: true or false, optional (default false). A locked layer cannot be active; lock: true or false, optional (default false); snap: true or false, optional (default true); glue: true or false, optional (default true); color: text, optional. The layer's colour as #rrggbb, or none (default none), laid over the shapes that are on this layer alone; transparency: number, optional, from 0 (opaque, the default) to 1 (clear) | edit |
| `layer.assign` | Assign to Layer | Home > Editing > Layers |  | ids: array of whole numbers, the shapes; layers: array of layers. Each is a whole number (the layer's number) or text (its name), empty for none; mode: text, optional, replace (the default: the shape is on these layers and no others), add or remove; preserve_members: true or false, optional (default true). False puts a group's layers on its members too, at any depth; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `layer.delete` | Remove Layer | Home > Editing > Layers |  | layer: a whole number (the layer's number) or text (its name), the layer to remove; unreferenced: true to remove every layer no shape is on, instead of one; shapes: text, optional. It is keep (the default: the shapes that were on the layer stay, on no layer if it was their only one) or delete (the shapes that are on none but the removed layers are deleted); page: whole number, optional. The id of the page (default: the first page that is not a background). The layers after a removed one move up, and the shapes' layer numbers follow | edit |
| `layer.list` | Layers | Home > Editing > Layers |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `layer.set` | Layer Properties | Home > Editing > Layers |  | layer: a whole number (the layer's number) or text (its name), the layer to change; page: whole number, optional, the id of the page (default: the first page that is not a background); name: text, optional. The name the layer takes (the shapes stay on the layer); visible: true or false, optional, show or hide the layer; print: true or false, optional; active: true or false, optional. Shapes made after it join the layer (refused for a locked layer); lock: true or false, optional; snap: true or false, optional; glue: true or false, optional; color: text, optional. It is #rrggbb or none; transparency: number, optional, from 0 to 1. Locking an active layer makes it inactive, and the answer says so | edit |
| `page.add` | Add Page | Page |  | name: text, the name of the page added (optional, at most 31 characters, not "page" and digits in any case, and not the name of another page, compared without regard to case). Without it the page is called "Page-N" for its id N, or for the next N no page is called by, and a background page "VBackground-N" for the first N no page is called by); like: whole number, optional. The id of a page whose setup (size, orientation, scale, units, shadow, ruler and grid) the page added copies. When that page is a foreground page, the page added also takes its background page; after: whole number, optional. The id of a page that is not a background, which the page added is put right after (default: after the last page that is not a background). A background page has no place among them, so `after` with `background` is refused; background: true or false, optional (default false). With true the page added is a background page, kept with the background pages before the pages that are not backgrounds, and the pages that are not backgrounds name it in Page Setup | edit |
| `page.auto_size` | Auto Size | Design > Page Setup |  | on: true or false, whether the page grows by whole sheets of its printer paper (each the paper less its two margins) when a shape is put or moved past its edge; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.background` | Page Background | Design > Page Setup |  | background: whole number, the id of a background page the page is shown over, or null or the text none for no background. A page names at most one, never itself and never a page that names it back, and a background page may have one of its own; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.delete` | Delete Page | Page |  | id: whole number, the id of the page to delete, with its shapes (a drawing keeps one page that is not a background, and the pages that named a background page deleted name none) | edit |
| `page.duplicate` | Duplicate Page | Page |  | id: whole number, optional, the id of the page to copy (default: the first page that is not a background): the copy has its shapes, connections, layers and page cells, and is a background page when the source is. A copy of a page that is not a background is named as an added page is ("Page-N") and put right after it. A copy of a background page is named "Background-N" (the number of background pages plus one, or the next no page is called by) and put after the last background page | edit |
| `page.fit_to_drawing` | Fit to Drawing | Design > Page Setup |  | page: whole number, optional, the id of the page (default: the first page that is not a background). The page takes the size of the box round the shapes it shows (not its guides, nor the shapes of hidden layers, their lines' widths in) with its print margins round it. Its shapes are carried so that the box sits inside the margins, and Auto Size goes off. A page that shows no shape is left as it is, and the answer says so | edit |
| `page.move` | Reorder Pages | Page |  | id: whole number, the id of the page to move (not a background page); to: whole number, the place it takes among the pages that are not backgrounds, counted from 0; renumber: true or false, optional. It names the pages with a default name (Page-1, Page-2, ...) for the places they come to, and is refused when a name it would give is another page's (default false) | edit |
| `page.orientation` | Page Orientation | Design > Page Setup |  | orientation: text, portrait or landscape: the page and the printer paper are turned to it; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.paper` | Printer Paper | Design > Page Setup |  | preset: text, optional, the id of a size in page.presets that is a paper; kind: whole number, optional. A paper kind from page.presets (give a preset or a kind, or neither); orientation: text, optional, portrait or landscape, the way the paper is held; page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.presets` | Page Presets | Design > Page Setup |  | none | query |
| `page.rename` | Rename Page | Page |  | id: whole number, the id of the page to rename; name: text, the name it takes, at most 31 characters, not "page" and digits in any case, and not the name of another page, compared without regard to case | edit |
| `page.ruler_grid` | Ruler & Grid | View > Show |  | grid_x: text, optional, fine, normal, coarse or fixed, the horizontal Grid spacing (XGridDensity 8, 4, 2 or 0). With fine, normal and coarse the lines change with the zoom, and fixed keeps them the Minimum spacing apart at every zoom; grid_y: text, optional, the vertical Grid spacing (YGridDensity); min_spacing_x: number, optional, paper inches, 0 or more. It is the horizontal Minimum spacing (XGridSpacing), the least gap between the lines along x, and for a fixed grid the gap, which must then be more than 0; min_spacing_y: number, optional. The vertical Minimum spacing (YGridSpacing); grid_origin_x: number, optional, paper inches from the page's left edge. It is the horizontal Grid origin (XGridOrigin), where the grid starts along x; grid_origin_y: number, optional, paper inches up from the page's bottom edge, the vertical Grid origin (YGridOrigin); subdivisions_x: text, optional, fine, normal or coarse. It sets the ticks of the top ruler (XRulerDensity 32, 16 or 8); subdivisions_y: text, optional, the ticks of the left ruler (YRulerDensity); ruler_zero_x: number, optional, paper inches from the page's left edge. It is where the top ruler reads 0 (XRulerOrigin); ruler_zero_y: number, optional, paper inches up from the page's bottom edge, where the left ruler reads 0 (YRulerOrigin); page: whole number, optional. The id of the page (default: the first page that is not a background). Give at least one value. A cell that holds the value given already is left as it is, and the others are written as one undo step | edit |
| `page.ruler_grid_settings` | Ruler & Grid Settings | View > Show |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.scale` | Drawing Scale | Design > Page Setup |  | preset: text, optional, the id of a scale in page.presets (none, arch_1_4, metric_1_100, ...); paper: number, optional, with drawing a custom scale: a length on paper (give a preset, or paper and drawing); paper_unit: text, optional. The unit of paper: in, ft, yd, mi, mm, cm, m or km (default: the page's present unit); drawing: number, optional, the length in the drawing that paper stands for; drawing_unit: text, optional. The unit of drawing, as paper_unit (default: the page's present unit); page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.setup` | Page Setup | Design > Page Setup |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.size` | Page Size | Design > Page Setup |  | preset: text, optional, the id of a size in page.presets (letter, a4, ...). The page takes that size in the orientation it has, and when the size is a paper the printer paper follows; width: number, optional. With height it is a custom size in inches on paper (give a preset, or both width and height); height: number, optional, see width; origin_x: number, optional, with a custom size. It moves the origin horizontally in inches on paper, positive to the right, and carries the shapes by the opposite amount; origin_y: number, optional, with a custom size. It moves the origin up in inches on paper, and carries the shapes by the opposite amount; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.type` | Page Type | Design > Page Setup |  | type: text, foreground or background. The page is made a background page (put with the background pages, and the pages that are not backgrounds can name it) or a page that is not one. Made one that is not, the pages that named it name none, the answer says how many, and it goes after the other pages. A drawing keeps one page that is not a background; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.units` | Measurement Units | Design > Page Setup |  | units: text, the units the page measures in: one of the twenty of page.presets' units by its code or its name, in any case. They are IN_F Inches, F_I Feet and Inches, YD, MI_F Miles, IN Inches (decimal), FT, MI, MM, CM, M, KM, P Picas, PT Points, C Ciceros, D Didots, EW Weeks, ED Days, EH Hours, EM Minutes and ES Seconds. The rulers, Size & Position and the labels show lengths in them, and the drawing scale and every length are unchanged (DrawingScale keeps its number and takes the unit); page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `snap.at` | Snap At |  |  | page: whole number, the id of the page; x: number, optional. A place in inches from the page's left edge (give x and y for a place, or left, bottom, right and top for a box); y: number, optional. Inches from the bottom edge; left: number, optional, a box's left edge; bottom: number, optional; right: number, optional; top: number, optional; ids: array of whole numbers, optional. The shapes that move (never a target, and with a box their connection points are pulled with it, where the box would put them), one shape with keep or rotate; connect: boolean, optional. The place is the end of a connector (glue targets as well), and goes with x and y alone: not with a box, edges, nudge, keep or rotate; zoom: number, optional. Screen points to an inch (default 96); scaling: number, optional, the screen's device pixels to a point (default 1 at 100% display scaling, 1.25 at 125%), which the grid's lines depend on; edges: array of text, optional, with a box. The sides of it that a resize moves, from left, bottom, right and top, and the answer's box is the one the resize comes to; keep: text, optional, proportions, with edges. The resize keeps the proportions of the one shape in ids and snaps inside them, the answer's landed being the box; lock: text, optional, x or y, with a place or a box. The move keeps to that page axis, the snap goes along it only, and the box is where the move keeps it; nudge: object, optional, with a box. It is {direction, tick}, one press of an arrow key, direction being right, left, up or down. The box goes to the next place it can snap to that way however far, or by tick inches (the ruler's tick at the zoom when it is left out) when nothing is ahead. The answer's dx and dy are then the press; view: array of four numbers, optional. [x0, y0, x1, y1], the visible part of the page in inches. A resize then stops at the width or height of a shape in it (every shape when it is left out); hovered: array of objects, optional, with a place. It is [{shape, x, y}], at most 3 places of shapes the pointer came near, the last one first, each with where it was over it. The place is pulled along their extension lines while snap_extensions and the ext_ options have them on; rotate: object, optional, with one id and no place or box. It is {angle, radius}, a turn by the rotation handle, angle being the pointer's in degrees counterclockwise and radius how far it is from the pin in inches. The answer's angle is where the turn comes to | query |
| `snap.set` | Snap & Glue | View > Visual Aids |  | snap: boolean, optional, the Snap switch (SnapToggle); glue: boolean, optional, the Glue switch (GlueToggle); ruler: boolean, optional. Snap to the ruler's subdivisions (flag 1 of SnapSettings); grid: boolean, optional, snap to the grid (2); guides: boolean, optional, snap to guides (4); snap_handles: boolean, optional. A shape snaps to the corners and side middles of other shapes' boxes (8); snap_vertices: boolean, optional, a shape snaps to other shapes' vertices (16); snap_connection_points: boolean, optional. A shape snaps to other shapes' connection points (32); snap_geometry: boolean, optional, a shape snaps to other shapes' outlines (256); alignment_box: boolean, optional. Snap to the edges and middles of other shapes (512); snap_extensions: boolean, optional, a drawing tool's point snaps along the shape extension lines that the ext_ options turn on (1024); intersections: boolean, optional. Snap to where shape geometry crosses (65536); glue_guides: boolean, optional, a connector's end glues to guides (flag 1 of GlueSettings); glue_handles: boolean, optional. It glues to the corners and side middles of a shape's box (2); glue_vertices: boolean, optional, to a shape's vertices (4); glue_connection_points: boolean, optional, to connection points (8); glue_geometry: boolean, optional. It glues to a point on a shape's outline (32); ext_alignment_box: boolean, optional. The sides of a shape's alignment box, run on (flag 1 of SnapExtensions); ext_centre_axes: boolean, optional, the lines through the middle of the box (2); ext_tangents: boolean, optional. The tangent of a curve where the pointer was over it (4); ext_segment_ends: boolean, optional, the ends of a segment (8); ext_segment_midpoints: boolean, optional, its middle (16); ext_linear: boolean, optional. A line run on from its end (32); ext_curved: boolean, optional, a curve run on from its end (64); ext_perpendicular_end: boolean, optional. The line at right angles to a segment at its end (128); ext_perpendicular_mid: boolean, optional, at its middle (256); ext_horizontal_end: boolean, optional, the level line through an end (512); ext_vertical_end: boolean, optional. The upright one (1024); ext_ellipse_centres: boolean, optional, the centre of an ellipse or an arc (2048); ext_isometric: boolean, optional. The lines through an end at the isometric angles (4096); isometric_angles: array of numbers, optional, at most 10 angles in degrees from -360 to 360, counterclockwise from level (SnapAngles), in place of the ones the drawing lists; dynamic_grid: boolean, optional. The dynamic grid (DynamicGridEnabled: alignment with other shapes, the page margins, equal spacing); strength_ruler: whole number, optional, 0 to 999 screen pixels. It is how far the ruler's subdivisions pull a shape (4 at first, the Rulers slider of the Advanced tab); strength_grid: whole number, optional, 0 to 999 pixels. It is how far the grid's lines pull (5 at first, Grid); strength_guides: whole number, optional, 0 to 999 pixels. It is for guides (10 at first, Guides); strength_points: whole number, optional, 0 to 999 pixels, connection points, vertices and handles (10 at first, Points); strength_geometry: whole number, optional, 0 to 999 pixels. It is for shape outlines and where they cross (8 at first, Geometry); strength_extensions: whole number, optional, 0 to 999 pixels, the dynamic grid's alignment lines, margins and spacings (13 at first, Extensions) | edit |
| `snap.settings` | Snap & Glue Settings | View > Visual Aids |  | none | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `guide.add` | `{page, id, orientation, at}` for a line guide, `{page, id, x, y}` for a guide point; one undo step, `Add Guide` |
| `guide.delete` | `{page, id}`, or `{page, ids}`; one undo step, `Delete`, that one Undo brings back whole |
| `guide.list` | `{page, guides: [{id, orientation, at}], points: [{id, x, y}], left_out}`; `left_out` counts the guides that lie along no axis |
| `guide.move` | `{page, id, at, moved}` for a line (step `Set Pin`), `{page, id, x, y, moved}` for a point, `{page, ids, dx, dy, moved}` for several (step `Move Objects`) |
| `layer.add` | `{page, id, name}` |
| `layer.assign` | `{page, shapes, layers, written}`; a call that changes no list is no undo step |
| `layer.delete` | `{page, removed, shapes_deleted}`, with `locked` and `says` when a lock kept a shape |
| `layer.list` | `{page, layers}`, each `{id, name, name_univ, visible, print, active, lock, snap, glue, color, transparency, shapes}`; `color` is `#rrggbb` or null, `shapes` counts group members too |
| `layer.set` | `{page, id, name, deactivated}`; a rename keeps the shapes on the layer, and a call that changes nothing is refused |
| `page.add` | `{id, name}` |
| `page.auto_size` | the page's setup, as `page.setup` gives it |
| `page.background` | the page's setup |
| `page.delete` | `{id, name, pages, unassigned}`: `unassigned` counts the pages that named it as their background |
| `page.duplicate` | `{id, name, from}` |
| `page.fit_to_drawing` | the page's setup with `fitted` true, `moved` `{x, y}` and `margins` `{left, right, top, bottom}`; on a page that shows no shape, `fitted` false and `says` |
| `page.move` | `{id, from, to, renamed}` |
| `page.orientation` | the page's setup |
| `page.paper` | the page's setup |
| `page.presets` | `{sizes, papers, scales, units}`: the Size gallery, the printer papers, the drawing scales and the twenty measurement units |
| `page.rename` | `{id, name}` |
| `page.ruler_grid` | what `page.ruler_grid_settings` gives, and `written`, the number of cells written |
| `page.ruler_grid_settings` | `{page, unit, units_per_inch, x, y}`; each axis is `{grid, grid_density, min_spacing, grid_origin, subdivisions, ruler_density, ruler_zero}` |
| `page.scale` | the page's setup |
| `page.setup` | `{page, name, background, back_page, width, height, orientation, size, drawing, paper, scale, units, auto_size, sheets}` |
| `page.size` | the page's setup |
| `page.type` | the page's setup and `unassigned` |
| `page.units` | the page's setup |
| `snap.at` | `{dx, dy, hits, marks, glue, holds, truncated, examined}` and the place or box after the snap; nothing is written |
| `snap.set` | the settings, as `snap.settings` gives them; no undo step |
| `snap.settings` | every option as a boolean, the six strengths, `isometric_angles` and `words`: the four settings words as the document holds them, null for one it lacks |

In `page.setup`, `width` and `height` are the page on paper. The other fields:

- `size` is the named size the page is in either way round, `{id, name}`, or null.
- `drawing` is `{width, height, units_per_inch}` in drawing units.
- `paper` is `{kind, name, assumed, width, height, orientation, orientation_set}`, one sheet as it is held.
- `scale` is `{preset, kind, family, paper, paper_unit, drawing, drawing_unit}`.
- `units` is `{code, name}`, and `name` is null for a unit the list does not hold.
- `sheets` is `{across, down}`, the sheets a print of the page takes.

## Page setup

The setup commands set a page's size, orientation, drawing scale, printer paper, measurement units and Auto Size. Every length
is in paper inches: the commands turn the page's cells, which are in drawing units, with the page's drawing scale. A command
with no `page` works on the first page that is not a background.

Each setup command is one undo step. One that would change nothing is no undo step and leaves the drawing saved. A call that
fails, for a page with no size, a number out of range or a cell under `GUARD`, changes nothing. Only the cells that read what
was written are worked out again.

### Size, paper and orientation

* The named sizes are held portrait, and choosing one gives the page that size in the orientation it has. A
  page wider than tall takes the size turned, and a square page is portrait. A custom size is taken as given, from 0.1 to
  10,000 inches each way.
  - By default the lower-left corner stays where it is, so no shape moves when the page changes size.
  - `origin_x` (to the right) and `origin_y` (up) move that corner by a signed offset, and the page carries its shapes and
    guides by the opposite amount.
  - `page.size` alone does not turn Auto Size off.
* A named size that is a paper of the table also sets `PaperKind` and `PrintPageOrientation`, so the page
  is one sheet. The paper codes are the Windows codes `PaperKind` holds. A custom size and a size with no paper (A0, A1 and
  the ARCH sizes) leave the paper alone. B4 (JIS) and B5 (JIS) print on paper codes 12 and 13.
  - The table of papers holds the codes of that have a size and are given taller than wide,
    and Ledger. `page.paper` takes each of them. The Print Setup tab of Page Setup lists codes 1 to 18 and the C, D and E
    sheets.
  - The gallery's families are **Standard** (Letter, Legal, Tabloid, Folio, Executive and Statement), **Metric (ISO)** (A0 to
    A6), **JIS** (B4 and B5), **ANSI Engineering** (A to E) and **ANSI Architectural** (9 by 12 in to 36 by 48 in).
  - Which sizes are offered, and their ids, are ours.
* A page whose sheet names no paper, or a paper the table has no size for, prints on US Letter, and
  `paper.assumed` says so. `PrintPageOrientation` 1 is upright and 2 sideways. Any other value holds the sheet the way the
  page's own size is.
* `page.orientation` swaps `PageWidth` and `PageHeight` when the page is not that way already, and sets
  `PrintPageOrientation`. A landscape page whose paper is held upright is turned on its paper, which is a change though its size
  is right. The shapes stay where they are.

### Drawing scale

* A change of drawing scale keeps the page's size on paper, so `PageWidth` and `PageHeight` are worked out
  again. A Letter page at 1/4 in = 1 ft is 528 by 408 drawing units. The shapes' cells are not touched, so they print at
  another size.
  - A `paper_unit` or `drawing_unit` left out keeps the unit the page's `PageScale` or `DrawingScale` has. A page in
    millimetres given a scale that names no units stays in millimetres.
  - `PageScale` and `DrawingScale` are written with all their digits. A scale of the list is read back by its ratio as
    `scale.preset`.
  - A scale cell that is missing, 0, negative or not a number counts as 1 on its own, so the size a command gives is the size
    the renderer draws.
  - The two lengths are above 0 and at most a billion inches. The ratio is from 0.001 to 1,000,000 drawing units to a paper inch,
    and a page is at most 1,000,000 drawing units on a side.
* **The scale lists are ours.** **Architectural** has 11 entries, 3/32" to 1' 0" up to a paper length to 1' 0", written
  `3/32" = 1' 0"`. **Civil Engineering** has 11 (1" = 1", and 1" = 10' 0" to 100' 0"). **Metric** has 15 (1 : 1 to 1 : 1000, and
  10 : 1 to 50 : 1). **Mechanical Engineering** has 11 (1/32 : 1 to 10 : 1). A page at a ratio no entry holds, such as 1/16"
  = 1' 0", has no `scale.preset`, and the dialog shows its custom scale. A ratio of 1:1 given as a custom scale is
  `DrawingScaleType` 0.
* `DrawingSizeType` and `DrawingScaleType` are written as the labels they are, and nothing draws by them.
  `DrawingSizeType` is 2 for a standard size, 5 metric, 6 ANSI engineering and 7 ANSI architectural; 3 for a custom size at 1:1
  and 4 on a scaled page. `DrawingScaleType` is the scale's family, 3 for custom. A page whose `DrawingResizeType` is 0 is first
  given the 1 or 2 its state comes to, so writing a label never turns Auto Size on or off.

### Measurement units

* A page measures in one of twenty units, listed here in the order of the Page Properties list. The first
  are Inches (`IN_F`), Feet and Inches (`F_I`), Yards (`YD`), Miles (`MI_F`), Inches (decimal) (`IN`), Feet (decimal) (`FT`),
  Miles (decimal) (`MI`), Millimeters (`MM`), Centimeters (`CM`), Meters (`M`) and Kilometers (`KM`). Then come Picas (`P`),
  Points (`PT`), Ciceros (`C`), Didots (`D`), Weeks (`EW`), Days (`ED`), Hours (`EH`), Minutes (`EM`) and Seconds (`ES`).
  - The fractional forms divide the grid in halves and the decimal forms in tenths.
  - The codes are ours, and provisional: Picas and Ciceros could be `P_PT` and `C_D`, which DiaCraft reads as the same
    lengths.
* The page's measurement units are the `U` of `DrawingScale`. The rulers count in them, the grid's ladder is
  theirs, and Size & Position, the status bar and the snap labels show lengths in them. `page.units` writes the `U` and keeps
  the number, so the drawing scale and every length are unchanged. A field that prints a page length is worked out again. A
  scale chosen with `page.scale` gives the page that scale's drawing unit.
* A drawing made in US units measures in fractional inches. The blank page, `file.new` in US units with no
  template and every US template hold `PageScale` and `DrawingScale` in `IN_F` where they are in inches. A drawing side in feet
  keeps feet.
  - A page added like another copies its units.
  - A metric drawing is unchanged, and a file that is opened keeps its own units.
  - So the grid of a US page shows eighths of an inch at 100% zoom, and its rulers count in eighths.
* On a fractional page, `page.scale` writes an inch or a mile in the fractional form. Choosing a listed scale
  keeps a US drawing in Inches, and `No scale` after 1/4" = 1' 0" brings it back to Inches. A page in decimal inches stays
  decimal. After a metric scale, a scale given in inches is written in decimal inches.
* `page.units` moves the paper side of the scale between the two forms of the inch, or of the mile, with the
  units chosen. Its number never changes, and a paper side in any other unit is left as it is.
* The ruler of a page in fractional inches or miles counts in eighths and their doublings. The ruler of a page in
  feet and inches counts in halves of its inches. Every other unit counts in 1, 2 and 5 times a power of ten. The nudge by a
  ruler tick follows.
* Provisional. A drawing inch is an elapsed day. A shape 14 inches wide on a page in Weeks is 2 weeks wide,
  and an inch is 24 hours, 1,440 minutes or 86,400 seconds. The rulers and the grid count through the same factor, and a field
  on such a page takes a unit of time (`3 days`) or a length.
* A length in feet and inches shows as whole feet and the inches left, to four places: `3 ft. 6 in.`,
  `-1 ft. 0.5 in.`. A plain number typed on such a page is feet. The rulers write inches, and the status bar and the snap labels
  decimal feet.
* The short names after a number are `in`, `ft`, `yd`, `mi`, `mm`, `cm`, `m`, `km` and `pt`. The pica,
  the cicero and the didot are `p`, `c` and `d`. The units of time are `ew.`, `ed.`, `eh.`, `em.` and `es.`.

### Auto Size

* Auto Size is on when `DrawingResizeType` is 1, or is 0 and `DrawingSizeType` is 0 or absent. It is off
  when `DrawingResizeType` is 2 or any other number, and off on a page that has no `DrawingResizeType`, as a blank page has.
  `page.auto_size` writes 1 or 2.
* With Auto Size on, a shape put or moved past the page's edge makes the page grow by whole sheets of its printer
  paper. A sheet is the paper, held as `PrintPageOrientation` says, less its two margins, over the print scale.
  - On each side the shape's box passes, the page gains `ceil(overshoot / sheet)` sheets. A box that only touches the edge does
    not make it grow.
  - A page with no `PrintPageOrientation` holds its sheet the way the page is, and the first growth writes the cell. So a blank
    drawing's 11 by 8.5 page with quarter-inch margins becomes 11 by 16.5.
  - A page grows to at most 10,000 inches on paper and 1,000,000 drawing units on a side. A shape that would need more stays off
    the page, and the command succeeds.
  - `page.setup`'s `sheets` and `paper` give where the page breaks fall.
* A growth on the left or the bottom moves the page's origin, so every top-level shape is carried by it, as a paste
  carries shapes. No route is made again, a glued end follows its shape, and the shape that made the page grow ends inside it.
  A page of more than 20,000 top-level shapes is not carried: it grows on the right and the top only.
* The growth looks at the shapes the command named or made, and no others. A shape that was past the edge
  before is left, and turning Auto Size on grows nothing.
* **Where it hooks.** The growth is part of the command's own undo step. These commands grow the page:
  - `shape.drop`, a drop from a stencil file, and `data.create_shapes`, once, after the last shape it made;
  - `swimlane.create`, `swimlane.insert`, `swimlane.insert_phase`, `swimlane.resize`, `swimlane.orientation`,
    `swimlane.direction`, `swimlane.style` and the drops of the swimlane shapes, for the whole
    structure;
  - `shape.move`, `shape.move_by`, `shape.place`, `shape.align`, `shape.distribute`, `shape.resize`, `shape.size`,
    `shape.set_end`, `shape.set_length`, `shape.rotate` and `shape.flip`;
  - `edit.paste`, `edit.paste_external`, `edit.paste_hyperlink`, `shape.duplicate`, `shape.array`, `shape.transfer_page` (for
    the other page) and `connector.autoconnect`;
  - `shape.draw`, `shape.close`, `shape.vertex_move`, `shape.vertex_add`, `shape.vertex_delete`, `shape.segment_bend` and
    `shape.arc_eccentricity`;
  - `text.box`, `insert.picture`, `callout.insert`, `container.add`, `data_graphic.legend`, `garden.repeat`, `page.relayout`
    and `shape.run_action` for Restore Default Size.

  `shape.delete`, `edit.cut`, `shape.group`, `shape.ungroup`, `shape.pin` and the other connector commands do not. The answer
  does not say the page grew: read `page.setup`. A growth that cannot be made, for a size or a pin under `GUARD` or a number out
  of range, is dropped, and the command goes on without it.
* The window reads the drawing again after any command that may grow a page with Auto Size on. A view of
  its own follows a drawing that carried, so the shapes stay where they were on the screen. A view that follows Fit
  shows the whole page. With no shape carried, the view stays.

### Fit to Drawing

* `page.fit_to_drawing` measures the box round every top-level shape the page shows: not a guide, not deleted,
  and not on hidden layers only.
  - A shape counts by the box round the paths it draws, a group by its members'. It counts by its frame's corners when it
    draws no path or the page's path budget is spent.
  - Line widths are in the box: each box grows by half the widest line the shape draws.
  - Line ends, shadows, effects and text past the frame are not in the box.
* The page on paper is the box plus the page's four print margins, a quarter of an inch where the page holds
  none. The print zoom is not applied to the margins.
* The shapes are carried, not the page's origin. Every top-level shape moves together, guides, hidden shapes and
  shapes of locked layers included, as carries them. The grid's and the rulers' origins stay with the page. A page of
  more than 20,000 top-level shapes that needs carrying is refused in words.
* Fit to Drawing turns Auto Size off: `DrawingResizeType` is written 2 and `DrawingSizeType` 1.
* A page that shows no shape is left as it is, Auto Size included. The answer says so and there is no undo
  step. The ribbon's command puts the words in the status bar.
* Only the page's own shapes count. Its background page is neither measured nor touched, and a background page
  named by `page` is fitted to its own shapes.
* A box narrower or lower than 0.1 inch with its margins gives the least page. A page that would be more than
  10,000 inches on paper or 1,000,000 drawing units on a side is refused in words, and so is one whose size cells are under
  `GUARD`.

### The Page Setup dialog and the Design tab

* The dialog works on a draft and applies on OK. Cancel and Esc send nothing. OK sends what changed on the
  tabs in this order: `page.rename`, `page.type`, `page.background`, `page.size`, `page.orientation` (only when chosen in the
  dialog), `page.scale`, `page.units` and `page.paper`. It sends one command, or one `command.batch` labelled `Page setup`.
  - **Shift+F5** opens it on Page Size, and does nothing while a text box is open.
  - It works on the page on view when it opened, or the one named. A refusal is told in the dialog, which stays open.
  - The Layout and Routing tab and the Alt Text tab work.
    The Print Setup tab's print zoom, sheets, margins, centring and grid are drawn quiet with the page's values.
* Apply stands between OK and Cancel. It is greyed while the draft would send nothing and for a page the dialog
  has not made. It sends what OK would, in one undo step of the same name, keeps the dialog open and reads the page again. So Apply and
  then OK with no further change are one undo step.
* The Custom size boxes show the page in the unit it measures in when that is a unit of paper. On a page of
  feet, yards or miles they show inches, and on a page of meters or kilometres millimetres. The text holds the unit (`210 mm`).
  - A plain number typed is of that unit, and a length typed with a unit is taken in it. OK sends `page.size` in inches.
  - The boxes are greyed unless Custom size is chosen. They show the size the choice gives the page.
  - Turning the orientation swaps the two typed sizes, and a typed length sets the orientation buttons.
* The orientation buttons are live under Pre-defined size and Custom size only. Under the other three choices
  they show the way the choice gives the page and send nothing.
* Choosing a family picks the smallest size listed in it (Letter, A5, B5 (JIS), A, Arch A), so the size box
  is never empty. DiaCraft's own Executive, Statement and A6 are passed over.
* **The Page Size tab.** Its choices send:
  - Let DiaCraft expand the page as needed: `page.auto_size {on: true}`;
  - Pre-defined size: `page.size {preset}`, from a family box over a size box;
  - Custom size: `page.size {width, height}`;
  - Same as printer paper size: `page.size` of the paper the draft holds;
  - Size to fit drawing contents: `page.fit_to_drawing`, sent after the scale and the units, and quiet on a page with no shape.

  A size chosen on a page that grows by itself sends `page.auto_size {on: false}` too. The size box writes each entry's name and
  its size with units, width first while the page is upright. The tab opens on the family that holds the page's size, on Custom
  size when none does, and on the first choice under Auto Size.
* **The Drawing Scale tab.** It has three choices: **No scale (1:1)**, **Pre-defined scale** with a family box over a scale box,
  and **Custom scale** with two lengths and their units.
  - Choosing a family puts its first scale in the scale box. OK sends nothing when the page has the scale chosen.
  - A page at a listed scale opens on its family and scale. A page with no scale or a custom one holds Metric's 1 : 1000.
  - While Pre-defined scale is chosen, the greyed custom boxes show its lengths. Cancel leaves an applied custom scale as it was.
  - The Page size boxes show the page's size in the drawing, in the units it will have after OK, greyed under No scale.
* **The Preview.** The Print Setup, Page Size and Drawing Scale tabs work out what OK's commands make of the page, and lay it on
  its sheets as printing does. `ui.inspect` reports the tab and the Preview (`pageSetupSize`, `pageSetupPreview`,
  `pageSetupScale`).
* The Measurement units list opens on the page's units. Until the person chooses there, it follows a
  scale chosen on the Drawing Scale tab. A choice is sent after the `page.scale`, so it wins, in the dialog's one undo step.
* **The Design tab.** Orientation and Size send `page.orientation` and `page.size` for the page on view, then put the whole page
  in view. Size lists the gallery by `group`, and its last row, Fit to Drawing, sends `page.fit_to_drawing`. Auto Size sends
  `page.auto_size` with the state the page is not in, and is pressed while `auto_size` is true.
* **Ctrl-drag of a page edge.** A Ctrl-drag of a page edge or corner with the Pointer Tool previews the paper size. On release
  it sends one `command.batch` of `page.auto_size {on: false}` and `page.size {width, height, origin_x, origin_y}`.
  - Escape or the window losing focus cancels it.
  - A press the drawing takes keeps it: a shape, a handle of the selection, an AutoConnect arrow, an open text box or Format
    Painter. So a Ctrl-drag that starts on a shape copies the shape.
  - A refused size is said in the status bar.

## Pages

### Names

* A command that names a page refuses a name of more than 31 characters, counted as characters. That holds for
  `page.rename`, `page.add` and the copy `page.duplicate` makes, whose name is cut short to leave room for its number. The words
  are `a page name must be at most 31 characters`. Nothing is written and no undo step is made. The tab's box and Page Setup's
  Name box take at most 31 characters.
  - A name a file holds stays as it is, however long, up to the model's 255 characters. A save writes it back.
  - A rename of such a page to its own name is refused.
* No two pages of a drawing have one name, and no page is named "page" and digits. Names are compared without
  regard to case.
  - **The commands.** `page.add`, `page.rename`, the copy of `page.duplicate` and the renumbering of `page.move` refuse a name
    another page has. They also refuse `page` in any case followed by digits only (`page1`, `PAGE12`). `Page-1`, `Page 1`,
    `page1a` and `pages1` are other names. A page may be given its own name again, in another case too.
  - A renumbering that would give a page a name another page keeps is refused whole.
  - A page added with no name is `Page-N` for its `ID` N or the next free N. A background page is `VBackground-N`, and a copy
    its source's name and `-N`. Each is looked for among the names and universal names of the pages.
  - **The VSDX writers.** A page whose `Name` or `NameU` is "page" and digits, or repeats another page's, is given `Page-N` for
    the lowest free N, the same in both. The save says so in its warnings, by the page's place and the name it is given.
  - Every formula that names such a page by its old name or number is rewritten to name it by the name it is given, in shapes, masters, styles and
    sheets. Only the bytes between the brackets change, and the cell keeps its value. A Save As then works out `PAGENAME()` and
    the fields that show a page's name; other fields keep the text the file held.
  - A link that names such a page follows it too: a `SubAddress` with no `Address` that names the page as plain text, and an
    `.odg` page link `#<page>` the drawing carries. The save's warning counts the links that followed.
  - After such a save, the drawing in the session takes the names the file holds.
  - **`page.rename` changes `Name` and leaves `NameU`.** A formula finds a page by either. One that names the page by its `NameU`
    keeps the page. So does a link, which is written with the `NameU` and shows the name of the page
    ([links](clipboard.md#links)).
  - A formula that names the page by a `Name` that is gone reads `#REF!`. A page DiaCraft makes has its first
    name as `NameU` too, so its first rename leaves no formula behind. A page of a file may have no `NameU`.
  - A plain save keeps a page row the file holds as it is. The first page of a name keeps it.
  - **The `.odg` and `.diacraft` writers** keep the names as they are, and readers keep the names a file holds. The `.odg`
    writer refuses in words two pages under one name.

### Which page a command works on

* A command that is not given a page works on the first page that is not a background, or the first page
  when every page is one. A file lists its background pages first, so the first page of the model is a background page in any
  drawing that has one.
  - `file.export` and the command line's `export` and `convert` draw page 1. `insert.picture`, `guide.list`,
    `text.field_choices` and `edit.paste` (when the source page is gone) take that page, as do the setup, layer, theme,
    container, relayout, swimlane and org chart commands.
  - A command about shapes that is not given a page works on the first page, in tab order, that holds all of them. A shape's
    `ID` is its page's own, so the search takes the page a person works on.
  - A command that names a page by its `ID` takes that page, a background page too.
  - `theme.variant` and `theme.preview` over every page say the theme of the first page that is not a background.
  - The round-trip tool's salted edit acts on the first shape of the first page that has one.
* A page's number counts the foreground pages first, in the order the file lists them, then the background
  pages, from 1. One function of the model gives that order, and every route that numbers pages or walks them asks it:
  - the page tabs and `Page N of M` in the status bar;
  - `document.inspect`, whose `pages` lists them in that order with `background` on each, and so `file.open` and `file.new`;
  - `--page N` of the command line's `export` and `convert`;
  - the search for the page that holds a shape, Find over every page, the Next and Previous of comments and the Hyperlinks
    dialog's page list.

  Numbering moves no page: the model keeps the file's order, and a save writes it. `PAGENUMBER()`, `PAGECOUNT()`, printing,
  the accessibility check and `page.move`'s `to` count the foreground pages only, in the same order.

### Adding, deleting, moving and copying pages

* **`page.add`.** It takes `name`, `like`, `after` and `background`, all optional.
  - `like` names a page whose whole page sheet the added page copies: size, orientation, scale, units, shadow offset, ruler and
    grid. When that page has a background page, the added page takes it too, in the same undo step.
  - `after` names a page that is not a background, which the added page stands right after. Without it the
    page stands after the last page that is not a background. A background page, a missing page, and `after` with `background`
    are refused.
  - `background: true` makes a background page.
  - The undo step is `New Page`, or `Add background page`.
* `page.delete` takes a page out with its shapes. A drawing keeps one page that is not a background, so the
  last such page is refused. A page that named the deleted page as its background names none after it, and Undo puts them back.
  A later `page.add` may take the page's `ID` again.
* `page.move` puts a page at a place among the pages that are not backgrounds, counted from 0 as the tabs show
  them. A background page is refused, and every background keeps its place. With `renumber`, every such page with a default
  name (`Page-` and a number) is named for its place; a name a person gave is left. A move to the page's own place with
  nothing to rename is no undo step.
* A copy of a page is the page whole: its page cells (its layers, size and scale), its shapes with their ids,
  its connects and its background page. It has an `ID` one past the highest.
  - The copy takes the name an added page would take: `Page-5` when `Page-1` to `Page-4` exist. A copy of
    a background page is `Background-N`, for the number of background pages plus one or the next free number.
  - A background page copied along with its source, because its size follows the source's, is named `VBackground-N`.
  - A copy of a page that is not a background stands right after its source. A copy of a background page stands after the last
    background page.
  - The shapes are shared with the source until one of them is written to.
  - What belongs to the page's place in its package is left behind: its part, its relationship and its kept markup. The file
    the drawing is saved into gives the copy a part of its own.
  - A picture or object the page's part names is shared, not copied: the copy's part gets a row for every part its shapes name.
    A picture with no relationship is given a part of its own.
  - An object of the copy stays the one of the page it was copied from, also when that page is deleted. A `.diacraft` drawing
    keeps which object that is ([the file format](../diacraft-format.md), 3.7). In a `.diacraft` drawing that an earlier version
    saved, two different objects may fit the copy's shape. A save as a VSDX type then writes the shape with its picture and
    without its object, and says so.
  - A drawing of 1,000 pages cannot have another, and says so.
* A command that changes the pages (`page.add`, `page.duplicate`, `page.rename`, `page.delete`, `page.move`,
  `page.type`, `page.background`) works out every cell whose formula names a page it gave another reading. That happens in the
  same undo step.
  - The formula's text is not rewritten. A cell that named a page that is gone reads `#REF!` with its last good value, and reads
    the page again when a page has the name.
  - A cell that reads the list (`PAGENAME()`, `PAGENUMBER()`, `PAGECOUNT()`, `BKGPAGENAME()`) is worked out after any such
    change. A rename alone works out `PAGENAME()` and `BKGPAGENAME()` only.
  - The work shares the evaluator's 20 million steps. A change it does not cover is refused in words.
* A command that renames, adds or takes away a master or a style works out every cell whose formula reads a
  name given another reading. That covers `Masters[..]!`, `Styles!..!`, a `USE` that `THEME` reads, and `MASTERNAME()` and
  `NAME()`. The formula's text is not rewritten, and a name that finds nothing reads `#REF!`. The work shares the evaluator's 20
  million steps, and a change it does not cover is refused in words.

### Background pages

* A page of Type Background is a page with `Background` on, and any page may name one background page of its
  own.
  - `page.add {background: true}` names the page `VBackground-N`, copies the setup of `like`, and puts it before the first page
    that is not a background. The tabs show the backgrounds after the other pages.
  - A page names only a background page, never itself and never a page that names it back. `page.background` refuses each in
    words.
  - `page.type` makes a page a background page or not. A page made foreground goes after every other page, and the pages that
    named it name none. The last foreground page cannot be made a background.
  - A foreground page draws over the shapes of its background, and the pointer meets only the page on view's shapes.
  - VSDX and `.diacraft` files hold the type, the assignment and the order. A VSDX file lists the background pages first, and
    every writer that makes the pages index puts the drawing in that order. A plain save into the opened file keeps the order
    the file has.
  - The window opens on the first page that is not a background, whatever the file names, and the writers set `TopPage` to it.
* An `.odg` or `.otg` save writes every background page, from Save As and from a save into the file.
  - Each background page is a master page of `styles.xml` that holds its shapes, on a page layout of its own size.
  - A page names its background's master page when the two are one size. A page of another size names a copy made for its
    size, the lower-left corners meeting. The drawing reads back with one background page.
  - A page that differs from its background only in margins or print orientation names that master page too.
  - Other programs do not paint a background page's own background page. DiaCraft keeps the chain in its document file.
  - A page design's shapes keep their size formulas in DiaCraft's data.
  - A program that drops DiaCraft's document file shows each master page with shapes as a background page of its own.
  - These are refused in words, with nothing written: a rename of a background page of the file, and background pages put in
    another order. So are a comment on a background page written anew and a change to the master pages of a flat `.fodg`.
  - A `BackPage` that names no background page is left out, and the save tells it.

### Pages from the window

* **The page tabs.** The plus, named `Insert Page (Shift+F11)`, sends `page.add {like}` with the page on view, then
  `page.select` of the added page, in one undo step, `New Page`. The tab menu sends:
  - Insert: Page Setup for a page the dialog has not made;
  - Delete: `page.delete`, quiet on the only foreground page; the status bar says how many pages lost a deleted background;
  - Rename: `page.rename`; Duplicate: `page.duplicate`, and the copy is shown;
  - Copy Page as Picture: `window.copyPagePicture` for the tab's page;
  - Page Setup...: `window.pageSetup` on Page Size; Reorder Pages...: `window.reorderPages`, with two foreground pages.

  A tab drag sends `page.move {id, to}`, and each Move Up or Move Down of Reorder Pages sends `page.move {id, to, renumber}`,
  with **Update page names** setting `renumber`. The background tabs come after the others, set apart by a gap and a line, and
  are not dragged.
* The tab menu's Insert opens Page Setup on Page Properties for a page it has not made. The draft has the setup of
  the tab's page, the name `Page-N` and that page's background page.
  - OK makes the page in one undo step, `Insert Page`, and shows it. It sends one `command.batch` of `page.add {name, like,
    after}`, with `page.background` and the other tabs' commands when needed.
  - The page stands right after that tab's page. On four pages, Page-1's Insert gives the tabs Page-1,
    Page-5, Page-2 and so on.
  - On a background tab, or with Type Background, `after` is left out and the page stands after the last of its kind.
  - Cancel makes no page and no undo step.
* **Shift+F11** adds a foreground page after the last foreground page, like the page on view and with its
  background page, and shows it. The selection plays no part, and it is one undo step, `New Page`. The window sends it as
  `window.insertPage`. It is quiet with no drawing open. With a background page on view, the page has no background page.
  - `Insert > New Page`, its `Blank Page` row and the tabs' plus do the same.
  - `Insert > New Page > Duplicate This Page` sends `page.duplicate` with the page on view and shows the copy.
* The Page Properties tab has the Name box, **Type** and **Background**.
  - Name takes at most 31 characters, and refuses another page's name or "page" and digits in words.
  - Type is Foreground or Background. Background is quiet, with a tooltip, for the only foreground page.
  - Background lists None and the drawing's background pages, but the page itself and those that have it as their own.
  - The **Measurement units** list is live.
* `Insert > New Page > Background Page...` opens Page Setup on Page Properties for a background page it has
  not made. The draft starts from the page on view's setup, with Type Background, Background None and the page on view's units.
  - Its name is `Background-N` for the first N no page is called by. The name offered stays whatever Type is switched to, and
    a typed name stays too.
  - The box `Open page in new window` is quiet and clear: DiaCraft shows a drawing in one window.
  - OK sends `page.add {name, like, background}`, then `page.background` and the other tabs' changes, as one command or one
    `command.batch` labelled `Add background page`. The page is shown.
  - If a program changed the page on view while the dialog was open, OK also sends the setup commands that give the page what
    the dialog showed.
  - A refusal is told in the dialog, and Cancel and Esc make nothing.
  - `page.add` from a script never opens a dialog, and keeps the name `VBackground-N`. `window.pageSetup {new: "foreground"}`
    opens the same draft for a foreground page, named `Page-N`.

## Snapping

Snapping is one function, `diacraft_engine::snap::snap`, which the commands and the window's drags both call, with the snap and
glue settings the document holds. Every length is in paper inches. The rules are ours unless a specification is named.

### The settings

* The snap options are the flags of the file's own words: `SnapSettings` (what a shape snaps to), `GlueSettings`
  (what a connector's end glues to), `SnapExtensions` (thirteen extension lines) and the boolean `DynamicGridEnabled`.
  - A file reads each option from its bit when the word is a whole number, and from `true`, `false`, `1` or `0`.
  - A change sets or clears that flag and nothing else of the word. Bits the table does not name, and the flag 32768, are kept
    as read.
  - A word the file lacks is made when one of its options changes; 65847 is `SnapSettings` at the defaults.
  - A word that is text and not a number is left alone, and a change to one of its options is refused.
  - A word in another application's namespace is neither read nor written.
  - A save that changes one option changes the text of that word and no other byte of the part. The windows part's copies are
    not touched: DiaCraft reads and writes the document's alone.
* **The switches.** The Snap and Glue switches (`snap` and `glue`) and the six strengths are DiaCraft's own, kept in DiaCraft's
  part of the file. A switch is written when it is off and taken out when both are on. The writer replaces only the data the
  reader read, and none of that fails a save. A part of another version reads as the defaults and is not changed.
* A blank drawing is written with `SnapSettings` 65847, `GlueSettings` 9, `SnapExtensions` 34 and
  `DynamicGridEnabled` 1. A word, or a file, that gives none reads as these.
  - Documented: `SnapExtensions` 34 (centre axes and linear extension), and the rulers and the grid on.
  - From a count over the sample files, a statistic and not any one file's values: snap to guides, connection points and
    outlines on; snap to vertices and intersections on; glue to guides and connection points on; the dynamic grid on. Snap to
    handles, the alignment box and extensions are off, and so is glue to handles, vertices and geometry.
  - The switches are on.
* **`snap.set`.** It takes any of the thirty-one options as booleans, any of the six strengths as whole numbers from 0 to 999,
  and `isometric_angles`, at most ten numbers from -360 to 360.
  - The drawing is changed and no undo step is made.
  - Naming nothing, or what is already so, changes nothing.
  - A bad strength or angle list is refused in words that name it and the range.
  - It fails, with nothing changed, when an option's word is text, or the file's DiaCraft data is of a version this build does
    not change.

### What a command snaps

* **The `snap` parameter.** `shape.drop`, `shape.move`, `shape.resize`, `shape.place`, `connector.add` and
  `connector.reconnect` take `snap`: `true`, or `{zoom, scaling, ...}`. `scaling` is the display's device pixels to a point, 1
  when left out. Left out, `false` or `null` is no snapping.
  - The answer then holds `snap`: `dx`, `dy`, `hits`, `holds` and `marks`.
  - A hit is `{target, axis, normal?, line, anchor, shape?, point?, span?, gap?}`. The target is one of `grid`, `ruler`,
    `guide`, `alignment`, `page_margin`, `spacing`, `connection_point`, `vertex`, `handle`, `outline`, `intersection` and `glue`.
  - `held` names the shapes the command leaves held to guides.
  - The document's Snap switch off makes `snap` do nothing.
  - A zoom is a number above 0. A zoom so small that a pull of 999 points is more inches than the largest number is refused in
    words.
*
  - A drop is dropped and then moved by the snap of its box, in the same undo step.
  - A move snaps the joint box of the shapes named by its three anchors on each axis (low edge, middle, high edge), the nearest
    of the strongest kind. At most 512 shapes move with `snap`; more is refused.
  - A resize snaps only the edges it moves. A turned or flipped shape snaps along its own axes, and one whose corners are no
    rectangle does not snap.
  - A connector end given as `{x, y}` snaps as a place. On a connection point it becomes glue to it; on a vertex, a handle or an
    outline it lands there and stays free.
  - Because of the three anchors, two masters of different sizes aimed at one height can land up to the grid strength apart.
    Alt turns the snap off for the drop.
* A shape's places are pulled to the same places of other shapes, by the options of `SnapSettings` and the Snap
  switch. A connector's end is pulled by `GlueSettings` and the Glue switch.
  - A box has nine places: four corners, four middles and the centre. The connection points of the moving shapes are places
    too, at most 32.
  - Its connection points go to theirs; its places go to their vertices and handles, to the nearest point of their outlines,
    and to the crossings of two outlines.
  - A place pulls both axes, wins over a line and glues nothing. A resize pulls its moved edges to lines only.
  - Only a shape's box, its connection points and the outlines its `Geometry` sections draw are places.
  - With the defaults, a placing reads the shapes near it.
* With `alignment_box` or `dynamic_grid` on, the edges and middles of the shapes within 2 inches, the nearest
  64, are lines. `dynamic_grid` adds the page margins and equal spacing to a neighbour within 4 inches. Each hit says how far
  the aid reaches (`span`) and the gap.
* A page with `InhibitSnap` 1 snaps to its ruler and grid only; a connection point still glues. `NoSnap` 1 on
  a `Geometry` section leaves its path out of the vertices, outlines and intersections. The members of a group are not
  targets.

### Strength and order

* A target pulls from as many screen pixels as its kind's strength. The six strengths are the
  document's settings, from 0 to 999:
  - `strength_ruler` 4 (ruler subdivisions), `strength_grid` 5, `strength_guides` 10;
  - `strength_points` 10 (connection points, vertices, handles), `strength_geometry` 8 (outlines, intersections);
  - `strength_extensions` 13: alignment, page margins, equal spacing, equal sizes and the extension lines.

  A target pulls only when its distance on the screen is within its strength, so 0 pulls only what lies on it. A turn's match
  of another shape's angle keeps its 6 pixels. Where several pull, the kind that stands first wins over a nearer one that stands
  later: connection point, vertex or extension point, handle, intersection, guide, outline, alignment or extension line, grid,
  ruler. A place pulls both axes; a line pulls one.
* A strength is how far its kind reaches, never where it stands. A kind in reach wins over every kind after
  it, and a kind out of reach is left. A guide 1.6 pixels off wins over an alignment line however far Extensions is moved.

### The grid

* **The grid.** It is the one the reference application draws at 100% and 125% display scaling, as measured. Grid density 8, 4
  and 2 are Fine, Normal and Coarse; any other density but 0 reads as Normal.
  - An axis has a major pitch and a finest pitch, both values of the ladder of the page's drawing unit. The ladder is 1, 2 and 5
    times a power of ten for most units. For fractional inches it is halves under an inch and 3 in above it. For feet and
    inches it is 6 in, 3 in, 1 in and halves under a foot, and 2 ft above it.
  - The major is one unit while a unit is 28.8 to 288 points on the screen, else the nearest ladder value inside that range.
  - The finest is the smallest step that divides the major at least a threshold apart. The threshold is 9.40 points (Fine) at
    125% scaling and 9.744 at 100%, or 9.44 and 9.80 when the next coarser step is more than 2.25 times it. Normal is twice
    Fine, and Coarse is 38.4 at 125% and four times Fine's at 100%.
  - A fixed grid (density 0) is the origin plus multiples of the spacing, thinned where lines would be under 3.5 device pixels
    apart. A spacing of 0 draws, and snaps to, no line.
  - So a Letter page in decimal inches shows 0.1 in lines in majors of an inch at 100% zoom on a 125% display. A fractional-inch
    page shows eighths.
* **The lines drawn.** The window draws the lines under the shapes, on the page only, in view only. The majors are gray 218;
  the finer steps are 228, 233 and 240 by their place in the major. Each line is one device pixel wide, the same in the light and
  the dark theme.
* **Snapping to the grid.** A drag, a drawing tool and an arrow key snap to every line drawn, the finest too. The window sends
  `snap: {scaling}` with every snapping command, so the grid snapped to is the one drawn. The zoom is 96 points to the paper
  inch at 100%.

### Words of `snap`

* **The words.** `snap.at` and every snapping command tell the same `marks`: lines with the shapes they run to, equal gaps with
  their lengths, sizes and angles, each with a label.
  - `lock` (`shape.move`, `"x"` or `"y"`): the move keeps to that page axis to the bit, and the free axis snaps to everything
    a free move snaps to. A place on a line the box travels along pulls it.
  - `nudge: {tick}` (`shape.move`): one press of an arrow key. The nearest place stops it, else it moves one ruler tick.
  - `view: [x0, y0, x1, y1]` (any snapping command; `shape.resize` reads it): a width or height stops at that of a shape in view.
  - `keep: "proportions"` (`shape.resize`): a corner keeps the proportions; a side keeps the opposite side, and the other axis
    grows about its middle.
  - `radius` (`shape.rotate`): how far the pointer is from the pin, for the pull of another shape's angle and the handle's step.
  - `hovered` (`connector.reconnect` and `snap.at`): the shapes the pointer came near ([SNAP-EXT](#extension-lines)).
* **Refusals.** A word of another command, a drop sent `lock` for one, is refused in words that name the command's words. A
  `view` that is not four numbers, a `keep` other than `"proportions"`, a `nudge` with two directions or a `tick` of 0, and a
  turn with no `radius` are refused. A resize with `keep` whose proportions are a ratio of millions is refused.
* **`snap.at`.** It takes a place (`x`, `y`) or a box (`left`, `bottom`, `right`, `top`). The list `ids` names the shapes
  that move, which are never targets, and `connect` makes the place a connector's end. It also takes the commands' words:
  `edges` (the box is a resize), `keep`, `lock`, `nudge` (`{direction, tick}` with a box), `view` and `rotate` (`{angle, radius}` with one id). Its `holds` are the
  guides a box would be held to, each `{guide, axis, anchor, cell}`. It refuses `connect` beside a box, `edges`, `nudge`,
  `keep` and `rotate`.
* A shape turned by other than whole quarter turns lines up by the level and upright box round the paths it
  draws. A group uses its members' paths, and a picture its corners.
  - The page builds those boxes once, under a budget: 2 MiB of constructor text, 65,536 points, 262,144 path elements and 80
    million of spline work.
  - A shape the budget cannot pay for, one that draws no path and a group of more than 256 shapes keep the box round their
    corners. `snap.corner_boxes` counts them.
* One turned shape that `shape.move`, `shape.place` or `snap.at` snaps also lines up its own
  sides. They meet the like sides of shapes turned the same way or by quarter turns from it, and a slanted guide parallel to
  one. A snap to a slanted guide is not held.
  - A hit on such a line has no `axis` and a `normal`, the angle of the line's normal in degrees.
  - A `shape.resize` of a turned or flipped shape snaps in its own axes. The box it comes to is `snap.frame` (`centre`, `width`,
    `height`, `angle`).
  - No hold is written for a turned or flipped shape, and a member of a turned group is not snapped.
* A line mark runs from the nearest shape on one side of the box to the nearest on the other.
* **`truncated`.** It also says that a turned target was lined up by the box round its corners because the page budget ran out.

### Extension lines

* **SNAP-EXT.** With Snap and `snap_extensions` on, a drawing tool's place is pulled along lines that run out of the shapes the
  pointer came near, for the `ext_` options that are on.
  - **Sources.** A source is the segment the pointer came within the Extensions strength of, or a shape whose alignment box it
    was in or near. The last three stay; the oldest gives way first, and one whose line the pointer is on is kept.
    A connector, a guide, a shape that draws no line, a shape on a hidden or non-snapping layer and a moving shape are never
    sources. A line has no alignment box.
  - **Lines.** A source gives the sides and centre axes of its box, and the tangent where the pointer was nearest a curve. A
    segment runs on from its nearer end, and an arc runs on as its ellipse, with its centre. There are also the
    perpendiculars at the end and the middle, the level and upright lines through the end, and one line per isometric angle.
  - **Pull.** A tangent pulls from 2 pixels past where it touches. The place goes to the nearest point of a line
    in reach, or to its crossing with another extension, an alignment, a guide or (with `intersections`) an outline. Extension
    points rank with vertices and extension lines with alignments.
  - **Answer.** A hit has `target` `extension` or `extension_point` and `option`. A mark is `{mark: "extension", option, points,
    shape, hit}`, with a 60-pixel stub for each other line of the newest source.
  - **Cost.** A look reads the outlines of at most 16 shapes and weighs at most 4,096 pieces of them.

### Container rooms

* With Snap and the dynamic grid on, a box that is dropped, moved or sized is pulled to
  the room of the container it would join or is in: the innermost whose box holds its middle.
  - The room is the container's box less its heading's strip and its margin. Its four sides pull the box's matching sides, and
    its two middle lines the box's middles, from the Extensions strength.
  - A dashed line marks it across the container. The hit is `page_margin` and names the container in `shape`.
  - Of two lines in reach the nearer wins; at one distance the container's, and a guide outranks both.
  - Lists, lanes, phases, lane frames, locked containers, turned or flipped containers and ones too small for their heading give
    no room. A connector's end takes no room.
  - A page reads at most 2,048 containers; past that the answer says `truncated`.

### Cost

* The grid, the ruler and the guides cost arithmetic and one pass over the top-level shapes; a guide past the
  1,000th is counted and not read. The other shapes' targets use an index of the page, bounded at 10,000 top-level shapes, and a
  query looks at most at 64 of them. A cap that is met sets `truncated`.
  - A gather visits at most 4,096 bucket entries, from the middle outward, so the shapes farthest from the pointer are the ones
    left. A query makes at most three gathers.
  - At most 4,096 target points and 16,384 pieces of outline are weighed, from at most 16 outlines and 64 pairs of them.
  - A `Connection` section of more than 256 rows, a `Geometry` section of more than 400 (at most 8 sections) and a guide's of more
    than 8 are skipped. Rows are counted over the shape, its master and the styles before any merge.
  - A query's `Geometry` rows come out of its 4,096 points, and its `Connection` rows out of 1,024. A shape the budget cannot pay
    for is a target by its box only.
  - A shape with more than 64 `Geometry` sections (a guide: 16) is not listed.
  - The outlines share one budget: 128 KiB of constructor text, 4,096 points, 16,384 path elements and 5 million multiplications
    of spline work.
  - A curve is flattened only when it is cheap: one past a million inches, out of reach, or estimated at more than 4,096 pieces
    is left out.

### Snapping in the window

* **Drags.** The window snaps nothing by itself. Its drags send their command with `snap: {zoom, scaling}`: a move is
  `shape.move`, a resize `shape.resize`, a drop `shape.drop`, a connector's free end `connector.add` or `connector.reconnect`.
  A drag ended without `snap` writes the pins, and a held shape is released. `ui.inspect`'s `lastSnap` keeps
  the last `snap`.
* **The preview.** It asks the same question first, through the functions the commands call, so it shows where the release
  lands.
  - The window keeps the page's snap read for the revision, so a pointer move costs one query.
  - Shift on a move is `lock`. A resize keeps a corner's proportions, and a side's with Shift. The rotation handle sends
    `shape.rotate` with `snap: {zoom, radius}`.
  - A drop snaps the box the drop will make at the pointer, with the master's connection points, and the drop is the ghost. A
    release before the reader has answered is sent without `snap`, where the ghost was.
  - An arrow key is `shape.move` with `snap: {nudge: {tick}}`, one ruler tick at the zoom. Shift with an arrow key is a plain
    move of one screen point. Past 512 shapes, an arrow key moves one ruler tick without `snap`.
  - Every snapping command is sent the window's `view`.
  - The page's index is built on a thread of the window's own, so the first frames of a drag on a big page go without `snap`.
    The command that sends the release finds that page ready. A drop makes it ready from the document as it is before the edit.
  - A length is sent rounded to a millionth of an inch.
  - The preview draws the engine's `marks`. A guide pulled to is lit across the drawing area. Another line is dashed from the
    dragged shape to the nearest shape on it. A place is a ring, an equal gap a double arrow with its length, and sizes and
    angles have labels.
* **The keys.** **Alt** held turns snapping off for the drag; a drawing tool's end on a connection point still glues.
  **Shift** holds a move to one axis and keeps a resize's proportions. Where the snap would break that, the move or resize goes
  without `snap`, and no hold is written.
  - A Ctrl copy-drag snaps its box as a move does, and sends the distance to `shape.duplicate`.
  - The Text tool's box and the Text Block tool's drags snap a place.
  - Past 512 shapes, a move goes without `snap`.
* **The Snap & Glue dialog.** The Visual Aids group's launcher and **Alt+F9** open it (`window.snapGlue {tab}`). It is the one
  place that holds the Snap and Glue switches.
  - **General** has the Snap switch over the list of what a shape snaps to, and the Glue switch over what a connector's end
    glues to. An end pulled to a handle, a vertex or an outline is left there unglued.
  - **Advanced** has the thirteen extension lines and the box **Isometric angles (deg)**. Then **Snap strength** has six rows,
    each a slider from 0 to 30 pixels and a number box from 0 to 999.
  - A box that is no whole number from 0 to 999 is outlined, and OK is refused in words that name the row. The dialog stays open
    and keeps what was typed.
  - Every box starts from `snap.settings`. OK sends one `snap.set` with what changed, and nothing when nothing did. Cancel and
    Escape send nothing, and Enter is OK while no control has the keyboard.
  - A refusal, such as an option whose word in the file is text, is said in the dialog, which stays open.
* **Visual Aids.** **Dynamic Grid** is the document's `dynamic_grid`; a press sends one `snap.set`.
  - **Connection Points** is a window setting (`view.connectionPoints`). On, the connection points of up to 300 shapes in view
    are marked; off, only while the Connector tool is on or an end is dragged. A section of more than 256 rows shows no points,
    and a frame marks at most 4,096.
  - An opened file takes it from its drawing window's `ShowConnectionPoints`, off where it has none. A blank drawing starts it
    off, with the grid, the rulers and the guides on.
  - **Snap** and **Snap to Grid** are check boxes of DiaCraft's own. They read the document's `snap` and `grid` options, and a
    press sends one `snap.set` the other way. Snap to Grid is the dialog's Grid box alone, so ruler subdivisions still pull.
  - The status bar's Snap mark shows the same switch, and its click sends `snap.set {snap}`.
  - All are quiet with no drawing open.
* **The Glue switch in the window.** The window's pick of a connection point or a whole shape under a connector's end takes
  nothing with the Glue switch or `glue_connection_points` off. The end is then free and snapped as a free end. The whole of a
  shape is taken only with glue to connection points on, because such an end lands on a connection point.

## Guides

* A guide is a page shape of `Type="Guide"` with one `Geometry` section holding an `InfiniteLine` row, `Angle` 0 or a
  quarter turn, `Width` and `Height` 0, and `NonPrinting` and the three `ShapePermeable` cells 1.
  - The renderer leaves it out, and a page's extents do not count it. Routing does not take it for an obstacle.
  - A guide read from a file counts when its line lies along an axis, within a thousandth of a radian. Another is left out and
    `left_out` counts it.
  - `guide.move` moves the pin by the difference. A guide's `Angle` is written to thirteen places.
* A guide point is a guide shape with `PinX` and `PinY` at the point, `Width`, `Height`, `Angle`, `LocPinX` and
  `LocPinY` 0, and no `Geometry` section. A `Guide` shape read from a file is a point when it has no `Geometry` section and its
  `Width` is 0; any other is a line. VSDX, `.diacraft` and `.odg` saves keep points. The renderer and the exports leave them out.
* A shape's centre, corners, side middles and moving connection points snap to a guide point on both axes,
  under the Guides option and strength. A point snaps before a line.
  - With glue to guides on, a box that rests with its centre, a corner or a side middle on the point is held to it on both
    axes. Its alignment cells are `INTERSECTX` and `INTERSECTY` of an upright and a level line through the point, with a
    `Connect` row for each.
  - It follows the point and is released as from a line guide.
* With the Glue switch and `glue_guides` on, a box that the snap pulls to a guide on an axis is held to it.
  `shape.drop`, `shape.move`, `shape.resize` and `shape.place` hold; `snap.at` only tells.
  - A shape is held when its own edge or middle on that axis is on the guide, within a millionth of an inch.
  - It must be a top-level 2-D shape, not a guide, not turned or flipped, and with no `GUARD` on its pins or alignment cells.
  - A guide whose line misses its pin by more than a millionth of an inch holds nothing.
  - **What is written**, in the command's undo step: the glued alignment cell of the axis and part (`AlignLeft`, `AlignCenter`,
    `AlignRight`; `AlignBottom`, `AlignMiddle`, `AlignTop`) is `INTERSECTX` or `INTERSECTY` of the guide's pin and angle. At a
    crossing of two guides, the upright guide comes first in both cells.
  - The other axis's middle cell is the other function; the four other cells are `_MARKER(1)`.
  - `PinX` becomes `LocPinX+AlignLeft` or the like, and `PinY` follows its axis's cell.
  - There is one `Connect` row for each glued cell: `FromPart` 1 to 6, `ToSheet` the guide, `ToCell` `Angle`, `ToPart` 4.
  - **Following.** A write to a guide's `PinX`, `PinY` or `Angle` moves the shapes it holds, and their connectors are routed
    again. A turned guide carries its shapes to the foot of the line square to it.
  - A resize with `snap` keeps a hold whose edge stays on the guide. `shape.size` keeps the pin's formula.
  - On Auto Size growth, the guides carry the shapes held to them.
  - **Read and kept, never written:** the share form, a shape with one guide cell and no row, and a line's end on a guide.
* A shape dropped, moved or placed with `snap` is pulled to a line guide by each of its connection points,
  under the Guides option and strength. A place that pulled outranks it, unless the Guides strength was moved above the
  place's kind.
  - A side or a middle wins over a point at one distance.
  - With Glue to guides on, the axis's cell is the guide's `INTERSECTX(...)` or `INTERSECTY(...)` less the point's place,
    `-Connections.X<n>`. So the shape follows the guide.
  - A key press, a turned shape, a connector's end and a resize pull no point.
  - At most 1,000 guides times 32 points are weighed.
* A guide cell is an alignment cell whose formula names a shape with `Sheet.<id>!`. After any edit, a shape
  whose `PinX`, `PinY`, `Angle`, `FlipX` or `FlipY` the edit wrote is judged:
  - **released** when it is turned (not by a half turn) or flipped, or turned by a half turn with its pin off its box's middle;
  - **kept** while each pin still reads its axis's guide cell;
  - **written again** where it is, when the axis that broke is a free axis or its edge is still on the guide's line;
  - else **released**.

  A released shape loses its rows, and each guide cell holds its value with no formula, so the shape does not move. So a move
  off the line, a turn and a flip release; a nudge along the guide does not. Every copy of a held shape is released. Grouping a
  guide releases its shapes first. A guide that goes, by `shape.delete`, `edit.cut` or `guide.delete`, releases the shapes
  held to it where they are, in one walk of the page.
* **`guide.delete`.** It takes one guide or several (`ids`, at most 5,000) of one page. It refuses nothing for a shape held to a
  guide: the guide goes and the shapes stay where they are, released. One Undo brings the guides and the hold back. With `ids`
  the whole is refused if one is not a guide of the page.
* **`guide.move` with `ids`.** It moves several guides of one page by `dx` and `dy`, at most 5,000. A point moves by both, a line
  across its own direction only.
* **Guides in the window.** They show while the View tab's **Guides** box (`view.guides`) is on, a setting of the drawing's
  window kept by a save. A hidden guide is not drawn or taken hold of, and still pulls.
  - A drag out of the top ruler adds a horizontal guide where it is let go, out of the left ruler a vertical one. A drag let go
    over the ruler or outside the drawing area makes nothing.
  - A press on a guide where no shape is selects it, and its drag sends `guide.move` with the held shapes previewed.
  - Delete on a selected guide sends `guide.delete`, with no prompt.
  - A drag from the corner where the rulers meet adds a guide point, drawn as a small cross. A click on the cross selects
    nothing, and Tab does not reach it. Select by Type with Guides selects every guide of the page.
  - With several guides selected, a drag of one moves all by the same offset, one `guide.move` with `ids`. Shapes selected with
    them stay.
  - With shapes and guides selected together, the Format and Arrange commands act on the shapes. Delete is one `shape.delete`
    of all, one undo step.
  - Size & Position and Shape Data say how many guides are selected, and the status bar `Guide point at ...` for a point.

## Ruler & Grid

`page.ruler_grid_settings` and `page.ruler_grid` are the **Ruler & Grid** dialog's commands. The dialog opens from the View tab's
Show launcher, or `Grid > Grid Settings...` in the blank drawing area's menu. They read and write the page's ten `Ruler & Grid`
cells, per axis: the grid's kind, minimum spacing and origin, and the rulers' subdivisions and zero. Every length is in paper
inches.

* Grid spacing Fine, Normal, Coarse and Fixed are `XGridDensity` 8, 4, 2 and 0. Subdivisions Fine, Normal and
  Coarse are `XRulerDensity` 32, 16 and 8; the rulers have no Fixed. A density is read as it is drawn: a grid's 0 is Fixed, 2
  Coarse, 8 Fine and any other Normal; a ruler's 32 is Fine, 8 Coarse and any other Normal. A cell the page lacks reads Fine and
  Fine and lengths of 0.
* A minimum spacing is 0 or more, and a fixed grid needs one above 0, checked on an axis the call names. An
  origin and a zero may be negative. Every length is within 1,000,000 drawing inches. An unknown word, a ruler of `fixed`, a
  length out of range, a missing page and a call that names no value are refused in words.
* Only a value that differs from what the page reads is written, within a billionth. A density is a plain
  number, and a length takes the page's drawing unit as its `U`. A call that asks for what the page reads is no undo step.
  Writing a length moves no shape.
* The dialog opens on the page on view, with a Horizontal and a Vertical column. A length shows in the page's
  drawing unit, and a number typed with no unit is in it. OK sends one `page.ruler_grid` with the fields that changed and nothing
  else. A bad length is refused in words with the dialog open. Changing the ruler zero does not move the grid origin.

## Layers

Layers are per page: the rows of the `Layer` section of the page's sheet, numbered from 0. A shape's layers are the numbers in
its own `LayerMember` cell, joined by semicolons. A layer is named by its number or its name. Every command is one undo step,
and one that is refused changes nothing.

* **`layer.add`.** It writes a row with all eleven cells at the end of the page's table: `Visible` 1, `Print` 1, `Active` 0,
  `Lock` 0, `Snap` 1, `Glue` 1, `Color` 255, `ColorTrans` 0, `Status` 0, and the name as `Name` and `NameUniv`.
* A layer's name is its text trimmed at both ends. It is not empty, holds no control character, is at most 255
  characters and is not another layer's of the page. It is not one of the five names the OpenDocument format reserves:
  `layout`, `background`, `backgroundobjects`, `controls` and `measurelines`. `NameUniv` follows a rename when it was the name.
* `layer.set` refuses `active: true` on a locked layer, and locking an active layer makes it inactive,
  which the answer's `deactivated` says. A layer a file holds both locked and active is left until it is changed.
* A drop of a built-in master that names layers puts the shape on the page's layers of those names, in any
  case, making a layer the page lacks. A drop from a stencil file or the Document Stencil does the same for the dropped shape and
  for each member of a dropped group, with the layers that its master shape lists in the master's own layer table. The drop
  writes each list, because a shape takes no `LayerMember` from its master. A locked layer, an invalid name and a full table
  are passed over, with words in the drop's `notes`. A shape that joins a named layer joins no active layer; one with no named
  layer to join does. No member of a dropped group joins an active layer.
* A shape added by `shape.drop`, `shape.draw`, `connector.add`, AutoConnect or `text.box` joins every active
  layer that is not locked. With none, it gets no `LayerMember` cell. A shape pasted, duplicated or made by a shape operation
  keeps its layers.
* A list is a set, written in rising order. `replace` makes the list these layers, `add` adds them and
  `remove` takes them out.
  - A locked layer takes no shape, and a shape on a locked layer is refused in words: unlock the layer first.
  - A shape's own `LayerMember` is the one read, never its master's. A shape with a master put on no layer gets an empty cell.
    The cell is not taken from the master anywhere: the drawing, the export, the print, the window's picks, formulas and
    `sheet.cell` go by the shape's own cell too, and a shape with none is on no layer.
  - Assigning a group keeps its members' lists, unless `preserve_members` is false, which writes the list on every member.
* A removal closes the numbers: the rows after it move up, and every `LayerMember` that changes is written
  again. It costs one walk of the page and a binary search per number. A shape on that layer alone is on no layer, or is
  deleted with `shapes: delete`; the window asks first. `unreferenced: true` removes every layer no shape is on.
  A formula that names a layer by its number follows the renumbering, and one that names a removed layer reads `#REF!`.
* Every `LayerMember` text is read by one bounded reader under one budget:
  - a text longer than 16 KiB is read as on no layer;
  - a call reads at most 8 MiB of list text and 1,024 pieces of a list;
  - a page whose lists pass 8 MiB is refused in words, and a table of more than 4,096 layers too.

  The pointer, the snap, the layer commands, the selections by type, region and layer, and the shape operations' lock test all
  read through it. A shape is on the layers its own cell lists, and an instance with no list is on no layer.
* A shape is **hidden** when it lists layers and every one is hidden, **locked** when any is locked, **off
  paper** when none prints, and allows **no snap** or **no glue** when none does. A list that names no row is no list. The
  layer's colour goes over a shape on exactly that layer. The snap leaves out the shapes of a layer whose Snap box is clear.
* A command that changes the drawing refuses a shape it names that is on a locked layer, before it runs.
  The words name the shape and the layer: `shape 3 is on layer 1 ("Frozen"), which is locked: ...`. The registry asks this for
  every journaled command, and a batch with such a step is refused whole.
  - The shapes are those named by `ids`, `id`, `container`, `shapes`, `group`, `lane`, `phase`, `into_group`, `continue` and
    `list`.
  - Commands whose `id` is a page, a master or a stencil are not checked.
  - A call that only reads is no edit, so `shape.alt_text` with nothing to write answers.
  - A command asks the same of each shape it would write though the call does not name it. It asks before its first write, so
    that a refusal changes nothing, and its words name that shape and its layer.
  - The commands that ask so are `swimlane.style`, `orgchart.change_family`, the page design commands, the data commands, the
    shape data commands and the data graphic commands. So are the schedule charts, a space's Union, the changes of a list or a
    swimlane structure, a theme removal, and the garden and panel rules that follow an edit. `edit.copy` is refused too.
  - Some commands pass over a locked shape and say so, as the rules below tell it. `data.refresh` writes its linked shapes
    wherever they are.
  - Two things are outside this rule: two lists that rebuild themselves and a carry of the whole page.
  - Each shape goes by its own list, so a group on no locked layer moves though a member is on one.
  - The opening a door makes in a wall is the wall's drawing following the door, and a lock of the wall's layer does not stop it. A
    door is dropped on such a wall, moved off it and deleted as on any other. The door itself goes by its own layers.
* A connector's end is glued anew to no shape whose layers all have `Glue` 0. `connector.add` and
  `connector.reconnect` refuse such an end in words that name the layer. A snapped end is not pulled to such a shape, and
  AutoConnect passes it over. Glue a drawing holds is kept when a layer's Glue box is turned off.
  * A locked layer whose Glue box is ticked takes a connector's end as an unlocked one does, with no message: glued to the whole
    shape, to a connection point, or to a point made on a line for the end. `callout.attach` ties a callout to a shape of such a
    layer too. `callout.insert` names the shape in `ids`, so it is refused.
* A command that edits a group through its members refuses a group with a member on a locked layer:
  `shape.format` and `text.format` of the group, `shape.resize` of it, and `layer.assign` with `preserve_members: false`. A
  move, a turn, a flip and the group's own text run.
* A connector on a locked layer keeps its route. Its glued ends follow by their formulas, and nothing
  routes it or changes its line jumps.
* A shape on a locked layer does not go with the shape it follows. A move that would carry a container
  member or a tied callout on a locked layer is refused in words, and so is a delete or cut that would take one. A group, a Bring
  to Front and a Bring Forward of a container are refused for such a member too. A member with `LockDelete` that a delete leaves on
  the page refuses nothing.
* A group that holds a shape on a locked layer, at any depth, is not deleted, cut or ungrouped. A
  container that holds one is not disbanded. A copy of such a group is made, and the copy's member is on the same layer.
* A container on a locked layer is left as it is: no shape joins or leaves it and it is not resized.
  The answer says so in `notes`. A command that would take a member out of it is refused in words, and a container command that
  changes nothing and passes one over fails.
* A theme writes no cell into a shape on a locked layer, nor into the master's shape that such a shape
  reads through. The answer's `locked` counts the shapes passed over, and a call that changes nothing and passed one over fails.
* A lock does not protect a Panel Directory or a Planting Key. These two lists are rebuilt by themselves
  after an edit that changes a part, also when the list is on a locked layer. A command that names the list is refused as for any
  other shape.
* A carry of the whole page is a change of the page, not an edit of a shape. Fit to Drawing and the growth
  of Auto Size carry the shapes on a locked layer with all the others, so the drawing keeps its place on the page.
* **The window.** A click, a rubber band, Select All and a click into a group pass over a shape on a locked layer or only on
  hidden layers. The connector tool passes over a shape that allows no glue, and such a shape shows no AutoConnect arrows.
  - `Home > Editing > Layers` holds **Assign to Layer** (`window.assignLayer`) and **Layer Properties**
    (`window.layerProperties`). Each works on a draft and sends one `command.batch` on OK, and Layer Properties also on Apply.
  - Layer Properties has the columns Name, #, Visible, Print, Active, Lock, Snap, Glue and Color, the buttons `New...`, Remove
    and `Rename...`, a colour row, Transparency, and Remove unreferenced layers. Ticking Lock clears Active.
  - Assign to Layer ticks a layer every selected shape is on, clears one none is on, and shows a dash for a mixed one.
  - `New...` opens the `New Layer` dialog over either. A name the engine refuses is said there, and it stays open.
* **Files.** A VSDX file saves the `Layer` section and `LayerMember` as cells, and `.diacraft` as the model. An `.odg` saves them
  as `draw:layer-set`, and the rest of each row in DiaCraft's document file.
  - The model writer declares the layers after LibreOffice's five, with `draw:display` from `Visible` and `Print` and
    `draw:protected` from `Lock`.
  - A drawing read from an `.odg` and saved in place declares a layer added in DiaCraft at the end of the document's layer set.
    A `styles.xml` with no `office:master-styles` is refused in words.
  - An added shape is written on the first of its layers when the set declares it, else on `layout` with its list carried. A
    shape of the file keeps its `draw:layer`, unless it was put on a layer the save declares.
  - A layer whose `Visible`, `Print` or `Lock` changed has its attributes written on the first `draw:layer` of that name. Of two
    pages that changed a layer, the later decides.
  - A page with a layer set of its own has a changed flag written in that set.
