# ShapeSheet commands

<!-- generated: commands sheet -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `sheet.add_row` | Insert a ShapeSheet row | Developer > Shape Design |  | id: whole number, the shape whose sheet gets the row (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Adds one row to a section the sheet has, as one undo step. The sections that take rows are Geometry, Connection Points, Controls, Scratch, Shape Data, User-defined Cells, Hyperlinks, Actions, Action Tag and the stops of the two gradients. The text makes the rows of Character, Paragraph, Tabs and Text Fields, layer.add those of Layers, and the comments those of Reviewer and Annotation. Answers {sheet, section, label, row, type, cells, renumbered, note}. Its section is the spelling a reference uses, row the row's number (a Geometry row's IX, any other indexed row's IX plus one) or its name, and label how a reference spells it (Prop.Row_2, 3). Its cells are the cells the added row holds as sheet.read gives them. Every cell the catalogue lists for the section is at its default, a Geometry row's X and Y are those of the row before it, and its other cells that its type uses are at 0. Its renumbered {rows, sections, formulas, connects, work} is what an insert in the middle numbered again. An indexed row keeps its number as its key. A number nobody holds is taken and nothing moves, and a number a row holds is taken by that row and the run of rows after it, which move one up. Every formula of the page that names one of them is written again with its changed number, as are the Connect rows of a connection point that moved. The evaluator's own reading of a reference finds them, the bytes of the number are all that change, and a text that holds the name of the section in a string is not a reference. A master's own rows and a style's own rows are numbered by the instances and the shapes that read them, so an insert in the middle of those is refused and the row goes at the end. An instance (or a shape that reads a style) that inherits the section takes its own copy of the rows first, and the insert then goes in, in the same undo step. A later edit of the master's rows does not reach it. A Geometry section that holds an Ellipse or an Infinite Line row holds that row alone, and such a row is added only to an empty section. An unnamed row of a named section is Row_1, Row_2 and on, the first not taken in any letter case. A refusal is in words and changes nothing; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text, the section as sheet.read names it (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags, FillGradientStops, LineGradientStops). It may also be named by its label (Shape Data, Connection Points), in any letter case; after: whole number or text, optional. The row the added one goes after (a row's name in any letter case, or its number as a reference spells it, the end when it is left out); before: whole number or text, optional. The row the added one goes before (not with after); name: text, optional. The name of a row of a named section (letters, digits and underscores, not starting with a digit, at most 256 characters, not a row of the section in any letter case); type: text, optional. A Geometry row's type (MoveTo, RelMoveTo, LineTo, RelLineTo, ArcTo, EllipticalArcTo, RelEllipticalArcTo, PolylineTo, NURBSTo, SplineStart, SplineKnot, RelCubBezTo, RelQuadBezTo, Ellipse, InfiniteLine, LineTo when it is left out) | edit |
| `sheet.add_section` | Insert a ShapeSheet section | Developer > Shape Design |  | id: whole number, the shape whose sheet gets the section (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Adds a section as one undo step, one of those sheet.sections lists in can_add. Geometry (also as Ellipse or InfiniteLine), Connection Points and Controls go on a shape only, Scratch, Shape Data, User-defined Cells, Hyperlinks, Actions and Action Tag on any sheet, and Text Transform and Layer Membership on a shape. A section other than Geometry is there once. An added section holds one row: a Geometry section a MoveTo and a LineTo, and an Ellipse or an Infinite Line section one row. Text Transform holds the seven formulas a shape reads when it has none, and Layer Membership an empty LayerMember. Answers {sheet, section, label, ix, rows, cells, renumbered}: section the spelling a reference uses (Geometry2) and rows the keys of the rows it holds. A refusal is in words and changes nothing; page: whole number, the page, whose sheet is changed when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text. The section as sheet.sections names it in can_add (Geometry, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags, Text Transform, Layer Membership) or by its label, in any letter case; variant: text, optional, only for Geometry: Ellipse or InfiniteLine | edit |
| `sheet.cell` | Read a ShapeSheet cell | Developer > Shape Design |  | id: whole number, the shape whose sheet holds the cell (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Answers the cell whole, as sheet.read gives a cell but with no text cut: {sheet, ref, name, formula, value, unit, shown, error, origin, from, guarded, parsed, worked_out, truncated, kind, class, listed, default, chain}. Its kind is what the cell holds (scalar, length, angle, days, color, text, font or point) and class which sheets it is looked for on (shape-only, style-any, fill-family, line-family, text-family, page-sheet, style-flag, style-local, local-only or unlisted). Its listed says whether the catalogue lists it, default {value, shown, formula} what it reads when found nowhere, and chain the sheets it is looked for on, nearest first, each {source, id, name, holds}. A cell that is not in the sheet reads its default; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is read when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is read; document: true, the document's sheet is read; cell: text, the reference a formula names the cell by with no sheet before it. Examples are Width, Geometry1.X2, Scratch.A1, Prop.Cost, Prop.Cost.Label and User.Total.Prompt (a cell directly under the sheet that the catalogue lists is read in any letter case, so WIDTH is Width. A name that is no reference, a leading = and a sheet such as Sheet.4! are refused in words) | query |
| `sheet.delete_row` | Delete a ShapeSheet row | Developer > Shape Design |  | id: whole number, the shape whose sheet loses the row (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Deletes one row of a section the sheet has, as one undo step. A row the sheet holds and no master or style gives is taken out. Where the section is the sheet's own the rows after it move one down, and every formula of the page that names one of them is written again with its changed number. A formula that named the row itself reads #REF! (REF()), as the Connect rows of a connection point are (the one glued to a point that went is dropped). A row a master or a style gives is dropped by a deleted row (Del) of the sheet's, with its key and no cell, and the numbers of the other rows stay. A master's own rows keep their numbers too. The first row of a Geometry section cannot go while the rows after it do not begin a path. Answers {sheet, section, label, row, how, renumbered}: how is removed or marked, and renumbered as sheet.add_row gives it. A refusal is in words and changes nothing; page: whole number, the page, whose sheet is changed when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text, the section as sheet.read names it (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags) or by its label (Shape Data) in any letter case; row: whole number or text. The row (a row's name in any letter case, or its number as a reference spells it) | edit |
| `sheet.delete_section` | Delete a ShapeSheet section | Developer > Shape Design |  | id: whole number, the shape whose sheet loses the section (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Deletes a section as one undo step, the ones sheet.sections lists in can_delete (Shape Transform never). A section the sheet holds and no master or style gives is taken out with its rows, and a formula of the page that names its rows reads #REF! (REF()), and a Geometry section that goes numbers the later ones again and the formulas that name them follow. A section a master or a style gives is dropped by a deleted section (Del) of the sheet's. Text Transform and Layer Membership are deleted by taking their cells out, and a shape then reads the defaults of the block again. Answers {sheet, section, label, ix, how, removed_cells, renumbered}. A refusal is in words and changes nothing; page: whole number, the page, whose sheet is changed when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text, the section as sheet.read names it (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags, Text Transform, Layer Membership) or by its label, in any letter case | edit |
| `sheet.evaluate` | Try a ShapeSheet formula | Developer > Shape Design |  | id: whole number, the shape whose sheet the formula is worked out on (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Answers {sheet, value, unit, shown, error, parse_error, budget_exhausted, worked_out, steps} and writes nothing. Its value is the number, text or true or false the formula works out to (in unit), shown its text as the Values view shows it, and error the error it works out to (#DIV/0!). Its parse_error is {kind, offset, words} when the text does not parse (offset is the byte in the text as given). It has budget_exhausted when the work passed 200000 steps of the evaluator. Its worked_out is false for a function the evaluator does not have; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is read when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is read; document: true, the document's sheet is read; formula: text, the formula to try, at most 65536 bytes. It is cut of white space at its ends and of one leading = as a write cuts it; cell: text, optional. The reference of the cell the formula is for, so that a bare number takes the unit the cell holds. A text that names the cell is a loop, as its write would make it | query |
| `sheet.read` | Read ShapeSheet | Developer > Shape Design |  | id: whole number, the shape whose sheet is read (with page: on that page, else on the first page that holds it, a group's member too, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Answers {sheet, name, sections, lines_total, from, lines, more}. Its sheet names the sheet back as {kind, page, master, style, id} with the keys that apply, and name is its title (Process.4, Page-1). Its sections lists what the sheet shows in the window's order, each {section, label, ix, kind, first_line, lines, rows, columns, can_add_rows, can_delete}. In each, section is the spelling a reference uses (Geometry2, Prop, User) for a section of rows and the label for a group of cells (Shape Transform). Its kind is cells or rows, and columns are the cell names of a section of rows. A line is a header, a cell, the column titles, a row or a note, each {line, section, kind, row, cells}. A row is {key, label, type, origin} and a cell {ref, name, col, formula, value, unit, shown, error, origin, from, guarded, parsed, worked_out, truncated}. Its ref is the reference a formula names the cell by (send it back as cell), formula is the text the file holds or the value as a literal, and value is the cached value in its unit. Its shown is the text of the Values view (four decimals), origin local, inherited or default and from the master or style an inherited cell comes from. A text longer than 4096 characters is cut with truncated true (sheet.cell gives it whole). Nothing is worked out and nothing is written; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is read when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is read; document: true, the document's sheet is read; sections: array of text, optional. Only the sections with these names (the section or the label of an answer, in any letter case, spaces ignored, at most 256), the lines then count over these only; from: whole number, optional (default 0). The first line to give, counted over the sections read; count: whole number, optional (default 200), from 1 to 2000. It is the most lines to give: the answer is cut at 8 MiB of text, and more says there are lines after it; all: true or false, optional (default false). With true it also lists the groups of cells the rules of the window leave out for this kind of sheet (1-D Endpoints on a box, Group Properties on a plain shape) | query |
| `sheet.sections` | ShapeSheet sections | Developer > Shape Design |  | id: whole number, the shape whose sections are listed (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Answers {sheet, name, present, can_add, can_delete}: what Insert Section and Delete Section offer. Its present is every section the sheet shows, each {section, label, ix, kind}. Its can_add is the sections that can be inserted on this kind of sheet and that the sheet has not, each {section, label, variant}. A Geometry section can be added again, as Ellipse or InfiniteLine too, named in variant. Its can_delete is the sections that can be deleted, each {section, label, ix}. Shape Transform is never among them; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is read when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is read; document: true, the document's sheet is read | query |
| `sheet.set_cell` | Set a ShapeSheet cell | Developer > Shape Design |  | id: whole number, the shape whose sheet holds the cell (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Writes the cell's formula as the window's formula bar does, and works out again what reads the cell and the connectors it moved, in one undo step (none when the cell already holds the text). Answers {sheet, cell, changed, formula, value, unit, shown, error, origin, worked_out, recalculated}: the cell as sheet.cell gives it after the write. Its recalculated is {cells, listed, more}, the cells that changed besides this one (listed holds at most 256 of them, each {sheet, cell}, and more says there are others). The text is cut of white space at its ends and of one leading =, at most 65536 bytes. An empty text clears the cell's own formula (the cell inherits again, or reads No Formula where nothing is inherited). A text that does not parse is refused with the kind of fault, its byte and words. A number alone (3, 3 in, -0.25 mm, 25%) is a value with no formula, and a bare number is read in the unit the cell shows (3 in a cell showing 50 mm is 3 mm). In a cell that expects text, what is typed without a leading = is a string. A cell must be there: one the sheet holds or inherits, or the catalogue lists for this kind of sheet (a cell of a row that is not there is refused: add the row first). Quotes a shape's name does not need are dropped from a formula as it is entered: 'Step.3'!Width is kept as Step.3!Width where that reads the same shape, and a file's formulas are never rewritten. A guarded cell (GUARD) is refused unless force is true. A shape on a locked layer is refused; page: whole number, the page, whose sheet is written when it is alone; master: whole number, the master, whose page sheet is written when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is written; document: true, the document's sheet is written; cell: text, the reference a formula names the cell by with no sheet before it. Examples are Width, Geometry1.X2, Scratch.A1, Prop.Cost.Value and User.Total.Prompt (a row's name matches in any letter case, and so does a cell directly under the sheet that the catalogue lists: WIDTH is Width); formula: text. The formula typed, or an empty text to clear the cell's own formula; force: true or false, optional (default false). True replaces a formula that GUARD protects | edit |
| `sheet.set_cells` | Set ShapeSheet cells | Developer > Shape Design |  | id: whole number, optional, the shape whose sheet the writes that name no sheet of their own use (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with page), page, master (with id), style or document. Writes up to 4096 cells in one undo step, all or nothing, and works out again each page it touched once, at the end. A write that is refused refuses the call and says which write it was (write 2: ...). At most 4194304 bytes of formula text and 262144 parts of formulas in all. Answers {written, unchanged, results, recalculated}. Its written is the writes that changed a cell, unchanged those that left it as it was, and results the first 256 writes' answers, each {sheet, cell, changed, formula, value, unit, shown, error, origin, worked_out}. Its recalculated is {cells, listed, more} as sheet.set_cell gives it. Each text is read as sheet.set_cell reads it; page: whole number, optional. The page whose sheet the writes that name none use when it is alone; master: whole number, optional, the master whose page sheet is used when it is alone. With id it is the master's shape; style: whole number, optional, the style whose sheet is used; document: true, optional. The document's sheet is used; writes: array of objects {cell, formula, force}, from 1 to 4096, each a write as sheet.set_cell takes it. Its cell is the reference and formula the text, and force is optional. A write that gives any of id, page, master, style or document names its own sheet whole and does not take the call's | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `sheet.read` | `{sheet, name, sections, lines_total, from, lines, more}`: the sections the sheet shows, in the window's order, and `count` of its lines from line `from`. The `count` is 1 to 2000 (default 200), `sections` holds at most 256 names, and `all` takes the groups the rules leave out. Nothing is written, worked out or journaled. [What a read gives](#what-a-read-gives) says each part |
| `sheet.cell` | One cell whole: a read's cell with no text cut, and `{sheet, kind, class, listed, default, chain}`. [What a read gives](#what-a-read-gives) says each part |
| `sheet.sections` | `{sheet, name, present, can_add, can_delete}`: what Insert Section and Delete Section offer. Its `present` is each section the sheet shows, `{section, label, ix, kind}`. Its `can_add` is each section this kind of sheet can take and the sheet has not, `{section, label, variant}`. A Geometry section can be added again, as `Ellipse` and `InfiniteLine` too. Its `can_delete` is each section that can go, `{section, label, ix}`. Shape Transform never can |
| `sheet.evaluate` | `{sheet, value, unit, shown, error, parse_error, budget_exhausted, worked_out, steps}`: a text worked out on the sheet **as the formula of the cell would be**, with nothing written. The revision, the history and the journal are as they were. [Evaluating a text](#evaluating-a-text) has the rules |
| `sheet.set_cell` | `{sheet, cell, changed, formula, value, unit, shown, error, origin, worked_out, recalculated}`: writes the cell as the formula bar does. It is **one undo step** (`Set Formula or Name`, or `Clear formula` for an empty text), **and none when the cell already holds the text** (`changed: false`). The cell is as `sheet.cell` gives it after the write. `recalculated` is `{cells, listed, more}`: the cells that changed besides this one, `listed` at most 256 `{sheet, cell}`. [Writing a cell](#writing-a-cell) has the rest |
| `sheet.set_cells` | `{written, unchanged, results, recalculated}`: **at most 4,096 writes** `{cell, formula, force?}` in **one undo step** (`Set Formula or Name`, or `Clear formula` when every text is empty), **all or nothing**, with one recalculation of each page touched, at the end. A write takes the call's sheet, or names its own. The answer counts the writes that changed a cell and those that left it as it was. Its `results` are the first 256 writes' answers. See [Writing a cell](#writing-a-cell) |
| `sheet.add_row` | `{sheet, section, label, row, type, cells, renumbered, note}`: adds one row to a section the sheet has, **one undo step** (`Insert row`). The answer gives the row's number or name, how a reference spells it (`3`, `Prop.Row_2`), and its cells as `sheet.read` gives them. Its `note` says a gradient's row past the tenth stop is ignored, and `renumbered` what an insert in the middle numbered again ([Rows and sections](#rows-and-sections)) |
| `sheet.delete_row` | `{sheet, section, label, row, how, renumbered}`: deletes one row, **one undo step** (`Delete row`). Its `how` is `removed` for a row the sheet holds and no master or style gives. That row is taken out, and the numbers after it close up where the section is the sheet's own. It is `marked` for a row a master or a style gives, dropped by a local `Del` row |
| `sheet.add_section` | `{sheet, section, label, ix, rows, cells, renumbered}`: adds a section, **one undo step** (`Insert section`). The section is one that `sheet.sections` lists in `can_add`. A Geometry section takes the next number and holds a `MoveTo` and a `LineTo`, or with `variant` `Ellipse` or `InfiniteLine` that one row. The answer gives the keys of the section's rows, and the cells of Text Transform or Layer Membership |
| `sheet.delete_section` | `{sheet, section, label, ix, how, removed_cells, renumbered}`: deletes a section, **one undo step** (`Delete section`), one `sheet.sections` lists in `can_delete`. Shape Transform never goes |

## The sheet and the cell

Developer, Shape Design, **Show ShapeSheet** opens the ShapeSheet window. A program reads and writes a sheet with the commands of
this page. The window reads the same sheet through the same engine module, on the session's document, and writes only through these
commands.

### The sheet

The sheet is named by the parameters every `sheet.*` command takes:

* `id`, with `page`: that page, else the first page that holds it, a group's member too;
* `page` alone: the page's sheet;
* `master` and `id`: the master's shape. `master` alone: its page sheet;
* `style`, or `document: true`.

Any other mix is refused in the words **give one sheet: id (with page), page, master (with id), style or document**. A sheet that is
not there is refused in words that name it: `the drawing has no page 7`, `page 1 has no shape 99`, `master 2 has no shape 99`. A shape
marked deleted (`Del`) is not there.

### The cell

The cell is named by **the reference a formula uses for it, with no sheet before it**: `Width`, `Geometry1.X2`,
`Geometry1.NoFill`, `Scratch.A1`, `Prop.Cost`, `Prop.Cost.Label`, `User.Total.Prompt`.

* A leading `=`, a sheet in the reference (`Sheet.4!Width`) and a text that is no one reference are refused in words.
* **A row's name matches without regard to letter case**: `Prop.COST` is the row `Cost`, and
  the command spells it so.
* **So does the name of a cell directly under the sheet that the catalogue lists**:
  `WIDTH` and `width` are `Width`.
* `ref` in a read gives each cell's reference back, `null` where none can be spelled.

## What a read gives

A read names the sheet back: `sheet` is `{kind, page, master, style, id}`, the keys that apply. Its `name` is the sheet's title:
`Process.4, Page-1`, `Page-1`, `Document`, `Heading (style)`, `Box (master)`.

* A section is `{section, label, ix, kind, first_line, lines, rows, columns, can_add_rows, can_delete}`, with `unlisted` when rows are
  not listed. Its `kind` is `cells` or `rows`.
* A line is `{line, section, kind, row, cells}`. Its `kind` is `header`, `cell`, `titles`, `row` or `note`, and a row is
  `{key, label, type, origin}`.
* A cell is `{ref, name, col, formula, value, unit, shown, error, origin, from, guarded, parsed, worked_out, truncated}`.

### Which sections show, in which order

One fixed order holds for every sheet:

1. Document Properties, Style Properties, and the page's Page Properties, Page Layout and Ruler & Grid;
2. 1-D Endpoints and Shape Transform;
3. the sections of rows: User-defined Cells, Shape Data, Hyperlinks, Connection Points, Actions, Controls, each Geometry section by
   `IX`, and Scratch;
4. Layers and Print Properties, Protection and the other groups, the 2013 groups, and the two gradients' stops;
5. MasterSelectors and Reviewer.

A section the table does not list follows by name. **Other Cells**, the cells directly under the sheet that no group lists, come last.

Which sections a sheet shows:

* **A shape** shows every group of a shape, with these exceptions:
  * 1-D Endpoints only when its four end cells are there, own or inherited;
  * Alignment and Text Transform only when one of their cells is there, own or inherited;
  * Group Properties only on a group, and Foreign Image Info only on a foreign object;
  * Layer Membership only when it holds the cell.
* Glue Info and Image Properties show on every shape.
* **A page** shows Page Properties, Page Layout and Print Properties, and every group it holds a cell of. Ruler & Grid shows on a
  page's sheet and not a master's.
* **The document** shows Document Properties and what it holds. **A style** shows Style Properties, Group Properties and what it
  holds.
* A section of rows shows when it holds a row not deleted, or a cell of its own.
* `all: true` shows the groups of the sheet's own kind that the rules leave out.
* A head of another kind, such as Page Properties on a shape, shows only when the sheet holds one of its cells. A cell of a group the
  rules hide is shown in no section.
* A section asked for by `sections` that the rules hide is refused with the way to see it (`all: true`).

### Lines

**A line is what the window paints.**

* A section is a **header** line. For Geometry, its five own cells (`NoFill`, `NoLine`, `NoShow`, `NoSnap`, `NoQuickDrag`) follow as
  **cell** lines. Then come a line of column **titles**, a **row** line for each row and, when the rows are not all listed, a
  **note** line.
* A group is a header and one **cell** line for each cell the catalogue lists for it. Shape Transform's Width, Height and Angle come
  first.
* The lines of the sheet are numbered from 0 through its sections in order, and `from` and `count` page through them.
* A section's `label` is what the window titles it: `Geometry 2`, `Line Gradient Stops`, `Fill Gradient Stops`. Its `section` is
  what a reference spells (`Geometry2`, `Prop`, `User`, `Char`), or the label of a group.
* A row's `key` is its name, or its number as a reference spells it. Its `label` is the Row column: `Prop.Cost`, or the number for
  an indexed row.
* **A row's cells are the cells it holds**, own or inherited, in the order of the section's `columns`, with `col` naming the column.
* The columns are the cells the catalogue lists for the section, then any other cell a row holds, at the end.
* A column is named as a formula names the cell: `Verify`, `XDyn`. The reference application's window titles those Ask and X
  Dynamics.

**The outline is built with no cell resolved**: each row of each sheet the section is looked for on, once.

* It lists at most 1,000,000 lines. A section past that lists the rows that fit and a note (`108 more rows are not listed here`).
* A section after the budget is spent lists none and says how many it holds (`unlisted`), counted without a merge.
* **The work is counted, not timed.** The outline of a Geometry of 31,273 rows merges 31,273 rows once and resolves no cell.
* Deciding which groups show costs at most 18 cells looked up, and a window of 50 lines resolves their cells and no others.

### A cell's value and formula

A cell's `value` is the cached `V` in the unit it shows in (`U`).

* With no unit, a length is in inches and an angle in degrees, the implicit unit of its kind. The drawing's own unit is not read.
* The number is cleaned of the noise of a conversion, to twelve digits.
* `shown` is the **Values view**:
  * four decimals, with the trailing zeros kept, and the unit: `44.5000 mm`, `0.0000 deg`, `25.0000%`;
  * a number with no unit that is whole shows whole (`1`, an index or a code). The catalogue does not tell an index from a real
    number that is whole, so a whole real shows `0`, and not `0.0000`;
  * true-false is `TRUE` or `FALSE`, a text is as it is, and a colour is `RGB(0, 0, 0)`;
  * the two sketch percentages show no padding zeros;
  * an error shows its value (`#DIV/0!`);
  * a formula that did not parse shows `not read`. Its text is kept as the file has it, and `parsed` is false;
  * a formula that calls a function the evaluator does not have shows the saved value and a `?`, and `worked_out` is false.
* `formula` is the **Formulas view**: the text the file holds, or `No Formula`. A value with no formula shows its literal with at
  most four decimals and the zeros dropped (`2.5 mm`, `0.6667`), and a text in quotation marks. **An inherited formula names each
  shape by the number it has on the page**, not by its number in the master. On the second plant of a page, the master's group
  `Sheet.5` reads as `Sheet.18`. The text written back therefore means the same shapes.
* A cell found nowhere reads its kind's default, or the formula its catalogue entry gives, worked out on the sheet. The seven cells of
  Text Transform and the two picture sizes have such formulas.

### Where a cell comes from

* `origin` is `local`, `inherited` or `default`.
  * `local`: the sheet holds the formula, or a value with no formula, or `No Formula`.
  * `inherited`: a master or a style gives the formula. `F="Inh"` is inherited, whatever value the sheet caches.
* `from` names the master an inherited cell comes from, `{kind: "master", id, name, shape}`, or the style,
  `{kind: "style", id, name, family}`.
* `guarded` is `GUARD(...)`.
* **`sheet.cell` adds** `{sheet, kind, class, listed, default, chain}`:
  * `kind`, what the cell holds: `scalar`, `length`, `angle`, `days`, `color`, `text`, `font` or `point`;
  * `class`, which sheets it is looked for on: `shape-only`, `style-any`, `fill-family`, `line-family`, `text-family`, `page-sheet`,
    `style-flag`, `style-local`, `local-only` or `unlisted`;
  * `listed`, whether the catalogue lists it, and `default: {value, shown, formula}`, what it reads where it is found nowhere;
  * `chain`, the sheets it is looked for on, nearest first, each `{source, id, name, family, holds}`, with `source` `local`, `master`
    or `style`.

### Evaluating a text

`sheet.evaluate` works a text out on the sheet as the formula of `cell` would be, and writes nothing.

* The text is cut as a write cuts it, of white space at its ends and one leading `=`, and is at most 65536 bytes.
* A bare number takes the unit `cell` holds.
* A parse error is `{kind, offset, words}`, with the byte `offset` in the text as given: `unexpected_end` for `1+`,
  `expected_operand` for `1+*2`.
* An error the formula works out to is `error` (`#DIV/0!`).
* The work is held to 200000 steps of the evaluator (`budget_exhausted`).

### What a read may cost

* A read gives at most 2,000 lines (`count`), and a text of a cell at most 4,096 characters (`truncated`). `sheet.cell` gives the text
  whole, up to the parser's 1 MiB.
* An answer holds at most 8 MiB of text. It stops after the line that passes it, and `more` says there are lines after it.
* A dry run takes at most 200,000 steps, and a read at most 256 section names.
* Every number is checked, and an unknown key is refused.
* A hostile sheet is read within these: 8,192 sections, 320,000 rows in a section, a deleted section or row (shown as nothing), a
  formula of a megabyte.

## Writing a cell

`sheet.set_cell` writes one cell, and `sheet.set_cells` many in one undo step.

* A refusal is in words and changes nothing.
* With `sheet.set_cells`, a write takes the call's sheet, or names its own by any of `id`, `page`, `master`, `style` or `document`. It
  then names all of its sheet and takes none of the call's.
* The answer's `written` counts the writes that changed a cell, and `unchanged` those that left it as it was. Each of the first 256
  `results` is a `sheet.set_cell` answer with no `recalculated`.
* A refused write refuses the whole call and is named in the words: `write 2: the cell Height is guarded by GUARD(): send force: true
  to replace it`.
* The `recalculated` of an answer lists at most 256 cells, and `more` says there are others.

**The text.** It is cut of white space at its ends and of one leading `=`.

* It is at most 65,536 bytes, and the 65,537th is refused. No limit is published, and a file's formula may be up
  to 1 MiB and is kept.
* **An empty text clears the cell's own formula.**
  * A cell the sheet holds of its own that can inherit one, from a master or a style that has the cell, goes back to inheriting.
    It holds `F="Inh"` with **no value of its own**, for the value it had was the result of the formula that went.
  * What the inherited formula works out to on the sheet is written by the recalculation, where it differs from the source's saved
    value.
  * A cell with nothing to inherit reads `No Formula` and keeps its last value.
  * **A cell the sheet does not hold of its own is not changed**: no refusal by an inherited `GUARD`, and no step.
* **Any other text must parse.** A fault is refused with its kind, its byte offset in the text as given, and words: `the formula has
  an error: a value is due at character 5 (expected_operand, byte 4)`. The window marks the fault from them.
* A formula is written as typed. The cell keeps the value it had until the recalculation works it out; a cell with none keeps the one
  it reads, else the default of its kind.
* A formula that fails keeps that last good value and records its `E` (`#DIV/0!`). A cell that reads a failing cell with a value reads
  that value.
* **A function the evaluator does not have is written**, and the answer says `worked_out: false`.
* **The same text over the same cell is no change**: no write, no recalculation, no step.
* **Typed text with no leading `=` in a cell that expects text is a string.** Such a cell's catalogue kind is `text`: labels,
  prompts, formats, menus and tips.
  * `Unit cost` in `Prop.Cost.Label` is written as the formula `"Unit cost"`, with the value `Unit cost`. A quotation mark inside is
    doubled.
  * **A text that is a string literal already is the formula as it stands.** So what a cell shows can be typed back, and a formula
    copied from one cell to another is not quoted twice.
  * With a leading `=` it is a formula. A text cell given an empty text is cleared, and not set to an empty string.

**A number literal alone** (`3`, `3 in`, `-0.25 mm`, `25%`) is written **as a value with no formula**, `V` and `U`,
as a file holds a plain value.

* **A bare number is read in the unit the cell shows.** `3` in a cell showing `50 mm` is 3 mm, stored as its inches with `U` `MM`.
  In a cell showing `2 in` it is 3 in, and in a cell showing a percentage it is 3%.
* A length cell that shows no unit takes the inch, and an angle cell the degree, the default unit of its kind. A cell that shows no
  unit, such as a flag or an index, takes the number as it is.
* **A number typed with its unit keeps it for display**: `U` is the typed unit.
* A unit of another measure than the cell's, such as `3 deg` in a length, makes the text a formula like any other. The recalculation
  fits it as the calculator fits a result.
* The cell the sheet shows is the cell of the master or style where the sheet has none. So a cell written on an instance carries the
  unit its master shows.
* **Known difference:** in units other than inches, the two rules of a bare number differ. The calculator's fitting of a formula keeps
  the stored number and changes only the unit.

**A master's literal reaches its instances.** Replacing a master shape's formula with a numeric literal updates the instances and
group members that inherit that cell, in the same edit.

* DiaCraft replaces the old cached result with the master's value and unit.
* The cell keeps its inherited formula marker, so a later formula edit on the master still reaches it.
* A local override keeps its own value.
* Opening and saving a drawing keeps a stored inherited result, even when it differs from a constant on its master.

### Quotes round a name

**Quotes a shape's name does not need are dropped when a formula is entered**, by `sheet.set_cell` and
`sheet.set_cells`, which the ShapeSheet window and its formula bar send. The answer's `formula` is the text kept. The reference
application shows `='Step.3'!Width`, typed, as `=Step.3!Width`.

* A name in single quotes that begins a sheet qualifier is written `X` when three things hold. The qualifier may be `'X'!` or
  `'X'.7!`, after `Pages[..]!` too, before a call as before a cell.
  * The parser reads `X` bare as that one name: a word, or words with spaces and points (`Step.3`, `Big disc`, `Big disc.8`), with
    no space at either end.
  * The first word is none that means something of its own: `Sheet`, `Pages`, `Masters`, `Styles`, `ThePage`, `TheDoc`, `TRUE`,
    `FALSE`, or the name of a function or of a section.
  * On the sheet whose cell is written, the reference with the quotes reads a shape, and without them reads the same one.
* These keep their quotes: a name with a hyphen, a slash or a bracket, and a name with a space at either end. So do a section or
  function word, a name that reads no shape, and a name whose bare form reads another shape.
* So does every quote of a formula in which a name with spaces would take in the words before it (`Width GT 'Big disc'!Width`).
* Every other byte of the formula stays as typed: text in a string, a quoted cell name or index, spacing.
* **A formula read from a file is never rewritten**, nor is one a command writes of itself, as the Actions, the stencils and the Org
  Chart write them. Only an entry is.
* A work budget of its own bounds the lookups, and past it the quotes stay. An entry is never refused for them.

### The sketch percentages

**`SketchLineChange` and `SketchFillChange` are typed and shown in percent, on half-percent steps.**

* A number typed alone is a percentage, as one typed with `%` is, whether or not the cell holds a unit. `0.3` is 0.3 %, and not the
  share 0.3.
* It goes to the nearest half percent, a tie going up, and is held to 0 to 100. The cell keeps the share, with `U` `PER` and no
  formula.
* So `0.3` keeps 0.005 and shows `0.5%`, `30%` keeps 0.3 and shows `30%`, and `0.004` keeps 0 and shows `0%`, as the reference
  application shows them.
* Both views drop the zeros after the last digit, and `sheet.cell` gives the number in percent with `unit` `PER`.
* This is the rule for what is entered: `sheet.set_cell`, `sheet.set_cells` and the ShapeSheet window. A formula (`=30%*0.41`), a
  value read from a file, and what a command writes of itself are not rounded, and are read in percent the same way.
* `shape.sketch` and `document.sketch` keep their own parameters. `SketchAmount`, `SketchLineWeight` and every other percentage cell
  are unchanged.

### Which cells may be written

**A cell must be there.** The sheet holds it, or it is inherited from a master or a style, or the catalogue lists it
at that place for that kind of sheet.

* A direct cell of the page-sheet class is listed on a page and on a master's page sheet, a style flag on a style, and the others on
  any sheet. A cell the catalogue lists for a section is listed in a section and a row that are there.
* Any other is refused in words, and nothing is made:
  * `the sheet has no cell User.Total.Value: add the row first (sheet.add_row)`;
  * `the sheet has no cell Geometry2.NoFill: add the section first (sheet.add_section)`;
  * `the sheet has no cell PageWidth: a shape sheet does not hold it`;
  * `the sheet has no cell NoSuchCell: no batch of the catalogue lists it, and the sheet does not hold it`.
* A program cannot make a cell no reader of a file would know.
* The cells of the protection, events and review batches are written only where a sheet holds them, until their batches are
  catalogued.
* A row's name matches in any letter case, and the cell written is the row the sheet holds.

**A formula typed in the sheet replaces a guarded one, and a program says so.**

* A guarded cell, with its own `GUARD` or one inherited, is refused without `force: true`, in the words `the cell Width is guarded by
  GUARD(): send force: true to replace it`. It is written with `force: true`, and the window sends it.
* A program may write **any cell of any sheet the drawing holds**: a shape, a group's member, a master's shape, a page, a master's
  page sheet, a style, the document.
* It writes under these rules:
  * the guard, the locked layer, and a cell that must be there;
  * a formula is data, parsed and worked out, never run. An action cell is never evaluated, and a `SETF` in a cell that is worked out
    writes only as [the recalculation rules](#setf-in-a-recalculation) say;
  * **every write is one undo step, journaled with its parameters.**

## SETF in a recalculation

**A `SETF` writes when its cell is worked out.** Documented behaviour wins here. The call is 0, and asks for a write.

* The cell it names is `GETREF(cell)`, or a string that reads as one reference. Any other first argument is `#VALUE!`. A cell found
  nowhere is `#REF!`, and no row is made.
* The formula it gives is a string as it is, or a number as a formula that reads back as that number. A text that does not parse is
  `#VALUE!` and leaves the target as it was, and a blank one writes nothing.
* **The commit that worked the cell out makes the writes**, once its cells are all worked out. That is every editing command's
  recalculation, and `sheet.set_cell`'s.
* They are cell writes whose formula becomes the cell's own, and no guard stops them. They are made in the order the calls were
  reached, **the last call that names a cell winning**. A call whose target holds its text already writes nothing.
* The cells the writes changed, and what reads them, are then worked out again in the same commit. So a call comes to rest once the
  cell it wrote holds its text.
* **The loop budget and the work budget.**
  * At most **64 formulas** are written by one commit, and at most **16 rounds** of working out again are made.
  * At most 4,096 calls are queued by one working-out. A commit whose budget ran out makes none, and every round is charged to the
    commit's own budget.
  * What is past a cap is dropped and counted in the commit's report: `setf_dropped`, with `setf_written`, `setf_same`,
    `setf_refused` and `setf_rounds`. `sheet.set_cell` then adds `setf_dropped` and a note to its answer.
  * So a call that sets itself off ends at the caps and not at the budget: a counter, two cells that write each other, or a chain of
    cells that each write the next.
  * The rounds share the budget's memory as they share its steps: what an earlier round wrote, and the drawing holds, is not there for
    a later one.

**When a call is worked out.** A `SETF` is worked out as any formula is:

* when an edit changes a cell its text reads, such as the width in `Width*2` or the counter a counter adds to;
* in a pass over every cell of the document or a page, such as the pass over a whole page that answers a theme or a style.

It is **not** one of the calls that are worked out after every edit that changes anything. Nothing in the specifications says a call
is worked out on an edit that changes nothing it reads. A `SETF` that sits with a call that is worked out after every edit (`EVALCELL`,
`LISTSHEETREF()!Width`) is worked out when that call is.

**A `GETREF` or `GETVAL` argument is no read.** The reference that is itself the argument of `GETREF` or `GETVAL` names a cell, and is
not a link of the dependency graph. A change to that cell does not work out the formula that holds the call.

* So a person's write to the cell a `SETF` names (`GETREF(Scratch.A1)`) leaves the call alone, and the person's value stands.
* A `SETF` that names its target by a string is no read of it either.
* One that also reads its own target by a reference of its own (`SETF(GETREF(N),IF(N<3,N+1,N))`) is worked out when `N` changes, for
  that reference is a read.
* A cell named by `GETVAL(PinX)` or `GetRef(User.Q)*22` does not work out the cell that holds the call when it changes.
* Only the reference that is the argument is an address: what a sum or a branch under the call reads is read.
* A cell that `GETVAL`, or a `GETREF` in a value's place, names is still **worked out first** when the formula is. So nothing reads a
  stale value inside one recalculation, and two cells that read each other's value by `GETVAL` are a loop for the evaluator.

**A `SETF`'s target is not worked out for the call.** The reference of the `GETREF` that is itself the first argument of a `SETF` is
located and written, and nothing takes its value. It may be on the formula's sheet or another: `Sheet.2!User.T`, `ThePage!User.T`,
`Pages[Page-2]!Sheet.9!User.T`.

* The formula the cell holds, with whatever that reads, is not worked out for the call. It costs the commit no step of its budget and
  counts no cycle of its own in the commit's report.
* It is not worked out by the dry run of a typed formula, and does not make the comparison with a file's saved values leave the call
  out as a reader of the clock.
* So a `SETF` that names a cell through `GETREF` alone reads nothing of it, and two calls that name each other are no circular
  reference.
* A reference to the same cell anywhere else in the formula is a read like any other (`SETF(GETREF(N),N+1)`). So is what a call before
  the target's reference takes to choose its sheet.
* A first argument of any other form, such as a string or an `IF` over two `GETREF`s, is worked out for the value that names the
  cell.

**A cell that reads a `SETF` cell's value does not make the call write.** A call's write is asked for by **the `SETF` cell worked out
as itself**:

* because an input it reads changed, so it is dirty;
* because a pass works every cell out;
* because a dynamic call (`EVALCELL`) works its formula out. The cell that holds the `EVALCELL` asks for the writes of the calls that
  formula reaches.

A formula that reads the cell's value (the call is 0, or the cell's cached value) takes that value and queues nothing. The cell is
worked out in place for its value, and its calls are not asked for.

* So a cell worked out for some other input (`Reader` = `Go + Width`, after `Width` changed) does not make `Go` write over a person's
  value at its target.
* A `SETF` cell that is dirty is worked out once, whichever of it and its readers comes first in the sheet, and its call is queued
  once. The last call that names a cell still wins, and a cell worked out as itself twice in one pass asks once.
* The caps and the dropped count are as above.

**Where nothing is written.**

* Opening a file recalculates nothing.
* An action cell is never worked out by a recalculation. Its `SETF` writes only when the item is chosen,
  or when an `EVALCELL` of the action cell's formula works it out.
* The dry run of a typed formula (`sheet.evaluate`) writes nothing, and says what a commit would make of the cell.
* The comparison with a file's saved values, and the work of the document before an edit, take the old reading: the call is 0
  whatever it names, and nothing is queued. That reading is kept as a setting of the evaluator, and the default performs the writes.

## The recalculation after a write

**A shape on a locked layer is refused by the registry's rule**, in its words, as for every command.

* A `sheet.*` call that names a `master` names a master's shape, which no page's layer locks.
* **Each write of a `sheet.set_cells` call that names a shape of a page is judged**, and one on a locked layer refuses the call whole.
* A page's own sheet, a master, a style and the document are no shapes.

**By kind of sheet.** The cells written and every cell that reads them are worked out, and the connectors they moved are routed again,
**once for each page the call touched, at the end**.

* **A shape of a page** and **a page's own sheet** are worked out on that page, the shape as touched.
* **A master's cell**, of a master's shape or its page sheet, is worked out on every page that holds an instance of the master, each
  as a whole page, as `theme.apply` does.
* **The document's cell and a style's cell** are worked out on every page, each as a whole page.

**The cells of other pages that read a cell worked out.** A cell may name a cell of another page through `Pages[..]`:
`Pages[Page-1]!Sheet.10!Width`, a page by its name or its number, a cell of the page's own sheet too.

* It is worked out in the same commit as the cell it reads, whatever page it is on. So are the cells that read it in turn, on its page
  or on a third.
* So a write on page 1 reaches a chain through every later page, each cell once, and the answer's `recalculated` lists those cells with
  the others.
* A pass over a whole page, for a master or a style, goes after them in one more commit. A call that works every page out whole (the
  document's cell and a style's) leaves that commit out, for its pass over each page works them out where they stand.
* Every step is counted in the budget the pages of the call share.
* **The connectors glued to a shape of such a page that moved are routed again.** Every command that writes a cell compares each page
  its commit worked cells out on with the page as it was. It routes what the shapes whose pose, size or outline cells changed are
  glued to, as after a change made to the shape itself.
* So `sheet.set_cell`, `sheet.set_cells`, `shape.move`, `shape.resize`, a data edit, a format and the page commands all do it, and in
  one place.
* **The commits that a refit of a group and the placing of a glued end make route the pages they reach as well.** Each takes its steps
  from the budget of the commit that made it.
* A routing or a refresh of fields that is a commit in its turn reaches pages again, to at most 8 recalculations one inside another. A
  deeper chain is refused in words, with nothing changed.
* **The fields in the text of those pages are refreshed**. The shapes of a reached page whose cells the
  commit worked out have the text of their fields worked out again.
  * That is for at most 256 shapes in an edit, within the evaluator's budget, and the others are left to `text.update_fields`.
  * The commit that works out what reads each text, and the routing of the pages that commit reaches, take their steps off the same
    budget. A budget that runs out refuses the call in words, as the routing does.

**The sheets no page works out** are worked out **first**, before the pages: the document's sheet, a style's, a master's page sheet,
and the shapes of a master that no page holds an instance of.

* The cells of them that differ from what the call began with are worked out, with the cells that read those. They may be written,
  added, rewritten by a renumber, or taken away with their row or section.
* So a formula typed into the document's sheet reads the value it gives, and the cells that read it follow it. That holds whether the
  call writes cells or adds or deletes a row or a section.
* A `REF()` left by a deleted row has its `#REF!` recorded there, as on a page.
* A sheet that holds no formula has no cell of its own to work out, and is left out, with two exceptions.
  * **A style, a master's page sheet or a master's shape that no page works out can read what changed.** One of them or the
    document's sheet names that kind of sheet (`TheDoc!`, `Styles!`, `Masters[..]!`) or reads at run time, or one takes a changed
    style's cell.
  * **The cells the call wrote on a master are worked out when some sheet names a master.** A number written to a master's shape that
    no page holds an instance of is read by the pages that name the master (`Masters[Meter]!Sheet.5!Width`). No pass over the pages
    that hold an instance reaches it.
* So the cells a call wrote there are worked out as changed, the cells that read them on any page follow in the one commit, and the
  connectors glued to the shapes they moved are routed again.
* A drawing in which no sheet names a master costs the listing, which the next commit finds kept. A write to the document's sheet or
  a style works every page out whole, and is not asked.
* A master's shape that a page holds an instance of is worked out by that page.

**The budget is the call's.** The evaluator's 20 million steps are shared by every sheet and page the call works out, each taking what
is left and taking off what it used.

* The budget is derived as that of a whole document. A drawing of many pages that each passed little less than it, worked out in as
  many budgets, would take hours.
* **The call is refused whole when a page passes what is left.** It says `the page 3 is too large to work out again after this edit, with the
  pages the edit reaches before it (they share 20000000 steps of the evaluator): nothing was changed`.
* The work grows with what the pages hold. A write to the document's sheet costs the sum of its pages, and 64 pages of 2,000 shapes
  cost a fifth of the budget.

**A value a sheet takes from one of those sheets.** A sheet that holds no cell of its own there, or holds it as `Inh`, reads what its
style chain gives it.

* So a cell of a style that the commit writes or works out counts as that cell of each sheet that takes it.
* The cells that read it there, by its plain name or by the sheet's from another, are worked out. So is a cell the sheet holds as `Inh`
  with a formula.
* The shapes of the pages that the call works out whole are left to that.

**A call that puts every cell it wrote back as it was is no step.**

* After a whole page, the connectors glued to a shape whose pose, size or outline cells changed are routed again, as after a move.
* The shapes a call names are found **in one walk of each page that holds them**, and of each master, not by a search for each write.
  4,096 writes on a page of 30,000 shapes walk it a few times.

**What the answer says of the recalculation** (`recalculated`): the cells that changed besides the ones written. They are counted on
the pages the call worked out, and on the pages its recalculation reached through a cell that names a page (`Pages[..]`).

* `cells` is their number, and `listed` the first 256, each `{sheet, cell}`. Its `sheet` is in the form of `sheet`, and its `cell` the
  reference, or `null` where none can be spelled.
* `more` is true when there are others, or a page could not be compared cell by cell.
* A call that changed no cell says `recalculated: {cells: 0, listed: [], more: false}`.

**What a write may cost**:

* a formula of 65,536 bytes; the 65,537th is refused;
* a call of 4,096 writes (`writes holds at most 4096 writes`);
* 4,194,304 bytes of formula text in all (`the formulas of one call are at most 4194304 bytes in all`);
* 262,144 parts of formulas in all, which holds the trees a call parses to about 32 MB (`the formulas of one call have too many
  parts: at most 262144 in all`);
* 256 cells and 256 results in an answer.

Each is checked before anything is written. An unknown key is refused by the registry. A number outside a whole number from 0 to
4,294,967,295, and a key of the wrong kind, are refused in words. The parser's own limits hold: 1 MiB, 131,072 nodes and 512 levels.

## Rows and sections

`sheet.add_row` and `sheet.delete_row` add and delete one row, and `sheet.add_section` and `sheet.delete_section` one section. The
`renumbered` of their answers is `{rows, sections, formulas, connects, copied: {rows, cells}, work}`: what an insert in the middle
numbered again, and the rows an instance took as its own first.

**Which sections take what.**

* Rows are added and deleted in Geometry, Connection Points, Controls, Scratch, Shape Data, User-defined Cells, Hyperlinks, Actions
  and Action Tag. So are the stops of the two gradients: a row past the tenth is ignored by whatever reads the stops, and the answer's
  `note` says so.
* Sections are inserted and deleted:
  * Geometry, with its **Ellipse** and **Infinite Line** kinds as `variant`, Connection Points and Controls, on a shape only;
  * the other sections of rows on any sheet: a page, the document, a style, a master;
  * Text Transform and Layer Membership, on a shape.
* **Something else makes the rows** of these, and each refusal names it:
  * Character, Paragraph, Tabs and Text Fields: `text.format`, `text.insert_field`;
  * Layers: `layer.add` and `layer.delete`, which keep the members' numbers right;
  * Reviewer and Annotation: `comment.add`.
* Shape Transform cannot be inserted or deleted. A group of cells has no rows, and a section no specification lists takes none.
* A section other than Geometry is there once (`the shape already has User-defined Cells: a section other than Geometry is there
  once`). A Geometry section takes the next number.
* A section the sheet dropped from what a master gives is not added again (`undo that delete to have it again`).
* **A Geometry section that holds an Ellipse or an Infinite Line row, its master's too, holds that row alone.** The file format
  forbids any other row in such a section.
  * So no row is added to it: `Geometry2 holds an Ellipse row, and a Geometry section that holds an Ellipse or an Infinite Line row
    holds that row alone: add the row to another Geometry section (sheet.add_section)`.
  * **Such a row is added only to an empty section**, or made with a section of its own by `sheet.add_section`'s `variant`.
  * Elsewhere the refusal says:

    ```text
    an Ellipse or an Infinite Line row can only be added to an empty section: Geometry1 holds other rows, and such a row is the only one of its section: add a Geometry section with the variant Ellipse (sheet.add_section)
    ```

  * A section whose rows were all deleted is empty.
* No command changes a row's type. `sheet.set_cell` writes cells, and the type `T` is no cell, so there is no change of type to
  refuse.

**What an added row holds.** It holds every cell the catalogue lists for its section, at its default as a value: a
length `0 in`, an angle `0 deg`, a text empty.

* A Geometry row's `X` and `Y` are those of the row before it, when both rows are lengths or both are shares of the size. So the
  drawing does not change until the row is edited.
* Its other cells are those its type uses, at 0. A `PolylineTo` holds `POLYLINE(1,1)`, and a `NURBSTo` holds `NURBS(1,1,1,1)` with its
  weights 1: a straight run, which a person then edits.
* The first row of a Geometry section must begin a path: `MoveTo`, `RelMoveTo`, `Ellipse` or `InfiniteLine`.
* **An unnamed row of a named section is `Row_1`, `Row_2` and on**: the first number no row holds in any letter case, a deleted row
  counting. That holds in Shape Data too, where `Property<n>` stays the Define Shape Data dialog's rule.
* A name given is letters, digits and underscores, not starting with a digit, and at most 256 characters. It is not a row of the
  section in any letter case (`the section already has a row Cost`).
* **An added section holds one row.** A Geometry section holds a `MoveTo` and a `LineTo`, and an Ellipse or an Infinite Line section
  its one row.
* Text Transform holds the seven cells with their creation formulas (`TxtAngle` 0), and Layer Membership an empty `LayerMember`.

### A row given by name

**A row given by name is read as a formula reads a name**: the row of that exact spelling first, and only when no
row spells it so, the row that spells it in another letter case.

* Two rows of a section may differ only in case. No drawing DiaCraft makes holds them, and a command refuses to add one, but a file
  from another program can.
* There the exact spelling wins. `sheet.delete_row` of `ROW_5` takes `ROW_5` and not `Row_5`, whichever comes first. An `after` or a
  `before` of `ROW_5` goes by that row.
* `sheet.cell` and `sheet.set_cell` of `Prop.ROW_5.Value` address that row's cell, and a formula that names `Prop.ROW_5` reads it.
* A name that no row spells exactly, and that more than one row spells in other cases, is the row a formula reads: of the nearer
  sheet, then of the lower `IX`, then of the earlier place. The commands and the formulas follow one rule.
* A row of the exact spelling that is deleted here (`Del`) is that row, and is not there. The name is not read as its live twin
  (`the section has no row Row_5`), as the evaluator reads it as nothing.
* A name no row has in any case is `the section has no row <name>`.
* A name for a row being added is refused when any row of the section has it in any letter case.

### The letter case of a reference

**A cell directly under the sheet that the catalogue lists is named in any letter case in a reference.** The reference
application reads `User.Score = WIDTH/1 in*12`, with a Width of 4 in, as 48.

* `WIDTH`, `width` and `wIdTh` are `Width`, and `PINX` is `PinX`. That holds in a formula, after a sheet (`Sheet.4!HEIGHT`), and in
  the `cell` of the `sheet.*` commands, where a write to `WIDTH` goes to `Width` and makes no cell of that name.
* The evaluator, the dependency walk and the commands read a reference's path through one reader. So a formula that reads `WIDTH` is
  worked out again when `Width` changes.
* **The formula is kept as it was typed** (`WIDTH/1 in*12`).
* **A name the catalogue does not lists is read as it is spelled**: a cell of an extension, or a name of a file's own. So are the
  names inside a section (`Char.Size`, `Geometry1.X2`). The reference application was seen with `WIDTH` only, so the section's name
  and the cells in its rows stay exact. A row's name is.
* **What a file holds is unchanged.** A cell written `pinx` in a file is an unknown cell, kept verbatim, though a formula that names
  `pinx` reads `PinX`.
* The arithmetic is as it always was: `Width/1 in*12` is 48. A quotient of two lengths is a number, and `*` and `/` rank alike and run
  left to right.

### Numbers, inserts and deletes

An indexed row's `IX` is its key, and a reference names it by its number:
`Geometry1.X4` is the row of `IX` 4, and `Scratch.A3` the row of `IX` 2. Whether a formula follows a row that moves is a DiaCraft
rule, for no public page says.

* An insert goes after the row `after` names, or before the row `before` names, and at the end with neither. The ribbon's Insert is
  `after`, the right-click menu's Insert Row `before`, and Insert Row After `after`.
* It takes the next number, or the number of the row it goes before.
* **A number nobody holds is taken, and nothing moves**: a gap a file left.
* **A number a row holds is taken by that row and by the run of rows after it, which move one up.** The run ends at the first number
  nobody holds. A delete closes the run after it up by one.
* **Every formula that names a row that moved names it still, and one that named a row that went reads `#REF!`**, the call `REF()`.
  These formulas are followed:
  * those of the sheet's page and of the document's sheet;
  * for the document's own rows, every style and master (`TheDoc!`);
  * those of another page that reach the sheet through `Pages[..]`.
* Each reference is read **by the evaluator's own reading**, so `Sheet.20!Connections.X3`, `ThePage!`, a peer's name and a row's name
  in any letter case are found.
* The bytes of its number are all that change. The spacing, the strings and every other reference of the formula are kept as typed.
* A reference with a call before it (`LISTSHEETREF()!Width`), a string worked out as a formula (`EVALTEXT`) and a formula that did not
  parse are not followed.
* **The `Connect` rows** of a connection point that moves follow it (`ToPart` 100 plus the `IX`, `ToCell` `Connections.X3`). A row
  glued to a point that went is dropped. Its end of the connector stays where it was, written as plain numbers. So does an end
  whose point a `Del` row takes, one a master or a style gives.
* A name does not move. So a named row that goes leaves the formulas that name it, which read `#REF!` as the evaluator reads any row
  nothing supplies.
* **A reference by number to a row of `Controls`, `Connections` or `Actions` follows its row, also where the row has a name.**
  `Actions.Action[3]` becomes `Actions.Action[2]` when row 1 goes, and `REF()` when its own row goes.
* In a section whose rows have names, the number is the row's place plus one, and a reference by name (`Actions.Three.Action`) stays
  as typed.
* **A master's own rows and a style's own rows keep their numbers**, for the sheets that inherit from them read them by number. That
  covers a master's shape or page sheet, a style and the root.
  * A delete there leaves the others as they are, **and the formulas that name the row or the section that went read `REF()` all the
    same**: those of the style, of the master's page sheet and of its shapes.
  * An insert that would move a row is refused in words: `rows of Scratch after row 1 are numbered by the instances of this master:
    add the row at the end`, `... by the shapes that use this style ...`.
* **A sheet that inherits the section takes a copy first** ([below](#rows-a-master-or-a-style-gives)), and then the rows move as in a
  section the sheet holds itself.
* A row cannot be numbered past 4,294,967,295: a Geometry row's `IX`, or any other's plus one (`no room for a row after row 4294967295:
  row numbers end at 4294967295`).

**What a renumber writes.** A formula that reads `REF()` after a renumber, and had a value, keeps that last good value and records
`#REF!`. A cell that reads it reads that value with no error. A formula that had no value to keep records no error, and a cell that
reads it errors.

### Rows a master or a style gives

* A row the sheet holds, and no master or style gives, is taken out (`how: removed`).
* A row a master or a style gives is dropped by a **local `Del` row** with its key and no cell (`how: marked`). The numbers of the other
  rows stay, and undo brings it back. A section is dropped likewise, by a `Del` section with its name and `IX`.
* **A master's own rows and sections keep their numbers**, for its instances hold rows by number. They are removed, not marked, and an
  insert at the end is the way to add one.

**Copy, then insert. A middle insert into a section a sheet inherits is allowed**: a dropped Process shape's Geometry, its Connection
Points, the stops a shape gets from its style.

* The sheet first takes its own copy of the rows. Then the insert goes as it goes into a section the sheet holds itself: the rows after
  it move up one, and the formulas and `Connect` rows that name them follow.
* It is all **one undo step**, with no `Del` row left dangling.
* The copy writes every row the sheet reads as a row of the sheet's own: its master's and its own, merged, a row it dropped staying
  dropped.
* **A formula is copied as its text**, with its cached value and unit, and so are the cells of the section itself (Geometry's
  `NoFill` and the rest). A copied formula that names another row is found and followed with the rest.
* It is not `F="Inh"`, as the copy of a group member's geometry is. An inherited cell reads the master's
  cell at its own number, which after the rows move is another row's.
* **The master's cells are kept from showing through.** The row at each number the master holds is given, as cells of its own at their
  defaults, every cell the master's row there holds that it lacks. So an arc's `A` is not read on the line that stands at the arc's
  number after the insert.
* **After a copy, the sheet's rows are its own.** A number or a formula the master's rows get later does not reach this instance. It
  still reaches every instance that holds no copy.
* A row the master adds later, at a number the instance has used, shows through there. That is expected.
* A row of the master that names one of the master's shapes by its `ID` (`Sheet.5!Width`) cannot be copied. The instance binds it when
  it is the master's, and as the sheet's own it would name another shape.
* So the insert is refused, and the end is still the place. The words are `row 1 of Scratch names a shape of the master (Sheet.5) in
  A: the instance cannot take a copy of it ...: add the row at the end`.
* A copy is held to 2,000,000 cells, refused in words before anything is written.
* A **named** row an instance's master gives comes first among the instance's rows, whatever the instance does. So a row cannot be put
  by it, and the end is the place: a named row has no number to move.
* **A Geometry section that goes numbers the later ones again**, for Geometry sections have no gaps. The formulas that name them
  follow: `Geometry3.X2` is `Geometry2.X2`.
* A section removed whole turns every reference to its rows to `REF()`.
* Text Transform and Layer Membership are deleted by taking their cells out (`removed_cells`), and the block reads its default
  formulas again.

### What a row or a section costs

* The answer's `renumbered.work` counts the formulas looked at (`visited`): every local formula of the sheets a reference to the section
  can be on.
* It counts those whose text holds the section's name and were read for their references (`parsed`). A drawing whose formulas do not
  name the section costs a pass over their text.
* It counts the references located (`located`).
* A copy costs the cells of the rows it takes (`copied.cells`), in one pass over the section. 31,273 rows are copied in one call.
* The evaluator's budget holds the locating, and a drawing too large for it refuses the call whole (`nothing was changed`).
* At most 200,000 formulas and 1,048,576 parts of formulas are written again in one call.
* A section holds at most 320,000 rows (`a section holds at most 320000 rows`).
* A section of 31,273 rows is numbered again in one pass over its rows. A renumber that touches 30,000 shapes, each reading a row,
  writes each formula once.
* A chain of 10,000 cells that each read the row before is followed in one call, and a formula of 6,500 references is read once.
* There is **one recalculation for each page** the call touched, at the end, as for a write.

## Saved and opened again

**Every edit of the commands of this page survives a save and a reopen.** That holds in each of the six types of a VSDX file, in
`.diacraft` (a drawing, a template and a stencil), and in a Save As from one to the other. It covers:

* a cell written on a shape, an instance, a group member, a page, a style, the document and a master's shape: a formula, a value, a
  clear, a text that holds the characters of markup, a guarded cell forced;
* a row added or deleted in every section that takes rows: at the end, in the middle with the rows after it numbered again, into a
  gap, and in a section whose rows have no `IX`;
* a section added or deleted: a Geometry section numbered again, an Ellipse, Text Transform and Layer Membership;
* a copy of an instance's inherited rows, and the `Del` row or section a delete of an inherited one writes;
* a batch of writes, and a chain of every kind in one save.

**The file reads back every sheet cell by cell and row by row**: `IX`, `N`, `T`, `Del`, the units, the formulas as typed, and the
unknown attributes and elements. `sheet.read` of the edited sheets gives the same lines.

* **The parts that hold no edited sheet are the same bytes. In the one that does, only the elements the edit reaches differ, in the
  same order.**
* A save with no edit after a save writes the same bytes.
* A file of the namespace the standard states, one of no namespace, and one whose elements carry a prefix are held the same.

**A VSDX save into the file patches its tree.**

* A row, or a Geometry section, that an insert or a delete **numbered again goes on being the element that held it**, with its unknown
  attribute, unknown element and comment.
* It is matched by what it holds that the model has no field for, not by its number, with at most 64 comparisons for each item, and
  then by the number.
* A row that took the number of one that was deleted is a row of its own, and the old row's unknown nodes go with the old row.
* **A second save in the same session is no refusal** after an insert before an unknown node. The patcher compares the nodes and their
  order, never their count.

**Unknown nodes keep their places.** The model's writers write each unknown node after as many typed children as its count says, so
**every writer of a cell, a row, a section or a shape keeps the count in step**.

* A row, a section or a cell that a command puts in or takes out moves the count of every node that stood after it, in each list that
  counts it.
* A section's nodes count its cells and then its rows, and a row's its cells. A sheet's count its cells and then its sections, and so
  do those of the shape or the style that holds the sheet, whose `Text` and members come after.
* **A node goes on following the child it followed.** It stays ahead of a row put in right after that child, a row at the end of a
  section too, and a section put in after the last.
* It stays behind a node that stood before the first row, and goes with the child before it when its own is taken out.
* **The writers of the model do it themselves**, so no command that goes through them can forget.
* **The unknown nodes of a `Shapes` list follow the shapes they followed.** A shape deleted, drawn, pasted, put in front or behind,
  grouped or ungrouped moves the nodes the same way.
* The cell commands are held to it, with every write of a cell through the document, a calculation's cached result among them. So
  are `shapedata.define`, `hyperlink.set`, `text.format`, `layer.delete`, the container and swimlane settings, the shape operations,
  and the other commands that make or take out a row or a section on a shape.
* So a drawing from a `.diacraft` file saved as a VSDX file, and any Save As across the formats, puts a comment or a foreign element
  after the same row that a save into the VSDX file does.
* An undo and a redo give the counts back with the rest of the document, for the history holds whole snapshots.
* A copy of an inherited section into an instance (copy, then insert) moves the nodes of the instance's section in one merge of the
  rows.
* A local section whose rows are out of the order of their numbers is put in order by a stable sort when it is copied into an
  instance, **and each node goes with the row it followed**. A row a cell write made for an instance goes after the rows it holds, and
  another program may list them so.
* **No write of a list of cells is left without a reason.** The writers that put a cell straight into a list of cells keep the count:
  the four cells of a picture's box in a Save As to VSDX, a drop's pin and scale cell, the pin a drop fixes.

**A list made again keeps each node with the child it followed.** The nodes and the keys are read once each, and nothing is read for
a list that holds no node.

* The rows of a connector's route, and of a path a tool carries on or closes, replace those of the `Geometry` section whole. Each node
  stays after the row of the same `IX` it followed.
* A node whose row is gone goes with the row before it, and the rows put in go ahead of the node that trailed the route.
* The sheet of a shape changed to another master takes the nodes of the old one. The sections the other master gives are that master's,
  whatever the old ones were called.
* The copy a Save As as `.odg` is given takes the nodes of the shape's sheet, of its sections and of the shape. That copy holds the
  frame and the style as constants, the sections merged with the master's, and the rows the master gives the text.
* So a node among the cells, the rows or the sections of a shape stands after the same cell, row or section in the VSDX file that
  comes back from the `.odg`.
* A list a Save As across the formats rebuilds one shape for one, a shape given back as itself or as the shape it was, keeps the
  counts it had.
* A doubling or a halving of connection points writes the shape's own `Connection` section. A node that trailed
  the last point stays after the points written, and a node among a point's cells stays after the cell it followed when the row takes
  its master's cells.

**Through an `.odg`.** The round trip of these edits through an `.odg`, as a whole, is not built. These parts are.

* The unknown attributes and nodes of a shape's own `Geometry` and `Connection` sections, and of their rows, are carried through an
  `.odg`, each node after the cell or the row it followed.
* The copy a Save As is given takes them onto the sections it makes again. A section that holds any rides whole in DiaCraft's data, so
  an edit of the section goes with them.
* A guide's `Angle` of 0 comes back as a cell. So does an `Angle`, `FlipX` or `FlipY` of 0 that an instance holds over a master that
  turns or flips.
* An `.odg` read does not keep the placeholder outline of a guide as the guide's own. So a guide that goes through an `.odg` and a
  VSDX file into a second `.odg` is no rectangle, and loses none of its data.
* **Known limits.** An `.odg` loses an unknown attribute or the content of a cell in a `Geometry` or `Connection` section, and the
  local name of a connection row. It loses the whole `Connection` section of a line or a connector, and an instance's own deletion of
  a master's row: that row comes back from the master.
* A section that rides is held to the 512 KiB of one attribute of the file, so a very long path that holds such a node is refused in
  words.
* The carried outline of a line or a connector is not judged against one another program changes.

## The ShapeSheet window

The window **reads** a sheet through the engine on the session's document. It **writes a cell only through `sheet.set_cell`**, and
**adds and deletes rows and sections only through `sheet.add_row`, `sheet.delete_row`, `sheet.add_section` and
`sheet.delete_section`**. It holds its tabs, its folds, its selection and its editor itself.

Its commands are the window's. `engine.commands` lists them beside the engine's, and the control channel and the command line reach
them as they reach the others. A command that acts on an open sheet is refused with the words **no ShapeSheet is open** while none
is.

### The window's commands

* **`window.shapesheet`** opens a sheet in a tab of the sheet area, or brings forward the tab that shows it, and gives it the focus.
  * No two tabs show one sheet. There are at most 32, and the 33rd takes the place of the one used least recently.
  * `of` is `shape`, `page`, `document`, `style` or `master`. Without it, the sheet is that of the first shape selected,
    else of the page on view.
  * The sheet is named as `sheet.*` names one, in the engine's words: `page 1 has no shape 99`, `the
    drawing has no style 9`. A shape of no page, given by `id` alone, is looked for on the page on view first.
  * From the window it is Developer, Shape Design, Show ShapeSheet: its big part, and Shape, Page and Document in its menu.
  * It is also on the right-click menu of a shape and of the page while the Developer tab is on, and on Drawing Explorer's drawing
    row, styles and masters. A master opens on its first top-level shape.
* **`window.sheetTab`** brings a tab on top, and **`window.sheetClose`** closes it, the tab on top when `tab` is left out. `tab` is a
  place from 0, or the title. The area goes with the last tab, and the bar with it.
* **`window.sheetDock`** takes `at`:
  * `below`, the default: 45% of the middle band, 160 points at least, the drawing keeping 120;
  * `beside`: at the right of the drawing, shown below while the band is narrower than 640 points;
  * `fill`: the whole band, with a tab of the drawing at the left of the sheet tabs, which goes back to the dock the area had before.
* **`window.sheetView`** sets the View group's two toggles. Both are on at first, and at least one stays on
  (`at least one of Formulas and Values stays on`).
* **`window.sheetSections`** is Show Sections: the sections named are shown and the others hidden. Without `shown`, every section
  shows. It is the tab's own state, not saved.
* **`window.sheetCollapse`** folds a section to its header or opens it. Without `open`, it turns the other way.
* **`window.sheetSelect`** selects a cell by its reference, as `sheet.read` gives it (`Geometry1.X2`, `Prop.Cost.Value`), or by
  section, row and cell, or a whole row, and brings it on view.
  * A hidden section is refused, and a folded one is opened.
  * It is refused while an edit is open: `an edit is open: commit or cancel it first`.
* **`window.sheetEdit`** drives the editor as a person would.
  * `text` begins an edit on the selected cell, or replaces the text of the one open.
  * `commit` commits it: one `sheet.set_cell` with `force: true`, and the selection stays. `cancel` gives it up.
  * The answer's `sheet.last` says what the engine answered. A refused text keeps the edit open, with its fault marked in
    `sheet.edit.fault`.
* **`window.sheetInsertRow`** inserts a row in the section of the selected cell or row, with one `sheet.add_row`.
  * `at` is `after`, the default and the Rows group's Insert, or `before`, the right-click menu's Insert Row.
  * With a header, or a cell of a section's own, selected, the row goes at the end.
  * The row added is selected, and the footer says what was numbered again.
  * It is refused in words where the window knows the engine would refuse. That covers `select a cell or a row of a section of rows
    first`, the rows the text makes, and a Geometry section that holds an Ellipse or an Infinite Line row. It is refused where the engine refuses
    (`add the row at the end`). The refusal is in the footer, and in `sheet.last` too.
* **`window.sheetDeleteRow`** deletes the selected row, or the row of the selected cell, with one `sheet.delete_row`. The selection
  stays where the row was.
* **`window.sheetInsertSection`** without `sections` opens the **Insert Section card**.
  * The card has a box for every section some sheet takes, in the window's order: the sections of rows, Text Transform, Layer
    Membership, and Geometry with its Ellipse and Infinite Line kinds.
  * What `sheet.sections` offers in `can_add` is on offer. The others are greyed: the sheet has the section already, or it belongs to
    another kind of sheet.
  * OK adds the ticked boxes with **one `command.batch` of `sheet.add_section`**, one undo step. A refusal is said in the card, which
    stays.
  * With `sections`, labels as `can_add` lists them (`Scratch`, `Shape Data`, `Geometry`, `Ellipse`, `Infinite Line`), it adds those
    with no card. `close: true` closes the card.
* **`window.sheetDeleteSection`** deletes the section of the selected cell, with one `sheet.delete_section`. It is refused for Shape
  Transform and the sections the engine's rules keep: `Shape Transform cannot be inserted or deleted: a shape always has one`.
* **`window.sheetEditFormula`** is the **Edit Formula card** (Ctrl+E): a text area of several lines on the selected cell's formula,
  with OK and Cancel.
  * It is **another place the one edit of the cell is held in**, as the bar is. `text` puts a text in it and opens it.
  * `commit` is OK: one `sheet.set_cell` with `force: true`. A refused text keeps the card open, with the fault marked and the engine's
    words.
  * `close` is Cancel. An edit the card began is given up, and one it moved into goes back to the cell's editor with the text it had.
* **`window.sheetAddRow`** is the Editing group's **Shape Data**, **Link** and **Shape Action**. It adds a row at the end of the
  section `Prop`, `Hyperlink` or `Actions` of the sheet on top, with one `sheet.add_row`.
  * When the sheet has no such section, `sheet.add_section` makes it first, with its one row.
  * The control of Shape Action is greyed until a cell or a row of the Actions section is selected.

### The area, the tabs and the bar

The area is docked with the drawing in one of three ways:

* a bottom panel, with the drawing's page tabs directly under the drawing;
* a right panel, left of the task panes;
* the whole middle band, in place of the drawing and its page tabs.


* **The formula bar** is a panel of its own under the ribbon body and over everything else. So the whole window shifts once when the
  first sheet opens, and once when the last closes.
* The bar holds the selected cell's reference name, and the cancel and accept buttons before the text. They are greyed while no edit
  is open, and work while one is.
* It holds the formula whole, and its value. A formula the read cut at 4,096 characters is read whole with `sheet.cell`, once for each
  revision and selection.
* **The sheet has the focus** from a press in the area or the bar until a press in the drawing, and the tab shows it. A press in the
  ribbon, a menu or a popup changes nothing, as the ShapeSheet Design tab's own controls are in the ribbon.

### What a cell box shows

**In the window.** With Formulas and Values on, a cell box shows the formula at the left and the
value at the right.

* **The value is left out when it reads as the formula does**, told by the number and not by the text: `2.5 in` and `2.5000 in`, a
  text in its quotation marks, `TRUE`.
* It is never left out for an error, a formula that did not parse, or one the evaluator cannot work out.
* With one toggle on, a box shows that one: the formula at the left, a plain value with at most four decimals and the zeros cut, or the
  value at the right, with four decimals and the zeros kept.
* A box's text is cut at the box's edge with no ellipsis, and is whole in its tooltip. The tooltip says where the cell comes from
  (**Own**, **From the master Process (ID 3)**, **From the style Normal**, **Default: not in the drawing**), and what an error
  means (`#DIV/0!`: Division by zero).

**And the colours.**

* A cell the sheet holds is drawn in `sheet_local`, with a small dot at its left edge, so that the difference does not rest on colour.
* An inherited cell is drawn in the text colour, a cell found nowhere in `sheet_default`, and an error value in `sheet_error`.
* `sheet_changed` is the background of a cell the last commit worked out again ([Editing in the window](#editing-in-the-window)).
* All four are checked at 4.5 to 1 on the sheet's ground, in both themes.
* A display group is **name and value pairs in columns**. A column's edge is dragged, from 24 to 2,000 points, and a double click on it
  fits it again.
* A cell's text is **cut at its box's edge with no ellipsis**, and a named row's name is right-aligned, and red for an error.

### Editing in the window

**The window edits only through `sheet.set_cell`**, one undo step each.

* An edit is **begun**:
  * by a double click or F2: the formula's own text, the caret at its end, and the arrows move the caret;
  * by a printable key: that character replaces the formula, in **typing mode**, where the arrows commit and move;
  * by Delete and Backspace, an empty text; by a press in the bar's text; or by `window.sheetEdit`.
* A cell that reads `No Formula` is edited from an empty text.
* A formula past 65,536 bytes is shown and cannot be edited: `This formula is longer than 65,536 characters: it is kept as it is and
  cannot be edited here.`
* It is **committed** as one `sheet.set_cell` with the tab's object, the cell's reference, the text and `force: true`. These commit:
  * Enter (down), Tab (right), Shift+Enter and Shift+Tab (up and left), and an arrow in typing mode;
  * the accept button, a press on another cell, or the paste of a formula (Ctrl+V on a selected cell).
* A text equal to the one the edit began with sends nothing: no command, no step, no revision. Escape and the cancel button send
  nothing.
* **A refusal keeps the edit open** with the command's words, in the footer in the error colour and on a line under the bar.
* For a formula that does not parse, the fault is **underlined from the byte `sheet.evaluate` gives to the end of the token there, or
  the last character when the text ended early**. The mark and the words go when the text changes.
* Each change of the text asks `sheet.evaluate` once (`work.evaluations`), and the bar shows the value, the error or the fault at the
  right of the text. A cell that expects text takes what is typed as a string, so its live value is the text.
* **What a commit worked out again** is read from the answer's `recalculated.listed`.
  * Those cells of the sheet on view have the `sheet_changed` background **until the next commit**. An undo or any other change of the
    drawing takes the marks away, with no timer.
  * The footer says `Worked out again: 12 cells changed, 3 on this sheet.` It names the written cell, and up to eight of the listed
    ones that read an error after the commit (`Width now reads #DIV/0!`).
  * It says `Nothing changed` for a text the cell held, and says that a function the evaluator does not have was written
    (`worked_out: false`).
* While the sheet has the focus, its keys are its own, and the drawing's Delete, arrows and clipboard keys wait. Ctrl+Z and Ctrl+Y are
  the drawing's undo and redo.

### Rows and sections in the window

The window says in the footer, and in the window state's `sheet.last`, what the engine answered or why it refused.

* **An edit that is open is committed first**, as a press on another cell commits it. A text the engine refuses stays in the editor and
  stops the command.
* **The Sections group.** **Insert** opens the Insert Section card, in two columns where the card is wide enough. OK sends one
  `command.batch` of `sheet.add_section` for the boxes ticked, with the first section added selected.
* **Delete** sends `sheet.delete_section` for the section of the selected cell, and is greyed on Shape Transform.
* **The Rows group.** **Insert** sends `sheet.add_row` **after** the selected row, and **Delete** sends `sheet.delete_row` for it.
  * A cell of a row is in its row, and a header selected adds at the end.
  * The footer says how many rows were numbered again and how many formulas followed them. It says when the sheet took its own copy
    of the rows it inherits first.
* **A control is greyed, with the engine's words in its tooltip, for what the window knows before it asks.** That covers the rows
  the text, the layers and the comments make, a section that cannot go, and a Geometry section that holds an Ellipse or an Infinite
  Line row.
* What it cannot know, such as an insert in the middle of a master's own rows, the engine refuses, and the footer says so.
* **The sheet's right-click menu**, on a cell, a row's number or a section's header, or with Shift+F10, holds **Insert Row** (before
  the selected row), **Insert Row After** (Geometry only), **Delete Row**, **Insert Section...** and **Delete Section**. Each is the
  command its control sends. Formulas and Values follow.
* **The Editing group.** **Shape Data** adds a row to the Shape Data section, **Link** to Hyperlinks, and **Shape Action** to the
  selected Actions section, greyed until one is selected. Each goes by `window.sheetAddRow`.
* **Edit Formula** and **Ctrl+E** open the Edit Formula card. Enter adds a line, Ctrl+Enter is OK, and Escape is Cancel.

### The window state

`ui.inspect`, and the answer of each of these commands, has a `sheet` key: `{open, focus, dock, shownDock, formulas, values, active,
tabs: [{title, sheet, gone}], sections: [{name, label, open, shown}], lines, first, visible, selected, bar, painted, work, card, ops}`.

* `work` counts what the sheets have done from the window's start: `outlines` made, `rows` those walks visited, `cells` resolved,
  `lines` read. The tests hold a cost to it.
* `painted` is what the last frame drew of each cell box: the ink of its formula and of its value by the name of its token, the dot,
  and the two texts.
* `card` is `insertSection` with its `items`, or `editFormula` with the cell, its text and the engine's refusal.
* `ops` is `{ok, reason}` for `insertRow`, `deleteRow`, `insertSection`, `deleteSection`, `editFormula`, `shapeData`, `link` and
  `shapeAction`, the reasons being the words of the tooltips.

### What the window costs

* The outline is made **once for each drawing generation, revision and object**, by one walk that visits each row once and resolves
  no cell. A tab brought forward after an edit makes its own again, and a tab behind makes none.
* Show Sections and a fold **arrange** the outline the tab holds, and make no outline again.
* A scroll that brings k lines on view resolves their cells and no others. The lines far from the view are let go past 800.
* **A frame in which nothing changed resolves no cell, reads no line and makes no outline.**
* There is no timer anywhere in the sheet, so a window with a sheet open comes to rest.
* The list is painted by the lines on view, with **its own scroll bar**. The position is a line number and a part of a line, in
  integers, so a list of a million lines keeps its place.
* A column is as wide as its widest box on view, from 56 to 240 points.

**Not built:** AutoComplete, reference by click, the same-window option, and Change Row Type and Expand Row, which the right-click
menu would also hold. The cells of the protection, events and review batches have the kind `scalar`, and no default of their own,
until the catalogue lists them.
