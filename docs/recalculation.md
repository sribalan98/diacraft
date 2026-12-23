# Recalculation after an edit

`diacraft-calc` (`crates/calc`) works out ShapeSheet formulas over the document model. This page is the design of how an edit
spreads: what the edit changed, which cells read what it changed, and how the results are written back. The code is in
`crates/calc/src/propagate/`.

- What each command does, as a person sees it, is in [`commands/sheet.md`](commands/sheet.md): "The recalculation after a write"
  and "SETF in a recalculation".
- The language and its functions are specified in `/`: and the
  `functions-*.md` batches.
- The oracle that scores the evaluator against the values a file saved is `diacraft-cli oracle` ([`cli.md`](cli.md)).

## Only what an edit reached

On a file from another program, a cell's saved value is that program's. Where this evaluator gives another result, working the
cell out would write a cell nobody edited, and the writer would then save it.

So an editing command works out the cells it changed and the cells that read them, again and again until nothing more does, and no
others (`commit_changed`). A cell not on that list keeps its saved value, byte for byte.

**A cell passes the change on only if it changed.** The cells that read a cell the edit wrote are worked out. The cells that read
one of those are worked out only if working it out planned a write (`Affected::changed`).

- A cell whose result agrees with its saved value passes nothing on, and so does a cell this evaluator cannot work out.
- The cells that read only such a cell are not on the list, because nothing they read changed. This evaluator might give them another
  result than the file's: a width a rounding away from the one the file saved, from two ends that did not move.

**When the walk is by the whole page instead.** Some edits cannot be followed cell by cell (`Changes::whole_page`): a style, a theme,
the colours, the document's sheet or a master changed, or the tree is too large to index.

- Every formula of the page is then worked out, which writes more, and does so without a word.
- The cells the page's instances inherit, and their masters' cells, are worked out only where the edit changed them. That is measured
  from the document the edit started from (`Changes::since`), as [Writing the results back](#writing-the-results-back) says.

## What an edit changed

`changes_between` finds the cells that differ between a document and the copy the edit started from. The command hands over both
documents, and the comparison finds what it changed.

The comparison costs what the edit wrote. A shape, a sheet, a section and a row are each behind an `Arc` that an edit replaces only
where it writes. Everything whose pointer is the same is skipped, and only the shapes an edit replaced are compared cell by cell.

For one page it finds:

- the cells of the page's sheet and of its shapes that were written, added or taken away, by address, so a cell in a row is found
  by the row's key;
- the shapes that were added, or whose master changed, which count as changed in every cell they hold or inherit (`Changes::fresh`);
- the `ID`s of the shapes that were taken out;
- the connectors whose `Connect` rows changed.

Two shapes of one list with one `ID` are told apart by their order among the shapes of that list. A row with no key is told by its
place among the rows of no key of its section, and its change is a change of the section as a whole. Neither is a reason to give up.

**When it gives up.** It sets `Changes::whole_page`, and the caller works out every cell of the page, for:

- a change outside the page's own shapes and sheet: a style, a master that was not only added, the document's sheet, the colours;
- a style link of the page's sheet that changed;
- a tree too large to index.

Such an answer carries the document the edit started from (`Changes::since`).

## What reads what

A cell reads another, and is worked out when the other changes, when:

- **its formula names it**, unqualified (`Width`, `Geometry1.X2`: a cell of its own sheet) or qualified (`Sheet.12!PinX`,
  `ThePage!User.Row`). The name is found as the evaluator finds it (`Evaluator::locate`), so a name in a formula found on a master is
  read for the instance.
- **its formula calls a function that carries a point or an angle between frames**: `PAR`, `LOC`, `LOCTOLOC`, `LOCTOPAR`,
  `ANGLETOLOC` and `ANGLETOPAR`. These read the pose cells of their own shape and its groups, and of every shape their references
  name and those shapes' groups. That is how a connector glued by `PAR(PNT(Sheet.4!Connections.X1, ...))` follows its shape.
- **a `Connect` row says its end is glued to a shape.** The end's cells read the pose of that shape, whatever their formulas are.
- **a section of it was written whole** (`Changes::sections`), as a route replaces the rows of its connector's first `Geometry`
  section. Every cell that reads any cell of it, by name or through a function that reads the whole section, reads the change.
- **it inherits a formula that reads the cell**: an instance's `Inh` cell, or a cell it does not hold and gets from its master. The
  master's references are read on the instance.
- **it names a sheet no page holds** (`TheDoc!`, `Styles!`, `Masters[..]!`). It is found for any page through the page links (below)
  when the cell it names is one a commit worked out.
- **it reads a cell its sheet takes from a style or a master's shape**, and holds no formula of: see
  [Sheets that take a cell](#sheets-that-take-a-cell).

The pose cells are `PinX`, `PinY`, `LocPinX`, `LocPinY`, `Angle`, `FlipX` and `FlipY`.

A row is told by its key. Where a section's rows may be keyed by name or by place, the key is dropped, and a name that reaches any row
of that section reads every row of it. More cells are worked out than needed, and none fewer.

A reference to a `Geometry` cell is listed under the section's own place as well as the cell's (`written_whole`). So a section
written whole finds it whichever cell it names, including the cells the rows lost and gained. No other section is listed twice.

**A reference that is the argument of `GETREF` or `GETVAL` is no read**. It names a cell and is
no link. So a person's write to the target of a `SETF` does not make the call write its own text over it. `Facts::links` leaves such a
reference out, and `Facts::named`, which orders the evaluation, keeps it.

A cell a sheet holds as `Inh`, whose formula the chain finds on a style, reads on the sheet itself. It is asked for only of a sheet
whose links name a style that holds a formula that reads beyond its sheet (`style_given`).

### What is always worked out

After every edit that changed anything, these are worked out:

- a cell that reads what its text does not name (`Facts::dynamic`). That is a reference with a call before it
  (`LISTSHEETREF()!Width`), a function that reads the members of a list, a container or a callout, or one that reads a string as a
  formula;
- a cell with a reference that finds no sheet, after an edit that took out a shape it may have named.

For the second, a plain `Sheet.<id>` of the part counts only when the shape of that `ID` was one of those taken out. One that names
another shape found nothing before the edit either, and keeps the value the file saved. Any other spelling counts after any such edit.

**What the graph links though the text does not name it.** `TEXTWIDTH` and `TEXTHEIGHT` read the formats of the text's runs, its
tab stops and margins, and the scale of the page or master the shape is on, and the graph links each of those to the cell that
measures. The path functions and the functions that carry a point between frames are linked the same way. So are `HASCATEGORY`
(`User.msvShapeCategories`) and `THEME` (`User.msvThemeColors` and `User.msvThemeEffects`) on the sheet they are read on.

**What is not followed.** What `THEMEVAL` reads of the sheet's theme cells. The editing commands change none of those, and a caller
whose edit does sets `Changes::whole_page`.

### What the walk costs

- The references of a formula are found once for each formula, and kept under the formula's address (`facts.rs`).
- The cells of a sheet that read one of its own cells are found when a change first reaches the sheet. That is once for a sheet, and
  once for a master shape whatever the number of its instances.
- The references to other sheets, the frame functions and the `Connect` rows are listed for the page once, and kept from one edit to
  the next: see [The reader index](#the-reader-index).
- Each step is charged to the budget.

## The reader index

`ReaderIndex` (`crates/calc/src/propagate/index.rs`) keeps the readers of the cells of a page from one edit to the next. The walk needs, for a cell,
the cells that read it through another sheet, the cells that read what their text does not name, and the cells whose reference finds
no sheet.

**Why it is kept.** Those readers are found by asking every formula of the page whether it reads beyond its sheet. Asked again for
each edit of one shape of twelve thousand, the 168,000 formulas are nine tenths of the work of the edit, as a profiler measured. The
answer for a formula does not change when another shape is edited. So the graph is made once for a page, and an edit puts right only
what it read of the shapes it replaced.

### What is kept

- The graph of the page the last edit was on.
- The page it was made for, held, so that a pointer to it is never another page's.
- What the graph reads of the rest of the document: the masters, the styles and the names of the pages.
- For each sheet that reads beyond itself, what the sheet put in the graph, so that its old entries can be taken out when its formulas
  change.
- The graphs of the pages a change reached through a cell that names a page (`Pages[..]`), up to `MAX_KEPT_PAGES`. Each is made when a
  change first reaches a cell of the page, and kept in step the same way.
- The page links, which `crates/calc/src/propagate/pages/page_links.rs` makes and keeps.

A page with no formula that reads beyond its sheet holds an empty graph, and a document that reads none is held for nothing.

### How it is brought up to date

`ReaderIndex::sync` brings the index up to date whatever edits came after it was made: a command's edit, its undo, a redo, or a file
opened over the one it was made for.

- The page, the masters, the styles and the names of the pages are looked at by pointer first, because an edit copies only what it
  writes.
- The shapes of the page are walked beside the shapes the graph was made for, **skipping every list and every shape that is the same
  allocation**. The walk costs what the edit replaced: a chunk of 64 shapes, and the shape.
- A shape that is the same shape in the same place, whose sheet is another allocation, is **a replaced sheet**. The same shape keeps
  its `ID`, names, kind and master links.
- Anything else that differs is **a change the graph does not follow**, and the graph is made again whole. That covers a shape added
  among the others or in a group, taken out, moved, or given another master or name, and a master, style, page name or `Connect` row
  changed.
- **Shapes added at the end of the page** (a drop, a paste, a copy) are classified after the others, each with its members. A walk
  of the page lists them last, so a reference that found a sheet finds the same one. The sheets with a reference that found none are
  classified again, because it may name one of them.
- A `Connect` row that named no shape of the page may name one of the added shapes, and the graph is then made again whole.
- A replaced sheet whose formulas are as they were changes nothing in the graph: an edit that writes values, such as a move, a fill
  or the results of a recalculation. One whose formulas changed is classified again, after its old entries are taken out.
- A replaced sheet that gained, lost or retyped a row or a section changes how a reference to a row of it may be spelled. So the
  sheets that read it through another are classified again too, found by the keys of that sheet, which the graph lists by sheet.

### The same graph a walk would make

Entries are kept in the order a walk of the whole page lists them, so the cells an edit reaches are handed out in the same order.

- The sheets are in the order of `walk_page`, and the cells of a sheet in the order of its formulas.
- The inherited formulas come after a sheet's own, and the `Connect` rows after all.

The walk the index replaces is kept as a test oracle, and the tests hold the two to the same cells in the same order
([`testing.md`](testing.md)).

### What it costs

- The graph is charged as the walk charged it, each entry by the same figure, to the budget of the commit that makes it: 320 bytes
  for each reading it holds (a cell, and the cell that reads it). A page of wired shapes holds some 280 bytes a reading.
- A commit that uses a kept graph is charged the whole graph first (`ReaderIndex::held_bytes`). So a graph made within a budget is
  within it again.
- The engine's session counts what it holds of the index with its own memory (`Session::held_memory`).
- The kept graphs of all pages together may be charged `MAX_KEPT_BYTES`, 256 MiB: the graph of a page of some 80,000 wired shapes.
  Past it the graphs of other pages go first, then that of the page of the edit.
- A page whose own graph is past the cap has it made again by each edit, which asks every formula of the page. On a page of 53,000
  wired shapes, an edit that makes the graph again took about 1 s, against 0.09 s with the graph kept (release build).
- A budget that runs out while a graph is made or brought up to date leaves none.

## Readers on other pages

The graph of the reader index is made for the page an edit is on. A cell of page 2 that names a cell of page 1
(`Pages[Page-1]!Sheet.10!Width`) is in no graph of page 1.

A graph of every page is not affordable. A document of a hundred pages of twelve thousand shapes would walk and classify a million
and a half formulas to answer its first edit.

### The page links

`PageLinks` (`crates/calc/src/propagate/pages/page_links.rs`) holds, for each page, the sheets that hold a formula that names a page, and **which page names they
use** (`Designator`). A walk finds them, looking at the text of each formula and at the tree of those that may matter, a step each.

- It holds no cell and **resolves nothing**. What `Pages[Site-2]!Sheet.9!EndY` reaches is decided when it is asked, against the
  document as it is then. So a shape added before the one it names, or a page renamed, never leaves a reader reading where a shape was.
- A document of one page holds none. One whose formulas name no page holds an empty list for each page, and costs a commit a pointer
  comparison for each page.

So that no formula that can read a page is left out, the listing also holds:

- **The sheets no page holds**: the document's sheet, each style's, each master's page sheet, and the shapes of each master. They are
  kept by the allocation of what they were made for, and put right for the master or the style an edit replaced and no other.
- **The formulas an instance inherits** from a master shape that names a page. The instance's sheet is listed with the names its master
  shape holds, so the instance reads the page through the inherited formula.
- **The formulas that read at run time** (`EVALTEXT`, `EVALCELL`). Their text does not say which page they read, so a sheet that holds
  one is read as naming every page (`Named::wild`). Its run-time cells are worked out once, after the first change to a cell of any
  page (`PageLinks::wild_readers`).
- **The formulas that read the list of pages** (`PAGENAME()`, `PAGENUMBER()`, `PAGECOUNT()`, `BKGPAGENAME()`): see below.

**Each instance is charged for each name it inherits**, a place in the index of names for each. The names are shared and the places
are not, so the memory of a listing is what it is charged. A master that names thousands of pages, with thousands of instances, ends
the commit as out of memory before the index is built.

The inherited names are looked at only in a drawing in which some master shape names a page. A page's listing made before the
masters changed in that way is made again (`LinkGlobal::epoch`).

The other calls whose reads the text does not name (`LISTSHEETREF`, `CONTAINERSHEETREF` and the like) read the shapes of their own
page, which the page's own graph follows.

**The formulas that read the list of pages** have no name in their text, and no change to a cell reaches them. A page renamed, added,
taken away, moved or made a background does (`Named::list`, `PageNames`).

- A page that is only renamed gives another reading to `PAGENAME()` and `BKGPAGENAME()`.
- It does not change `PAGENUMBER()` or `PAGECOUNT()`, which read the order of the pages (`ListReads`), so the value those hold is kept.

### Sheets that name a sheet no page holds

A commit may work out a cell of the document's sheet, of a style, or of a master or its shapes. That cell is read on every page by the
sheets that name it: `TheDoc!`, `Styles!Name!`, `Masters[Name]!` (`Unpaged`, and `Target` for what a change is read through).

- The listing finds them as it finds the cells that name a page.
- They are classified for the commit when first asked (`CrossMap::make`).
- A sheet of the commit's own page is answered by that page's graph, and left out of the answer (`PageLinks::naming_unpaged`).

### Formulas a sheet inherits from a style

A cell a sheet holds as `Inh`, whose formula the chain finds on a style, is that formula worked out on the sheet.

- `StyleReach` says which styles hold a formula the listing or the graph looks at, and which styles are based on one.
- `style_given` asks a sheet for its inherited cells **only if a link of the sheet, or of its master shape, names such a style**, a
  step each. So a drawing whose styles hold none asks nothing of any sheet.
- A page's listing made before a style changed is made again (`LinkGlobal::epoch`) when a style gave a sheet such a formula before
  the change or after it.
- A sheet given another link is classified again (`index::same_formulas`).

### How the links are kept and used

`PageLinks::sync` keeps the listing up to date, whatever edits came after it was made, in the way of the reader index
(`index::replaced_in`).

- A page is looked at by pointer first. A page that is another allocation is put right by what the edit replaced.
- A replaced sheet whose formulas are as they were changes nothing in the listing.
- A page whose shapes are not the same shapes in the same places (one added, taken out or moved) is made again whole.

When a cell changes, the cells that read it on other pages are the readers in the sheets that name its page.

- Those sheets are classified when first asked, for one commit, by the classification of a page's graph (`affected::classify_sheet`).
- `CrossMap` keeps the entries that name a cell of the page.
- **No formula that names no page reads another page**, except the ones listed above.
- When the pages themselves change, `PageNames` says which names found another page, or none. `PageLinks::readers_naming` gives the
  cells that name them, and `commit_changed_across` works them out in the one commit.

A master or a style renamed, added or taken away changes the names a formula finds it by. A walk finds its readers (`PartNames`,
`crates/calc/src/eval/references/parts.rs`), as it finds a page's (`PageNames`).

**What is not followed.** A string that a cell holds and another reads **as a formula**, such as a text converted to a number, is read
where it is found.

## Sheets that take a cell

A sheet that holds no cell of its own, or holds it as `Inh`, reads what its master shape or its style chain gives it. A formula of the
sheet reads that cell by its plain name (`LineWeight*3`), and one of another sheet by the sheet's (`Sheet.10!LineWeight`).

So a change to the style's or the master's cell is a change to that cell of every sheet that takes it. No graph holds this, because
the sheet holds no formula of the cell.

- `Heirs` (`crates/calc/src/propagate/heirs.rs`) walks the sheets **once for a commit**, the first time a cell of a style or of a master's shape
  changes in it, a step for each sheet. It finds which sheets each style's chain can reach, and which page shapes stand for each master
  shape.
- Whether a sheet takes a changed cell is asked of the resolver (`takes`), a step for each sheet asked.
- A sheet that takes it is read as the sheet whose cell changed. The cells that read it are worked out on their own sheet and on every
  page that names it, and a cell the sheet holds as `Inh` is worked out itself.
- A caller that works out whole every page that takes a cell says so (`Changes::heirs_worked`, `Changes::other_pages_worked`), and the
  shapes of those pages are left to that.

## Writing the results back

`crates/calc/src/propagate/commit.rs` writes the results as cached values, through the document model's `write_batch` under the `Evaluation` origin.

### What is written

The rules are.

- A formula cell gets the evaluator's result as `V`, with its formula left exactly as it is.
- It gets its `U` when the result's kind is one a unit carries: `DATE`, `CY`, `PNT`, `NURBS`, `POLYLINE`, `MULTIDIM`, `STR` and
  `BOOL`.
- A recalculation can give a result with no such unit and write another `V` than the cell holds. It then takes away a unit of
  these that the cell had: a number under `BOOL` would read as a truth value, and under `DATE` as a date. One that writes the `V`
  the cell holds, or the first `V` of a cell that holds none, keeps the declared unit. A unit that only says how a number is shown
  stays, and an error keeps the unit. A reading takes the unit of the cell the formula is in for a value that has none, so where
  that is another cell and says a kind, the cell gets `NUM`.
- A bare number takes no unit that says a kind, such as `DATE`, from the unit the cell last held.
- It gets `E` when the formula failed.
- A cell whose result agrees with its saved value is not rewritten, so its `V` text stays as the file had it: `1.50` stays `1.50`.
  Only a stale `E` is cleared, so a second commit changes nothing.
- A cell an instance does not hold, whose inherited formula gives a result that differs from the master's saved value, is added as
  `F` `Inh` with that value. It goes in a local row and section made as files make them (`COMMIT_ADDS_DIFFERING_INHERITED_CELLS`).
  Where the result equals the source's, nothing is added, and a cell already in the file stays. The formula text is never copied down.

### What is not written

- A cell whose result is unknown: an unsupported function, a formula that does not parse, an action cell.
- A cell whose saved value is `Themed`, or a date past the year 9999.
- A cell the chain gives no formula to.
- A cell whose evaluation met the native depth limit.
- Every cell once the budget is spent.

A spent budget or the depth limit is not a result, so no `E` is put on a cell for it. A real cycle is a result (`rules::LOOP_ERROR`),
and is written.

### An elliptical arc's C and D

The `C` and `D` of an arc's row (`_ELLIPSE_THETA`, `_ELLIPSE_ECC`) are the pair the reference app saved for the arguments the file
had. The rule differs from it, raw, in 2.6% of the angles and 0.5% of the ratios.

- A commit keeps a saved pair whose rule's pair names the same ellipse (`compare::names_the_saved_ellipse`).
- A pass over the whole page that answers an edit which changed no argument of an arc (`Changes::arcs_untouched`) does not work them
  out at all. So a theme applied or a style edited does not turn the arcs of the reciprocal family
  into another curve.
- A resize writes the rule's pair, because the cells read `Width` and `Height`.

### Which cells

- `commit` and `commit_in` work out every formula cell of the document or of one page.
- `commit_in` with `Scope::Shapes` works out a part of a page: the shapes at some places of its list with their members, and with the
  first of them the page's own sheet. The parts of a page one after another write what one commit of the page writes. The evaluator
  remembers the cells of one part at a time, so an import of many shapes needs less memory.
- `commit_changed` works out the cells an edit changed and the cells that read them, transitively. `changes_between` finds the first,
  and `crates/calc/src/propagate/affected.rs` the rest. **The chain goes on from a cell only if it was written.**

The cells are written by the same rules.

### A pass over the whole page that answers an edit

When the comparison cannot follow the edit cell by cell (`Changes::whole_page`: a style, the theme, a master's cell changed), every
formula cell the page holds is worked out, as `commit_in` does. **It is measured from the document the edit started from**
(`Changes::since`).

- **The masters' cells.** Each formula cell of a master shape that an instance of the page inherits from is worked out where the edit
  changed its result, that is where it differs from its result in the document before. It is written by the rules above, so an
  instance that leaves the cell to its master reads the written value through it. A master's cell the edit did not change keeps the
  value its file saved.
- **An instance's inherited cells.** An instance is given a cell it does not hold only where the edit changed what the cell works out to
  on it. The result must also be neither its master's saved value nor what the master's own cell works out to (for "the source's"
  value after the evaluation).
- A cell the edit did not change stays as its file left it, whatever this evaluator gives for it. Examples are a cell of a size other
  than the master's that a file left to the master, and a colour this evaluator works out otherwise than the file did.

The cells worked out in the document before are charged to the commit's budget. With no document before, a pass over the whole page
gives no inherited cell to any instance and works out no master. `commit` and `commit_in` answer no edit, and give every instance its
differing cells.

### What a commit costs

- All the writes go through `Document::write_batch` in chunks, so the lookups of the document (the maps of pages, masters, styles and
  shapes) are built once for a chunk and not once for a write.
- A chunk the model refuses, such as one with a row deleted here, is written again one by one, and the refused writes are counted.
- The pending writes are held memory, accounted. Past the budget's memory, the commit stops adding and ends as
  `budget_exhausted`, and what it had gathered is still written.
- The passes of one commit share that memory: its `SETF` rounds, and the pass over the readers on other pages. A value an earlier
  pass wrote, and the document holds, is not there for a later one.
- Beyond the cells it works out, `commit_changed` costs the finding of the cells that read the ones the edit changed.
  `commit_changed_with` is given a kept reader index, so a commit costs what the edit touched. `commit_changed` makes an index for the
  commit and drops it, which costs a walk of every formula of the page.
- A kept index is charged to the commit's memory at its start, as it was when it was made. So it is within the budget a commit is
  given, and a commit whose budget cannot hold it ends as `memory_exhausted`.

### A write through a formula

`write_value` writes a number to a cell through its formula.

- A cell with `BOUND` keeps the call, and takes the written number as its first argument.
- A cell with `SETATREF` keeps its formula, and the number goes to the cell the call names, up to ten calls deep.
