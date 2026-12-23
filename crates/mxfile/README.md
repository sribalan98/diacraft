# diacraft-mxfile

`diacraft-mxfile` reads and writes draw.io files. It finds the drawing in a file or an image, reads its pages into DiaCraft's
shapes, and writes files back. Every step has a size and work limit, so a hostile file is refused in words.

The crate is named for the `mxfile` root element of those files. It is a layer-3 file format crate beside `odg`, `vsdx` and
`native`. The engine opens draw.io files through `diacraft_engine::drawiofile`: it reads every page, routes the connectors that
`Report::to_route` lists and turns `Report::warnings` into words for the person. The writer puts together a file from the cells
the engine maps a drawing to ([Writing](#writing)).

## What it reads

`read(&[u8], &Limits) -> Result<Read, DrawioError>` gives a `Read { doc, report }`. The `Document` has a page for each page of
the file. The report holds the form of the file, the warnings by class (a count and up to 200 named cases each), the
connectors to route and the work the read did. The function `file::read_sources` walks a file the same way and hands on each page's place, id,
name, settings, `defs` and cells.

- **By its bytes, never by its name** (`sniff`). A PNG signature is an image that may hold a drawing. Otherwise the bytes are text
  in UTF-8, UTF-16 or US-ASCII, and the root's name decides. A root `mxfile` is a file of pages, and `mxGraphModel` and `diagram` are
  one page. A root `svg` is an image that may hold a drawing, and `mxlibrary` is a library. The sniff reads at most 64 KiB before the root's
  name, so a ZIP archive (VSDX, `.odg`, `.diacraft`) is never read as a drawing.
- **Pages.** An `mxfile` is walked one `diagram` at a time, so only one page's tree is held. A page is named by its `name`, or
  `Page-N`; the name is cut to 255 characters and made unique (`A`, `A (2)`). A file with no page is one empty page.
- **Compressed pages** (`decode`). A page's text is Base64 of raw DEFLATE of the URI-encoded XML. The reader undoes each step with
  browser-forgiving Base64, a bounded inflate and `decodeURIComponent`. Plain XML and a zlib stream are read too. A page that fails
  a step is empty, with a `drawio_page_undecodable` warning that names the page and the step; the other pages are read.
- **A drawing inside an image** (`embed`). An SVG holds one in its root's `content` attribute, as it is, URI-encoded or as Base64.
  A PNG holds one in a `tEXt` or `zTXt` chunk named `mxfile` or `mxGraphModel` before the first `IDAT`. Only the SVG's root tag and
  the PNG's chunks before `IDAT` are read. An image with no drawing is `NotMine`, and a passed budget is a refusal.
- **The file's properties** (`file`). The `mxfile`'s `vars` JSON is read by the crate's own one-pass reader, 64 levels deep at
  most. At most 320,000 names are kept as they are read; the rest are checked and skipped, never held.
- **Page settings**: `pageWidth` and `pageHeight` (850 by 1,100 by default, held to 1 to 1,000,000 px), `pageScale`,
  `background`, `math`, `shadow` and the `src` of `backgroundImage`. The editor's own settings are skipped.
- **Cells** (`cells`, `geom`). The flat list of the `root` becomes a tree, in one linear walk with an explicit stack.
  - A wrapper element is the cell's user object: `label`, `tooltip`, `link`, `tags`, `placeholders` and other properties in order.
  - The first cell with an id owns it. A later cell with the same id is kept under an id of the reader's own (`<id>~2`).
  - A cell whose parent is missing, itself, a cycle, or more than 200 levels deep moves to the end of the first layer, counted.
  - Each cell takes a role: root, layer, shape, connector, connector label, port, or a cell that is only a group of its children.
  - A cell's box on the page sums its own and its ancestors' offsets, held within 10,000,000 px. Every number is finite or 0.

Unknown attributes and elements are skipped and counted once a page.

## Labels

`read_html` reads a label whose cell has `html=1`, and `read_plain` any other, into paragraphs of runs. A run's format says only
what the markup says: bold, italic, underline, strike, sub or super, a family, a size and a colour. The first `http:`, `https:`,
`mailto:` or page link is kept.

DiaCraft never renders HTML. The tokenizer is the crate's own, adapted from WordCraft's (`docs/provenance.md`).

- `b`, `i`, `u`, `s`, `sub`, `sup`, `font`, `span` and `a` give a format. Block elements end a paragraph, and `br` is a line break.
- A list item starts with "• " or "1. ", and a table row is a paragraph with a tab between cells.
- `style` attributes give the font, size, colour, weight, slant, decoration and alignment.
- `script`, `style` and `template` are dropped with their content. `img`, `svg`, `math`, `iframe` and the like are dropped and
  counted (`drawio_label_content_dropped`). Any other element is its text.
- In a plain label a line feed is a line break. In an HTML label it is one too, unless the style has `nl2Br=0`. With `math`
  on, text between `$$` marks is shown as written and counted.

## Style strings

A cell's look is one `style` attribute. `StyleCache::resolve` gives a typed `Style`, and each distinct text is parsed once.

- The string splits at every `;`. A piece with `=` is a key and value; a piece without one names a style of the stylesheet. Case
  counts.
- A shape and a connector start from the stylesheet's defaults unless the string starts with `;`. Pieces apply left to right, and
  `none` removes a key. The named styles are in `named.rs`.
- A value is typed by its key: a finite number, a flag, a colour (hex, `rgb()`, `hsl()`, CSS names, `light-dark()`) or a word. A
  value that does not fit is dropped, and one `drawio_style_bad_value` names the key. Nothing fails a cell.
- The built-in family is `Arial,Helvetica`.
- `default`, `inherit`, `parentFillColor` and `parentStrokeColor` resolve one level against the parent, never in a loop.
- Unread keys change nothing; the twenty most frequent are named in `drawio_style_keys_ignored`. The effect keys `glass`,
  `sketch`, `comic` and `rough` are counted in `drawio_effect_dropped`, and the shape is drawn plain.

Each byte and piece is charged to the read's work before it is used.

## The model

Each page's cells become shapes in two passes that visit each cell once. The first, parents first, gives each cell its id, style,
box and the drawing's extent. The second, children first, makes each vertex a `Shape` holding its members. Every shape links to
the root style, as other readers' shapes do.

- **Units.** One px is 0.01 inch. The model's y grows up, from the origin of the page's grid. A `rotation` is an `Angle` of the
  other sign.
- **Pages.** Names are made unique without regard to case. The page is the grid of draw.io page tiles that covers every shape,
  waypoint and expanded container, so a shape at a negative coordinate is on the page. A `pageScale` other than 1 gives
  `DrawingScale`.
- **Layers.** Two or more layers give a `Layer` row each, named, made unique, and kept off the five names an OpenDocument drawing
  reserves. `visible="0"` and `locked=1` set `Visible`, `Print` and `Lock`.
- **Shapes.** Each vertex is a `Shape`, or a `Group` when it has members. IDs run from 1 in drawing order; connectors and labels
  take theirs too, so shape ids stay put. A hidden cell stays hidden.
- **Outlines.** The common draw.io shapes become `Geometry` sections of `Width` and `Height` formulas: box, ellipse, rhombus,
  triangle, hexagon, parallelogram, trapezoid, step, process, note, card, cylinders, document, swimlane and others. `size`,
  `direction` and `rounded` apply. A `table` with a `startSize` has its title in that header. A `tableRow` draws the sides its
  style gives. A name of draw.io's libraries that `library_keys.tsv` lists is marked for the DiaCraft master it names, or drawn as
  an ellipse, and is not counted. Any other shape is a box stand-in, counted in `drawio_shape_approximated` and named in a `User`
  row `drawio_shape`.
- **Fill, line and shadow.** Fill pattern, colour and transparency, a linear gradient, dash pattern, line colour and weight, and a
  shadow. A colour's own opacity counts in the transparency.
- **Groups.** A group is drawn behind its members (`DisplayMode` 1), as draw.io draws a cell behind what it holds. The picture of a
  label is a member too, so the words are under it where the two overlap. A member is measured in its group's frame, and a turned
  group's members are placed where the file saved them. A collapsed container opens expanded, counted in
  `drawio_container_expanded`.
- **Protection.** `movable`, `resizable`, `rotatable`, `deletable`, `editable` and `locked` set the matching `Lock` cells.
- **Pictures** (`src/model/figures/images.rs`). A data picture (PNG, JPEG, GIF, BMP, WebP or SVG) is decoded once per address, checked by its
  first bytes and kept as it is. A picture named by an address is never fetched: it is a placeholder that keeps the address as a
  link. A background image and a page colour become background pages.
- **Inline stencils** (`src/model/figures/stencil.rs`). `shape=stencil(…)` is decoded like a compressed page, within 4 MiB of XML and 100,000
  elements. Its figures become `Geometry` sections; a `quad` is one `RelQuadBezTo` row and a `curve` one `RelCubBezTo` row. Colours, text and images inside are dropped and
  counted. A stencil past its budget is the box stand-in.
- **Memory.** Each shape is charged to the model's memory budget (`Limits::max_model_bytes`, 1 GiB) after it is made and before
  the next. A page of a million cells is refused (`out_of_memory`) after a few, never built whole.

## Connectors

The connectors of a page are made before its shapes (`model/connectors/edges`). Each is a one-dimensional shape with the frame
cells, glue formulas and `User.DiaCraftRoute` row of `connector.add`, so the engine edits it as its own. A connector has no fill.
A `shape` other than draw.io's own `connector` is drawn as a plain connector and counted; its name, fill colour and widths are
kept in `User` rows, so that a save writes them again.

- **Ends.** A floating end of a straight or a curved connector lies where the line from its shape's centre toward the next route
  point crosses the outline. That of a right-angle connector lies where draw.io's bends put it, level or upright with the bend
  next to it. Both are glued to the whole shape. The keys `routingCenterX` and `routingCenterY` of a shape move the centre that
  a right-angle end is level with. A fixed end (`exitX`, `exitY`) lies at its box point, glued by point glue to the connection
  row there or to a row the reader adds. A `portConstraint` side counts only for a right-angle connector with no
  waypoint and for an entity-relation connector, and is the side draw.io takes. An end with no shape is free and counted
  (`drawio_end_unresolved`).
- **Connection rows.** A shape has the four standard rows, one row per point of `points=[[x,y,...]]`, or none.
- **The route.** draw.io's routers are not documented, so the route is close, not exact. With no `edgeStyle`, it is straight
  through the waypoints. A right-angle style turns at each waypoint. An elbow one takes draw.io's bends instead, which its first
  waypoint alone places. An entity-relation one leaves its waypoints out, as draw.io never reads them. With no waypoints, the route is provisional and listed in `Report::to_route` for the engine to route.
  `curved=1` is a quadratic spline, and a loop sits 20 px out of the right side. A loop with `orthogonalLoop=1`, one fixed exit
  point and no waypoints has no length, as draw.io shows no line for it.
- **Line ends.** `startArrow` and `endArrow` map to the model's numbered line ends by size class. A near match is counted in
  `drawio_arrow_approximated`, and `jumpStyle` is dropped and counted.
- **Labels.** The connector's own label, or its first label cell that shows and holds only text, is its text, placed along the
  route. Each other label cell is a text shape tied to the route by a `POINTALONGPATH` formula, at most 2,000 a page. A child cell
  that is a shape (a figure on the connector) is that shape tied the same way, with the `User` row `drawio_edge_figure`. A turned label cell keeps its heading, and the
  engine lays one within 3 degrees of the line along it. `User.DiaCraftLabel*` rows keep each text's place for the engine's
  routing.
- **In a group**, a connector is a member of its parent's group, and a port is a member of its shape.

## Text and data

A label becomes the shape's text (`model/contents/text`), with a line feed between paragraphs and U+2028 inside them.

- **Formats.** `Character` row 0 holds the look the cell's style gives; each other run format is a row of its own, holding every
  cell. A `Paragraph` row holds alignment and `textDirection=rtl`. At most 65,536 rows of a kind; runs past them take the row
  before, counted in `drawio_label_format_dropped`.
- **The text block.** Margins, vertical alignment, label background, `noLabel`, and the block's width and place: the box when the
  label wraps, else the text's width. `labelPosition`, `verticalLabelPosition` and `horizontal=0` move or turn the block. A
  swimlane and a table have theirs in the header. A `labelBorderColor` is not drawn: it is counted, and kept in a `User` row.
- **Placeholders** (`placeholders`, `lookup`). With `placeholders="1"`, `%name%` is looked up in the cell's properties, its
  ancestors', the file's `vars`, and the names draw.io defines. A cell property becomes a field; a `vars` value is copied.
  `%page%`, `%pagenumber%`, `%pagecount%` and `%filename%` become field formulas. `%date%`, `%time%` and `%timestamp%` stay as
  written, because a read has no clock, and are counted in `drawio_placeholder_frozen`. A label is held to 1 MiB.
- **Data** (`data`). Each wrapper property is a `Property` row with its name made a safe, unique row name. The `tags` go to
  `drawio_tags`. A `link` becomes a `Hyperlink` row for `http`, `https`, `mailto` and page links; other links are dropped and
  counted. The `tooltip` becomes the shape's `Comment`. The page's data become page `Property` rows, and `vars` become the document's custom
  properties.
- **Late links** (`fixups`). A link to a later page, and `%pagecount%`, get a stand-in that is set right once the file is read.

## Writing

The writer is pure: the same values give the same bytes, with no file system, clock or randomness. It never writes a file its own
reader refuses.

- **A whole file** (`write_file`): one `mxfile` with a `diagram` for each page, plain or compressed, holding the page's settings,
  root cell, layers and cells. A cell or layer with a link, tooltip, placeholders, tags or properties is wrapped in a
  `UserObject`. Numbers are rounded to a hundredth of a px.
- **A drawing in an image** (`write_file::write_image_file`): an SVG's root gets `content`, and a PNG gets a `tEXt` chunk after
  `IHDR`. The whole image is read back before it is returned.
- **The selection writer** (`write`) shares the cell, escaping, number and style code with the file writer.
- **Inline stencils** (`write_stencil`) and **HTML labels** (`write_html`).

| What | Cap | Refusal |
|---|---|---|
| Pages | 1,000 | `TooManyPages` |
| Cells of a page, the root and the layers counted | 1,000,000 | `TooManyCells`, before anything is written |
| One attribute value, as written | 32 MiB | `AttributeTooLarge` |
| One page's XML, plain or compressed | 64 MiB | `PageTooLarge` |
| All pages' XML, and the file | 256 MiB | `FileTooLarge` |
| Elements of a page's model, XML items of a page | 2,000,000, 6,000,000 | `TooManyElements` |

A page or stencil that DEFLATE would shrink past the reader's 200-to-1 ratio is written as stored blocks.

## What it refuses

A refusal is a `DrawioError` with a kind, a class word and words that name no content beyond a page's name:

| Class | When |
|---|---|
| `drawio_not_a_drawing` (`NotMine`) | any other root, a ZIP, or an SVG or PNG with no drawing: the engine tries the next reader |
| `drawio_library_not_drawing` | the root is `mxlibrary` |
| `drawio_encoding_unsupported` | a declared encoding other than UTF-8, UTF-16 and US-ASCII |
| `drawio_entity_refused` | a document type or an entity declaration, in the file or in a decoded page |
| `drawio_too_large`, `drawio_ratio_exceeded`, `drawio_too_deep`, `drawio_too_complex` | a cap below |
| `out_of_memory` | the model would pass its memory budget, or memory ran out while a page was decoded |
| `xml_malformed` | XML that does not parse |

## The caps

Every cap is in `limits.rs` and is a field of `Limits` too.

| What | Cap | Past it |
|---|---|---|
| The file | 256 MiB | `drawio_too_large`, before a byte is looked at |
| One page's XML, plain or inflated and decoded | 64 MiB | `drawio_too_large` |
| The XML of all the pages, decoded | 256 MiB | `drawio_too_large` |
| An inflated page against its compressed size, past 1 MiB | 200 to 1 | `drawio_ratio_exceeded` |
| XML depth | 64 | `drawio_too_deep` |
| Items of one page's XML tree | 6,000,000 | `drawio_too_complex` |
| Elements of one page's model | 2,000,000 | `drawio_too_complex`, before any cell is read |
| Cells of one page | 1,000,000 | `drawio_too_complex`, before any cell is read |
| Levels of cells below a layer | 200 | the cell moves to the first layer, `drawio_too_deep_tree` |
| One attribute value | 32 MiB | `drawio_too_large` |
| Pages | 1,000 | `drawio_too_complex` |
| Layers of a page | 320,000 | `drawio_too_complex` |
| The model a read builds | 1 GiB | `out_of_memory`, at the shape that passes it |
| Waypoints of a connector | 10,000 | the rest dropped, `drawio_too_many_points` |
| Connection points of a shape | 320,000 less 1,024 | the list is cut; a fixed end with no room glues to the whole shape |
| Labels of a page tied to their connector | 2,000 | placed as plain values, `drawio_label_not_tied` |
| A coordinate, a size | 10,000,000 px | held there, `drawio_bad_number` |
| A number's text | 64 bytes | no number, `drawio_bad_number` |
| `vars` kept, levels of JSON | 320,000, 64 | the rest checked and counted; deeper is not read |
| A label, or the text it comes to with placeholders | 1 MiB | cut at a character, `drawio_label_too_long` |
| Placeholders asked in a label | 1,000 | the rest left as written, `drawio_placeholder_frozen` |
| Properties of a wrapper | 320,000 | the rest dropped, `drawio_too_many_properties` |
| `Character` or `Paragraph` rows a text names | 65,536 | later runs take the row before |
| The read's work | 1,000,000,000 steps | `drawio_too_complex` |

Every loop charges the units it walks to the read's work before it runs (`Reading::charge`). `Report::work` says what a read cost,
and `read_counted` gives it on a refusal too.

## What it never does

It never renders HTML or hands a label to a browser engine. It never fetches anything a file names and never runs anything in it.
The XML parser refuses a DTD and expands no entity. No input makes it recurse, panic or allocate in proportion to a size the file
claims: each page's tree is dropped before the next is read, and counts are checked before any cell is read. It uses no clock, file
system or network, and it builds for `wasm32`.

## Tests

The integration tests are in `integration-tests/crates/mxfile/it`, in the folders `html`, `model`, `read`, `style` and `write`.
They hold the specification's vectors, one test per vector or rule, and properties, such as outlines inside their boxes. Hostile
inputs are counted in the units each loop walks. Some run in a child process under `ulimit -v` to show a refusal in words at
1 GiB. The writer's output is read back by the reader. Unit tests are in `unit-tests/crates/mxfile/src`.

Ignored twins time the same inputs beside a yardstick (`cargo test -p diacraft-mxfile -- --ignored`). Inputs are built in code by
`diacraft_testkit::mxfile`; no file made by another program is committed. `fuzz/` holds the targets `mxfile_decode`,
`mxfile_read`, `mxfile_embed`, `mxfile_style`, `mxfile_label` and `mxfile_page`.
