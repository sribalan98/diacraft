# Architecture

This page says how DiaCraft is built: its crates and layers, the document model, the threads, and the parts that span several crates. The binding rules are in [`AGENTS.md`](../AGENTS.md). The command `cargo xtask layers` prints the layer of each crate and what it depends on, and fails on a dependency that breaks the layering.

The table lists every crate of the workspace by layer, with the description in its `Cargo.toml`. `cargo xtask layers --write` writes it, and `cargo xtask layers` fails when it is out of date.

<!-- generated: crates -->
| Layer | Crate | Description |
|---|---|---|
| L0 standalone | `diacraft-clipboard` | The system clipboard for desktop programs: one item in several formats, made on request where the system allows it, read with a size cap and a time limit, on Windows, macOS, X11 and Wayland |
| L0 | `diacraft-color` | DiaCraft colour: RGBA, theme colour slots and DrawingML-style colour transforms |
| L0 standalone | `diacraft-container` | DiaCraft container: a bounded, safe ZIP reader and writer and a bounded XML tree, shared by the VSDX and OpenDocument packages |
| L0 standalone | `diacraft-data` | Bounded tabular input for drawing wizards |
| L0 | `diacraft-formula` | DiaCraft ShapeSheet formulas: a parser and a printer for the formula language, without evaluation |
| L0 | `diacraft-geom` | DiaCraft geometry: the rows of a ShapeSheet Geometry section built into paths on kurbo |
| L0 standalone | `diacraft-help` | Offline help for an app: Help Markdown topics, help catalogs, command search ranking, a topic index, and the tables that map controls to help, all bounded and with no network |
| L0 standalone | `diacraft-i18n` | The languages DiaCraft's window is offered in: the built-in catalogs, the current language, the lookups and the choice of a language from the system's preferences, all bounded |
| L0 standalone | `diacraft-metafile` | DiaCraft metafiles: EMF, EMF+ and WMF pictures read to a display list of paths, bitmaps and text runs, with every length and count checked |
| L0 standalone | `diacraft-opc` | DiaCraft OPC: a bounded, safe reader for the zip-based Open Packaging Conventions package every .vsdx is |
| L0 standalone | `diacraft-prefs` | DiaCraft settings: the person's config.toml and the dictionary and AutoCorrect files beside it, on craft-settings, bounded and named |
| L0 standalone | `diacraft-sort` | DiaCraft's one sort: every sort of a list that is not hot goes through it, so the WebAssembly module holds one copy of the standard library's sort for them |
| test base | `diacraft-testkit-base` | DiaCraft test helpers with no DiaCraft types: a hand-written ZIP writer, seeded streams, memory and child-process probes, and the rule for a test whose program is missing |
| L0 | `diacraft-units` | DiaCraft units of measure: the unit names of the formula language and values stored in internal units |
| L1 | `diacraft-doc` | DiaCraft document model: the ShapeSheet of pages, masters, styles and shapes, and how a cell inherits |
| L1 | `diacraft-fonts` | DiaCraft fonts: the font database (system, optional craft-fonts and bundled faces), stand-ins for names that are missing, metrics, outlines and shaping |
| L2 | `diacraft-calc` | DiaCraft recalculation: an evaluator of ShapeSheet formulas over the document model, and an oracle that scores it against saved values |
| L2 | `diacraft-layout` | DiaCraft graph layout: a diagram's shapes and connectors placed as a flowchart, a hierarchy, a compact tree, a radial tree or a circle, within a budget |
| L2 | `diacraft-proof` | DiaCraft proofing: spelling checks over craft-proof with the proofing options, custom word lists and dictionary sources |
| L2 | `diacraft-route` | DiaCraft connector router: right-angle routes round boxes and other routes, found by A* over the Hanan grid within a work budget |
| L2 | `diacraft-sheetxml` | DiaCraft ShapeSheet XML codec: reads and writes the sheet, section, row and cell elements of a drawing, for the VSDX package and for the OpenDocument one |
| L2 | `diacraft-text` | DiaCraft text layout: runs with ShapeSheet character, paragraph and block formats to lines of positioned glyphs |
| L3 | `diacraft-bpmn` | DiaCraft reader of BPMN 2.0 models and their diagrams, read into plain values: pages of pools, shapes and connectors, within budgets |
| L3 | `diacraft-dot` | DiaCraft reader of Graphviz DOT graphs: the language, its labels, colours, styles and layout, read into plain values within budgets |
| L3 | `diacraft-emf` | DiaCraft EMF: a part of a page written as an Enhanced Metafile of plain EMF records (paths, pens, brushes, clips, pictures and text), within caps |
| L3 | `diacraft-graphml` | DiaCraft reader of GraphML graphs: nodes, edges, typed values and the extension that holds their looks, read into plain values within budgets |
| L3 | `diacraft-mermaid` | DiaCraft reader of Mermaid flowcharts: the header, the nodes, links, classes and styles of the text, read into plain values within limits |
| L3 | `diacraft-mxfile` | DiaCraft reader and writer of .drawio diagram files: reads a file into the ShapeSheet model within budgets, and writes whole files, stencils and labels within the reader's caps |
| L3 | `diacraft-native` | DiaCraft's own file format, .diacraft: the package (manifest, model parts, blobs stored once, state) written and read through the whole-model codec |
| L3 | `diacraft-odg` | DiaCraft OpenDocument Drawing: the .odg package (mimetype, manifest, parts), its reader into the ShapeSheet model, and an element-level comparison of two packages |
| L3 | `diacraft-pdf` | DiaCraft PDF export: a page of a document written as a vector PDF (craft-pdf, Krilla), with text as text in embedded font subsets where the face allows |
| L3 | `diacraft-pptx` | Bounded presentation writer for drawing exports |
| L3 | `diacraft-render` | DiaCraft renderer: a page of a document to premultiplied RGBA pixels (vello_cpu backend), with a budget per frame and a report of what was left out |
| L3 | `diacraft-scenejson` | Bounded scene JSON import into editable diagram cells, and the scene JSON of a page |
| L3 | `diacraft-svg` | DiaCraft SVG: a page of a document written as SVG, and pasted SVG read into editable shapes within budgets |
| L3 | `diacraft-vdx` | Bounded import of legacy XML drawings into DiaCraft's model |
| L3 | `diacraft-vsdx` | DiaCraft VSDX: reads a drawing package (.vsdx and its kin) into the ShapeSheet document model, and writes one back |
| L5 | `diacraft-engine` | DiaCraft engine: sessions, undo, the command registry and the panic guard |
| L6 | `diacraft-mcp` | DiaCraft MCP server: JSON-RPC 2.0 over stdio, driving a headless session or a running app |
| testkit | `diacraft-testkit` | DiaCraft test helpers: hostile values and ready-made documents and sessions |
| L6 | `diacraft-ui-egui` | DiaCraft egui interface: the window, its theme tokens and the control channel's side of it |
| exempt | `diacraft` | DiaCraft desktop app |
| exempt | `diacraft-cli` | DiaCraft command line: an MCP server on stdio, and headless runs of commands |
| exempt | `diacraft-stencil-gen` | Writes the pre-built stencil files that DiaCraft loads on demand and the pictures of the templates; run by `cargo xtask stencils` and `cargo xtask previews`, never shipped |
| exempt | `diacraft-web` | DiaCraft in the browser (eframe web runner, WebGPU with WebGL2 as the fallback) |
| exempt | `xtask` | DiaCraft workspace tooling: the gates behind `cargo xtask ci` and the other workspace commands |
<!-- end generated -->

## Commands and layers

Everything is a command in `crates/engine/src/cmd/`. The menus, the command line, the control channel and the MCP server reach the same registry. `cargo xtask layers` enforces the layers. [`AGENTS.md`](../AGENTS.md) holds the rules of evidence and of where code may come from.


The layer table in `xtask/src/code/layers.rs` names the crates of the workspace and no others: `cargo xtask layers` refuses a row that no crate has, so a crate brings its row with it. No crate has layer L4. There is no `diacraft-pathops`: the shape operations run on `craft-pathops` and snapping on `craft-snap`, two engines shared with the other Craft apps through craft-libs, which `diacraft-engine` uses directly.

## The document model

**A place of cells.** The cells of a sheet, a section or a row are a map by name that also holds the order its cells were read in (`crates/doc/src/sheet/order.rs`). A lookup and a walk are the map's own, by name, and a writer asks for the written order. The VSDX and `.diacraft` readers keep one list for each order a file holds and share it between the places that hold it. The order is not part of equality.

**Both formats.** The model holds the data of the VSDX and OpenDocument formats, each tagged, in `crates/doc/src/held/`. An object that can carry more has one extension slot. A held value keeps what one format has and the cells cannot say exactly, beside the stand-in cells. The format's writer uses it only while the stamp of those cells still matches, so a held value never overrides a cell.

- **The VSDX reader** (`crates/vsdx`, `held.rs` and `unheld.rs`) fills the VSDX side. Every part of a package that no field rebuilds is a `Part` of `Document::parts`. The rows no field says, the property parts and `windows.xml` are `Document::vsdx`. What each typed element has that no field reads is in its owner's slot, so nothing a read leaves out is only in the file's bytes.
- **Its charges.** All of it is charged to the read's memory budget before it is kept, except the bytes of the held parts. Those are the package's, moved into the document when the read is done. A save's check, and the read of the file a save splices into, share those bytes where an entry of the package holds them (`Package::read_knowing` of `diacraft-opc`).
- **The VSDX writer** (`crates/vsdx`, `crates/vsdx/src/write/from_model/held.rs` and `crates/vsdx/src/write/from_model/model.rs`) has two paths. A save into a file patches the file's own bytes. A model that holds anything of a VSDX package is written from the model alone, from the held parts, rows, slots and names the reader gave it.
- **The carrier** (`crates/vsdx/src/carry.rs`). Both paths carry the data of the other format: the `odf` and `native` sides of the slots, and the other format's parts and properties, are items in DiaCraft's solution part. The reader judges each item against what the file says.
- **Objects.** An `.odg` object frame can hold a compound file and a picture a VSDX file draws. Both writers write it as an embedding (`crates/vsdx/src/write/foreign/objects.rs`), and the carrier leaves out the part that went natively.
- **The `.odg` reader** (`crates/odg`, `crates/odg/src/read/kept/held.rs`, `crates/odg/src/read/kept/keep.rs` and `crates/odg/src/read/kept/odfdoc.rs`) fills the ODF side. It keeps the markup of each shape, group and page and the held values with their stamps. It also keeps the definitions, layers, styles, units, font faces, `meta.xml`, `settings.xml`, the manifest and the entries no field reads. A drawing opened from an `.odg` is saved as `.diacraft` and loses nothing the `.odg` held.

**`.diacraft`** is DiaCraft's own file format and the default for a drawing: the package of the model, with the data of VSDX and OpenDocument drawings beside the cells. [`diacraft-format.md`](diacraft-format.md) is its public specification. The whole-model codec is in `diacraft-sheetxml` (`model`), `diacraft-native` reads and writes the package, and the engine opens and saves it (`crates/engine/src/io/formats/nativefile`). A drawing is saved in its own format unless the name says another.

**A save across formats** (`crates/engine/src/io/across/`) is the target's model writer writing the model, with what the target cannot say in its carrier. In it, `across::hold` finds the macro projects and objects in the model, and `across::onto` makes the copy the writer is given. Then `across::classes` names what is carried in plain words, and `across::note` is the structured `carried` field.

## The allocator

`apps/diacraft` and `apps/diacraft-cli` set mimalloc as their global allocator (`#[global_allocator]` in each `main.rs`), for every target but `wasm32`. It is the one C library in the build, so building the two apps needs a C compiler. Opening, saving and reading again a large drawing is mostly small allocations and frees: a drawing of 12,000 shapes took 20 to 25 percent less CPU time on mimalloc than on the system's allocator.

- **What keeps the default.** The web build and the library crates keep Rust's default allocator. The engine's memory budgets count its own allocations, not the allocator's overhead, so they do not change.
- **Address space.** mimalloc reserves 1 GiB of address space, not memory, when the process first allocates. A process under `ulimit -v 3000000` has that much less to work in. So the child tests of `crates/engine`, `native`, `odg` and `container` under that limit keep the default allocator: they check peaks of the process that mimalloc moves.

## Rendering

`diacraft-render` draws a page of a drawing. It reads the value each cell saved, found through the document's resolver, and recalculates nothing. A frame runs a formula only where `crates/render/src/cells/read.rs` says: for a `Themed` marker, and for a cell that saved no value.

**Coordinates.** The walk of a page works in paper inches: the origin at the page's lower-left corner, x right and y up. A shape's cells are in drawing units, and the walk multiplies them by `PageScale` over `DrawingScale`. Line weights, text sizes and shadow offsets are on paper already. `View::to_px` takes paper inches to device pixels and flips y for a window, and `View::fit_page` makes the usual view. No grid, ruler or guide is drawn, in a frame or in an export: the window draws them over the result.

**What draws.**

- Pages and their background pages, and shapes in document order with groups, masters and omitted members put together.
- Layers, hidden and coloured.
- Geometry rows of all 15 types, with arcs, splines and rounded corners.
- Fills: solid, gradients in the four layouts, hatch and stipple. Lines: patterns, caps and joins. Shadows: simple and oblique. Line ends.
- Text, laid out by `diacraft-text` and drawn as outlines.
- Pictures, clipped to their frame. An EMF, EMF+ or WMF picture is drawn from the display list that `diacraft-metafile` reads it to.

**Targets.** The walk draws onto a `Target`, not onto pixels. The raster canvas is one target, and the SVG and PDF writers implement the same trait. So a page is read, placed, dashed, shaded and laid out once, whatever it becomes. `Renderer::draw_onto` draws a page onto any target, and `crates/render/src/output/export.rs` holds what the outputs share and the PNG.

- **Text.** A target that writes letters as text says so (`Target::wants_text`) and is offered each run. A run it cannot write as text is drawn as outlines and counted as `SkipKind::TextAsOutlines`.
- **Labels.** A target that writes what a shape says of itself (`Target::wants_labels`: its alt text, from `diacraft_doc::alt_text`, and its name) is told where each drawn shape begins and ends, members inside their group. The SVG writer makes a group of each. A raster or a recording is never asked.

**Thin lines** (a project rule). A stroke narrower than one device pixel comes out of a rasteriser as a faint grey, lighter the thinner the stroke. The reference app's published pictures draw such lines a pixel wide.

- A target that rasterises, the window or the PNG, draws a stroke under a pixel one pixel wide, in the line's full colour and transparency. `Target::min_stroke` is 1 there, and `MIN_STROKE_PX` in `canvas.rs` sets it.
- An SVG or PDF writer (`Target::min_stroke` 0) writes the true width and leaves the pixels to the reader.
- The rule covers a shape's outline, its shadow's outline, the strokes of a hollow line end, the pens of a metafile picture and the stand-in for a picture that is not drawn. It leaves the hatch marks of a fill pattern and the thickening of a made-up bold alone.
- The size of a line end and the dashes stay in weights of the line, not of the width it is drawn at. The caps' share is taken out of each mark, so a mark looks as long as the pattern says.
- A weight of 0 is one device pixel on a raster at any zoom and a quarter point in a file. PDF's zero-width line (ISO 32000-1 8.4.3.2) is not used: its width is the device's, so one file would draw a pixel on a screen and a fraction of a point on a printer.
- On screen, a thin straight run along the pixel grid is drawn on the middles of pixels, so it shows full colour on whole pixels. The weight it applies to, and the measurements behind it, are in `dash::SNAP_MAX_PX`. Every export keeps the drawing's place.

**Budgets.** Every frame has a budget (`Limits`): a time for the whole frame and one for text layout, and counts of shapes, rows, characters and the steps of the cells that are worked out. A frame that reaches one leaves out what is past it, and `Rendered::skipped` says how much. An export (`export_limits`) has a minute, and larger counts of characters and steps than a window's frame, because nothing draws later what a file leaves out. The time is read from the renderer's `Clock`, which a test can step past every deadline. The preview a save writes is drawn within `Limits::preview`: no time limit, and a budget of work charged before the work is done. So the same drawing gives the same pixels however loaded the machine is.

Glyph outlines and laid-out blocks are kept between frames, each in a table of at most 64 MiB, so panning over the same text does not pay for it again. A full table is not emptied (`caches::Kept`): it lets go of what the last two frames did not use, and lays out again only what it has no room for. Decoded pictures are kept too, at most 64 and 512 MiB (`painting::picture::Pictures`). A full cache lets go of what the frame being drawn has not used, the longest unused first. When the frame uses every picture in it, the next picture is drawn and not kept.

## Threads

The heavy work of a frame runs on the machine's cores, by `std::thread::scope` and nothing else: there is no thread pool crate, and `vello_cpu` is built without its own threads. **A frame is the same bytes at any thread count**: the pixels and the list of what it left out.

- **The count.** `Renderer::set_parallel(Parallel::with_threads(n))` sets it, and `diacraft_render::default_threads()` is what an app takes: the cores less one, between 1 and 64. `DIACRAFT_THREADS` overrides it, and 1 is the single-threaded way, the renderer's own until it is told otherwise.
- **Who sets it.** The window's render worker, the PNG export and the thumbnail of an `.odg` or `.diacraft` save. SVG and PDF are written by one thread, and the web build draws on one thread and starts none.
- **Small frames.** A frame under `Parallel::min_shapes`, 200 shapes, or under 512 by 512 pixels is drawn on one thread, where threads would cost more than they save.

**What is shared out.** The walk of a page reads the cells of every shape and is four fifths of a frame of thousands of shapes. It is cut into **shares** of neighbouring top shapes, two for each thread, each walked on a thread onto a recording (`crates/render/src/frames/par/record.rs`). The recordings are joined in order (`crates/render/src/frames/par/share.rs`). The pixels are then drawn in **bands** of rows (`par.rs`), one context for each band in the frame's own coordinates, cut off below the band. A context moved by whole pixels would round the paths differently.

**A walk in order on one thread instead.** The frame is drawn straight onto the canvas, as on one thread, when the page holds a picture or a placeholder, when the shares together reached a budget or could have, or when a share met a bug. The frame's time budget is the one thing that cannot be the same at any count: it stops the frame at a shape that depends on the machine's speed.

**Memory.**

- The shares report what they spend to one tally, and **all stop when the sum passes a budget**. What the walk may spend on cells that are worked out, and hold of them (`Allowance`: steps, 1 GiB for each of two evaluators, answers and cells kept), is cut into a part for each share. A share whose part is too small sends the page to the walk in order.
- The walk in order lets go of the cells it worked out once they take half of that memory, between two shapes. So a page of any length is worked out in it.
- The recordings are capped together at `Parallel::max_steps`: 250,000 steps, about 140 MB, or 4,000,000 pieces of path, about 220 MB, which are the outlines of some 200,000 letters. Past it the shares stop, and the walk is done in order onto a canvas, once.
- The threads of the bands hold the rows of their contexts within `Parallel::scratch_bytes`, 128 MiB, and the layers of their blurs within `Parallel::blur_pixels`, 32 million pixels.
- **Address space.** A process under `ulimit -v` draws on the threads that `diacraft_container::spare::threads_fit` allows: each thread counted at 192 MiB, in an eighth of what the limit leaves. So neither the frame nor a save after it aborts.

**A save** may use the cores too. The engine chooses the count and the writers take it as a parameter: `diacraft_vsdx::write_with_threads` and `diacraft_native::write_threads`. The count is the one a frame and an open take, from one function (`diacraft_container::par::default_threads`). The container's lane (`diacraft_container::par`) starts a worker only when a task waits and none is free, and gives the results back in the order the tasks were given. **A file saved is the same bytes at any count.**

- **What runs apart.** For VSDX, the page and master parts an edit touched are patched together, and the parts of the package are deflated on workers. For `.diacraft`, the codec makes the pages and masters of a save's first pass together, and the entries are deflated on workers while the next part is made.
- **What does not.** The check that an open would take each part runs on one thread, because an open's budget is spent from one part to the next. `.odg` and the VSDX writer from the model alone are one thread: an `.odg` splice is one `content.xml`, one deflate stream.
- **Memory.** What a worker holds is charged before it is made, to the budget the single-threaded save is held to. An entry the meter cannot afford beside those in flight waits for them. A worker that panics is an error of the save, in words, in the place of its entry.
- **Address space.** Under a limit, a save is held by the rule of a frame and an open (`diacraft_engine::threads`). That is one thread for a drawing near the edge of what a save may hold.

## Threads of an open

A file opens on the machine's cores, and **an open is the same document, report and refusal at any count of threads**. The engine chooses the count (`diacraft_engine::open_threads`), and each reader takes it in its limits (`Limits::threads`, 1 by default). The threads are the container's lane; no pool is added.

- **What runs apart.** The entries of the package are inflated on threads (`Archive::inflate_many` and `inflate_each`). Each thread reads an entry no further than the size its row states, so the bytes, the counts of work and the first error are those of one at a time. The VSDX reader parses page and master parts ahead of its turn for them and drops their trees on the threads (`crates/vsdx/src/ahead.rs`). The `.odg` and `.diacraft` readers inflate pictures on threads, held to their media budgets.
- **What does not.** **The model is built on one thread, in the order of the file.** The reader charges its budgets as it builds, and the table of what is shared charges a unit by what was read before it. A build in another order would make another model of the same memory. So an open gains the share of the read that is not the build: about 1.6 times for a `.vsdx` of many pages, 1.9 times with large pictures.
- **Memory.** A thread holds no more than the budget the single-threaded read is held to. The memory a tree parsed ahead will hold is **set aside from the budget** before the part is asked for (`SheetReader::set_aside`), at the dearest the parse can make it. What is set aside goes back to the budget only when the memory is gone: when the tree is charged by its real size, or dropped.
- **Address space.** A read holds its threads to the few that keep up with the one that builds, three ahead on the trees and eight inflating. It also holds them to an eighth of the address space left beside the read's own memory, at 192 MiB a thread (`diacraft_container::spare::threads_beside`). Under `ulimit -v 3000000` the largest drawing the budget admits is read on one thread.
- **Failure.** A thread that fails is an error in words (`read_worker_failed` for a VSDX read), never a panic of the read.

## Built-in stencils

A shipped program holds the tables of the basic set alone: Basic Shapes, Basic Flowchart Shapes and the hidden line ends. Every other built-in stencil is a `.diacraft-stencil` file that `cargo xtask stencils` writes, read when a master is asked for.

**The stencil index.** `crates/engine/stencil-index/` holds a text file for each built-in stencil and `_catalogue.tsv`, the order of the stencils. A stencil's file gives its title, folders, Quick Shapes and members, and the name, size and digest of its stencil file. It also gives the part of the file each master reads, and a line for each master. That line holds the master's names, aliases and search words, identities, sizes in both units, listing text, connection points and the Shape Data a drop adds. For the stencil hooks it adds the effect of each menu row, the dialog a drop asks for and the text a drop writes. `crates/engine/build.rs` checks the files with the engine's own reader (`crates/engine/src/stencil/catalogue/index/format.rs`) and deflates them into the program. `find_master` and the other lookups answer from them, without reading a stencil's file.

**The store** (`crates/engine/src/stencil/store.rs`). Code that puts a built-in master into a drawing calls `stencil::ensure_master` or `ensure_master_in`, which read it from the store, never a builder of the tables.

- **Tables.** The tables of every stencil outside the basic set, and the code that builds masters from them, compile only with the engine's feature `stencil-tables`. A table or family added goes under `#[cfg(feature = "stencil-tables")]`. Anything a program asks of a master that the index does not hold goes into the index or the hooks registry.
- **Records.** The shipped catalogue's descriptors are made of the index's records (`crates/engine/src/stencil/catalogue/records.rs`). A method of `MasterSpec` that the tables answered answers from the record, and tests hold the two to the same answer for every master.
- **Providers.** `Provider::Tables` serves the basic set everywhere, and every stencil in a build with `stencil-tables`. `Provider::Files` reads the stencil files of a folder, and `Provider::Fetched` is fed by the browser's page. `Provider::Missing` has no way to load a file and is never the default.
- **The folder.** A shipped program uses `Files` with the first folder of `store::candidates` that exists: `DIACRAFT_STENCILS_DIR`, then `stencils/` beside the program, then the package layouts. A build with `stencil-tables` uses it only when `DIACRAFT_STENCILS_DIR` is set. A failure is the error `stencil_unavailable`, in words.
- **The browser.** A master of a stencil whose file has not come answers `not_loaded` and changes nothing, and the store notes the request. Each frame the window asks `store::take_wanted()` and has its `StencilHost` fetch each file, at most four at once. The page's host is `apps/diacraft-web/src/stencils.rs`. `store::supply` takes the bytes after checking their size and SHA-256 against the index, and the window runs the command again.
- **Reading.** A stencil file is kept as its bytes, and a master's part is read when it is asked for (`diacraft_native::LazyPackage`). A test that counts the reading counts parts (`masters_inflated`), not files.

A test chooses a provider for the work of one thread with `store::with_provider`, and makes the files it needs with `stencil::files::build`.

**The stencil hooks** (`crates/engine/src/stencil/hooks`). Behaviour that a shape of a drawing needs of its master goes here, never into a family's table or builder, which a shipped program does not hold. A menu effect that is code is a `Handler` or a `Maker` with a `key` of its own, listed in `crates/engine/src/stencil/hooks/declared.rs`; the family's table names the constant, the index writes the key, and the registry finds the code by it. A drag law, an after-drop step or a drop rule is a module of `hooks`, keyed by the master's id. Data it needs that the index does not hold stands in the module, with a test that holds it to the family's table, master by master.

## Icons

`cargo xtask icons` imports outline icons into master data for `diacraft_engine::iconset`. Each folder of `assets/icons/` holds a pinned list, `manifest.toml`, with the release, the commit, a SHA-256 for the licence and for every file, and the outputs. The published data the engine builds its icon masters from is one `static` definition for each file, named after it: `outline/dice-5.svg` is `DICE_5` in `crates/engine/src/stencil/icon_data/tabler.rs`. A file is listed once, however many masters show it, and each master refers to its one definition with its own id, name and size.

- **The outline reader** reads `path` elements of a stroked, unfilled `svg`: no transform, clip, style, text or DTD. The one fill it reads is a dot no wider than the stroke, painted in the stroke's colour, which it reads as its outline. Elliptical arcs become cubic curves.
- **The filled reader** (`xtask/src/generators/icons/filled.rs`, `style = "filled"`) reads groups, `path`, `rect`, `circle`, `ellipse`, `text`, `tspan`, the six transforms, and paint from attributes and `style`. The list names the `paints` an icon may use, `alike` colours and a `trademark` line. Each icon is written as one area for each paint, worked out with `craft_pathops` on a box whose longer side is 1,000 units.
- **Refusals.** A changed input, a file the list does not name, a brand mark or logo, a link, and anything either reader does not read stop the command in words and keep the last output. A gradient, a clip, a mask, a filter and a part half see-through are such things.
- **Budgets.** An outline icon has at most 16 KiB, 512 XML nodes, 64 runs and 1,024 rows. A filled icon has at most 64 KiB, 2,048 nodes, 16 levels, 64 painted parts, 4,096 path elements and 4 labels, and for each paint 64 outlines and 400 rows.

The same inputs give the same bytes, and `--check` fails when a committed output is out of date. [`development.md`](development.md), "Files a command writes", says how to add an icon.

## The person's settings

One store keeps everything the person sets, for the window, the command line and the MCP server: the crate `diacraft-prefs`, on craft-settings, re-exported as `diacraft_engine::prefs`. `config.toml` has a `[section]` for each area and `schema_version = 1` first; the dictionaries and AutoCorrect lists are files beside it.

| | Linux | macOS | Windows | The web |
|---|---|---|---|---|
| `config.toml` | `$XDG_CONFIG_HOME/diacraft/` or `~/.config/diacraft/` | `~/Library/Application Support/diacraft/` | `%APPDATA%\diacraft\` (roams) | the `localStorage` key `diacraft.config`, the same TOML text |
| Custom dictionaries and AutoCorrect lists | `<config>/proofing/dictionaries/<name>.dic` and `<config>/proofing/autocorrect/<language>.tsv` | the same | the same | keys of the same names under `diacraft.proofing.`; the settings and word lists take at most 1 MiB together, and a write past that is refused in words |
| The log | `<config>/diacraft/logs/`, or `config/logs` beside the program with the `portable` marker | the same | the same | none |
| The marks of starts that are not over | `<config>/diacraft/logs/starting/` | the same | the same | none |

- **Which folder.** craft-settings' rule, first match wins: `DIACRAFT_CONFIG_DIR`, a file named `portable` next to the program (settings in `config/` beside it), then the platform's folder. The Windows `-portable.zip` ships the marker; the `.msi` and the Linux tar.gz do not, and the tar.gz's `README.txt` says how to add one.
- **No profile.** `DIACRAFT_NO_PREFS` set to anything, or a `DIACRAFT_CONFIG_DIR` set and empty, opens the profile in memory. Nothing is read or written, and the log has no file. Every test is isolated this way or with a folder of its own.
- **Programs.** A program changes the settings as the window does, in the same store. `Profile::update` returns the keys it changed. A word added or removed is merged into the file under a lock, so two programs adding words at once keep both. A save of `config.toml` merges what this program changed into the file as it is then, in the browser too, so two tabs keep each other's changes; an option both changed takes the saver's value. `diacraft-cli run` and `mcp` open the same file and keep the window's own keys as they are.
- **Types of settings.** `diacraft_engine::prefs::Prefs` is what a type of settings implements. The window's `WindowPrefs` holds the engine's sections and its own `[interface]`, such as `connection_min_gap` and `display_language`. `WindowPrefs::sanitize` brings a field with a range into it.
- **Hostile files.** `config.toml` is read up to 1 MiB. A file that is bigger, is not UTF-8, is not TOML or has more than 256 top-level keys is moved aside unread as `config.broken-<time>.toml`. In the browser such a text is copied to `diacraft.config.broken` before a save writes over it. Where a file cannot be moved, or a copy cannot be kept, the settings of the run are kept in memory only. Every list is capped and every entry checked. The files beside it are read only if they are regular files, by size first, and written whole through `craft-atomic`.
- **Nothing stops the app.** A file from a later build is shown and never written over, and a folder that cannot be written opens the profile read-only. What was wrong is said once, in the status bar and the log, or on standard error.
- **The first editing language** of a profile that has none is the system's, or the browser's on the web. A system that names no language, such as `LANG=C`, leaves the profile undecided, and the programs read `en-US` until a run under a real locale decides.
- **The list of recent drawings** is kept apart, in `recent.toml` in the platform's folder for state (`crates/prefs/src/recent/disk.rs`). It goes beside `config.toml` in portable mode and under `DIACRAFT_CONFIG_DIR`, and nowhere under `DIACRAFT_NO_PREFS`. Only the desktop window opens it.

## The window's graphics adapter

On macOS and Windows the desktop window tests a graphics adapter before it draws on it (`apps/diacraft/src/graphics.rs`). A device made as the window will make it clears a small texture and reads it back. An adapter that reads back anything else is passed over, with a warning in the log, for the next one. Linux keeps eframe's choice and makes no test.

- **Order.** macOS prefers the power-saving GPU and turns wgpu's check of indirect draws off. Windows keeps the high-performance preference and puts DirectX 12 before Vulkan for the same kind of GPU (`Rules::dx12_first_for`), so the machine's own graphics stack is tried before a Vulkan driver that may be broken.
- **Variables.** `WGPU_POWER_PREF` (`low`, `high`, `none`) sets the preference, `WGPU_ADAPTER_NAME` puts an adapter first, and `WGPU_VALIDATION_INDIRECT_CALL=1` turns the check of indirect draws back on on macOS. A `WGPU_BACKEND` the person set keeps wgpu's order.
- **A frame the system is late for.** When macOS gives the window nothing to draw on in time, the window configures its surface again and draws again (`fallback.rs`), so the screen does not keep an older picture until the next event. Linux and Windows keep eframe's answer, which waits for the next event: a hidden window there can be late for as long as it is hidden.

**A test that never returns.** A driver that crashes or blocks never returns an error, so four defences stand in `graphics.rs` and `marker.rs`:

- The log says which adapter is tested before the driver is called, and is flushed to the disk.
- A marker, `graphics-testing.<process id>.txt` in the settings folder, names the adapter and the version and is locked while the test runs. A start that finds one unlocked knows a start died testing that adapter.
- The left-out list, `graphics-left-out.txt`, takes the adapter of a dead start's marker of the same version, and every try leaves its adapters out. It holds at most 16 adapters and lasts until the version changes or the person starts `diacraft --reset-graphics`.
- Each test runs on a thread of its own, and the start gives up on it after `PROBE_GIVE_UP`, 12 seconds. A test still running then is passed over and left out of every later try.

`DIACRAFT_GPU_PROBE_FAIL=<part of an adapter's name>:<abort|hang>` makes the test of that adapter end the process or block, to try the defences on a machine whose drivers work. On Linux a run that reaches a test starts with `WGPU_BACKEND=" "`, so the software try tests `llvmpipe`.

**Tries.** A start that cannot make its window tries again in the same process (`apps/diacraft/src/fallback.rs`). Each try is one `eframe::run_native`, and a graphics error before the app was built goes on to the next.

| System | Tries, in order |
|---|---|
| Windows | the usual try, DirectX 12 alone, the software adapter (WARP), OpenGL alone, the first adapter that can show the window with no test |
| macOS | the usual try, the first adapter with no test |
| Linux | eframe's own choice, the software adapter, OpenGL alone |

The adapter the last try chose is remembered as failed for the next. Every try and failure is in the log, and the status bar says when a later try drew the window. With `WGPU_BACKEND` set to anything but blanks, the tries are the usual one and the untested adapter of that back end.

**When every try fails** (`apps/diacraft/src/failure.rs`), the start logs the failure, writes one line to standard error and, where nothing would show that line, shows a message box. The box says that DiaCraft could not start, the reason of each try, the log file's path and what to try. It is not shown when a terminal reads standard error, with `--control`, with `DIACRAFT_NO_ERROR_BOX` set, or where there is no screen. Every early exit goes through it, a caught panic too.

**Start marks** (`apps/diacraft/src/sentinel.rs`). A start leaves a mark in `starting/` in the log's folder before the window is made, locked by its process. The mark is removed when the window is ready, after its third frame begins, or when the start ends with an error the person was told. The next start reports each mark it can lock as a start that did not finish, in the log and in the status bar, and removes it once its own window is ready. A mark another process holds is left alone. Marks are a help and never a condition: a folder that cannot be made or read means no mark.

## The language tables

`crates/doc/src/lang/lcid.rs`, `names.rs`, `quotes.rs`, `scripts.rs` and `weekdays.rs` are generated and committed. Each starts with `// @generated` and names its sources, releases and licence, and `rustfmt` skips them.

- `lang::from_lcid`, `to_lcid` and `known`: the LCID numbers of the legacy XML paired with language tags.
- `english_name`: the English names of languages, scripts, regions and variants, with CLDR's own patterns.
- `quotes`: each language's quotation marks. A locale that says what its parent says is left out.
- `script_of_language`: a language's likely script.
- `first_weekday`: the day each region's week begins on. The date picker takes it from the region of the system's locale of dates.

The rules the generator applies to ICU's table are in the header of `lcid.rs` and in `xtask/src/generators/langdata.rs`. A number is read as ICU reads it, a sort-order keyword is dropped, the root and the invariant locale are no languages, and a number past 16 bits is no pair. [`development.md`](development.md), "Files a command writes", says how to regenerate them.

## The start-up splash and the build line

**The splash** (`crates/ui-egui/src/window/splash.rs`). The desktop app and the web page start the window with a popup over it: the cover with the version, the build line, the year of the commit and the licence, whose two names are links. It is 836 × 470 points on every screen, scaled down only to fit a small window, and drawn from the full cover above one pixel to the point. It goes after four seconds of the window's clock, held while the pointer is over it, and on a click outside the links or Escape, which it uses up. `DIACRAFT_NO_SPLASH` turns it off. `app.about` shows it with no timer, and a window made with `DiacraftApp::new` has none. In the web build the cover is fetched, and the four seconds begin when it comes.

**Third-party licences** (`crates/ui-egui/src/window/licenses.rs`). A link under the licence line runs `app.licenses`: a modal card with the list of `THIRD-PARTY-LICENSES.txt`, or `THIRD-PARTY-LICENSES-WEB.txt` in the web build. The desktop window carries the text built in, and the web window fetches it when the card first opens. The card lays the text out a screen of rows at a time.

**The build line** is the splash's second line, the About panel's and the `git` of `app.version`. A build script takes it from `git describe --tags --always --dirty` and the workspace version, never at run time. The work is the one file `apps/diacraft/build_info.rs`, which `apps/diacraft-cli` and `apps/diacraft-web` take with `#[path]`.

- **The line follows the version.** A describe text that names the version's tag reads as the version: `v0.2.0` is `0.2.0`, and `v0.2.0-12-gaab1664d` is `0.2.0+12.aab1664d`. An older tag or none is a development build of the version, `0.2.0-dev+aab1664d`. An uncommitted edit adds `.dirty` last, and a text that says nothing of the version is kept as it stands.
- **Sources.** `DIACRAFT_BUILD_GIT` replaces the describe text for a tree with no `.git`, such as the public export, and with neither the line is `unknown`. Git is believed only for this checkout or a linked worktree of it. The year is the commit's, then `DIACRAFT_BUILD_YEAR`, then `SOURCE_DATE_EPOCH`'s, then 2026, so a build of one commit is the same build every time. A variable that is no good is passed over.
- **Rebuilds.** A crate with the script is built again when the commit changes and not otherwise, because cargo watches `HEAD`, the branch it names and `packed-refs`. The engine and the window do not have the script, which would rebuild everything above them at every commit.

## Shared libraries

DiaCraft reuses the engines of the other Craft apps through craft-libs rather than building them again, and uses what is carved as soon as it can (owner, 2026-11-07 and 2026-11-08). Each carve follows the route `craft-pathops` set:

- a crate in craft-libs, opened as a pull request from the `intergrado` fork;
- DiaCraft depends on the fork, pinned to a pushed revision, until the pull request is accepted, then on storytold;
- no DiaCraft or the reference app names in public;
- bugs the source app shares are reported to it in one batch once the pull request is ready.

The order (owner, 2026-11-09):

| Order | Library | Drawn from | What DiaCraft gains | State |
|---|---|---|---|---|
| 0 | `craft-pathops`, path operations | VectorCraft `pathops` | Union, Combine, Fragment, Intersect, Subtract, Join, Trim, Offset and Fit Curve | Storytold's crate on `craft-geom`'s paths, with DiaCraft's limits added in the `intergrado` fork and offered upstream as storytold/craft-libs#9852 to #9857. The engine uses it for all nine operations, which the Draw and Developer tabs reach, and `diacraft-metafile` for the region clips that putting paths together cannot make. |
| — | Audit of what craft-libs already holds | craft-libs `text`, `font-*`, `cms`, `pdf` | No second carve of fonts, text or colour management | Done: keep `color`, `pdf` and the text layout |
| — | Fonts from craft-libs | craft-libs `fonts-build`, `font-catalog`, `font-store` | Fonts found where the system keeps them; an opt-in install of the free fonts that match Office's widths | Planned |
| 1 | `craft-snap`, snapping | CADCraft, FigCraft, VectorCraft, DesignCraft, PhotoCraft, PDFCraft | One snapping engine: object snaps, guides, spacing | The crate is built, and DiaCraft's commands and the window's previews use it. Its pull request is a step of its own. |
| 2 | `craft-container`, bounded zip and XML | DiaCraft `container` | A safe package layer for every app; closes a known hang in apps on the `zip` crate | Planned |
| 3 | `craft-metafile`, EMF and WMF | DiaCraft `metafile` (readers), VectorCraft `metafile` (writers) | EMF and WMF export | Planned |
| 3 | `craft-svg`, SVG import and export | VectorCraft `svg` | SVG import as pictures and shapes, a full SVG export | Planned |
| 4 | `craft-odf` and the preset shapes | DiaCraft `odg`, WordCraft and GridCraft ODF code; DeckCraft preset geometry | One ODF layer for `.odg`, `.odt`, `.ods`, `.odp`; one `ooxml-*` preset table | Planned |
| 5 | `craft-dxf` | VectorCraft `cad` (writer), CADCraft (reader) | DXF import and export | Planned |
| 5 | `craft-effects` | VectorCraft `effects` and `three-d` | Shadow, glow, soft edges, bevel, 3-D rotation | The solids are carved in the `intergrado` fork, on `craft-geom` and storytold's `craft-pathops`. DiaCraft draws 3-D rotation and bevels with them, text and lift included; the raster effects are not carved. |
| 5 | `craft-opc`, the Office package layer | DiaCraft `opc`, DeckCraft, WordCraft, GridCraft | One OPC layer for `.vsdx`, `.pptx`, `.docx`, `.xlsx` | Planned |
| 6 | A shared face and shaper crate | The font loading and shaping of eight Craft apps | One text stack across the apps | Planned, design first |

Left out as specific to an illustration app: brushes, image trace, EPS, Affinity import, the script checker, and the tool and UI layers.
