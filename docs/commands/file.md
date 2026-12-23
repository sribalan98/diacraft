# File commands

<!-- generated: commands file -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document.activate` | Switch Windows | View > Window |  | document: text, the id of the document to make the active one: drawing, or master:N for a master window (see document.list). Every command then works on that document, and the drawing is as it was when it is made active again | edit |
| `document.inspect` | Inspect Document |  |  | none | query |
| `document.list` | Documents |  |  | none | query |
| `document.run` | Run in Document |  |  | document: text, the id of the document to run the command in. It is drawing, stencil:ID for a stencil open for editing, or master:N for a master window (see document.list); command: text, the id of the command to run, which may not open, close, save or switch documents. Those are document.activate, document.run, file.new, file.open, master.edit, master.close and the stencil commands that open, close or save a stencil, which name the stencil in their own params; params: object, optional, the command's own params. The step the command makes is recorded in that document's undo history, and the active document is the one it was before | edit |
| `file.check_compatibility` | Check Compatibility | File > Info |  | path: where the drawing would be written, as file.save_as takes it (its extension says which kind of file it is). Left out, it means the drawing's own file, as file.save saves it; drop_macros: true to leave the macro project out of the file, as file.save_as takes it. It is false when left out, and given only with a path; drop_objects: true to leave the embedded objects of the other format out of the file, as file.save_as takes it. It is false when left out, and given only with a path; force: true to ask as a save with force would. Such a save writes over the drawing's own file even if something else has changed it on the disk after the drawing was opened or last saved (false when left out) | query |
| `file.export` | Export | File |  | path: where to write the picture, and its extension (.png, .svg or .pdf, in any case) says which. It may be a .drawio or .dio file, a copy of every page of the drawing as one diagram file, whose `written` field says what the file could not keep. A stencil is refused, and a macro project is left out and said there. It may be a .drawio.svg or .drawio.png, the picture of one page with that diagram file inside it. It may be an .html or .htm file, a web page: one file of inline SVG with a list of links to the pages, no script and nothing fetched, whose `pages`, `title` and `details` are below. It may be a .pptx file, a presentation: a wide slide for each page with the page's name as its title and the page as a picture under it, which takes `page` and `pages` and no other choice. An .excalidraw name writes one page as an Excalidraw scene, whose `written` field says what the file could not keep (a stencil is refused). An .excalidraw.png or .excalidraw.svg name writes the picture of that page with the scene inside it; page: the ID of the page to export. It is the first page that is not a background when left out, and it is ignored for a .drawio file, which holds every page. It is the page drawn by a .drawio.svg or .drawio.png, and the one page of a web page or a presentation, which is refused with pages; pages: for a web page or a presentation only. It is `all` (the default: every page that is not a background, in order) or a list of page ids. Each is a page of the drawing, refused with page; title: for a web page only, the title and heading of the page (the drawing's file name without its type when left out). The title of a presentation is the drawing's own, which document.set_properties sets; details: for a web page only. It is true (the default) for a closed Shape data table under each page that has shown shape data rows, false for none; dpi: pixels to the inch of a PNG. It is 96 when left out, above 0 and at most 2400, and refused for a .drawio file, a web page or a presentation; text: for an SVG, a PDF or a web page. It is `text` (the default: letters are text where the font allows it) or `outlines` (every letter as paths), refused for a .drawio file or a presentation; transparent: true for no white paper under the drawing. It is refused for a .drawio file, a web page or a presentation; compressed: true for the compressed form of a .drawio or .dio file. It is the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it, and a web page or a presentation refuses it | edit |
| `file.new` | New | File | `Cmd+N` | template: text, optional. A built-in id from template.list or a template file (.diacraft-template, .otg, .vstx or .vstm), blank when omitted; units: metric or us for a built-in or blank drawing. It defaults to the system measurement region; variant: text, optional, only with a built-in template that has variant_choices in template.list (cross_functional_flowchart). It is cross_functional (the template's own drawing), horizontal, shared_process or vertical, the last three making their lanes with a sample flowchart on them (not with wizard or sample); wizard: optional object for a built-in startup wizard. It is either {empty:true} to create its template page or {input:{...}} with the complete parameters of its diagram builder; sample: text, optional, an id from sample.list. That sample diagram is made by running its script into a drawing of its own, unsaved and with no file, in the units given (not with template or wizard) | edit |
| `file.open` | Open | File | `Cmd+F12` | path: the drawing, stencil or template file to open (.diacraft, .diacraft-stencil or .diacraft-template, DiaCraft's own, or .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm), or an OpenDocument drawing (.odg) or drawing template (.otg). The file's own type decides, not its extension. A flat drawing .fodg is read, saved back as a flat file by file.save, and saved by file.save_as as a .diacraft file, an .odg or a VSDX type, as any drawing is, but never as a .fodg. It may be a draw.io diagram (.drawio or .dio, and any file whose bytes are one, a .xml among them, and an SVG or a PNG image that holds a diagram). The bytes decide, and the window's Open dialog lists only .drawio and .dio. Such a diagram opens as a drawing of its own that has no file, clean and with nothing to undo, and the result's imported field says what the open left out, drew plainly or routed again. An opened diagram has no file of its own, and file.save_as writes it as a .drawio file too, or as a .diacraft file, an .odg or a VSDX type. Its own file is written only by a save or an export that names it. It may be a legacy XML drawing, stencil or template (.vdx, .vsx or .vtx, told by its root). That opens as a drawing of its own that has no file, and a .vsx as a stencil of its own, clean and with nothing to undo, with what the open left out in the result's imported field. No save writes these three types. It may be an SVG drawing (.svg or .svgz, told by its bytes) that holds no diagram. That opens as a drawing of its own holding it as one picture in the middle of its page, with no file, clean and with nothing to undo, the result's warnings saying why a picture shows as a placeholder. It may be a scene JSON drawing (.excalidraw or .json) or saved clipboard JSON payload, which opens as a drawing of its own with counted import notes and no source file to save over. It may be a DOT graph (.dot or .gv), a GraphML graph (.graphml) or a Mermaid flowchart (.mmd or .mermaid), each opening as a drawing of its own with editable shapes and glued connectors. It may also be a BPMN process model (.bpmn), opening as a drawing of its own with editable BPMN notation; edit_template: true to open a template file itself, to change the template. It is false when left out. A template then opens as a drawing made from it, which has no file until it is saved with file.save_as; as_copy: true to open the file as a copy (Open a copy on a recent drawing's row). The copy is a drawing of its own that holds what the file holds, has no file, is clean and has nothing to undo, and that file.save_as gives a file to, while the file itself is only read. The answer's file.as_copy is true (false when left out) | edit |
| `file.print` | Print | File | `Cmd+P` | path: where to write what would be printed, a PDF with a page for each sheet of paper (.pdf, in any case); page: the ID of one page to print. It is every page that prints when left out, or the page of a scope that names one; text: `text` or `outlines`. With `text` (the default) letters are text where the font allows it, and with `outlines` every letter is drawn as paths; color: `color` or `grayscale`. With `color` (the default) the drawing's colours print, and with `grayscale` black and white: every colour as its grey, 0.299 red + 0.587 green + 0.114 blue; scope: what to print. It is `all` (every page that prints, in file order), `current` (the page `page` names) or `view` (the part `view` of the page `page`). It may also be `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`). When it is left out `page` prints that page, and no `page` every page; view: the part of the page in view, {left, bottom, right, top}. It is in inches from the page's lower left corner, cut to the page; shapes: the IDs of the shapes to print, a member of a group printing with its group; from: the first page to print. It is counted from 1 among the pages that print; to: the last, at most their count | edit |
| `file.print_header_footer` | Read Print Header and Footer | File |  | none | query |
| `file.print_preview` | Print Preview | File |  | page: the ID of one page to look at. It is every page that prints when left out, or the page of a scope that names one; scope: what to print. It is `all` (every page that prints, in file order), `current` (the page `page` names) or `view` (the part `view` of the page `page`). It may also be `selection` (the shapes `shapes` of the page `page` and nothing else) or `custom` (the pages `from` to `to`). When it is left out `page` prints that page, and no `page` every page; view: the part of the page in view, {left, bottom, right, top}. It is in inches from the page's lower left corner, cut to the page; shapes: the IDs of the shapes to print, a member of a group printing with its group; from: the first page to print. It is counted from 1 among the pages that print; to: the last, at most their count | query |
| `file.save` | Save | File | `Cmd+S` | force: true to save over the file even if something else has changed it on the disk after the drawing was opened or last saved (false when left out). A drawing opened from an .odg is saved as an .odg (an .otg as the template it is), and a change the .odg writer does not write is refused with the reason and nothing is written. A drawing opened from a flat .fodg is saved back as a flat file, whatever the file is called. A drawing opened from a .diacraft file, or saved as one with file.save_as, is saved as a .diacraft file of the same kind (a drawing, a stencil or a template), whatever the file is called. One opened from a VSDX file is saved as that. A drawing whose own file is a .drawio or .dio (one that file.save_as wrote) is written again as that, every page, from the drawing alone, in the form (plain or compressed) that Save As chose. The result's `written` field says what the file could not keep. A file is never turned into another format by its name: a file whose name is another format's (a VSDX package called a.odg, an .odg called a.diacraft) is refused with the way out, which is file.save_as | edit |
| `file.save_as` | Save As | File | `Cmd+Shift+S` | path: where to write the drawing, and its extension says which kind of file it is. It may be .diacraft, .diacraft-stencil or .diacraft-template (DiaCraft's own format, which any drawing can be saved as, and the default for a drawing with no file). It may be .vsdx, .vsdm, .vssx, .vssm, .vstx or .vstm: a drawing opened from a VSDX file is written into that file's own parts as before. A drawing with no file and a .diacraft drawing have no VSDX file to write into, and are written from the drawing alone. It may be .odg (a drawing) or .otg (a drawing template), the OpenDocument package: a drawing opened from an .odg is written into that file's own package. A drawing with no file and a .diacraft drawing are written from the drawing alone, and a stencil is never saved as one. It may be .drawio (or .dio, its other name), every page of the drawing as one diagram file, written from the drawing alone, whose `written` field in the result says what the file could not keep. A stencil is never saved as one, and every page is written whatever is shown. It may be .drawio.svg or .drawio.png (any case), the same file inside the SVG or the PNG picture of the first page. It may be .excalidraw, one page of the drawing as an Excalidraw scene, written from the drawing alone, whose `written` field says what the file could not keep (a stencil is never saved as one). The file written becomes the drawing's own file. A drawing with a page that its .excalidraw file does not hold stays unsaved (`dirty` true), and a later file.save writes the same page again, the first when that page is gone. A drawing is saved in its own format unless this names another. A save across the VSDX and OpenDocument formats writes the file from the drawing alone, and what the type cannot say rides inside the file: the result's `carried` field says what. A flat .fodg is never offered (save the drawing as an .odg). A drawing opened from a flat .fodg is saved by this command as any drawing is, written from the drawing alone. The .fodg is left as it is, and file.save writes it back as a flat file; force: true to save over the drawing's own file. It does so even if something else has changed it on the disk after the drawing was opened or last saved (false when left out); drop_macros: true to leave the macro project out of the file. It does so when the drawing holds one and the type cannot hold it: a VSDX type that allows no macros (.vsdx, .vssx or .vstx, whatever language the project is in), or a file of the other format. It is false when left out: a save to a type that cannot hold the project is refused, and nothing is written. A Save As that leaves it out leaves it out of every file.save into that file after it, and the drawing keeps it; drop_objects: true to leave the embedded objects of the other format out of the file. Each shape that showed one shows its picture, and the drawing still holds them. It is false when left out, and the objects are then written where the type can hold them and ride in the file where it cannot. A Save As that leaves them out leaves them out of every file.save into that file after it. The result's `carried` says what the file carries. A .drawio file holds each object as its picture whatever this says, and no macro project. So a drawing with one is saved as it only with drop_macros; compressed: true for the compressed form of a .drawio or .dio file. It is the same for the file inside a .drawio.svg or .drawio.png (false when left out: plain). Another type takes no form from it; page: for an .excalidraw file only, the ID of the page it holds (the first page that is not a background when left out) | edit |
| `file.set_print_header_footer` | Edit Print Header and Footer | File |  | header_left: text, optional, the left text of a printed header (empty clears it, as with the other five texts); header_center: text, optional, the centre header text; header_right: text, optional, the right header text; footer_left: text, optional. The left footer text; footer_center: text, optional, the centre footer text; footer_right: text, optional, the right footer text; header_margin: number, optional. The distance from the top of the paper in inches; footer_margin: number, optional, the distance from the bottom of the paper in inches; font_family: text, optional. The shared font family (empty for the default); font_points: whole number, optional, the shared font size in points; bold: true or false, optional. Use the bold face; italic: true or false, optional, use the italic face; color: text, optional, the text colour as #rrggbb | edit |
| `file.status` | File Status | File |  | none | query |
| `report.export` | Export Shape Report to CSV | Review > Reports |  | report: text, the id of a report that report.list gives or its name in any letter case, as report.run reads it; path: text, the file to write, whose name must end in .csv in any letter case. Another type is refused before anything is read, and so is the drawing's own file, and the file is written whole or not at all; scope: text, optional. With page (the default) it reads one page, and with all every foreground page in order with a Page column first and no background page; page: whole number, optional, only with scope page. The id of the page read (default: the first page that is not a background); separator: text, optional, comma (the default), semicolon or tab. Answers {report, name, path, bytes, scope, pages, matched, rows, read, cut, notes, message}. Its bytes is the file's size, pages the pages read and matched the shapes of the report's class. Its rows are the records written under a heading record (for inventory one for each kind of shape, and with scope all one for each page and kind). Its read is the shapes the scan read, and cut whether a cap stopped it (at most 20000 shapes read on a page and 200000 in all, 100000 records and 64 MiB). Its notes are the caps met, the fields that got a quote before them because a spreadsheet would run them and the fields cut at 32767 characters, never written into the file. The columns are report.run's, so the heading of a process list's file starts with Displayed Text. A run that matches nothing answers matched 0 and message (inventory's goes on to say what it counts when the scan read shapes) and writes no file. It changes nothing in the drawing and records no undo step | edit |
| `report.list` | List Shape Reports | Review > Reports |  | none | query |
| `report.run` | Run Shape Report | Review > Reports |  | report: text, the id of a report that report.list gives (inventory, door-schedule, window-schedule, space-report, asset-report, move-report, equipment-list, pipeline-list, valve-list or instrument-list) or its name in any letter case; page: whole number, optional. The id of the page read (default: the first page that is not a background); place: true or false, optional. Whether the table is placed on the page as well, as one undo step (default false); at: array of two numbers, optional, with place. It is where the table's centre goes, in inches from the page's left edge and from its bottom edge (default: the page's centre). Answers {report, name, page, matched, columns, rows, read, cut, notes, message, id, width, height}. Its matched is the shapes of the report's class, and columns {key, label} in order. Each list's first column, Displayed Text, is always there, and in the equipment, pipeline and instrument lists it holds the shape's tag where the shape has no text. Its rows are the cells of each match as plain text, at most 500 rows of at most 16 columns and 160 characters a cell. For inventory there is one row for each master's name with how many shapes of it the page holds, in name order. The connectors of the Connector tool are in the row Dynamic connector, the shapes with no master's name are left out, and matched is the shapes counted. Its read is the shapes the scan read (at most 20000, top-level shapes and members), and cut whether a cap stopped it. With place it adds the table's id and its size in inches. A run that matches nothing answers matched 0 and message (inventory's goes on to say what it counts when the scan read shapes), places nothing and records no undo step | edit |
| `sample.list` | Sample Diagrams | File > New |  | none | query |
| `template.list` | Templates | File > New |  | query: text, optional, at most 128 characters. Each word must start a word of the template's name, category, ID, description or keywords, ignoring case and accents. Omit it or use empty text for the full catalogue. | query |
<!-- end generated -->

## Results

| Command | Answer |
|---|---|
| `document.activate` | `{document, switched}`. No undo step, and no document changed. `switched` is false for the document that is active already. A call that would change the active document is refused inside a batch. A stencil is never the active document: it has no page to show. |
| `document.inspect` | `{title, version, pages: [{id, name, background}], history: {undo, redo}}`, the pages in the order they are numbered: the foreground pages first, then the background pages, each in the file's order. It includes `source_template` (ID and units) when the extended properties record a known template filename. |
| `document.list` | `{active, documents}`, each document `{id, kind, title, active, unsaved}`, and for a master window `owner` and `master` (the master's `ID`). The drawing is first, and with no drawing open `active` is null. |
| `document.run` | `{document, command, result}`, `result` being the command's own answer. The document is active for the call only, a failure included, and the command's undo step is recorded in that document. |
| `file.check_compatibility` | `{writer, format, variant, carried, checked, bytes}`: what the save would write, made in memory and not written. The writer is `diacraft`, `vsdx_model`, `odg_model`, `vsdx_splice`, `odg_splice`, `drawio_model` or `excalidraw_model`. It fails as the save would, in the same words, and changes nothing. |
| `file.export` | `{format, page: {id, name}, width, height, bytes, skipped: [{kind, count, first}]}` for a picture, in the format's own units. A draw.io name answers, a web page, and a presentation. |
| `file.new` | The drawing as `document.inspect` gives it, with `template` (`{id, name, builtin: true, units}`, and `variant` when one was asked for), `stencils` (`{open, ignored}`) and `warnings`. A template file adds `file`. A sample adds `sample` (`{id, name}`). |
| `file.open` | The drawing as `document.inspect` gives it, with `file`: `{variant, bytes, warnings, warning_count, skipped_count, diacraft}`, and `stencils` when the file's list opened any. `diacraft` is `{state: "absent"}`, `{state: "loaded", version, children}` or `{state: "unreadable", why}`. |
| `file.print` | `file.print_preview`'s answer, with `bytes` and `skipped` added. It writes the PDF a printer would be given, a page for each sheet, and changes nothing in the drawing. |
| `file.print_header_footer` | `header` and `footer`, three stored texts each (left, centre, right); `header_margin` and `footer_margin` in paper inches; `font_family`, `font_points`, `bold`, `italic` and `color`. |
| `file.print_preview` | `{sheet_count, pages: [{page: {id, name}, paper: {kind, name, known, width, height}, orientation, sheet, printable, page_size, scale, across, down, sheets: [{number, column, row}]}], jobs: [{first, sheets, paper}]}`, sizes in inches. A print the drawing cannot have is an error in words. |
| `file.save` | As `file.save_as` answers for the drawing's own file and type. An `.odg` answers, a `.diacraft` file, and a draw.io file. |
| `file.save_as` | For a VSDX type `{bytes, variant, dirty: false, parts: {kept, rewritten, added, removed}, warnings, warning_count, carried, checked}`: `carried`, and `checked`. The other formats answer as their rules say. |
| `file.set_print_header_footer` | The answer of `file.print_header_footer`. One undo step. |
| `file.status` | `{dirty, has_file, format, variant, kind}`. |
| `report.export` | `{report, name, path, bytes, scope, pages, matched, rows, read, cut, notes, message?}`. It writes the CSV file whole or not at all, changes nothing in the drawing, and is no undo step. A run that matches nothing writes no file and says `No shape on the page matches the report "<name>", so no file was written.` |
| `report.list` | `{reports: [{id, name, description, provisional, columns: [{key, label}]}], caps: {shapes, rows, columns, cell_chars}}`, the ten in the dialog's order, Inventory first. A query. |
| `report.run` | `{report, name, page, matched, columns, rows, read, cut, notes?, message?, id?, width?, height?}`. With `place: true` the table is placed as one undo step, and the answer adds its `id` and size in inches. A run that matches nothing answers `matched: 0` and `message`, places nothing, and records no undo step. |
| `sample.list` | `{samples: [{id, name, description, stencils: [{id, name}]}]}`, in the order of the gallery. The scripts are not run. |
| `template.list` | The matching entries whose stencils have shipped, their categories and the ordered Featured IDs. Each entry has its default page, theme and stencils, its `variants` (the units), a `starts` entry per unit (pages, paper size in inches, stencil IDs), and `variant_choices` where it has kinds. |

## Saving

- **A file changed on the disk is not replaced without `force`.** The session records the size and modified time of the file
  it read or wrote. `file.save`, and `file.save_as` onto the drawing's own file, compare them with the file before they
  write. If they differ, the command fails with an error that says so and names `force`, writes nothing, and leaves the
  drawing as it was. `{"force": true}` saves anyway. A file that has gone from the disk is written again. A save as another file
  is not compared.
- Our rule. In the window that error is a question: Overwrite (the same command with `force`), Save As, or
  Cancel. A save that was to be followed by `file.new`, `file.open` or the close is followed only when the file is written.
- Our rule. While a file is being read, the window takes no edits from the person. A program on the control
  channel is not held: what it changes is replaced when the file arrives, as any `file.open` replaces the document.
- **A link is resolved when the drawing is opened.** A drawing opened or saved through a link writes the file the link led
  to then. `file.save` and `file.save_as` judge the extension of the file that would be written. `file.save` of a file
  opened from a name with another extension is an error, and `file.save_as` names the kind of file.
- Our rule. A save of a VSDX type reads the file it made back to check it, a page at a time. A shape the file says as
  the drawing does is the drawing's own as soon as its page is read. Beside what the session holds, the save so holds the file's
  parts, and its largest page as XML and as shapes. All of it and 150 MiB for the program may come to 2,883 MiB.
  - **A file whose shapes differ from the drawing's holds more**, and is not kept when that passes the same figure.
  - **The session holds a drawing it saved once.** The model the file reads as is kept for the next save to compare with. It
    shares each page, master, style sheet and shape that equals the drawing's own.
  - **A save with no room lets go of what the session keeps beside the drawing, the least that makes the room.** First these are
    the undo and redo steps. Then it is the model of the file as well, and the file is written whole from the drawing.
  - The first of the answer's `warnings` say which was let go of, and that the file was written whole.
  - Nothing is let go of when that would not make the room. A stencil, and a drawing that stands on an `.odg`, let go of the
    steps alone.
  - `file.check_compatibility` lets go of nothing. It is refused, in words that say the save itself has the room.
- Our rule. A drawing that one type of file refuses for its size is saved as another. The refusal begins with the
  types that take the drawing: "the drawing is too large for this type of file, so save it as a .vsdx file or a .diacraft
  file (Save As)". The cause follows. A stencil, a template and a drawing with macros are named the types of their kind. When no type
  takes the drawing, the refusal names none.
- **The six VSDX types.** A file is a drawing, a stencil or a template, with macros allowed or not, by the content type of
  its document part and not by its extension. `file.save` keeps the type the package has, and `file.save_as` takes the type
  from the extension.
  - **A template opens as a drawing made from it** (`file.open` without `edit_template`). The session keeps no file's bytes
    and no path, so `file.save` is an error that says to use `file.save_as`, and `file.status` says `has_file: false`. The
    drawing is unsaved from its first edit, and the template on the disk is never written. The drawing's creation date is
    the time it is made. `file.open {edit_template: true}` opens the template itself.
  - A Save As between the types rewrites the document part's content type and keeps every other part. A drawing or template
    saved as a stencil keeps its pages and says so in `warnings`. A stencil saved as a drawing or a template gets an empty
    page part for each page that had none.
- **Macros are bytes.** The VBA project of a `.vsdm`, `.vssm` or `.vstm`, with its signature parts, is kept by every save,
  never run and never read.
  - Saving a file that holds one as `.vsdx`, `.vssx` or `.vstx` fails with an error that names the two choices, and writes
    nothing. `file.save_as {drop_macros: true}` leaves the project out of the file with every relationship to it, names its
    parts in `warnings`, and counts them in `macros_dropped`. The drawing keeps its file, so the macro file is untouched.
  - A part named as a part of a project is treated as one, whether or not the file calls it one
    ([`diacraft-format.md`](../diacraft-format.md) 7.3).
  - The window shows that refusal as the card "Leave the macros out?", and Save without runs `file.save_as` again with
    `drop_macros`. A program gets the error and no card. `file.save` keeps the type and is never refused for macros, and no
    save is refused for an embedded object.

### What a VSDX save writes

- Our rule. A save of a VSDX stencil writes the stencil's own title as `dc:title`. A title a person or a
  file gave is kept by every save. `Untitled`, or a blank title, is no name: a stencil made by a first save or a Save As is
  written with no `dc:title` element, and no name is made up from the file's. A save into the drawing's own file leaves the
  title that file holds.
- Our rule. A master's `Prompt` stays exactly as it is, the empty one too. A save of a VSDX stencil that
  writes the file anew or changes it gives every master that has none, in this order:
  - the `Prompt` the drawing's file holds for it, matched by identity, names and place;
  - else the alt-text description of its one top-level shape (`master.alt_text`, at most 32,768 characters);
  - else its own `Name`, or its `NameU`.

  A save with no change writes the file as it was. A drawing saved as a drawing or a template gets no prompt. The title, the
  prompts and the absence of Quick Shapes are the file's alone: a stencil save does not change the drawing in the session.
- Our rule. A stencil file has no place for Quick Shapes, so a save of a VSDX stencil leaves DiaCraft's
  `quick_shapes` data out of the file, and only that. A stencil opened again has no choice of its own.
- Our rule. The display names of the built-in stencils and masters come from one table keyed by their
  stable ids, which translations read.
- **A row an instance holds of its own is saved with its type.** After a size change, an instance holds the `X` or `Y` of a
  `Geometry` row as `F="Inh"` with the result of the change. The row has its `IX` and the `T` of the master's row (`LineTo`,
  `MoveTo`, ...). The rows a write makes go in the order of their `IX`. A `Connection` row is left as the master has it.
- Our rule. The root style of a VSDX file DiaCraft writes states what the renderer assumes for a cell no row
  holds.
  - The root of a drawing made by `file.new` holds a `Paragraph` row 0: `HorzAlign` 1, `SpLine` -1.2, `BulletFontSize` -1,
    the rest 0 or empty. It holds the nine cells of the text block: `DefaultTabStop` 0.5, and `TextBkgnd`,
    `TextBkgndTrans` and `TextDirection` 0, beside the margins and `VerticalAlign`.
  - It holds the cells of the first `Character` row: `FontScale` 1, `ComplexScriptSize` -1 and the cells that are 0. The root
    states no face and no language. `TextPosAfterBullet` and `ColorTrans` are left out, as a reader takes them as 0.
  - A Save As to a VSDX type of a drawing that came from no VSDX file adds to its root the cells whose absence a reader
    reads as another value, and only those. A cell the root holds is never changed.
  - A drawing read from a VSDX file keeps the root it has in every save. The `.odg` writer takes a `ComplexScriptSize` of -1
    as no attribute.
- Our rule. A `Character` or `Paragraph` row past the first that DiaCraft makes holds every cell
  In its section, so a reader of the file and the renderer read one value.
  - The 12 cells of `Character` are `Size`, `Color`, `Style`, `Case`, `Pos`, `FontScale`, `Letterspace`, `DblUnderline`,
    `Overline`, `Strikethru`, `DoubleStrikethrough` and `ComplexScriptSize`. The 12 of `Paragraph` are `Bullet`,
    `BulletFont`, `BulletFontSize`, `BulletStr`, `Flags`, `HorzAlign`, `IndFirst`, `IndLeft`, `IndRight`, `SpAfter`,
    `SpBefore` and `SpLine`.
  - A Save As to a VSDX type completes the rows of a drawing whose rows are DiaCraft's to state: one that came from no VSDX
    package. The value is what the drawing's own reading says. A paragraph of an `.odg` that states no alignment is
    left-aligned (`HorzAlign` 0).
  - The held styles of an `.odg` stand beside the completed rows, so the `.odg` written back says what the source said.
  - A drawing that came from a VSDX package keeps the file's own rows on every route. A save into a file leaves the rows it
    holds as they are, and a save with no edit writes the same bytes.
- Our rule. Every VSDX writer writes a language cell as the tag alone (`<Cell N="LangID" V="fr-FR"/>`), with
  no formula and no unit: `LangID` and `DocLangID` under a sheet, and the `LangID` of a `Character` or `Property` row.
  - A formula that is no string is written with its unit. A cell the file already holds, a number a file holds (read as the
    language it pairs with), and an `Annotation` row's `LangID` are left as they are.
  - The session's cell is not changed by a save: `.diacraft` holds the typed formula whole, and an `.odg` says the language
    in `fo:language` and `fo:country`.
- Our rule, beside. The `Value` of a `User` or `Field` row that reads as a text says the unit `STR`
  in the VSDX files DiaCraft writes, and no other cell does.
  - A number, an empty value, a colour, `Themed` and a cell that says a unit already are left as they are. A `Property`
    row's `Value` is typed by its `Type`. A `Field` row whose `Type` is not 0 is typed by it and left as it is.
  - A save into a file gives the unit only to a text the file does not hold, so another program's cells stay as they were.
  - A drawing never saved and a Save As from `.diacraft` or `.odg` give the unit in a drawing whose units are DiaCraft's to
    state: one that came from no VSDX package, or from one whose properties name DiaCraft. The drawing becomes what the file
    reads as.
- **How much a file holds.** One page of a VSDX file holds about 1,570 Tasks of the BPMN stencil.
  - The limit is on the XML elements and attributes of a file: 6,000,000 in one page and 12,000,000 in the file. The save and the
    open have the same limits.
  - The file writes every shape whole, however many are alike. A Task is 12 shapes and 3,819 elements and attributes, because it
    holds the geometry of every mark it can show.
  - A save past the limit writes nothing and says "the drawing could not be saved: … more items in one page or master part than a
    read of the file takes". An open past it says "this file is too big to open safely (xml_too_complex)".
  - A `.diacraft` file keeps such a drawing, because it writes what is alike once. 5,000 Tasks on one page are a file of 480 KB.

## Opening other formats

`file.open {path}` reads the formats below as a drawing made from the file and not tied to it.

- **What every import shares.** The drawing is clean, with an empty undo history and no file, and is named after the file's
  stem. The result has `file.variant`, `file.form`, `file.new_from_import: true` and the `imported` report. Each class of
  `imported` starts with the format's prefix and counts one kind of thing that was approximated or left out.
- **A refusal leaves the session as it was**, with words that say why and, for a text format, the line. The command line's
  `convert` and `export` print the classes and their counts, without the cases, which may be text of the file.
- **Save** points the person to `file.save_as`, and the source is never overwritten.

### Excalidraw scenes

- `file.open` knows a scene or a saved clipboard JSON by its contents, `.excalidraw` and `.json` files among them. The result
  has `file.variant: "excalidraw"` and `file.form` `scene` or `clipboard`. The drawing has one foreground page. A stored page
  colour may add a background page. Each shape keeps its element's `id` and whole-number `seed` in the `User` rows
  `excalidraw_id` and `excalidraw_seed`.
- Shapes, text, groups, connected paths and labels, freehand and the supported embedded pictures stay editable.
  - Damaged or unusual input is repaired as the source editor repairs it, and each repair is counted. A repair mends no
    `elements`, a missing or repeated id, or a missing position or size. It also mends a negative size, a line with fewer
    than two points, a label position outside 0 to 1, or a text two shapes list.
  - An element of an unknown type is left out and counted. A locked element gets every lock, selection included.
  - The look follows the source editor's rules: CSS colours and their alpha, a 2 px stroke, each font's line height, the
    width of a freehand stroke, closed and filled loops, rounded corners and part ellipses. Older files' `strokeSharpness`
    and `font` are read. Only an arrow's bindings glue. No router runs.
  - The drawing is worked out before the open drawing is replaced, so a refusal keeps its document and history. Frame
    clipping, binding movement and other differences of look are counted. [The mapping](../scene-json-import.md) lists the
    fields and limits.
- `file.save_as {path, page}` with a name that ends in `.excalidraw` writes one page: the one `page`
  names (the window gives the page on view), or the first that is not a background, with the background pages it shows. The
  answer has `format` and `variant` `excalidraw`, `page {id, name}`, `elements`, `written` and `dirty`. The file becomes the
  drawing's own. `page` with any other type is refused. A stencil is refused, and a drawing with a macro project is saved
  only with `drop_macros`.
- `file.save` writes the page the Save As wrote, whole, or the first that is not a background when
  that page was deleted.
- While the drawing has a page its file does not hold, it stays unsaved (`dirty` true in the answer and
  in `file.status`), so closing it asks. The card names the reason and offers Save As. The mark goes when those pages are
  deleted and the drawing is saved, or when it is saved as a type that holds every page.
- `file.export` writes the same scene as a copy. The copies `.excalidraw.png` and `.excalidraw.svg` are
  DiaCraft's picture of the page with the scene inside: in the PNG's first text chunk after `IHDR`, or in a `metadata` element that is
  the first child of the SVG's root. The keys `dpi` and `transparent` go with the PNG, `text` and `transparent` with the SVG, and none
  with the scene alone.
- `written` is the field a `.drawio` write answers, with `scene` true. Shapes on hidden layers are left out and
  counted (`excalidraw_write_hidden_left_out`).
- The scene is held to the reader's own budgets and read back in memory before anything is written. A
  scene DiaCraft could not open again is refused (`this page is too big to save safely (<class>): <words>`), and the file
  that was there stays.
- **How a shape is written.** A shape whose one outline is its box, an ellipse that fills it, or the diamond of its sides'
  middles is that element. Any other outline is a `line` for each figure, in a group.
  - A 1-D shape is an `arrow` when it has a line end or an end glued to something the file can hold, and a `line` otherwise.
    A route's line jumps are not drawn.
  - A text whose block is in the middle of its shape, level with it and no larger, is bound to it. So is a label shape tied
    to a box or an arrow that has no text of its own. Any other text is free, in a group with its shape.
  - An element opened from a scene gets its own `id` and `seed` back, and nothing else of it.

### DOT graphs

`file.open` reads a Graphviz DOT file whose name ends in `.dot` or `.gv`, after every reader that knows its files by their
bytes has passed on it. The result has `file.variant: "dot"` and `file.form: "text"`, one page, and the prefix `dot_`.

- **Nodes** are shapes in the file's order, with ids from 1, named after the node when the drawing can hold the name. Each
  has its own outline (box, ellipse or diamond) and four connection points. A corner a port names is added as a point.
- **Edges** are connectors, each end glued to the whole shape, or to the point of a compass port.
  - A loop goes from the node's right side round to its top, unless an end names a port: that end stays at the port, and the
    other takes the first free side. A loop whose two ends name one port, with no path in the file, moves its end to the first
    free side (top, right, bottom, left), counted as `dot_loop_port_moved`.
  - Of the edges between the same two ends with no path, the first is routed. The others run on either side of it in turn,
    up to 64 of them (`ConFixedCode` 1). A label stands upright.
- **Layout.** With a `bb` on the graph and a `pos` on every node, places and sizes are the file's, and an edge's `pos` is its
  path, held as drawn by hand (`ConFixedCode` 3). Any other graph is laid out by `page.relayout`'s flowchart style, and the
  page is fitted round it.
  - The space between ranks is `ranksep`, or more where an edge's label needs it, with room for the marks at both ends.
  - Where the page would pass its limits, the space is `ranksep`. A graph past the limits of a layout stays in rows, and
    the report says why.
- **Text** is measured, and a shape grows round its label unless `fixedsize` says otherwise. A node with no label, or with
  `\N` alone, shows its name, in which `\n`, `\l` and `\r` end a line. An edge label that keeps the file's path stands with
  its middle at `lp`, or half way along the path on a white ground.
- **Limits.** A file holds at most 16 MiB, 8,192 nodes and 16,384 edges.

### GraphML graphs

`file.open` reads a file whose name ends in `.graphml`, after every reader that knows its files by their bytes. The result
has `file.variant: "graphml"`, `file.form: "text"` and the prefix `graphml_`. Each graph at the top of the file is a page,
named after the graph when there are several.

- **Nodes** are shapes in the file's order, with ids from 1, named after the node's id. The outline, line, fill and label are
  the file's drawing extension's, else those of a shape drawn in DiaCraft. The label is the look's own, else the key called
  `label` (or `name`), else the id. A label beside or under its node stands there.
- **Groups** are containers that keep the file's size, with the label at the top and the nodes inside as members. A closed
  group is drawn open and counted. A node that holds a graph and is no group has no frame.
- **Edges** are connectors. An edge with a path keeps it as drawn by hand (`ConFixedCode` 3), and its ends are where the path
  meets each node's outline.
  - An end away from the middle of its node is glued to a connection point there: one of the node's four within half a unit,
    else a point added, up to 256. Any other end is glued to the whole shape.
  - An edge with no path is routed, and edges between the same two ends are drawn beside each other.
- **Data** is Shape Data: a row for each key the node or edge has a value or a default for, as text, a number or a Boolean.
  A whole number a drawing cannot hold exactly stays text.
- **Layout.** When every node has a place, the file's is kept at 72 units to the inch. Any other graph is laid out down the
  page by the flowchart style, a group at a time from the innermost.
- **Limits.** A file holds at most 16 MiB, 128 graphs at the top, graphs 32 deep, 8,192 nodes and 16,384 edges. A document
  type or an entity is refused, and nothing the file names is opened. A compressed `.graphmlz` file is refused in words.

### BPMN models

`file.open` reads a BPMN 2.0 model whose name ends in `.bpmn`. The result has `file.variant: "bpmn"`, `file.form: "xml"` and
the prefix `bpmn_`.

- **Pages.** Each diagram of the file is a page with its name, at most 128. A file with no diagram is one page with all its
  processes.
- **Units.** A diagram's `resolution` from 1 to 10,000 says how many units make an inch. Any other value, or none, is read as
  96. The report names the number used.
- **Shapes** are instances of the BPMN Shapes masters, at the file's places and sizes. Their Shape Data holds the kind, the
  markers, the id, the name and the documentation. An event on the edge of an activity is a shape of its own that does not
  move with it.
- **Pools** hold their lanes, and the lanes their shapes. Where lanes hold lanes, the innermost are the pool's. Lanes with no
  pool get one. A pool with no process is as long as the longest pool of the page.
- **Connectors** are glued to the shapes they join, with the file's bends, else routed.
- **Layout.** A model with no diagram is laid out. With no pool and no lanes, the flowchart style runs from left to right.
  With them, each step stands in its lane, in the column its place in the flow gives.
- **Limits.** A file holds at most 16 MiB, 5,000 shapes, 8,000 connectors and 256 pools of at most 128 lanes. A file with a
  document type declaration is refused.
- **Memory.** Shapes of one kind and one size share their paths, so a file of 5,000 shapes and 8,000 connectors opens. A file
  whose 5,000 tasks all differ in size needs more memory than an open has, and is refused before a shape is made; 4,200 such
  tasks open.

### Mermaid flowcharts

`file.open` reads a Mermaid flowchart whose name ends in `.mmd` or `.mermaid`. The result has `file.variant: "mermaid"`,
`file.form: "text"` and the prefix `mermaid_`. Another type of Mermaid diagram is refused by its name.

- `edit.paste_external` pastes a text as the same shapes when its first line is a flowchart's header (`flowchart`, `graph`
  or `flowchart-elk`, then a direction or nothing). Front matter, directives, comments and blank lines before it are passed
  over. Any other text is pasted as text. A flowchart that cannot be read pastes nothing.
- **Nodes** are instances of Basic Flowchart and Basic Shapes. Five outlines no master has, and a block of text, are shapes of
  their own. Each is as large as its label needs. Letters are 8 points unless a style says otherwise.
- **Labels** keep their lines (`<br>`, a line end and `\n`). `#35;` and `#quot;` are characters. Markdown marks are taken
  off. Other HTML tags and icon names stay as text.
- **Connectors** are glued to the whole shapes. Dotted, thick and invisible links and their end marks are cells of the
  connector. A link's length is not used.
- **Styles.** `classDef`, `class`, `:::`, `style` and `linkStyle` give fill, line, line width, dashes, text colour, size, bold
  and italic. Any other property is counted.
- **Layout.** The flowchart style runs in the header's direction, 0.52 in between nodes and ranks, with right-angle
  connectors with curved bends. Subgraphs give their nodes with no frame, and a link to a subgraph is not drawn.
- **Nothing runs.** Click actions, pictures, icons and settings are counted and never run, fetched or applied.
- **Limits.** A text holds at most 1 MiB, 10,000 nodes, 10,000 links and 32 levels of subgraphs. A label is cut at 8,192
  characters.

### Legacy XML drawings

`file.open` opens a drawing (`.vdx`), a stencil (`.vsx`) or a template (`.vtx`) of the legacy XML format.

- **What opens.** The file's root says it is this format, whatever its name. The extension says the type: a `.vsx` opens as
  a stencil, any other as a drawing. The result has `file.variant` (`vdx`, `vsx` or `vtx`), `file.kind` and `file.form:
  "xml"`. A file named as one of the three that is none is refused in words.
- **What is kept.** Pages, backgrounds, layers, shapes, groups, masters and their icons, styles, colours, fonts, connections,
  text, and the cells of every section with their formulas, units and values. Pictures are kept by what their bytes are: PNG,
  JPEG, GIF, TIFF, BMP and enhanced metafiles.
- **What is left out** is counted, and `file.warnings` says the same in words. Macros are never run or kept. Windows
  metafiles, embedded objects and ink are not shown, and the shape keeps its frame, cells and text. Print settings, event
  lists, data connections and add-on data are dropped.
- **Saving.** Nothing writes the three types. `file.save_as` writes the types its `path` parameter lists. A stencil saves as a
  stencil type or as a drawing.
- **Limits.** A file is refused past 64 MiB, 4,000,000 XML items, 2,000,000 cells, 500,000 shapes, 200 nested elements or 64
  nested groups. An attribute holds at most 1 MiB, and a text past 1 MiB is cut and counted. A document type or an entity is
  refused. Damage is told with its line and column.

## `.diacraft` files and saves across formats

`file.open` reads DiaCraft's own format, and `file.save` and `file.save_as` write it. [The format page](../diacraft-format.md)
describes the file.

- Which types a Save As writes is the engine's to say. The window's Save dialog asks the engine and lists
  those types, and its Open dialog lists DiaCraft drawings first.
  - A `.diacraft-template` opens as an unnamed drawing made from it (`file.open` without `edit_template`, or `file.new
    {template: path}`). The template's identifier ledger still stands, the stencils it names are open, and the template on
    the disk is never written. `file.open {edit_template: true}` opens the template itself, and a save writes it with the
    built-in stencils open at that moment.
  - A `.diacraft-stencil` opens as a drawing with `file.open`, and `stencil.open {path}` reads it as a stencil. A `.diacraft`
    drawing or template given to `stencil.open` is refused by its content, not its name.
- The bytes decide, in this order: DiaCraft's own package, then the OpenDocument package, then draw.io and
  scene JSON, then VSDX. No other reader can claim a `.diacraft` file.
  - The kind the file says it is decides, and the extension only gets a warning: a `.diacraft` file called `a.vsdx` opens,
    and `file.warnings` says so.
  - The answer is the document as `document.inspect` gives it, and `file: {variant, kind, format, new_from_template, bytes,
    warnings, warning_count, skipped_count, diacraft}`. Its `variant` is `diacraft`, `diacraft-stencil` or
    `diacraft-template`, and `format` the version the file says. Its `warnings` holds the first 20, and `skipped_count`
    counts the parts of a role this build does not know, kept as bytes.
  - A file of a later major version is refused in words (`made by a newer DiaCraft (format 2.0)`). A damaged file, or one
    past a limit, is refused in words with the class and no path or text of the file. Damage confined to pictures, themes
    and kept parts does not refuse the file: it opens, and `warnings` counts what was lost.
- A read and a save are held to what is left of the process's memory budget beside everything the
  process holds: the open drawing and its file, the open stencils and every other session. The model is counted once.
  - A `.diacraft` read takes the same reservation as a VSDX read, before the file is loaded. A path that names nothing, a
    folder or a pipe is refused at once. A file larger than the room is refused from its size, and not a byte of it is read.
  - A refusal says it is for memory, in words that give the numbers (`not enough memory beside what is open`). A file too
    large for the whole budget is told as too big. The file opens once the memory is given back. No refusal is an abort.
- The drawing's working file decides the save path, and `file.save_as` switches the working file to the
  file it writes, which `file.save` then writes in its own format.
  - A `.diacraft` drawing, or one with no file, is saved as `.diacraft`, or from the model as a VSDX type, an `.odg` (a
    drawing) or an `.otg` (a template). A VSDX drawing is saved into its file by splicing, or as `.diacraft`. An `.odg` is
    saved into its file by splicing, or as `.diacraft`, which loses none of it.
  - The engine's own shapes are handed to the `.odg` writer flattened to what an `.odg` shape is. A drawing made from a
    built-in template is given without DiaCraft's own skeleton package data, which no `.odg` says.
  - The thumbnail and the generator follow the content stamp, never the unsaved mark. While the drawing is
    the content its `.odg` held, the writer writes them as the model holds them. Otherwise the generator is DiaCraft and the
    first page is drawn as the thumbnail, at most 256 pixels.
  - Refused in words, with nothing written: a stencil as an `.odg` or `.otg` (OpenDocument has no stencil format), what the
    `.odg` cannot say that is the drawing's own, and a `.fodg`, which no Save As writes.
  - **`file.save` never turns a file into another format by its name.** A name of another format than the file's is refused
    with the words of the file's own format, and `file.save_as` is the way. A name that is no type is refused, listing the
    types. The link, changed-on-disk and atomic-replacement rules of the other types hold, and every save is made whole in
    memory first.
  - The answer of a `.diacraft` save is `{bytes, variant, kind, format, macros_dropped: 0, dirty: false, copied, warnings,
    warning_count, carried, checked}`. Its `copied` counts the entries copied as they were from the drawing's file. An
    `.odg` save answers `{bytes, variant, kind, form: "package", edited, macros_dropped: 0, dirty: false, warnings,
    warning_count, notes, carried, checked}`.
  - A save that changed nothing writes the file it read. One that changed a page rewrites that page's part and the picture
    of the first page, and copies the rest. A page of more than 5,000 shapes has no picture, and neither has a stencil. The
    same drawing gives the same bytes after a reopen.
- `file.save_as` writes the crossings: a drawing opened from a VSDX file as an `.odg` or `.otg`, and one
  opened from an `.odg` as one of the six VSDX types, each by the target's model writer.
  - A title or property changed or taken away after an `.odg` is read wins over the file's in a copy of another type, one by
    one. The box, name and display of its comments are left out of a VSDX type, which has no words for them.
  - What the target cannot say rides in its carrier, and the answer's `carried` says what: `{classes, document_level, macros,
    objects, signatures_stale}`. Every save answers it, empty for a save into a file and for a save as `.diacraft`.
  - The classes are plain words. They are line ends, gradients, hatches, glue directions, layer settings, style names,
    document properties, settings, macro project, embedded objects and window settings. They are also unknown parts, dash
    patterns, fill images, page layouts, package details, digital signatures, shape data, page data, style data and
    document data. Nothing is carried
    unnamed. The window's note words the field.
  - **Options, never requirements.** `drop_macros` leaves the macro project out where the type cannot hold it. A macro
    project goes into a VSDX file of a macro-enabled type only. `drop_objects` leaves the other format's embedded objects
    out, and a shape that showed one keeps its picture. The drawing keeps both, so a `.diacraft` saved later holds them.
  - **What a Save As leaves out stays out of every later save into the file it wrote**, in every pair of formats. The drawing
    keeps what was left out.
  - After a save across to VSDX, the drawing becomes the model the file reads as, with no undo step, when that holds
    everything the drawing did. A picture an `.odg` held gets the cells of its box (`ImgOffsetX`, `ImgOffsetY`, `ImgWidth`
    `Width*1`, `ImgHeight` `Height*1`). A picture that a master gives gets none: the box is the master's.
  - The `.odg` model writer carries a VSDX drawing's style sheets in DiaCraft's document file, with every cell they hold, the
    page cells of the root style among them. Two style sheets of one ID are refused in words. The shapes' links to their
    style sheets are lost, and a warning says so. Each master instance is written as the shape it shows, with its master's
    text and rows, and the master rides in DiaCraft's document file.
  - A cell that a master gives a shape by a formula stays the master's. The file writes the value for other programs, and
    DiaCraft's data in it says that the shape inherits the cell, so the shape opened again follows the theme and its master.
    A cell of the shape's place and size holds the master's formula as its own. A later change to that formula in the master
    does not reach the shape.
  - A style sheet that lacks a `Name`, a `NameU` or both is written under a name made for it, and read back without the names
    it lacks.
  - Refused in words: a picture the `.odg` reader does not draw, as a TIFF. Background pages are written.
  - **The save after a Save As, with no edit, is no edit**, and gives the file's own bytes (`edited: false`). An object or a
    picture is held once by every save into the file, an edit too.
- `file.check_compatibility`, File, Info, Check Compatibility, makes in memory what a save would write,
  reads it back, and writes nothing.
  - Its params are `file.save_as`'s. Without `path` it means the drawing's own file as `file.save` saves it, and then
    `drop_macros` and `drop_objects` are refused.
  - The answer is `{writer, format, variant, carried, checked, bytes}`. Its `writer` is `diacraft`, `vsdx_model`,
    `vsdx_splice`, `odg_model`, `odg_splice`, `drawio_model` or `excalidraw_model`. Its `checked` is `null` where the save
    is not checked, and `carried` is empty for a splice.
  - It fails as the save would, with the same error in the same words, naming this command. The one exception is a save that lets
    go of undo steps to have the room.
  - It is a query: no undo step, and the unsaved mark, the history, the working file, the ledger and every baseline stay as
    they were. A save that follows it writes the same bytes and answers the same. The window's card with Continue and
    Cancel asks before such a save.
- Every save that splices into a VSDX file is checked after the file is made, as a save from the model is.
  The file is read back and compared with the drawing class by class, and `checked` names each class that differs. The file
  is written all the same.
  - The forms a save gives the drawing are no loss: page names the target program keeps, language cells as tags
    and the unit of a text cell. So are a section other than Geometry without another program's
    `IX`, and root cells a writer stated. A macro project the person chose to leave out is no loss.
- Every save that splices into an `.odg` is checked the same way, and `file.check_compatibility` answers the
  same `checked` for `odg_splice`.
  - A shape or page the save rewrote is not asked for the markup it held. Shapes are paired by their place. Points come back
    within a hundredth of a millimetre, and an angle may come back a whole turn off. A turned or flipped shape's outline is
    judged by its values. A cell the theme gives is the theme's to draw.
  - What the save said in its own notes is not named again: a route kept as the file has it, a group frame not kept, or an
    outline approximated. Nor are a pattern written solid, a field written as text, or a shape whose markup was not written.
  - **A colour of fixed numbers is no loss.** A colour chosen in DiaCraft is held as `RGB(r,g,b)`, the save writes the colour
    alone, and the check names nothing when the file holds that colour. A colour formula that reads a cell or the theme is
    named lost (`formulas`) when it does not come back.
  - **What the master and the style sheets give is asked too**, here and in a save of another drawing as an `.odg`. For each
    cell a master gives by a formula, the shape in the file resolves to the same formula, or `formulas` names it. A shape
    that has another master or other style sheets in the file is asked for the fill, line, shadow and text block it shows.
- A drawing made by `file.new`, blank or from a template, keeps its model and no file's bytes. It has no
  file, so `file.save` says to use `file.save_as`, and `file.status` is `{has_file: false, format: null, variant: null, kind:
  null}`.
  - Its first save is `.diacraft`, and the window offers that type first. A Save As to a VSDX type writes from the model:
    its `created` is the drawing's own, `modified` the save's, no thumbnail, and DiaCraft as
    `Application`. The page and master names in `docProps/app.xml` are made from the model.
  - A drawing opened from a `.vsdx` is saved as a `.vsdx` by splicing, silently. A drawing opened from an `.odg` is saved as
    `.odg` by splicing, or as `.diacraft`.
- A deleted shape's id is not given again, also after a reopen. The file keeps, for each page, the
  highest shape id ever given on it. A ledger raises a mark and never lowers one: a row below the page's highest id reads as
  that id, and a row for a page the drawing lacks is ignored. A mark of 4,294,967,295 ends the page's ids with `no shape ids
  are left on the page`.
- The content stamp is the fingerprint of the model as it was read from a VSDX file, or as a `.diacraft`
  file says it.
  - It is made when it is first needed, not at the open and not at a save into the VSDX file. The document it is made from is
    kept in memory until then, and counted in the session's memory.
  - It says whether the drawing is the content its file held: an edit that is undone makes them equal again. A drawing that
    never came from a foreign file has none, which reads as edited. The decision never asks the unsaved mark, which does not
    survive a reopen.
- `file.status` answers `{dirty, has_file, format, variant, kind}`. `format` is `diacraft`, `vsdx` or
  `odg`, and `variant` the extension of the type the file was read or last saved as. The key `kind` is `drawing`, `stencil`
  or `template`. The last three are `null` for a drawing with no file.
- A test can pin the clock every save reads its time from, so two saves compare byte for byte.
- Every save of a changed drawing, and every Save As, records the time in UTC as the drawing's modified time,
  in the file and in the drawing.
  - It is `modified` of `docProps/core.xml` in a VSDX type, `dc:date` of `meta.xml` in an `.odg`, the model's date in
    `.diacraft`, and `modified` of `mxfile` in a draw.io file, which an open reads too (at most 64 bytes).
  - A Save with no change into the drawing's own file records none and writes the bytes it wrote. A save is no undo step.
    `DOCLASTSAVE()` gives the last save time, or the creation time of a drawing never saved.
  - A Save As with no edit is still no edit: the thumbnail, the generator and `Application` stay.
- A cell called `Value` with no `V` whose element holds text has that text as its value, whatever its `F`
  says: `<Cell N="Value" F="Inh">Seats left</Cell>`.
  - The text is read as XML reads it: CR LF, or CR alone, is one line feed. The cell's own value is its last word, also over
    a master's cell that calls `SHAPETEXT`. A cell with a `V` as well reads the `V`.
  - A save writes the text back as read, with no `V`. A cell given another value is written once as `V`, and its text goes.

## `.odg` files

`file.open` reads an OpenDocument drawing, and `file.save` and `file.save_as` write one. The window, the CLI and the MCP
server reach them through those commands. A save into the opened file is a splice: it changes only what an edit touched, in
the file's own bytes. A drawing that is not the opened file is written from the model.

Two terms hold on this page. An **added shape** is a shape the file does not hold: one drawn, dropped, pasted or duplicated
in the session. **DiaCraft's data** is the `diacraft:` attributes on a shape's own automatic style and DiaCraft's document
file in the package, which DiaCraft reads back and other programs ignore.

### Opening and saving an `.odg`

- The file's own type decides, as for the six VSDX types. `file.open` sniffs the package (the manifest's root
  row, else `mimetype`) and reads an `.odg` with the OpenDocument reader. Any other file goes to the VSDX reader.
  - The answer is the document as `document.inspect` gives it, with `file: {variant: "odg", kind: "drawing", form: "package" |
    "flat", new_from_template: false, bytes, warnings, warning_count, skipped_count, diacraft: {state: "absent"}}`. The key
    `warnings` holds the first 20. The key `skipped_count` counts what the reader kept in the file's bytes without modelling
    it.
  - **The first warning says what the drawing does not hold**, when there is any. Its first line is `What DiaCraft does not
    hold of this file: a save into the file keeps it, and a copy saved as another file (.diacraft or another format), or a new
    drawing made from it, is without it`.
  - A line follows for each class, with its count. Form controls are kept as placeholders, which a copy writes as plain
    shapes. The other classes are font declarations that repeat a name, style properties no copy writes (a default tab
    distance), and markup no part of the drawing holds.
  - A file that does not open leaves the open document as it was. The words hold neither the path nor the file's text.
  - **A drawing template (`.otg`) opens as a drawing made from it.** The key `file` says `variant: "otg"`, `kind: "template"`
    and `new_from_template: true`. The drawing keeps no file's bytes and has no file until `file.save_as` gives it one. With
    `edit_template: true` the template file itself opens, and a save writes a template.
  - A call of `file.new {template: path}` starts from an `.otg` too. A drawing is refused there as "not a template", and a
    flat template is refused in words.
  - **An `.odg` read from a file has its content stamp pending**. A drawing that visits `.diacraft` and comes
    back unedited keeps the thumbnail and generator it was read with. The session keeps the file's bytes and the index that
    maps each shape of the model to its element.
- A drawing opened from an `.odg` is saved as an `.odg`. `file.save` writes it to its file, and `file.save_as`
  takes the type from the extension. Save As to another type writes from the model.
  - The link, extension, folder and changed-on-disk rules of the other types hold: `ChangedOnDisk`, `force`, and a link refused
    unless it leads to the drawing's own file.
  - The answer is `{bytes, variant: "odg", kind, form, edited, macros_dropped: 0, dirty: false, warnings, warning_count, notes,
    carried, checked}`. The key `notes` is, `carried` is the (empty for a save into the file), and
    `checked` is the check of the file read back.
  - There are no `parts`: the writer keeps every part it does not edit, and `edited` says whether it changed any.
  - **A value that a formula works out from elsewhere is saved when it moves.** A formula may read another shape, a page, the
    document, the clock, the text or another cell of its sheet. The file's element cannot work such a value out by itself, so
    the save writes the shape, or the page's cell, again when the value differs from the file's. A formula that reads only the
    shape's own width and height, or the equations of its own outline, changes nothing: the frame stretches what it draws. A
    flat `.fodg` holds no document cell and only the size, margins and orientation of a page.
  - **The type a drawing is saved as is the type it was read as**, not what its file is called. An `.odg` called `a.vsdx` is
    saved as an `.odg`, and a VSDX file called `v.odg` as a VSDX one.
  - Save As in the window starts with a name of that type, and gives that type to a name typed with no extension. A call of
    `file.save` on a VSDX drawing whose file is called `.odg` fails with words that say to use `file.save_as`.
- A flat OpenDocument drawing (`.fodg`: one XML document whose root is the office `document`) is read by every
  route. Save writes it back as a flat file. Save As writes a `.diacraft` file, an `.odg` or `.otg` package or a VSDX type,
  and never a `.fodg`.
  - `file.open` tells it by its content, so the name decides nothing. It reads it as the package that holds the same elements,
    so the model is the package twin's: the same pages, shapes, order, looks, texts, glue and picture.
  - The key `file` says `form: "flat"`, and the first warning says what Save does with it. The Open dialog lists `.fodg`.
  - **`file.save` writes a flat file back in place, whatever it is called.** Unedited, it writes the file's own bytes with
    `edited: false`. An edit is spliced into the one document, and untouched markup stays byte for byte. No thumbnail is
    rendered. A second save is no edit. The changed-on-disk check and `force` hold.
  - **What the flat writer cannot write is a refused save:** a change of the document's masters (a dropped stencil shape brings
    its master), themes, colours or cells, and a page added, taken away, moved or renamed. The file and the drawing stay as
    they were.
  - Those words end `Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds
    it: a drawing opened from a flat file is saved only as a flat file by Save.`
  - **`file.save_as` is available for a drawing from a flat file**, and writes it from the model: a `.diacraft` file, an `.odg`
    or `.otg` by the model writer, or a VSDX type. The flat file stays as it was, and the file written becomes the drawing's
    own.
  - Its `office:meta` and `office:settings` come along as a package's `meta.xml` and `settings.xml` do. An inline picture
    becomes an entry of `Pictures/`. Container markup that no field reads, such as `office:scripts`, is not held, so Save As
    does not carry it ([gaps](../gaps.md) F257).
  - **`file.save_as` of any drawing to a `.fodg` is refused** (`BadParams`), judged on the file that would be written. A call
    of `file.save` on a package called `.fodg` is refused by its name (`the file name must end in .odg`). The window's Save
    dialog never offers `.fodg`.
  - A flat template is refused as a template is. A hostile flat file (a DOCTYPE, UTF-16, another kind of document, a tree past
    the depth cap, a cut file) is refused in words that name the kind of trouble and hold none of the file.
- After a save, the session's file is the bytes the save made, and its index is the writer's. The next
  save compares the drawing with those and does not read the file again.
  - **The same drawing saved again is no edit and writes the same bytes** (`edited: false`), and a note is said once. This
    holds for a move, a resize, a turn, a restyle, a retext, a delete, a reorder, an added shape, a connector, a page resized
    and a page split.
- The writer's gate counts the drawing, the file read again, the package it makes and the model's growth after
  the read. The save also counts what the engine holds beside the drawing: the undo and redo steps, the pages the last save
  gave the writer, the shapes it flattened and the shapes the copy replaced.
  - These are measured, never priced by a share. Each page, chunk of a shape list and shape is counted once, whoever holds it,
    and a group's members are walked as a page's shapes are.
  - A shape is priced by its cells, rows, sections, text and kept attributes. A shared formula is priced once, and an unshared
    one at 25 times its text.
  - The walk stops as soon as the sum passes what a save may hold. A refusal for memory names the save's limit, never what is
    left, and names what the engine holds beside the drawing when that is much. A drawing whose history holds more than a save
    may hold is refused before anything is made.
  - **An `.odg` that DiaCraft wrote whole is written whole again** when there is no room to change it in place, by the writer of
    the first Save As, which holds no second model of the file. The first of the answer's `warnings` says so. The refusal for
    another program's file names the types that take the drawing.
  - A Save As of a drawing opened from an `.odg` to another format reads that file's package data, one shape at a time. So it
    holds no second model of the file.
  - A mass delete is no such case: 4,000 rectangles with 3,990 deleted cost a few megabytes. The estimate stays within a factor
    of three of the reader's own figure. Whole-drawing edits of 350,000 shapes are refused after one or two.
- An edited save writes a PNG of the first page, at most 256 pixels on its long side, on white paper, as the
  package's thumbnail. An unedited save keeps the file's own, byte for byte. A drawing that cannot be drawn keeps the file's
  thumbnail and says so in `warnings`.
  - The first save of a drawing with no file writes the picture even when nothing changed, into a package that has none, with
    its manifest row. A package that has one keeps it.
  - A first save whose picture cannot be made writes none and says so. An edited save writes no second manifest row for a
    thumbnail the manifest lists.
- A signed drawing keeps its signature parts as they are. An edited save warns that the signature does not
  match the edited drawing. An unedited save says nothing.
- A save keeps to the version a part declares in `office:version`, and never raises it.
  - A part of ODF 1.0 or 1.1, or one that declares none, gets **no `xml:id`**. A shape an added connector is glued to gets
    `draw:id` alone, and glue is by `draw:id`.
  - It gets **no `svg:d` and no `svg:viewBox` on a `draw:connector`**. An added or rerouted connector is its `svg:x1` to
    `svg:y2`, and a path it held goes, with its `draw:line-skew`, when it is routed again.
  - One note for each such connector names it and its page (`route_dropped_for_version`), also when the file held no path for
    it.
  - The rule covers the connector and `xml:id` only. A `draw:path` keeps its `svg:d` in every version, because the schemas of 1.0
    and 1.1 require it there.
  - Saves of every kind of edit in 1.0 and 1.1 documents are valid against OASIS's RelaxNG schemas of those versions. A part of
    1.2 or later is written as usual.
- Some pages of a VSDX drawing have no form in an `.odg`. The drawing is saved, every save tells what the
  file says in their place, and the drawing in the window stays as it is.
  - A page with no width or no height is written at the size its root style gives it. Where that gives none, it is written on
    US Letter paper, and the save tells it.
  - A page whose background page is missing, or is not a background page, is written with none. Nothing was drawn behind it.
  - A drawing of background pages alone gets one page more, which shows the background page.
  - A page size, margin or orientation that is a formula is written as its value, and DiaCraft reads the formula back.
- A page written as an empty element (`<draw:page .../>`) is opened and closed round what is put in it. A
  `content.xml` with no `office:automatic-styles` gets one before `office:body`, written only when a style goes in it. A
  manifest with the OpenOffice.org document type declaration is scanned as the reader scans it, so a save that adds a manifest
  row is not refused for it.
- A shape inside a hyperlink (`draw:a`) of an `.odg` is a shape of the page, or of the group, that the hyperlink
  stands in. It is listed, drawn, edited, glued to and exported as any other.
  - The hyperlink is kept round the shape as the file has it, with what else stands in it. It is no row of the shape's
    Hyperlinks section, so DiaCraft neither shows nor follows it.
  - It goes with the shape: into and out of a group, to another place in the order, and to the file after a move, a resize or
    a retext. A deleted shape takes it along, and a group that is deleted or taken apart takes the hyperlink round itself.
  - A copy of the shape stands in a copy of the hyperlink, without the hyperlink's `xml:id`, which only one element may have.
  - A hyperlink round several shapes stays one element until an edit deletes, moves in the order or regroups one of them, or
    puts a shape between them. It is then divided, and each part has the same address.
  - Save As, and a drawing that came through `.diacraft` or a `.vsdx` of DiaCraft's own, write one hyperlink for each shape.
- The answer of `file.save` and `file.save_as` for an `.odg` has `notes`. It is empty when the drawing holds
  nothing a LibreOffice save would drop. Else it holds one `{class: "libreoffice_would_drop", words, cross_shape_formulas,
  shape_data}`.
  - It is judged by shape on the copy the writer gets. A trigger is a cell whose formula names another shape (by `Sheet.<ID>`
    or by name), a `Property` row, or a `User` row other than the engine's markers `DiaCraftRoute` and `DiaCraftAddedPoints`.
  - A connector's glue is not counted, and an instance of a master is no trigger. The members' formulas that read their group
    are counted.
  - It is no warning, and comes with every save, unedited ones too. The window shows its words once a session, in a banner a
    person dismisses. The count is held to the flattening's step bound.

### What a save writes for an added shape

- The writer writes an added shape as a native element, and the engine's shapes are not that. A dropped
  shape holds only its pin, a stencil shape links to its style sheet, formatted text holds `Character` and `Paragraph` rows,
  and `connector.add` writes no route cell the writer reads.
  - So the save hands the writer **a copy** of the drawing in which each added shape is flattened. The engine's model is not
    changed.
  - A shape an earlier save flattened is given again when nothing it was made from changed: the shape, the document's styles,
    themes, colours and sheet, its master, its glue and how a connector is drawn. Else it is flattened again.
  - A flattened shape **keeps its links to its master** (`Master`, `MasterShape`), which go into DiaCraft's document file, and
    has the three links of the root style.
  - Its frame, fill, line, vertical alignment and margin cells are constants of the values the shape resolves to. A themed
    colour is worked out, and a palette index becomes its RGB.
  - A 1-D shape takes the vertical alignment and the margins only where itself or a style sheet other than the root states
    them. A 2-D shape with a `Geometry` section keeps each end that is not none, with its size, in DiaCraft's data, and takes
    those such a style sheet gives as constants. One with no outline draws no end, and the check after the save names them.
  - **A line end of none that the shape holds over another is kept as none.** The other is the end its master, its style sheet
    or its theme gives. A shape with an open outline also keeps the size it holds for an end of none.
  - Its `Geometry` and `Connection` sections are merged with the master's. A 1-D shape's connection points ride in DiaCraft's
    data, so a shape glued to a point of a line is glued again after a reopen.
  - A row or a section of the master's that the shape deletes is named as deleted in DiaCraft's data, so it does not come
    back from the master when the file is opened.
  - A line of a VSDX drawing, glued or not, keeps the formulas of its frame, such as `GUARD(EndX-BeginX)` for its `Width`.
    So its frame follows its ends after the file is opened again.
  - A turn or flip of 0 that a top-level 2-D shape holds by its own formula keeps the formula, such as `ANGLETOPAR(0 deg,
    ...)`. A constant 0 writes nothing.
  - A connector (glued, marked `DiaCraftRoute`, or with a route cell) gets the `ShapeRouteStyle` and `ConLineRouteExt` that
    its cells and its master's give, 0 where they give none. So a connector that follows its page still does after a reopen.
    Its `draw:type` is that of the route it is drawn in.
  - The copy holds plain text and no id of the file's (`xml:id`, `draw:id`).
  - A group is copied with its frame as constants, its other cells and sections as they are, and each member flattened in
    place.
  - Every master of the model is the copy's, so the writer writes them all into the document file. `DrawingSizeType` is left
    out of a page of a flat drawing; a package keeps it in the document file.
  - A colour a person chose (`RGB(r,g,b)`) is a constant, because the writer refuses a formula in a style cell. An added shape
    keeps its formulas beside the values.
  - **Nothing on an added shape is dropped without a word.** The copy carries everything the shape holds itself, in
    DiaCraft's data, so the file read again draws the same. What the master holds is kept by the link. The corners a master
    rounds are also in the copy, as inherited cells, so that another program, which knows no master, draws them round.
  - That covers rounding, a shadow (one from a style sheet as constants), a moved text block, shape data and `User` rows. It
    covers the layer, the text's background and direction, `Character`, `Paragraph` and `Tabs` rows, run markers, fields, and
    any other cell or section.
  - What a style sheet other than the root style gives a shape is the shape's own in the file, under its own cells and its
    master's. This covers the cells of the fill, the line and the text block, such as the second color of a pattern, the
    stops of a gradient that is on, and the rows that format the text. A shape with no text has them too, for words typed
    later. A color or a font of the theme is written as its value.
  - A group has the same in DiaCraft's data, for its frame and its words, because the format gives a group no look.
  - A shape or a group that shows none of its master's words shows none when the file is opened again.
  - Three losses are left, and are classified and said. They are a cell of the text formatting, or one of the fill or the
    line, that a style sheet gives and that comes to no value, and the link to the Theme style when the three links differ.
  - The note gives how many shapes lost it and the first. It is said again only for a shape that loses something more.
  - `ResizeMode` is carried when it is not 0, and a 0 is carried when the shape would have another value without it.
  - The label cells of a line or a connector are carried, with a text and without one. So a reopened line keeps its label
    size at its own scale, and a label typed after the open stands where it would have stood before the save.
  - **A shape read from an `.odg` is written back as it was read** when the drawing goes through `.diacraft` and is saved as an
    `.odg`. A `draw:rect` stays a `draw:rect`, on its style name, its lengths in the file's units. A moved one gets a fresh
    `svg:x` and `svg:y`. The layer and text style name are written only where the file had them.
  - Dashes, gradients, hatches, turns and flips are written, as is a turned or flipped group. What stays a refusal says its way
    out ("What is refused", below).
  - The work is counted and held to 6,000,000 steps, about 74,000 added rectangles in one save. Each copy is charged to the
    save's memory before it is made.
- A shape copied from a shape of the file can hold attributes and elements the model has no field for, shape
  data (`Data1` to `Data3`) and foreign data. The save is not refused, because copying a shape is common.
  - One warning says how many attributes and elements, and which of the other two kinds, the copy held that the file does not.
    The attributes and the geometry element the writer writes itself are not counted.
  - Cells, sections and text the writer does not write are told.
- Some objects are written again as their own elements: a callout, a dimension line, a 3-D scene and a
  text box beside an image map or contour (`draw:caption`, `draw:measure`, `dr3d:scene`, `draw:frame`).
  - This holds for a drawing that is not the opened `.odg`: Save As, or a drawing that came through `.diacraft`. It holds
    for an added shape in a save into the file too: a duplicate, a paste, an undo after a save took it out.
  - They are written from the element the shape holds and the flips it was read with. A callout's point is mirrored across its
    frame, and a dimension line's points swap.
  - A scene's `dr3d:transform` takes the mirror. For a turn it takes a stretch and the turn about the line of sight that fit
    the scene into its box as LibreOffice does: `rotatez (<degrees>)` for LibreOffice's camera, else a `matrix`.
  - Where the turn cannot be worked out, the upright box of the turned frame is used, with the note `scene_turn_approximate`.
    The turn, width, height and flips ride in DiaCraft's data.
  - **A turned callout is written upright about the middle of its frame**, its turn in DiaCraft's data, in a copy and a save
    into the file alike. The style keeps what no cell reads: `draw:caption-type`, `draw:measure-align` and a solid's
    `dr3d:edge-rounding`.
  - **A form control is written as a custom shape that stands for it.** So is an object whose element cannot say what the
    drawing holds: a text added to a callout, dimension line or scene, an outline drawn on it, a callout without its points,
    or a dimension line that is not one-dimensional.
  - The stand-in holds only what ODF allows a custom shape. What the object held beside (a callout's point, a scene's camera,
    lights and solids, a control's name) goes in DiaCraft's data. Its words go before its geometry, where another program
    draws them.
  - The save says so in the note `object_stand_in`, naming the page and the shape. LibreOffice draws a plain shape in its
    place.
  - An object DiaCraft cannot draw and has no picture of is drawn as its frame's outline, a pale fill, a cross and its name
    (`User.ODFObject.Value`). That covers a table, an embedded object, a 3-D scene, a dimension line, a callout, a form control
    and fontwork.
  - The label is left off when the frame is too small to read it in. The status bar says "N objects DiaCraft cannot draw,
    shown as labelled boxes". The labels have their own layout budget (`Limits::max_label_chars`, `Limits::label_time`).
  - **A custom shape with an extrusion is no such object.** It reads, edits and draws flat as an ordinary custom shape, with
    its outline, glue points and text, and keeps the extrusion's attributes for the save.
  - **A copy of an embedded object, a table or a form control is refused in words** when the drawing is saved as an `.odg`, as
    is one an undo brought back after a save deleted it. The way out is to delete it.
  - The same refusal covers a copy of an object that has a picture, a copy of a text box that holds an object's frame, and an
    added group that holds either at any depth.
- An added custom shape's outline is written as the path it draws, in sets.
  - The sections that fill go in one set, with `S` when none of them strokes. The sections that only stroke (`NoFill`) go in
    a set with `F`. Hidden sections (`NoShow`, or `NoFill` and `NoLine`) go in a set with `F` and `S`.
  - Each run of a section is a subpath (a `MoveTo` starts one), closed with `Z` where it ends at its start.
  - A fill-only section beside one that fills and strokes, or a filled section of several runs not all closed, cannot be split
    without changing the fill. Then one set holds every filled section as one ring with `S`, and the next set holds the runs
    of every stroked section with `F`.
  - **Arcs are exact at the size written.** An `ArcTo` is `A` or `W` on the circle's box, and a bow of 0 is a line.
  - An `EllipticalArcTo` with `C` 0 and `D` above 0 is `A` or `W` on the ellipse through its three points; three points on a
    line are their chord. An `Ellipse` row with axes along the frame is `U` from 0 to 360 degrees. With turned axes it is four
    cubic curves, a quarter turn each.
  - **A line with no end** (`InfiniteLine`) is the part of its line on the page, in a set with `F`. A row after it that draws
    from the pen, before the next move, draws nothing, as on the canvas.
  - **A coordinate that is a share of the frame** (`Width*k`, the bare name, the constant 0) is that share. One whose formula
    names another cell or calls a function, such as `MIN(Width,Height)*0.12`, is the share its value is at the size written.
  - A length beside the size (`Width*0.5+0.25`) and any other row are refused. The shape then keeps the stand-in rectangle,
    with a warning that says so.
  - Rows of shares (`RelMoveTo`, `RelLineTo`, `RelCubBezTo`, `RelQuadBezTo`, `RelEllipticalArcTo`) are written by their values.
    The reader makes such rows for polygons, polylines, regular polygons, rectangles and straight paths. So a flipped triangle
    of a file draws as the mirrored triangle in a program that reads only the outline.
  - Straight lines under a `Rounding` above 0 get rounded corners: an arc where both sides run along the frame's axes, else a
    cubic curve. The radius is held to half the shorter side, and the model's rows go in DiaCraft's data.
  - The reader makes a section of each subpath. A shape whose sections follow the sets, one run each with plain flags and
    rows, carries nothing more. Any other carries its rows in DiaCraft's data.
  - An outline of more than 8,184 subpaths or 100,000 rows is refused and keeps the stand-in, because the reader stops at 8,188
    sections. No master of Basic Flowchart Shapes or the Gane-Sarson stencil is written as the stand-in.
  - An outline edited in a shape of the file is written in the plain form while its rows are that, else as an added shape's
    outline. Rows the reader would give back as others are carried, stamped with the path written, so a path another program
    changes wins over them.
  - The points of a polygon or a polyline, and the path of a `draw:path`, say no fill flag and no formula of a row. An edit
    that sets one writes the points or the path, and DiaCraft's data carries the rows in the same way.
  - A cell that names the first point of its section (`Geometry1.X1`, `Geometry1.Y1`) is that point's own place. So an outline
    that the drawing tools close is written closed, whatever its saved values round to.
  - **A shape that shows no `Geometry` section** (it never had one, or its sections are deleted) is written as its frame, with
    its words, neither filled nor stroked. The save says nothing of it, and the shape has no section when the file is read
    again.
  - **A row or a section that a master's instance deleted stays deleted**, in `Geometry` and in `Connection`. The path draws what
    the shape shows, and DiaCraft's data keeps the mark.
- A `draw:circle` whose outline is stretched out of round is saved as a `draw:ellipse`, because a reader
  draws a circle with its smaller side. The element keeps its attributes and children, so an arc stays an arc. A circle of a
  file whose box was not square already is drawn round in it, and stays a circle. A circle given by its centre and one radius
  (`svg:r`) is refused when its sides would differ.
- A drawn curve that is put in a group, or taken out of one, keeps its two ends: DiaCraft's data says where they are on the
  page, in a group too.

### Lines, fills and styles in an `.odg`

- `BeginArrow`, `EndArrow`, `BeginArrowSize` and `EndArrowSize` are written as `draw:marker-start` and
  `-end`, with `-width` and `-center`. This happens on an added connector, and on an edit of an arrow cell or of the weight of
  a shape of the file, by the restyle rules: a shared style is cloned, and an orphan taken out.
  - **Every number from 1 to 45 is written, in every size class from 0 to 6.** The marker is DiaCraft's own `draw:marker` in
    `office:styles` of `styles.xml`.
  - A mark with no band (2, 4, 5, 6, 8, 10, 11, 13, 39, 42) is named `DiaCraft_20_end_20_<n>`. A mark with a band is
    `DiaCraft_20_end_20_<n>_20_t<k>`, with the band class k = round(100 w / `S`), 1 to 99. The display name (`DiaCraft end 16
    t23`) is always written, because LibreOffice builds a marker's name from it.
  - A marker the file holds under such a name is used as it is: it is DiaCraft's by its name alone. Only the markers the file
    lacks are written.
  - A marker of DiaCraft's name that the save left no style naming is taken out, if no common style or style of `styles.xml`
    names it. A marker of another producer, or one no style named before, is left alone.
  - The width is the spread times `S` of the size class at the line's weight, in points to four places (`6.54pt` for number 13,
    class 2, 0.75 pt). Discs, squares and the slanted stroke through the vertex (9, 10, 11, 20, 21, 42) are centred
    (`-center="true"`). A missing size cell is class 2, and a missing weight is 0.75 pt.
  - A number of 0 writes the empty marker name and takes out the width and the centre. A weight change writes again the name
    and width of DiaCraft's markers that the shape's own style names. A marker of another make keeps its width.
  - **The art is ours.** Each marker is one path, the union of the mark's pieces, in whole thousandths of `S`, with holes
    against their outer contour, so even-odd and nonzero fills agree.
  - A test builds all 3,475 markers and checks each against its pieces; the largest needs 2,736 steps. The 1,024-byte bound on
    a path is on the markers the writer draws (the longest is 499 bytes), not on a marker the file holds.
  - **The custom end (254)** is written as number 4's marker at the cell's size class. Its cell, formula and value, is carried
    in DiaCraft's data, so the model reads back as it was. An added picture has no such data, so a picture with a custom end
    is refused in words.
  - DiaCraft's own filled diamond has a marker of its own, `DiaCraft_20_end_20_254`, read as number 4 at the class its width
    gives, its cell carried the same way.
  - A number past 45 or a size class outside 0 to 6 has no art. The save writes no marker, and DiaCraft's data carries the
    cells.
  - A line whose weight is above a million points has no marker either. In an added line the end is carried. In a weight edit
    of a line that names our marker, or an end set on a line of the file, it is refused in words. A size cell that is no class
    is refused in a weight edit.
  - **A line end another program changed is told.** The 254 cell is carried with a fingerprint of the marker. When another
    program sets another marker, the reader gives the stand-in 4 and no 254. A rewrite of the marker's width alone is no edit
    and keeps the 254.
  - **The inside of a hollow mark**. ODF's marker is a path in the line's colour, with no fill of its own. So the
    fill DiaCraft paints inside a hollow mark rides in the shape's own style.
  - The fill of a 1-D shape is written (`draw:fill`, `draw:fill-color`, `draw:opacity`, and the gradient, hatch and stipple
    forms of [the markup of an `.odg`](format.md)), and DiaCraft reads it back.
  - LibreOffice 26.8.2.2 draws the inside of every marker empty, and no fill on a connector. Nothing is dropped from the file,
    and `checked` says no more than it did.
- **A line pattern of 2 to 23 is a dash of DiaCraft's own**: `draw:stroke="dash"` and a `draw:stroke-dash`
  named `DiaCraft_20_dash_20_<n>` in `office:styles`, with `_20_flat` after the number for the form a flat cap draws. Its
  lengths are in percent of the line's weight.
  - This holds for a drawing made by `file.new`, an added shape, a pattern or cap set on a shape of a file, and a style sheet
    written whole. A pattern past 23, a custom one and a fraction have no dash and ride in DiaCraft's data.
  - **A line the file says is dashed keeps the file's dash through every save that does not set the pattern.** A style that
    says `dash` and names none takes its parent's dash, or none, and the program that reads the file draws its own.
  - The model writer writes the stroke as it read it, and names no dash of DiaCraft's beside it. A dash of another make that
    the line's own style names is written as held.
  - A dash of DiaCraft's that the file names is written as held when the cells cannot say the same name again: a style with no
    stroke, or a flat form under another style's cap. Else it is written from the cells. DiaCraft draws pattern 2 for a line
    that says `dash` and names none.
  - **A pattern the person sets after the read** is written as above, over the inherited or named dash. An edit of anything
    else leaves the dash as the file has it.
- A colour set, or a gradient turned off, on a shape whose edit says nothing of `FillPattern` writes
  `draw:fill="solid"` when the model's fill pattern is 1.
  - The pattern is the shape's own, else the first its style sheets give, ending at the root. `FillGradientEnabled` is found
    the same way; when it is on, no fill mode is stated, because the colour is not the fill.
  - So a solid colour set on a gradient, hatch or bitmap fill leaves no gradient, hatch or image name.
  - A pattern of 0 is never stated by an edit that does not change it. The colour is written alone, and the file's fill stays.
    Where the shape's own style states the same, nothing changes.
  - A pattern of 1 that is set while the gradient is on states no fill mode either: the gradient stays, and DiaCraft's data
    carries the cell.
- Style sheets in a saved `.odg`.
  - A style sheet the model adds is an empty common `graphic` style at the end of `office:styles`, with its sheet an entry of
    DiaCraft's document file. A shape whose three links name it has it as its automatic style's `style:parent-style-name`.
  - A style sheet of the file is named by its own markup's `style:name`, not by the `NameU` the document file may restore: `My
    Theme` is held as `My_20_Theme`. Names use the characters of an XML 1.0 `NCName`, so `ª`, `µ`, `²` and `½` are written
    `_AA_`, `_B5_`, `_B2_` and `_BD_`.
  - **What is written is read back:** the style sheets added, taken out or carried, and the links of each shape whose parent
    was written. A parent the file does not hold is a refused save. A package of more than 16 MiB is not read back.
  - **A style sheet the model lacks** (an undo of a saved `theme.apply`) is taken out when it is the file's last and an empty
    common style, with its document-file entry and the parents that named it.
  - Any other such style is refused, in words that say an undo took it back, so the way out is a redo.
  - An empty common style of the file, such as the `Theme` style after another program's save, may be filled in again.
    `theme.apply` fills it (`style_added` says so), and the shapes that name it follow the theme. A change of any other style
    sheet of the file is refused.
  - An `.odg` opens one way, for `file.open` and `diacraft-cli export` alike. A theme of the document file that cannot be read
    whole is a warning (`theme_unreadable`, `theme_entry_unreadable`, `theme_list_capped`, `theme_name_unknown`), with its
    bytes kept.
  - **A drawing with no root style sheet is written with one.** A `.diacraft` drawing may have none, or no style sheet at all.
    The `.odg` gets a style sheet named `No Style`, which states the text values DiaCraft assumes, so the text looks the same.
- What an `.odg` holds and DiaCraft does not read is in the `.odg` written from the model too, also after a save
  as `.diacraft` ([format](../diacraft-format.md) 3.15).
  - An automatic paragraph or text style keeps its parent. A value an edit changed is written on the style itself.
  - A text box keeps its attributes, and what stands among its paragraphs keeps its place there. So does what stands in a list
    or a list item, a field, or an image beside its paragraphs, characters or picture.
  - The automatic styles of `styles.xml` and `content.xml` go back to their own part, also when the two hold one name. A style
    that repeats a name goes after the first.
  - A `style:writing-mode` comes back as the file wrote it.
  - What cannot be kept is counted in the answer's `warnings` ([gaps](../gaps.md) F257, F270).
- **What a style's attributes cannot say is carried, not refused.** A dash, gradient, hatch, palette colour, shadow,
  transparency past 1 and a formula in a style cell are saved. The style keeps its attributes, and DiaCraft's data carries the
  cell. Another program shows the style's own attributes.
  - User cells, sections the writer does not write and a handle's section are carried the same way. So is a formula on a pose
    cell whose value stays the same, as `shape.pin` sets on `LocPinX` and `LocPinY`.
  - **A connector's end is the exception.** Its ends are rebuilt from its glue, so a formula or attribute of its own on an end
    whose glue did not change is refused in words.
  - A shape a LibreOffice paste made, whose style repeats another shape's `ID`, reads as a copy with none of that shape's data.
    An edit that adds a cell gives it an `ID` and data of its own. A duplicate `ID` is a refused save, never a lost edit.
  - A group's own cells are carried by its `group` entry. A flat drawing refuses them in words, and a group's
    rename is refused in words.
- Other programs draw a saved drawing as DiaCraft does, for three cases found in a UML Class and Interface
  joined by an association.
  - **A hidden text is written as no characters.** A shape whose `HideText` works out to a value other than 0, such as a
    classifier's keyword line or its template parameter box, has an empty paragraph, and its words go in DiaCraft's data.
    Written out, the parameter box made LibreOffice route glued connectors round a rectangle metres wide.
  - Such a text, changed in the drawing opened from the file, stays in DiaCraft's data. Once it is shown, a save writes it in
    its paragraph.
  - **A group whose first four connection rows are the side middles in another order** (a classifier's are left, right, bottom
    and top) names the side each row is on in a connector end's glue id. LibreOffice numbers 0 top, 1 right, 2 bottom and 3
    left.
  - The group lists the four ids in `sides` on its entry, which the reader inverts. This holds for an upright, unflipped group.
    A flat drawing has no entry, and a group with none uses the fixed map.
  - **Text with no paragraph row of its own is centred and spaced 1.2 lines, as the root says.** A package made from a blank
    drawing writes the root's alignment and spacing on its default graphic style, which LibreOffice applies and the reader
    reads. A drawing read from an `.odg` keeps its own styles. The size is not said there.
- The size and alignment of a text that states none are what the drawing program draws.
  - **An added shape's text whose rows state no size is written at the size DiaCraft draws it.** Each paragraph's characters go
    in one `text:span` of an automatic text style with the root's `fo:font-size` (12 points in a blank drawing) and
    `diacraft:default-size="true"`, one style for each size.
  - LibreOffice takes no size from the default graphic style or a shape's styles, and draws such text at 18 points, but it
    takes one from a span. The reader makes no cell of a marked size, so the model read back is the model saved.
  - A text whose every row states a `Size`, and the text of a shape read from a file, are written as usual. A save into an
    opened file writes the style for added shapes only.
  - **A file whose default styles say no `fo:text-align` reads a root aligned left** (`HorzAlign` 0), as LibreOffice draws it.
    The line spacing of such a file still reads as the root's 1.2 lines where LibreOffice draws one line (open).
- The line break that ends a text is not a paragraph of the `.odg`. It draws nothing in DiaCraft, and another
  program draws an empty paragraph as a line, which moves the words up by half a line in the middle of a shape.
  - DiaCraft's data on the shape says the line break, and the text reads back with it. Once another program changes the words,
    the text is what the file shows.
  - A text with two line breaks at its end has one empty last paragraph, the empty line that is seen.
  - A drawing whose own file has an empty last paragraph keeps it. A last line with a character or paragraph row of its own
    keeps its paragraph in a save into the opened file.

### Text in an `.odg`

- A line break is a line feed. The text commands refuse a carriage return (`BadParams`), as they refuse any
  control character other than a line break and a tab. A model that holds one by another road is refused by the save, in the
  writer's words.
- A text is compared with the file's paragraph by paragraph: by the characters, the `Paragraph` row and each
  run's `Character` row, **never by a row's `IX`**. A plan keeps the equal paragraphs, edits those that differ, and puts in or
  takes out the rest.
  - A kept paragraph keeps its bytes. A paragraph written again keeps the `text:span` of each unchanged run (in the shared head
    or tail, in the same place with the same row), with its `xml:id`.
  - An edit inside one run of raw text, with the runs and row unchanged, is spliced in place: a span keeps its bytes, and a
    bookmark or a soft page break stays.
  - Any other edit writes the paragraph's content again from the model. A run with a row is a `text:span` whose automatic text
    style is the span's own when it had one, else a style of the part with exactly the row's attributes.
  - Else it is a style named with the prefix most of the file's text styles use, one more than the largest number (`T13`
    beside `T9` and `T12`). A paragraph's own style (`P`) changes only when its row does, by the same rule. An orphaned text
    style is taken out.
  - The attributes are `fo:text-align`, `fo:margin-*`, `fo:text-indent`, `fo:line-height`, `style:writing-mode`, and
    `fo:font-size` in points. The bits of `Style` give the weight, style, variant and the complex forms. Underline,
    strike-through, overline, `fo:text-transform`, `style:text-position`, `fo:color`, `fo:letter-spacing` and
    `style:text-scale` follow their cells.
  - A face is the `style:font-name` of the part's own `style:font-face`, declared in `office:font-face-decls` when the part has
    none for the family.
  - Every colour written (`fo:color`, `draw:fill-color`, `svg:stroke-color`) is `#` and six hexadecimal digits. A palette
    index becomes its RGB, and a chosen `RGB(r,g,b)` becomes a constant.
  - A paragraph put in is a `text:p`. Beside a list item with its row, it is an item of that list, with that paragraph's
    style. A paragraph taken out takes its list item when it is the item's only child.
  - Where no neighbour has its row, it goes outside any list. Between two items of one list it is refused in
    words.
  - Paragraphs put in at one place are written in the model's order. One that would become a list item ahead of a paragraph
    already put in after the list is written after it, outside the list. One that would fall between two items of one list is
    refused.
  - **Refused, in words:** a link, a change mark, an index mark or another element the writer does not map. So are a tab stop
    marker or foreign markup among a text's parts, a format that cuts through a field, and a list item whose paragraph
    settings change.
  - Bookmarks, reference marks, soft page breaks and text fields are put back. A page number, page count or file
    name field is kept: its shown text is among the characters, and its element stays.
  - **Also refused:** a text format set where no character is, such as an empty shape or paragraph, or a formatted run deleted
    from a paragraph's end. The cells of a row no character uses are not written, and the file would read as having none.
  - A row that no marker holds in force, or that only an empty stretch holds, is no format a person sees, and is saved.
  - Also refused: a bullet of more than one character (`BulletStr`) and a bullet font other than 0. So is a list item that
    holds more than its paragraph, a list header or another list, next to a paragraph put in or taken out.
  - A row cell that holds a formula is written as the value it works out to, and DiaCraft's data in the file keeps the formula.
  - Also refused: a font other than entry 0 of the table, a family that cannot be a name, and a row cell with no attribute
    (`Locale`, `Tabs`). So are a formula with no value worked out and a shape whose file holds no `text:p`. Added shapes keep
    their formatting told, not written.
  - The work is counted and linear: each paragraph and run is walked once, and each paragraph of the file is tokenized once,
    its bytes charged before. A text over 2,000,000 paragraphs or 16 MiB is not rewritten.
  - The lists of paragraphs, about 250 bytes each, are charged before they are made. When a paragraph is put in, taken out or
    made a list's, the package made is read again once to count the paragraphs of each changed shape.
- A paragraph whose `Paragraph` row has a list's cells (`Bullet` not 0), and that no neighbour has the row of,
  is an item of a `text:list` the save makes. Its automatic `text:list-style` has one level and is named `L` and a number.
  - Its `text:list-level-style-bullet` has the character of `Bullet` 1 to 7 (U+2022, U+25C6, U+25AA, U+25A1, U+2756, U+27A2,
    U+2713) or of `BulletStr`, and the face and size of `BulletFont` and `BulletFontSize`.
  - The label's `fo:margin-left` and `fo:text-indent` come from `IndLeft` and `IndFirst`. The other cells of the row go on the
    paragraph's own style.
  - A `BulletFontSize` of -1 ("same size", the cell's default) names no size; any other share below 0 is refused in words. A
    `Bullet` of 8 or more with no `BulletStr` is refused in words.
  - The items that come in a row at one place are one list: two bulleted paragraphs and a plain one are one list and a
    paragraph. A plain paragraph of the file given such a row is wrapped in a list of its own.
  - A nested bullet list from an `.odg` that keeps its source markup keeps each horizontal indent its paragraph style declared,
    and the list level keeps its own spacing and label alignment.
- Bookmarks, reference marks (a point, or the two ends of a range), soft page breaks and text fields the model
  holds as plain text **stay in the file when their paragraph is written again whole**, with their own bytes.
  - A plain-text field is a fixed date or time, the title, the author, or another field of the standard that shows only its
    characters. The page number, page count and file name are `Field` rows.
  - Each element's place is its offset in the model's text, carried block by block across the edit. A block is the run of plan
    steps between two kept paragraphs. A kept paragraph, and one edited in place, keeps every element where it stands.
  - In a block, the common prefix of the old and the changed text (length p) is taken first, then the common suffix of the rest
    (length s). An offset up to p stays, one from the old length less s on moves by the change of length, and any other goes to
    p.
  - A block that puts in no paragraph sends its elements to the start of the next kept paragraph, or to the end of the last.
    The elements at one offset keep their order.
  - An element stands at the top level at a paragraph's start or end, and between two runs of different rows. It stands inside
    a run's `text:span`, which is not split, when the characters on both sides are that run's.
  - **A field is kept when its characters lie wholly in the common prefix or suffix**, inside its run's span. A field whose
    characters changed is written as the characters, with no element.
  - The save says so once for each kind of field in a shape, however many of that kind changed, so a shape has at most 42
    notes.
  - **Memory:** a paragraph's tokens are held to the save's memory while it is planned, and given back after. One whose tokens
    do not fit is refused as a limit ("memory for the paragraphs of a retext").
  - A paragraph of 1,300,000 bookmarks, 600,000 paragraphs of one each, and 50,000 changed fields each save within 3 GB of
    address space, at a peak of 0.8 GB. A range outside the text is a fault (`write_mismatch`).
  - **White space** in a paragraph with elements is written in one pass. A space is plain unless it would not read back as one
    (after another space with only elements between, at the start after elements alone, after a field, and at the end), where
    it is `text:s`.
  - A space that ends a paragraph is one of the model's characters. The reader keeps a run of spaces there as one space, and
    drops only a run that holds a tab, line feed or carriage return.
  - **A soft page break between paragraphs** is an anchor at the start of the paragraph after it, and maps as a bookmark does.
    While that paragraph is kept or edited in place, the break stays, and a paragraph put in before it goes before the break.
  - When the paragraph is written whole or taken out, the break lands with its block. On a paragraph's start it goes between
    the paragraphs, at the start of the list item in a list. Else it goes inside the paragraph at its offset. Its bytes, and
    the white space before it, are copied.
  - **The paragraph written is read again** and must hold exactly those elements, each at its offset with its bytes.
  - **Refused in words:** a link (`text:a`), a change or index mark, any other element the writer does not map, a format that
    cuts a field, and an element put where the namespace prefixes its bytes use are not in force.
  - The work is counted and charged to the save's memory before the elements are listed. It is linear in the elements, the
    spans and the characters compared.

### Order, flips and glue in an `.odg`

- An added shape and a page reorder in one save are written.
  - Where the order is the document's, one plan puts the moved and added shapes in the model's order. The shapes that stay are
    a longest run that keeps its order, and the rest go after the shape before them.
  - Where the page's shapes carry `draw:z-index`, no element moves. An added shape takes the value of the shape before it (the
    least value when it is first) and is put after that shape's element.
  - A shape of the file with no value gets the value the order needs. The order the reader will read must be the model's, or
    the page is refused in words (values that repeat). The second and third saves are no edit.
- An edit routes again only the connectors glued to the shapes it changed. Every other connector keeps its
  bytes.
  - The line-jump rebuild rewrites a connector no command routed only when a hop is made or taken away. A hop has no place in
    an `.odg`, so the save keeps the file's path for such a connector and says it could not write the route.
  - A route is compared with the file's by its corners on the page, hops out. Rows that spell the route another way are no
    change, and keep the bytes and `draw:line-skew`. After a save that kept the file's path, a later save writes the model's
    route once its hop is gone.
  - A change of the page's height keeps `PinY`, so every end moves by the change. An untouched connector keeps its own path
    shifted by it, with its `draw:line-skew` and `svg:viewBox`, hops included.
  - A kept route is named once, in the save that kept it, until it changes, and a height change does not name it again. A path
    with two subpaths is no hop.
  - A path that begins with no move gets `M 0 <shift>` in front. A number that moves keeps four places, or the places it had
    when it had more.
- A turn or resize of a flipped shape writes the turn of its frame **without the file's flips**, which stay as
  `draw:mirror-horizontal` and `draw:mirror-vertical`. A shape flipped both ways reads back at the angle asked.
  - Beside exactly one mirror, the turn written is minus the model's, because LibreOffice 26.8.2.2 draws a single mirror after
    the turn.
  - A change of flips is written. A turn or resize with no flip change, of a plain element whose `draw:transform`
    flips its frame, is refused in words. A custom shape's flipping term goes, and its mirrors say the flip.
  - An added shape with `FlipY` gets `draw:text-rotate-angle="180"`, so its text reads as in the session. An added connector
    glued to point 1 or 3 of a shape with one flip names LibreOffice's point 3 or 1 on the frame it draws.
  - An added connector with line jumps is written as the corners of its route, its rows carried in DiaCraft's data.
  - An added connector of any other rows (an arc, a rounded corner, a spline) has the one line it draws as its path, where its
    own frame puts it on the page, its rows carried too. One that draws no line has a style with no line. One that draws more
    than one line is written with no path and with a note that names it (`path_not_written`). Other programs draw a line of
    their own between its ends, and DiaCraft reads what it draws.
  - **A turn of a shape of the file glued at a `draw:glue-point`, or at a standard point of a polygon, polyline or path, is
    refused in words.** LibreOffice places those points on the shape's box on the page, which a turn moves.
  - A resize is saved, and so is a turn of a shape glued only at a custom shape's standard or listed points. A frame's
    `draw:glue-point` counts too; a move or resize of such a frame carries the end glued to it.
  - An added shape whose connection points are not the four side middles is written with them as its geometry's glue points
    (`draw:glue-points`, their directions in `draw:glue-point-leaving-directions`) and `diacraft:glue="own"` on its style.
    An added picture with such points has a `draw:glue-point` for each of them after its image, and the same mark.
  - A connector glued to its row r names glue point r + 4, as does one glued to a shape of the file whose style says so. A
    move of a shape whose `draw:transform` gives plain numbers writes plain numbers back.
- A save into the file writes a change of a shape's flips (`shape.flip`, `FlipX`, `FlipY`) by what the element
  is. A copy writes the flips of a callout, a dimension line, a 3-D scene and an image-map text box in the same forms.
  - A custom shape is edited in place. Its `draw:enhanced-geometry` takes the mirrors for the flips on the page and the turn of
    its text, its frame is written whole, and a flipping term of its `draw:transform` goes.
  - A `draw:rect`, `circle`, `ellipse`, `polygon`, `polyline`, `path`, `regular-polygon` or text-box frame is rewritten in
    place as a `draw:custom-shape`. It holds the path of its rows and the mirrors, and stays a custom shape after a flip back.
  - It keeps its name, style, layer, ids, text, glue points, links, listeners and DiaCraft's data.
  - A picture keeps its element and says `style:mirror` on a style of its own, a vertical flip being a horizontal mirror and
    half a turn. A line and a connector are written by their ends. A group is written by its members, its own turn and flips
    in DiaCraft's data.
  - What the markup does not say (rows that read back as others, the rounding, a picture's turn and flips) goes in DiaCraft's
    data. An undo before a save leaves the file as it was. An undo after a save is a flip back, written the same way.
  - A connector glued to point 1 or 3 names the point the file numbers for the flips. Connection points come back as the
    session has them: where the markup would read a point elsewhere, the points go in DiaCraft's data.
  - That covers any point of a polygon, polyline or path, a frame's own glue point, glue points numbered with a gap, and a way
    out that is no direction along the page's axes.
  - A flip of a polygon, polyline or path the file turned, glued at a standard point, is refused in the words of a turn.
    Written as a custom shape, its standard points are on its frame in LibreOffice, and the connector would end elsewhere.
  - A Save As to `.odg` of a drawing that is not the opened file follows the same rule for points and refusals. A flip of an
    upright outline, and a flip alone of a turned one, save.
  - Two limits remain in LibreOffice, with no refusal. A resize of an outline the file turned ends a connector at a standard
    point 0.15 to 0.30 cm off. On the model route, a connector at the file's own glue point ends 0.1 to 2.0 cm off after a turn
    of a polygon, path or frame, or a resize of a turned outline. DiaCraft reads both right.
  - **Elements with no place for a mirror.** A caption keeps its element, `draw:caption-point-x` and `-y` mirrored in its
    frame, and its flips in DiaCraft's data. A dimension line with one flip on the page is written from its second point to
    its first.
  - A frame that holds an image, an image map or a contour beside its text box, or shows nothing, keeps its element. A 3-D
    scene takes a mirror along its camera's axis as the last term of its `dr3d:transform`, and a flip back takes it out.
    LibreOffice shades mirrored faces dark.
  - A connector glued to a caption, such a frame or a scene names the file's point at the place the session has it. A flip of
    an element written empty (`<draw:rect .../>`) is saved with a text, title or description given in the same save.
  - A turn or resize of a plain element whose `draw:transform` flips it writes its frame whole as `scale (1 -1) rotate (...)
    translate (...)`.
  - An outline with a `NURBSTo`, a spline, a turned elliptical arc, a turned ellipse or an infinite line is written as follows.
    A spline of degree 1 to 3 with equal weights is exact, and any other is fitted cubics. A turned ellipse is four cubics,
    and an infinite line is cut at the page's edges.
  - **Refused in words:** a flip of an embedded object, a table or a form control (the words say to undo it, or to save as
    `.diacraft`), and a flip of a shape whose outline no path can say.
- A drawing opened from an `.odg` is saved in place after a connector's glue changed. That covers
  `connector.reconnect`, `connector.reverse_ends`, an end dropped on or taken off a shape, a glued shape moved or deleted, and
  the undo of any of them.
  - Connections are matched by the elements they join, so a save that numbered the file's elements again is no change.
  - An end names its shape by `xml:id`, else `draw:id`, else an id the writer gives it once for the page. The glue point is the
    number the shape has for it: the standard points by their map, beside one flip as the reader numbers them, a custom
    shape's own and listed points, and `diacraft:glue="own"` from four on.
  - An end glued to the whole of a shape names no point, and LibreOffice places it. A free end loses both attributes. The ends
    and the path go as for a connector that moved.
  - The cells of a glued end are not carried in DiaCraft's data: the reader rebuilds them from the glue.
  - **A connection the markup has no place for rides in DiaCraft's data**, on its page. It is one of an end or a shape held by
    a guide, of a shape glued by its side, of a second place of one end, or of a shape the page does not hold.
  - Read again, the page has every row with its cells and parts, and a guide moves what is glued to it.
  - The save counts those that tie two shapes of a page (`glue_by_data`), because other programs show each shape where it is
    and do not hold it there. A flat drawing has no such data: it leaves them out and says so (`glue_left_out`).
  - A row that names no part is the glue its cells say, as in a VSDX file, and comes back without the part.
  - A formula of a glued end that is not the glue's own, such as the pin of a shape, rides in DiaCraft's data too.
  - One whose shape another program moved or took away is left out on opening, with one warning
    (`diacraft_connection_ended`).
  - **Refused in words, with nothing written:** a line of the file glued to a shape (`draw:line` has no attribute for it). So
    are a shape that is not the first holder of its name on the page or whose name is empty, and a formula of its own on a
    glued connector end whose glue did not change. A formula on a free end rides in DiaCraft's data.
  - **The file made is read again**, and each glued end is held to the model's glue; a save that would number a point
    otherwise is refused.
  - A connector glued to a point the shape's rows hold and its file does not declare, as doubling adds, is saved naming the
    point's number. The point is written as a glue point of the file ([connection points](draw.md)).
- A connector of the file glued to a shape an undo put back (a delete of both ends, a save, then the undo) is
  saved with the shape and the glue.
  - `connector.style` with no `ids` changes the page's own cells, which DiaCraft's document file carries: it is saved and says
    nothing of the page. A curved connector is written.
- A shape of an `.odg` that a formula or a connection names keeps its `ID` through a save into the file. The
  reader numbers a page's shapes by their place, so a shape put or taken away before a named one moves its number.
  - The save writes the number where the reader takes it: `diacraft:id`, with `diacraft:version`, on the shape's automatic
    style, copied for that shape alone when another shape shares the style. A group's `id` goes in its entry, with `nth` where
    its name is not its own.
  - It is written for each shape of the file that a formula of an added shape names: a lane put in a structure from the file,
    a shape dropped into a container, a callout for a shape of the file.
  - It is also written for the target of each added connection, and for each named shape whose number the save moves.
  - The file made is read, the shapes it numbers otherwise than the session are found, and the save is made again with their
    numbers, at most four more times. A save that moves no place and names nothing anew writes no number.
  - **Refused in words:** a formula that names a group of a flat drawing whose number the save would move. LibreOffice drops
    the attribute on a save, and the reader then numbers the shapes by place.

### Groups in an `.odg`

- A group of added shapes is saved as a `draw:g` holding its members, placed on the page by the groups round
  them, with no `draw:z-index` on a member. It reads back as the session's group, and is saved again as no edit.
  - **A turned or flipped group is written.** Each member is written at its pose on the page, and the group's figure or words
    in its face at the group's pose. The group's page turn and flips go in its entry as `turn="a fx fy"`, beside `box` and
    `frame`.
  - Read again, the group is turned or flipped with its members' own cells. A face another program turned turns the group.
    Without the entry or a face, the group is the upright box of its members.
  - A turn with no place in a package's entry (a group whose name is not its own) is keyed by its place. In a flat `.fodg` it
    rides on the group's own automatic style. A group is written as its members with the note `group_frame_not_kept` only
    when its frame is not numbers.
  - A flip of a group of the file, in a save into that file, is written by its members. **Still refused in
    words:** a picture whose page flips are on, and a text on a group whose frame is not numbers.
  - **A group's own text is written in its face:** one more member on the group's frame. It is the custom shape of the group's
    figure, or for a group that draws none, a custom shape with no fill and no line whose style says `diacraft:face="text"`.
    It is first when `DisplayMode` is 1, and last otherwise.
  - The face holds the words the group shows (an instance's own, or its master's) with their runs and paragraphs. A field is
    its shown text, and the save's note says so. The text block is the face's text area, and the margins go on its style.
  - DiaCraft's data of the words rides on the face's style. So other programs draw the words in place, and DiaCraft reads them
    back as they were while their characters are the ones written.
  - A group of the file whose text changed has its face written again. One that gained text gets a face, and one that lost it
    loses it.
  - DiaCraft folds the face back into the group, with or without an entry, taking the markup's words when another program
    changed them. A group whose entry keeps no frame takes its face's frame. A group with two faces folds the first and reads
    the second as a shape, with a warning.
  - **A group's frame is judged against the box of its members**, at a millionth of an inch or a billionth of the group's
    largest length, whichever is more. A group of members turned by any angle is the box, and is written with no note.
  - A group whose frame is not that box is written as its members, with one note for each such group naming it and its page.
    Such a frame is held by `LockCalcWH` after a member moved out, has a margin, or has a pin set away from the middle.
  - A group in a group is judged by the box of its leaves. A group of the file that a save changed something under is judged
    the same way. A connector glued to the group itself is named in the note, because its end stays where it was in the file.
  - **DiaCraft's document file keeps such a frame** for a group whose `draw:name` is its own on the page and that no connector
    is glued to. It keeps it too for a glued group whose frame is still the box with only its local pin elsewhere, such as a
    UML classifier's at its bottom-left corner.
  - The entry holds the members' box in the frame (`box`) and the frame (`frame`: the width, the height and the local pin). A
    save gives such a group a name of its own, as it gives one with data (below), and gives no note for it.
  - The reader puts the frame over the box while the members' box is the size it was written beside. A group another program
    moved whole keeps its frame. One whose member another program moved apart reads as the box, with one warning
    (`diacraft_group_frame_stale`).
  - The markup holds no frame of the group, so other programs read it as its members' box, and the figure below when it draws
    one.
  - A group with no name of its own, an upright, unflipped glued group whose frame is not the box, and every upright group of a
    flat drawing keep the note.
  - **A group's own outline is no edit of its element:** its `Geometry` rides in its entry, so a resize of a group of the file
    that draws a figure of its own is saved.
  - **A group that draws a figure of its own is written with one more member:** a custom shape on the group's frame. Its path
    is the group's `Geometry`, with its master's merged in. Its automatic style says the group's fill and line and carries
    `diacraft:face="1"`.
  - The figure member is first when `DisplayMode` is 1, and last otherwise. A group whose `DisplayMode` is 0, or whose outline
    is rows no path can say, has none.
  - The figure member has the group's layer, no name and no id, takes a number among the page's shape elements, and is no shape
    of the model. A group with an entry is read by it.
  - A group with no entry, from a file another program saved without DiaCraft's document file, takes the member's frame, its
    `Geometry`, and the fill and line its style gives. A text on it is not read, and the reader says so.
  - A save writes the figure of a group of the file again, in its place, when the group, a group round it or the page changed.
    A figure that moves between first and last is taken out and written anew.
  - A save writes a figure for a group of the file that has none once the group changes, and takes it out when the group draws
    none. A save that changes nothing of the group leaves it as the file has it.
  - **A picture that is a member of an added group is written where the group's map puts it.** An added picture that holds
    members is refused in words.
  - **An added line or connector that holds members** (a block arrow, a bus) **is a group in the file.** Its entry holds its
    two ends, their formulas and what each is glued to, and its frame. The save says how many such groups a page has and how
    many of their ends are glued (`line_groups`), because other programs show what they draw and not their ends.
  - A shape or a group whose `Width` or `Height` is 0 or negative (a line drawn to the left, a flat arrow) is drawn on a
    frame of the same middle with sides above 0. DiaCraft reads its own sizes back from its data in the file.
  - A line in a group keeps a pin or an angle that its two ends do not say, until another program moves an end.
  - Read again, it is the same one-dimensional shape. An end that another program moved with its group stands where the group
    has it in the file, with no glue and no formula, and one warning says so (`diacraft_group_ends_moved`).
  - A group's own cells beyond its frame, its sections, its `ID` and its link to a master ride in `group` entries of
    DiaCraft's document file. A group that a formula or glue names has an entry for its `ID` alone.
  - An entry is **found by the group's `draw:name`, which is unique among the page's groups**. A group made in DiaCraft with no
    name is named `Group_<ID>` (`Group_<ID>_2` when a group of the page has that name) in the saved copy, and its entry has no
    `nth`.
  - **Of the groups of a page that share a name, one keeps it**: the file's own, or else the first added one from the back.
    Each other added group is written as `<name>_<ID>` (`<name>_<ID>_2` when that is taken), and its entry says the name it
    was given (`given`). DiaCraft reads the given name back, and a later save writes the same names. Another program shows the
    written one.
  - A flat `.fodg` has no document file, so the groups of one name keep it there.
  - **A group of the file that holds no data of its own** has no entry to find, and is written with no name, as the file had
    it. That is a group with no cell beyond its frame, no section, no named `ID`, no master link, and only the four standard
    connection points.
  - An entry for a group with no name, an empty one or a shared one says its place among the groups of that name in `nth`,
    always, the first too. It keeps no `ID` alone.
  - Such an entry is written only when the file holds it, or holds it for the same group at another place. A save that moves a
    group among the groups of its name, by a regroup, a delete or an added group before it, writes the entry with the changed
    `nth`.
  - So data given to an unnamed group of the file is refused in words, and no program that reorders, adds or takes away groups
    moves a group's data to another.
  - **That refusal has words of its own, and none of them says to undo.** It names the group (`the group with no name numbered
    2 on the page "Page-1"`) and says nothing was written; for a flat file it says so.
  - It gives three ways out: name the group, put its data on a shape beside it, or use Save As to save the drawing as a
    `.diacraft` file, which holds it.
  - The cause is the group's, not the last change. A second save, a save after another shape moved, and the undo of that move
    leave it as it was. The words are short, because the window shows the first 300 characters of a refusal, and cut the page
    name at 40 characters.
  - **A group with no connection points says so in its entry**, because the reader gives every group the four standard rows. The
    group comes back with none.
  - A line or connector with none says the same on its own style. A segment's outline that holds a flag of its own (`NoFill` 1,
    as `connector.add` makes it) is carried whole. A group with no key of its own gets no entry for its connection points
    alone, and comes back with four.
  - **What a group's own markup gives it is no data of DiaCraft's.** A nameless group of the file whose data is still what its
    markup gave it (its graphic style, `draw:style-name`, and its glue points, `draw:glue-point`) needs no entry, because the
    reader builds that data again.
  - So a save that rewrites the document file for something else, such as a window setting turned, is no refusal. It keeps the
    item of the group's VSDX data ([the `.diacraft` format](../diacraft-format.md), 7.3). The same group given data in
    DiaCraft is still refused.
  - **This is judged up to a save's rounding.** A cell value within a trillionth of an inch and of its own size is the same
    number, so a moved nameless group with glue points of its own saves again.
  - The cached value of a formula cell is not judged for a group whose entry is left out, because the reader makes it again, so a
    resized group saves too. A name, a formula, a unit, a place and every other attribute must be equal.
  - **A group of the model is the file's by the element it is in, never by its `ID`.** A shape put last, taken out or added in
    a save changes the `ID`s the reader gives the shapes after it. The save's two indexes say which element each shape is.
  - The reader reads the entries before the pages. An entry no group of its page takes, because the group was renamed or taken
    away in another program, is warned of once (`diacraft_group_unclaimed`). A page that has none is warned of
    (`diacraft_group_unknown`).
  - **An entry with no `nth` binds to a group only while exactly one group of the page has that name.** Else it is left unread,
    with one warning (`diacraft_group_name_shared`). The `ID` of an entry no group takes is given to no other group of the
    page, so a formula that names it reads no shape.
  - A copy of a group that holds an object is refused in words, as a copy of an object on the page is. A member the file holds,
    put into the group, moves into it with its object.
  - A group dropped from a master of several shapes carries its links to the master (`master`, `master-shape`) in its entry,
    and a file read again has them. A saved group can be moved, given data and deleted.
  - **A shape of the file can move into or out of a group.** Group, Ungroup, Add to Group, Remove from Group and an added shape
    put into a group of the file are saved into the file.
  - Each element of the file moves whole into the list that holds its shape (the page or a `draw:g`). It keeps its bytes: its
    name, layer, styles, text, `xml:id` and `draw:id`, kept attributes and children, and its position.
  - What changes is `draw:z-index` (none inside a `draw:g`; a page whose top-level shapes carry it is numbered again), the
    formulas in DiaCraft's data, `diacraft:id` when a named shape's number moves, and a position the same save moved.
  - A group taken apart loses its tags, title, description, face, entry, and its automatic style when nothing else names it. A
    hyperlink round the group goes with it, and a hyperlink round a member moves out with the member. A connector keeps its
    element and its glue.
  - **Refused in words:** a group's rename, and in a flat `.fodg` a regroup that would move the number of a group that a
    formula or a connection names.
  - **A flat drawing keeps none of a group's own data**, because it has no document file. User cells, Shape Data, its own
    connection points beyond the markup's, alt text, and any other cell or section the markup does not give a group are
    refused in words.
  - The words name the group, say a flat file keeps none of it, and hold no "Undo"; nothing is written. The data goes on a
    shape beside the group, or Save As writes a `.diacraft` file. `edit.undo` takes the data back, and the save is then no
    edit.
  - In a flat drawing, what the markup gives a group, a group moved or resized, data on a member, and an added group that holds
    none are saved as in a package. A master link is refused as in a package. A group made in DiaCraft comes back from a flat
    file with the four standard connection points.
  - A Data Flow's label is written as the text of its connector, with its place carried, and the route of a connector that
    moved is written again.
- A group read back from an `.odg` keeps its size and place formulas, and so do its members.
  - A group's own `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY`, `Angle`, `FlipX` and `FlipY` that hold a formula,
    its own or its master's, ride as cells in its entry, formula and value.
  - The reader puts each over the cell it rebuilt while the value agrees at the precision of a group's frame: an `Angle` within
    a billionth of a radian, a flip exactly. Else it keeps the rebuilt cell without the formula and warns once
    (`diacraft_group_frame_stale`).
  - A member at any depth keeps every formula of its frame and pose cells, its own and its master's, on its own style. The
    reader gives it the markup's value before it judges the formula. A member another program moved or resized loses that
    formula, with the warning `diacraft_stale`.
  - **Every group keeps its frame:** a glued group, one keyed by `nth`, and one in a flat `.fodg`, whose `box`, `frame` and
    `turn` go on its automatic style (LibreOffice drops them on a save).
  - So a reopened org chart position widens its parts, a UML class grows with its compartments, a page design follows the
    page's size, and the check after a save names no frame formula lost.
  - A frame that is not numbers, or is past the reader's limits, is written as its members with the note
    `group_frame_not_kept`. Other programs draw the members where the markup puts them, and end a connector glued to a group
    on its members' box.
- A group of the file whose members are all made again is written anew where it stood. Examples are the
  Planting Key when it shows other parts, a position after `orgchart.change_family`, and a group after Change Shape
  (`shape.change`).
  - The engine flattens it as an added group. When it needs a key, it is named by an `ID` it keeps, the same at every later
    save: `Group_<ID>` when it has no name, and `<name>_<ID>` when another group of the page keeps its name.
  - What names the group by its `ID` follows it. A connector of the file glued to it is glued to the rewritten element, and a
    comment on it stays on it. Containers, formulas, hyperlinks and layers are as they were.
  - Another program's nameless group that holds no data stays nameless. **Still refused:** a shape added to a group of the
    file that keeps one of its own members.
- A classifier list is a group of its parts, with its items beside it.
  - Its local pin at its bottom-left corner is kept in the group's entry, glued to or not. So the file reads back with the pin
    as two lengths of 0, not `Width*0` and `Height*0`, and the save says nothing of the frame.
  - An `.odg` has no list. A UML Class, Interface or Enumeration (its four header parts) is written as a `draw:g` of the parts,
    its name in the group's face, and each Member and Separator as a shape of the page. LibreOffice Draw shows a group and
    free shapes.
  - DiaCraft's data beside the shapes holds the list's `Relationships`, its `User` rows, each item's tie, and the formulas by
    which a part follows its group (the master's `GUARD(Sheet.<group>!Width)` and the like), naming the group's own `ID`.
  - A classifier made in DiaCraft, saved in place and read back, shows its name and saves again as the same bytes, and its
    parts follow a resize. A Member's height stays its master's `TEXTHEIGHT` formula, so after a reopen a Member fits its
    words.
  - The name becomes the group's own text on reading. A program that saves the file again may drop DiaCraft's data: DiaCraft
    then reads a group and free shapes, and nothing is laid out. The reference app's own form comes back the same.

### What an `.odg` save refuses

- **A refusal is in the writer's words, with nothing written and the session as it was** (`EngineError::Failed`). The window
  shows it as its banner, the CLI prints `step N (file.save): ...`, and the MCP server returns an `isError` result. The cases
  are:
  - an outline edited in a shape of the file that no path can say, and a text edit lists;
  - in a flat `.fodg`, a regroup that moves the number of a group a formula or a connection names;
  - a page whose `draw:z-index` values repeat, when an added shape or a reorder cannot be read back in the model's order;
  - a text set on an object frame of the file (a chart, a table, an embedded file), which has no place for words;
  - a text set on a picture whose image holds words another program wrote, because they would be lost;
  - a shape of the file made into a group, as a data graphic made of items (`data_graphic.apply` with `graphic`, and `data.link`
    with one) and Convert to Group make it;
  - the flips refuses, and a carriage return.
- **A refusal for something of one shape names it.** Examples are an outline no path can say and a text cell whose formula has
  no value. The words name the shape and its page, counted from 1 (`shape 3 on page 2`). Where one cell is the cause, they name
  it as a formula spells it (`Geometry1.NoLine`, `Char.Color[1]`).
- **Every refusal says the way out.** The words end with "Undo the change (edit.undo) to save", and the undo is followed by a
  save. The refusal for a group with no name that holds data has its own words and no undo. A refusal that an
  undo caused says to redo.
- **A refusal for the work or memory of a save says one reason.** It reads "as an .odg this drawing needs more work or memory
  than a save may take, because each shape is written with all that it takes from its master". It gives no count. It asks for
  an undo only when the drawing has a change to take back.
- **A picture's words are written in its image.** LibreOffice Draw shows them over the picture, and DiaCraft reads them back
  as the picture's text, with their formatting. DiaCraft shows the words another program changed there. It keeps the words of
  a picture that another program made as they are, and does not show or edit them.
- **The words of an added object frame ride in DiaCraft's data.** The save warns that other programs do not show them
  (`object_words`).
- **Two shapes of a page with one `ID`** (a VSDX file may hold them) **get their own when the drawing is saved as
  `.odg`.** The first shape keeps the `ID`, and each later one takes a free number. The save says how many
  (`shape_ids_given`), and the session has the same numbers as the file.
- **A shape with two sections of one name** (two `Character` sections, say) keeps both, in their order.
- **How much a file holds.** One `.odg` file holds about 300 Tasks of the BPMN stencil.
  - The limit is on the memory a save may use, 2,766 MiB. The style of each member of a Task carries its whole geometry as escaped
    XML, hidden marks too, with formulas that name its own instance. So no two Tasks share a style.
  - A save past the limit writes nothing and says the reason above. The types of file that take the drawing stand before these
    words.
- **A curved connector is written.** Its spline is written as the cubic pieces that draw it,
  which a curved draw.io connector opens as too, and its own rows are carried. A curve of one straight leg is written as that
  line. So `connector.add` and `connector.style` give no `warnings` for it, as for every master of the built-in stencils.

## draw.io files

`file.open` reads a draw.io file, and the window, the command line (`convert`, `export`) and the MCP server reach it through
that command. A draw.io file opens as a drawing with no file. DiaCraft writes one too: Save As, Save, Export and `convert`
write the whole drawing as a `.drawio` file, or inside a `.drawio.svg` or `.drawio.png` picture. A paste reads draw.io's copied
diagram text with the same reader, and Copy as draw.io Diagram writes one for the clipboard ([clipboard](clipboard.md)).

### Opening a draw.io file

- The bytes decide. `file.open` asks the `.diacraft` sniffer, then the `.odg` sniffer, then the draw.io
  sniffer, and only then the VSDX reader. The draw.io sniffer looks at no more than 64 KiB for the root: `mxfile`, a bare
  `mxGraphModel` or `diagram`, an SVG or PNG image, or an `mxlibrary`.
  - **The name is never looked at.** A draw.io file called `a.xml`, `a.dio`, `a.vsdx` or nothing opens as one. So the window's
    Open dialog lists only `.drawio` and `.dio`, while `file.open` takes any file whose bytes are one.
  - **A diagram inside a picture** opens as that drawing, whatever the file is called. That is an SVG whose root's `content`
    attribute holds a drawing (as it is, URI-encoded, or Base64 of its `escape` form). It is also a PNG with a `tEXt` or `zTXt`
    chunk of keyword `mxfile` or `mxGraphModel` before its first `IDAT`.
  - Only the SVG's root start tag and the PNG's chunks before `IDAT` are read. The picture round the diagram is neither read
    nor kept. A budget passed while deciding (64 MiB of `content` or of an inflated chunk, 200 to 1 past 1 MiB) is a refusal
    in words, with its class.
  - A file the reader says is no drawing of its kind goes on. That is an SVG or PNG that holds none, such as an SVG whose
    document type has an internal subset, or a PNG whose chunks run past the file or past 10,000.
  - An SVG or SVGZ then starts a drawing holding it as a picture, and any other file goes to the VSDX reader,
    whose refusal says what it is not. A library of shapes (`mxlibrary`) is refused in words by `file.open` and by
    `stencil.open`.
- An import is a drawing with **no file and no bytes**. It opens clean, with no unsaved mark until an edit,
  and has nothing to undo (`history: {undo: 0, redo: 0}`).
  - Its title is the file's stem: `flow.drawio` is `flow`. The endings `.drawio.png`, `.drawio.svg`, `.drawio`, `.dio` and
    `.xml` come off in any case, and a drawing from inside a picture loses a plain `.svg` or `.png` too.
  - `file.save` is refused as for any drawing with no file (`this drawing has no file yet: use file.save_as to give it one`).
    `file.save_as` writes a `.drawio` file, a `.diacraft` file, a VSDX type or an `.odg` from the model. The
    file it came from is written only by a Save As or an export that names it.
  - The result's `file` is `{variant: "drawio", kind: "drawing", form: "plain" | "compressed" | "svg" | "png" | "page",
    new_from_import: true, bytes, pages, warnings, warning_count, skipped_count: 0, diacraft: {state: "absent"}}`.
- The engine finishes the drawing before it is the session's.
  - **Every page is worked out once**: every formula cell, because the reader cannot work `TEXTWIDTH(TheText)` out. The pages
    share one budget of an edit's steps. A page past it keeps the reader's values, and the card says how many pages
    (`drawio_values_not_worked_out`). On every page the budget reached, a full evaluation changes no cell.
  - **The right-angle connectors the reader lists are routed** (no waypoint, both ends placed), a page at a time, as
    `connector.reset` routes a connector. At most 10,000 are routed for the whole open, in the file's order.
    The rest keep the reader's first guess, and the answer counts them (`left_unrouted`).
  - **A connector's own label is put where the file puts it along the route**: the share of the length rounded to a whole
    px, the distance to the left of the way, and the offset.
  - Only `TxtPinX`, `TxtPinY` and `TxtAngle` are written, so the block's size and the file's background stay. A connector with
    no label of its own has the place, as every connector DiaCraft routes has.
  - The routing's commits share one index of the drawing's readers, as an edit's do, so their cost grows with the pages and
    not with their square.
- **An end of a draw.io connector whose terminal is another connector** is glued by point glue to a
  connection point the reader adds on that connector. The place is draw.io's, from the points of that connector as the file
  gives them.
  - A **fixed** end is at its `exitX` and `exitY` (`entryX`, `entryY`) shares of their box plus its offsets. Its row is `X`
    `Width*<a>` and `Y` `Height*0.5` plus the distance to the left of the line from begin to end.
  - A **floating** end is half way along the path. Its row is the middle of its own path (`PNTX(POINTALONGPATH(Geometry1.Path,
    0.5))` and `PNTY(...)`), so it stays at the middle when the connector is routed again.
  - The end has the `Connect` row and the formulas `connector.add` writes for point glue. An end within half a px of a row
    already added takes it, and a connector takes at most 4,096 rows.
  - The ends are placed in rounds from the connectors that end on none, so a chain is placed from its far end. An end on a
    loop of connectors, on a connector below another, or past the rows is free at its point (`drawio_end_unresolved`).
  - A `.diacraft` or VSDX save keeps the glue. A straight connector on a connector draws to its end wherever the other one
    moves. The window makes such glue by hand ([connectors](connectors.md)).
- **The open routes a connector on a connector after the one it is on**, a link of a chain at a time, when
  the reader listed it to be routed. Links more than 16 apart go together.
  - Else the legs it has are followed square to the end its target's route gave it, so a bend set in the file
    stays where it is on the page.
  - A page with such connectors is taken twice. Until a target is routed, the connector on it stands where the reader put it,
    and a line jump made across it would stay in the target's path.
  - After the open, a move or reroute of the target routes the connectors on it again in the same edit, after it.
    The rows a draw.io file adds hold formulas of the target's width and height, so they follow the target's
    frame.
- The routes an edit writes are read in the same edit. After it writes the routes and their label cells, the
  settle step works out the cells that read the rows of each connector's first `Geometry` section, and what reads those.
  - Such a cell is a shape tied to a connector by `PNTX(PAR(POINTALONGPATH(Sheet.N!Geometry1.Path, ...)))`, or a text that
    shows its length. The work fits within the steps left of the edit's routing.
  - The commit counts only when something reads the written cells, so a move on a page where nothing reads a route makes one
    commit. A tied label follows its connector in the edit that moved it, and one undo takes both back.
- The result has **`imported`**: `{name, notes: [{class, count, cases}], routed, left_unrouted}`. That is
  the file's name as the person knows it, each class of warning the reader and the finish noted (with at most five cases
  each), the connectors routed and the connectors left.
  - The card's sentences are one for each class that applies, and one for the routing. The first says the file was opened as
    a drawing with no file, and that Save asks before it replaces the file.
  - For a format DiaCraft opens and never writes (legacy XML, BPMN, Mermaid, DOT and GraphML), the first says Save asks for a
    file name and the file stays as it is.
  - The result's `file.warnings` holds the same sentences without the first, at most 20. **No sentence names the file's
    format.**
  - A class this build has no sentence for is still said, with its count and class. A test reads the reader's source for every
    class it declares and holds each to a sentence. The field reads back bounded, whatever it holds.
- A connector's label cell with a `rotation` of its own within 3 degrees of the line it sits on (3 included,
  taken modulo 180) is laid exactly along the line.
  - The finish tests each such cell once, on the route the drawing shows. An anchor within 1/100 px of a corner is tested
    against both legs, and takes the nearer.
  - The connector's text holds `TxtAngle` `IF(FlipX=FlipY,0 deg,180 deg)+ANGLEALONGPATH(Geometry1.Path,<t>)+<h> deg` and its
    four anchor rows, written when they are the default too.
  - A label that is a text shape holds `Angle` `ANGLETOPAR(ANGLEALONGPATH(Sheet.<c>!Geometry1.Path,<t>),Sheet.<c>!PinX,PinX)+<h>
    deg`. One past the 2,000 tied labels of a page holds the value of that heading.
  - The term `<h>` is 0 when the label reads along the path's way and 180 when it reads back, whichever is nearer the file's
    turn. Every later route works the formulas out again, so the label stays along its line.
  - A `rotation` of 0 or of whole turns is no turn, and the label stays level. A turn further from the line is the file's
    heading on the page, which no route changes. A connector's own label is never turned, as draw.io turns none.
  - Open, `convert`, `export`, MCP and a pasted draw.io diagram read the same. VSDX and `.odg` labels keep their cells.
- A connector's label cell with a `labelBorderColor` opens as a box: a text shape tied to the route, lined
  with that colour at 1 px and filled with its `labelBackgroundColor`.
  - When the cell gives no size, it is as big as its text (`Width` `TEXTWIDTH(TheText)`, `Height`
    `TEXTHEIGHT(TheText,Width)`). It is never taken as the connector's text, which has no box.
  - A label cell with no border keeps its background behind the words (`TextBkgnd`). The words of a connector have a white
    background unless the style says `none` or a colour. The border round a connector's own label and a shape's label is not
    drawn: it is counted with the style keys that are not read, and a save writes it back.
  - A label cell with a fill, a line or a `shape` of its own, and a width and a height, is a **figure** on the connector. It
    keeps its outline, fill, line and words, and is tied to the route as a label shape is.
  - A hidden label cell, and one with data, a link, a tooltip or tags, is a shape of its own and is never the connector's text.
    A hidden one stays hidden.
- A refusal ends the open in words, and the open drawing stays as it was.
  - The reader's refusals are `OpenProblem::NotAPackage` for a library or an encoding it does not read, and `Damaged` for a
    document type, an entity, or XML that does not parse.
  - `TooBig` is past a budget of the file, the page, the depth, the work or the model's memory. Each comes with the class word
    and the reader's words, which hold numbers and names cut and escaped, and never the path.
  - **The memory** the model may hold is what is left of the open's reservation after the file, at most the reader's 1 GiB.
    Past it the file is refused as `out_of_memory`, as the other readers refuse.
- The window adds no command: it reads the answer of `file.open`.
  - **The Open dialog's filters** are DiaCraft drawings, the VSDX and OpenDocument types, "draw.io diagrams (*.drawio, *.dio)"
    and All files, each type in one filter only. A test holds each extension to `file.open`'s params doc, and the command
    line's completions to the dialog's lists.
  - `.xml` is not listed, because the bytes decide and a list of every XML file would be no help. A diagram called that opens
    from All files. The browser's chooser takes `.drawio` and `.dio`, and a file dropped on its page opens whatever it is
    called.
  - **The card** is the engine's words for the result's `imported` field, over the drawing, under the message and over the
    save note. There is one card at a time, closed by its button (`import-note.dismiss`), and gone when another drawing
    replaces the open one.
  - The card is never a modal, and takes no key from the drawing. It wraps to the width and scrolls in a window too short for
    it, and `ui.inspect` has its sentences as `importNote`. A file that does not open leaves the card of the open drawing.
  - **The status bar's list** of what the reader said is the sentences after the first, a line for each class. It says "and N
    more notes" only past the twenty the answer holds. The answer's `warning_count` adds up the counts of the classes (forty
    shapes are forty), while the window counts sentences.
  - **Save** on an import asks for a name, because the drawing has no file. It offers `<stem>.drawio`, the diagram type first
    and the other types after it, in the folder the diagram came from (a browser starts nowhere).
  - Replacing a file asks first: the desktop's dialog, and in a browser that only downloads, the window's name card when the
    name is the diagram's. A compressed diagram is saved compressed, and every write of a `.drawio` shows the summary card.
  - The title is the stem, with no mark until an edit. The diagram's own file is written only by a save or an export that names
    it, and the person is asked first when it would replace the file.
  - The desktop window takes a dropped file, asking first about unsaved changes, and the browser's page takes a drop.
- The text and data of a shape.
  - A label is the shape's `Text`, its HTML runs `Character` rows and its paragraphs `Paragraph` rows. A label of line breaks
    alone is text, while one empty line is none, as an empty value is. A plain label keeps a line break at its end. In an HTML
    label a line feed of the value breaks the line, as draw.io draws it, unless the style has `nl2Br=0`.
  - A right-to-left paragraph (`textDirection=rtl`) carries `Flags` 1, and its `HorzAlign` is the one `align` or `text-align`
    says. It is then mirrored as every right-to-left paragraph is, so left is drawn on the right. Whether the
    file means that side is open ([gaps](../gaps.md) F221).
  - The title of a swimlane, and of a table with a `startSize`, stands in its header, at the top or at the left as the header
    does. A table row draws the sides its style gives.
  - A label beside, above or below its shape that does not wrap begins, ends or is centred where the shape's own width would
    put it, as it is aligned, so a long label does not cross the shape.
  - A wrapper's properties are the shape's `Property` rows (names made safe and unique, 320,000 at most). Its link is a
    `Hyperlink` row, its tooltip the `Comment` cell, and its tags the row `drawio_tags`.
  - The page's own data are `Property` rows of the page, its tags the page's row `drawio_tags`, and the file's variables the
    document's custom properties. A `.drawio` save writes a shape's `drawio_tags` back as its wrapper's `tags`, and a page's as
    the `tags` of the page's root wrapper.
  - A layer's data come back on its layer. Its wrapper's properties, `tooltip`, `link` and `tags` are rows of the page named
    `drawio_layer_…` and labelled `<layer>: <name>`, which a save writes on that layer.
  - A row whose layer is renamed or removed is saved as the page's own data. A link that is no web address is counted
    (`drawio_link_dropped`).
  - **Placeholders** (`%name%`) work in a label whose wrapper says `placeholders="1"`. A property of the shape is a field
    (`Prop.<row>`), and `%page%`, `%pagenumber%`, `%pagecount%` and `%filename%` are the fields `PAGENAME()`, `PAGENUMBER()`,
    `PAGECOUNT()` and `FILENAME()`.
  - Any other name found (a shape above it, a variable of the file, `%id%`, `%width%`, `%height%`) is copied into the text at
    import. `%date%`, `%time%` and `%timestamp%` are left as written and counted (`drawio_placeholder_frozen`), because a read
    has no clock.
  - **After the open**, on every page the budget reached, every cached value is the evaluator's, with no cell left out. The
    width of a label that does not wrap is `MAX(Width,TEXTWIDTH(TheText))`, which the reader caches as the box's and the
    finish measures.
  - **The file's name field** is `FILENAME()` with no text until the drawing is saved. `text.update_fields`, or a Save As and
    then that command, shows the name.
  - **A field of a value with a line feed** shows and caches the property's own text. A copied value has a soft break (U+2028)
    where it had a line feed.
  - **A shape of more than 512 properties** is held whole in its `Property` section: the ShapeSheet window, `sheet.read` and
    every saved format have them all. `shapedata.list` refuses it as a whole, so the Shape Data window shows "the shape has
    more than 512 shape data fields, and at most 512 are read".
  - **Every connector has No Fill** (`FillPattern` 0), as the connectors DiaCraft makes have; a file gives a connector no fill.
  - **Saved as `.odg`**, an import reads back with no difference of this kind: a connector's text keeps the margins and
    vertical alignment of its text block, and tied labels' formulas and the No Fill of connectors are kept.
- An import holds what a drawing DiaCraft makes holds.
  - Every connector has `ObjType` 2 and `GlueType` 2 beside No Fill. A floating end is glued to the whole of
    its shape (a `Connect` row with `ToPart` 3) and holds plain places.
  - **A save across to a VSDX type gives it the `_WALKGLUE` formulas and the trigger**, and from then on the
    session's drawing is the drawing its file reads as.
  - A field's row holds the picture of its kind (`@` for a text, `esc(0)` for a number), and every text a cell holds says
    `STR`. A `Character` or `Paragraph` row of `IX` 1 or more holds every cell the root states for its section beside its
    format's.
  - No two pages have one name **compared without regard to case**: a repeat gets " (2)", " (3)" and so on. The
    root style is a blank drawing's, which states the text cells.
- A cell that holds others opens as a group drawn behind its members, because draw.io draws a cell and its
  label before what the cell holds.
  - The group's own sheet holds `DisplayMode` 1, so its fill, line and words are under every member. The root style keeps 2, and
    a shape that holds nothing gets no such cell.
  - That covers containers, swimlanes, tables and their rows, shapes that hold a port or a connector, `group` cells and groups
    at any depth. It also covers the group a label makes with its picture.
  - Open, `convert`, `export`, MCP and a pasted draw.io diagram read the same, and the open's card says nothing of it. A VSDX
    save writes the cell, and an `.odg` save puts the group's figure first in its group.
  - A `.drawio` save does not write the cell. A group that draws its figure or its words over its members is written with a
    front cell, and reopens drawn in front. A group that hid them reopens with them shown behind its members.
  - **The front cell** is a plain cell, the last child of its group, named `<group id>_front`, in the group's own box, turned and
    flipped as it, with no connector on it, in a group that draws nothing itself. It is no shape: the group takes its figure and
    words and draws them in front (`DisplayMode` 2), and keeps its own name, data, link, locks and connection points. A
    changed text, font, colour or outline of it is taken as it is. A cell that another program moved, resized, turned, wrapped,
    connected, gave a child or followed with another stays an ordinary member, and the group has no figure and no words.
  - A flipped group's connection points are mirrored with its outline, as those of a flipped shape are.
- A data address of PNG, JPEG, GIF, BMP, WebP or SVG is decoded once for each distinct address. It is
  checked by its first bytes against the type it says, and held as its own bytes, shared by every shape that shows it.
  - One picture is at most 32 MiB decoded and 64 megapixels by its header, and all the pictures of a file at most 256 MiB.
    `image=def(n)` takes the page's `n`-th `def`.
  - A `shape=image` is a `Foreign` shape with no fill and no line. With `imageAspect` on (the default) and a size in the
    picture's header, `ImgWidth`, `ImgHeight`, `ImgOffsetX` and `ImgOffsetY` are formulas of the box that keep the ratio,
    centred. Otherwise the picture is stretched.
  - An `image` on another shape (a `label` or `icon` style) makes it a group of its own outline and text with one picture
    member. The member is `imageWidth` by `imageHeight` px (42 unless said), flush with the side `imageAlign` names and
    placed by `imageVerticalAlign`.
  - That picture is over the shape's fill, and over its words where the two overlap. draw.io draws the words on top, but a group
    has one place for its figure and its words together. The usual styles put the words beside the picture or
    under it.
  - A `shape=image` that holds members has the picture as its first member, filling its box. A hidden cell's picture has an
    image box of no size, because the renderer draws a picture whatever its geometry says.
  - **Nothing is fetched.** A picture named by a web address or a path is a rectangle with no fill and a thin grey line
    (`drawio_picture_not_embedded`).
  - An `http`, `https` or `mailto` address, or a plain relative path, is kept as a `Hyperlink` row after the cell's own link. A
    script, a file, a share, a drive, an absolute path or a path that goes up is not kept.
  - A data picture that cannot be read (`drawio_picture_unreadable`) or is past a cap (`drawio_picture_too_large`) is the same
    rectangle with no link. GIF is held and saved, and drawn as a placeholder. SVG and WebP are shown through a PNG made of
    them.
- A page whose `backgroundImage` is a page link is given the linked page as its `BackPage`, and the linked
  page is a background page.
  - A link to no page, to the page itself or one of a loop gives no `BackPage` (`drawio_background_link_dropped`). A background
    picture is not kept (`drawio_page_picture_dropped`).
  - A `background` colour other than white and `none` becomes a background page named "Background colour", numbered when the
    name is taken, one for each colour and drawing scale. It comes after the file's pages.
  - It holds one rectangle the size of the largest page of the colour, with size and place formulas of the page, no line and
    `LockSelect`. The pages of the colour take it as their `BackPage`.
  - A page number or page name field on a background page shows the first page that uses it, directly or through other
    background pages.
  - A page that has a background page keeps it, and its colour is dropped (`drawio_page_colour_dropped`), as is a colour when
    no page can be added. A value that is no colour is not read (`drawio_attribute_unreadable`).
- Each page of an opened draw.io file takes its own measurement units.
  - **DiaCraft's attribute** `diacraftUnits` on the page's `diagram` element wins. It is the code of any unit a page can
    measure in: Measurement units' twenty and also `NM`, `DL`, `DP`, `DT`, `DE`, `C_D` and `P_PT`, in any case, with the
    spaces at its ends left out.
  - A page without it, or whose value is no code, takes its units from its paper, the model's `pageWidth` and `pageHeight`.
    One `drawio_attribute_unreadable` for the page names `diacraftUnits` when the value is no code.
  - An ISO A or B size (A0 to A10, B0 to B10, JIS B4 and B5, and draw.io's own entries of A0, A1, A2, B4 and B5) is
    Millimeters (`MM`). Both values must be given, and they are read with no repair.
  - A US size (Letter, Legal, Tabloid, ANSI engineering C to E, ANSI architectural 9 × 12 to 36 × 48 in, Folio, Executive and
    Statement) is Inches (`IN_F`). Either way round counts, within 1 px on each side.
  - Any other size, a page with no model and a page that gives no whole paper follow the system's measurement region, as
    `file.new` does with no `units`. A page added for a page's colour measures as the first page that takes it.
  - The units are given as `page.units` gives them. `DrawingScale` holds the code as its unit, and the page sheet's size, scale
    and margins are shown in millimetres for a metric unit (`MM`, `CM`, `M`, `KM`) and in inches for any other.
  - No value changes, so the pages are as large as they were, and the rulers follow the page's unit. The shapes' cells stay in
    inches. The command line's `convert` and `export`, and the MCP server, open by the same rule.
- An inline stencil (`shape=stencil(…)`, or a `shape=def(n)` that names one) opens as its outline. Each
  figure a paint follows is one `Geometry` section whose rows are formulas of `Width` and `Height`, so a resize keeps it.
  - A `stroke` gives `NoFill`, and a `fill` gives `NoLine`. A `background` figure is painted by the first paint of
    `foreground`, or filled and lined when there is none.
  - A `quad` is one `RelQuadBezTo` row and a `curve` one `RelCubBezTo` row, holding the curve in shares of the box (formulas of
    `Width` and `Height` in a stencil that keeps its ratio).
  - Arcs are `EllipticalArcTo` rows: an arc of more than three quarters is two, and a `roundrect`'s corners are arcs, not the
    shape's `Rounding`. In a stencil that stretches, an arc's angle and ratio are formulas of the box too, so a resize draws the
    stretched ellipse.
  - `aspect="fixed"` keeps the ratio, and `direction` and a group's flips turn and mirror it. The stencil's `connections` are
    the shape's `Connection` rows unless the cell has its own `points`.
  - What the stencil sets inside (colours, alphas, dashes, widths, line joins and caps, fonts, `text`, `image`,
    `include-shape`) is dropped and counted once a shape (`drawio_stencil_style_dropped`).
  - A stencil paints its figures one over another, so a filled figure inside an earlier filled one is no hole: it keeps its
    lines and takes `NoFill`, and a figure that draws neither is left out. A filled figure round earlier filled ones gives
    them `NoFill`. Two filled figures partly over one another both keep their fill, which leaves the area they share
    empty. The shape is then counted once (`drawio_stencil_overlap`). It is also counted when its figures take more than
    1,000,000 pairs of lines, or 16,000,000 pairs of their boxes, to compare. A `path` of several subpaths is one section, and its holes
    are where an even-odd fill leaves them.
  - A text is decoded once a page. Its XML is at most 4 MiB and 100,000 elements, and a stencil past that or past the model's
    caps is a rectangle (`drawio_stencil_too_large`).
  - One that fails to decode or parse is a rectangle counted as `drawio_shape_approximated` under the name `stencil`. Either
    rectangle takes the corners `rounded=1` gives a box. One with a document type refuses the open, as a page with one does.

### Library shapes drawn as DiaCraft's masters

- A shape of draw.io's libraries that DiaCraft has a master for opens as an instance of that master.
  - **The key table** is one data file of the draw.io reader (`crates/mxfile/src/model/library_keys.tsv`): `key<TAB>master<TAB>
    kind`, and a `<TAB>condition` for a name whose master the style's values choose. It is read only while a file is read.
  - A key is a `shape` value exactly as written (`mxgraph.Flowchart.annotation_1` is no row), or the shape and its icon joined
    by `|`. No key is a name, an alias or a search word of DiaCraft's. The table is the list of what is drawn; the rules below
    say how.
  - **The flowchart library.** `annotation_1` and `annotation_2` are the BPMN Text Annotation. 27 more names are DiaCraft's
    flowchart masters. Two go by the picture draw.io draws, not the name: `database` stands upright and `direct_data` lies on
    its side.
  - Among those, `or` is Summing Junction (a circle with two diagonals), `or_2` and `summing_function` are Or (a circle with an
    upright cross), and `summing_junction` is Summing Junction. The wave of DiaCraft's Document and Multiple Documents stays
    the mirror of draw.io's.
  - `start_1` and `start_2` are `figure` rows, drawn as an ellipse. `loop_limit`, `sequential_data`, `paper_tape`,
    `parallel_mode`, `card` and `transfer` have no row.
  - **The basic library** has 31 rows, such as `rect` (the Rectangle; its corner styles and inner band are not drawn),
    `isocube` (the Cube), the stars, triangles, Basic Shapes and Decorative Shapes. Its `document`, callouts, `x`, `tick`,
    `polygon`, `pie`, `arc` and the other names with no DiaCraft figure have no row.
  - **The block arrows** are chosen by the style, an absent value being draw.io's own (`direction` east, `notch` 0, `dy` 0.6).
    `arrow` with a shaft and no notch is the Right, Left, Up or Down arrow by its `direction`.
  - With a notch and a shaft, east only, it is the Notched arrow, and with a notch and no shaft (`dy=0`), east only, the
    Chevron. With neither it is draw.io's Signal-In Arrow, which has no row.
  - `twoWayArrow` is the Left-Right arrow (east or west) or the Up-Down arrow (north or south). The name `stripedArrow` (east
    only) is the Striped arrow, and `bendArrow`, `uTurnArrow` and `triadArrow` (east only) are the Bent, U-Turn and Left-Right-Up
    arrows. `quadArrow` is the Four-Way arrow in any direction.
  - **BPMN.** `event`, and the older `shape`, is the Start Event with `outline=standard`, the Intermediate Event with
    `eventInt`, `eventNonint`, `catching`, `boundInt`, `boundNonint` or `throwing`, and the End Event with `end`.
  - `gateway2`, and the older `shape` with `outline=none` and a `symbol` ending in `Gw`, are the Gateway. The names `task` and
    `task2` are the Task with no `bpmnShapeType`, the Sub-Process with `subprocess` and the Call Activity with `call`. The names `data` and
    `data2` are the Data Object.
  - The other BPMN names and values have no row, `bpmnShapeType` `transaction` among them. An event's `symbol`, a task's
    `taskMarker` and a gateway's `gwType` are not put into the master's Shape Data, so the instance shows the master's default
    trigger and type.
  - **C4.** `person` and `person2` are the Person, and `webBrowserContainer`, `webBrowserContainer2` and
    `mobileDeviceContainer` the Container; the browser or device frame is not drawn. draw.io's other C4 entries are plain
    shapes that carry C4 data. A BPMN or C4 shape turned by `direction` is a stand-in.
  - **The cloud icon libraries.** The two palettes' names, 372 of the newer and 173 of the older, are rows each to one of
    DiaCraft's generic cloud masters.
  - An icon-carrying shape (the resource icon, the product icon, the group frame) is looked up by the shape and its icon, then
    by the icon alone when it is itself a library name with a row, then by the shape. So one row serves a name used as a shape
    and as an icon.
  - An icon with no row, and every name with none, leaves the shape a stand-in that keeps both names. A group frame is reached
    by its group icon, and one that holds members stays a group with the stand-in frame.
  - The file's fill colours the master's tile and its line the glyph (the tile has no line). A label below the box is the
    shape's own text block there, and the master's own name text is not shown.
  - **The Kubernetes icons and other cloud libraries** are 112 more rows. The Kubernetes palette's `icon` and `icon2` are each
    joined to the 39 values of `prIcon` (`mxgraph.kubernetes.icon2|c_role`), each the Icons for Kubernetes master of the
    value's name with `_` written `-` (`kubernetes.c-role`).
  - A value that is none of the 39 (`control` among them), and an icon with no value, leave the shape a stand-in. The other
    rows are 23 of the second cloud library, nine of the third and two of the management library.
  - A Kubernetes master is a group of two constant paints, so its picture is the set's own blue and white. The
    group keeps the file's fill and line and a save writes them back, and the label stands under the picture where the file
    puts it.
  - The table's file is the one place besides the cloud import keys that holds the providers' names, and the brands check lets
    it through as such. No key is shown by the program.
  - **The two annotations turn.** Their rows have the condition `turns`, which every direction meets. An annotation whose
    `direction` is `south`, `west` or `north` opens as the instance with its frame turned, standing where draw.io draws it.
  - Its sides swap for the first and the last direction. `Angle` is the direction's turn plus the file's `rotation`, `FlipX` and
    `FlipY` change about, and its pin is the middle of the cell's box. Its connection points, and the ends glued to them, turn
    with it, and `User.drawio_turned` keeps the word.
  - A label in its box has `TxtAngle` that takes the turn back (the other way round under one flip). For a quarter turn the
    master's two sizes of the text block change about, so it stays level. A label beside the box has its pins carried into the
    turned frame.
  - A save writes the shape's name with `direction`, its box as the cell has it, `rotation` less the direction's turn, the
    flips changed back, and the label measured against that box. This holds after a turn, flip or resize made in DiaCraft too.
  - A label that then stands half a turn or three quarters against the box has its pose said the other way: both flips changed
    and half a turn on. A shape with an outline of its own is written with no `direction`.
  - A cell with members keeps its `direction` in `drawio_library_values` and stays the stand-in's frame. An annotation whose
    master cannot be brought stays the box in the turned frame.
  - **The Notched and Striped arrows are lines** in DiaCraft. The line's begin is the middle of the box side the arrow's tail is
    on, and its end the middle of the side its tip is on. The key `rotation` turns them, and a `flipH` box is a line that runs the
    other way with `FlipY`.
  - The label's `TxtAngle` makes it read as in the box, and a save reads the flips back from it. The line keeps the box's
    length and takes the height its master draws (0.315 in and 0.394 in).
  - Its connection points and text block are that box's. A connector fixed to a side that moved in with the thinner box follows
    it, its legs kept as keeps them; a curved one keeps the file's path.
  - **A block arrow that stays a stand-in** keeps what its style gave `direction`, `dy` and `notch` in
    `User.drawio_arrow_values`, which `.vsdx` and `.diacraft` hold too. A save as draw.io writes them back beside its name.
  - **A BPMN or C4 stand-in** does the same with `User.drawio_library_values`: what its style gave `direction`, `outline`,
    `symbol`, `bpmnShapeType`, `taskMarker` and `gwType` (a C4 shape: `direction`). Each is only a word of letters, digits,
    `_` and `-`.
  - **A `figure` row** needs no master. The reader draws the vertex as `shape=ellipse` is drawn, moves a connector's end to the
    ellipse, keeps `drawio_shape`, and counts it as drawn.
  - **The reader** makes a vertex of a master row as a stand-in and marks it with three transient `User` rows. It does not when
    the vertex holds a member or an `image`, or when no row of its name fits its style. A name with no condition asks that
    `direction` be east.
  - A marked shape is counted as drawn (`drawio_library_shape_drawn`, with its key), not as a stand-in.
  - **The swap** is one step of the engine that `file.open`, `convert` and `export`, the MCP server and a paste of draw.io text
    all take before the finish. In the browser an open first waits for the file of the master's stencil.
  - The swap brings the master into the drawing once, charged to the open's memory. A master that does not fit or resolve
    leaves its shapes as the stand-ins they were, counted so.
  - Each marked shape becomes an instance of it. The outline is the master's, and the stand-in's own `Geometry` goes. The box,
    turn, flips, fill, line, `Rounding`, text and its rows, data, locks and the `User` rows `drawio_shape`, `drawio_icon` and
    `drawio_icon_key` stay.
  - A label in its box loses the cells that place it, so the master's text block shows. A label outside the box, or turned,
    keeps them.
  - The label is the shape's own text. A cell with none shows none of the words its master holds, such as a C4 shape's data or
    the Text Annotation's "Text". A BPMN instance takes the typing itself (`IsTextEditTarget` 1), so what is typed on it is the
    file's label.
  - **Connection points.** A `points` list is the shape's own rows, in place of the master's. With the four standard rows the
    master's show, and a connector glued to one of the four is glued to the master's row at the same place (within 0.5 px).
    Else it keeps a row of the shape's own, as does a row the reader added for a fixed end.
  - The parts of a master that is a group (the Cube, the Pyramid, the Semi Circle, the Smiling Face and the BPMN shapes) take
    the file's fill and line on opening. A part keeps what its master sets itself: a face of the Cube or Pyramid keeps its
    shade, the Smiling Face's eyes stay the line colour, and an End Event's ring stays thick.
  - **Saved as `.drawio`**, or copied in draw.io's clipboard form, a shape that is still an instance of its row's master, with
    no `Geometry` of its own, is written with `shape=<its name>` and its icon key. draw.io then draws its own library shape.
  - A block arrow writes the values that chose its master: `direction` when it is not east, `dy=0` and `notch=15` for the
    Chevron, `notch=15` for the Notched arrow. The arrow's other parameters are not kept, so draw.io draws its defaults.
  - A BPMN shape writes the values that chose its master: `outline` for an event, `outline=none` and `symbol` for the older
    gateway, `bpmnShapeType` for a sub-process or call activity. Where several choose it, the file's own word comes back from
    `User.drawio_library_values` (`outline=catching`, `symbol=parallelGw`). An event's marker and a `gateway2`'s type are not
    kept.
  - Its other keys are a vertex's, and `points` come from its own `Connection` rows only. An edit of the outline, or Replace
    Shape, ends the way back.
  - A Notched or Striped arrow with both ends free is written the same way, as a vertex as long as the line and as high as the
    shape, with its `rotation` and flips. With a glued end it is written as an edge, without the library name.
  - The parts of a group master are draw.io's to draw, and are not written in a save or a copy. Text typed into a part, or an
    edit of its outline, ends the way back, and the shape is then written as the group it is.
  - A figure's shape is written with its name the same way while it is no master's instance and its one outline is still the
    ellipse. Saved as `.vsdx`, `.odg` or `.diacraft`, a library shape is an instance like any other and keeps its `User` rows.
  - **Data and labels in a save.** A shape that keeps a library name (`User.drawio_shape`) writes the Shape Data it holds
    itself, the file's and the person's, not the rows its master gives it. So a draw.io file that is opened and saved gains no
    data, and a row a person fills in is written. Inherited rows are not counted as data kept as text.
  - A label beside, above or below its box, as high as the box and at least as wide, is written as that label position. That
    covers `annotation_2`'s, and any cell whose label position puts it outside without `whiteSpace=wrap`.
  - Such a label is written with the shape's own four margins and no offset that moves the block, and `whiteSpace=nowrap` when
    it is wider than the box. A save and an open again keep the block where it was, on one line. A wider one also keeps where it
    begins, ends or is centred (`align=left`, `right` or `center`).
  - **A flip moves no label.** The pins of a flipped shape's text block are mirrored back (`labelPosition=right` with `flipH`
    has `TxtPinX` `-Width*0.5`), and a label that does not wrap stays against the side it is aligned to. The title of a flipped
    lane that holds shapes is the exception: it goes with its header to the other side.
  - Vertical text keeps `TxtAngle` of the other sign under one flip, so it reads from bottom to top. An opened and saved file
    writes the file's own `labelPosition`, `verticalLabelPosition`, `align` and `horizontal`.
  - **The card** says "*N* shapes from draw.io's shape libraries are drawn with DiaCraft's shapes of the same kind". The
    stand-ins' line names the three libraries with most of them ("*N* shapes from shape libraries DiaCraft does not draw are
    shown as rectangles: 7 of mxgraph.cisco19, 3 of mxgraph.office, 1 of mxgraph.mockup, and 1 more").
  - The `imported` field's note of that class has `libraries`, as `[name, count]` pairs. The shapes of draw.io's other
    libraries, and the names DiaCraft draws no figure of, open as rectangles that keep their name.

### Saving a draw.io file

- `file.save_as {path}` with a name ending in `.drawio` or `.dio` (any case; `.dio` is another name for the
  same file) writes every page of the drawing as a draw.io file. It writes to a temporary file beside the target, renamed
  over it, as every save does.
  - **Every page writes its units** (`diacraftUnits` after its name) on every save, Save As and export. That is the unit of its
    `DrawingScale` by its own code, also one outside Measurement units' list (`P_PT`, `C_D`, `NM`, `DL`, `DP`, `DT`, `DE`), so
    DiaCraft reopens the page in it.
  - A cell with no unit, or one that is neither a length nor a time, writes `IN`, Inches (decimal). A colour page is written as
    no page and carries none, and Copy as draw.io Diagram writes none.
  - **A page is written large enough for its shapes.** The file holds a place, a size and a page to a hundredth of a px. So
    `pageWidth` and `pageHeight` are rounded up to the next hundredth where a shape that ends on the page's edge would be
    written past it, and a metric page reopens at its own size. An open takes an end within 0.02 px of an edge (times the page
    scale, when that is above 1) as on the edge.
  - **The file becomes the drawing's own**, and the drawing is marked saved. A drawing that stands on a `.drawio` is written as
    a `.diacraft` file, a VSDX type or an `.odg` from the model. The words for a name of no type list `.drawio`,
    `.drawio.svg` and `.drawio.png`.
  - **Refused, and nothing is written:** a stencil ("a stencil is not saved as a draw.io diagram"). So is a drawing that holds
    a macro project, unless `drop_macros` is true (`MacrosNotAllowed`); the drawing keeps the project, and every later
    `file.save` into that file leaves it out again.
  - A drawing past the writer's budgets is refused in the writer's words. Every file is counted by the reader before it is
    written, and is refused when the reader refuses it, past its budget of work or memory above all.
  - An outline of more sections or rows than the reader builds of a stencil is saved as a rectangle
    (`drawio_write_outline_as_box`). A shape or page with more rows of shape data than are read (320,000, a master's counted
    with its instance's) is refused by name.
  - `drop_objects` is accepted and changes nothing: an embedded object is written as the picture it shows.
    `file.check_compatibility` of such a name answers `writer: "drawio_model"`, with nothing written.
- `file.save` of a drawing whose own file is a `.drawio` writes it again from the model, in the form (plain
  or compressed) of the Save As that made it its file.
  - **The session keeps no byte of the file**: each save writes it whole, with its summary. A name of another format is refused
    ("the drawing's file name must end in .drawio or .dio: use file.save_as to give it one").
  - A file that something else changed on the disk is replaced only with `force`. `file.status` says `format: "drawio"`,
    `variant: "drawio"` (`"dio"` for a file named so) and `kind: "drawing"`. An opened draw.io file stays a drawing with no
    file.
- `file.export {path}` with such a name writes a copy with every page. It changes nothing in the drawing: no
  undo step, no saved mark, no file given to it.
  - `page` is ignored, and `dpi`, `text` and `transparent` are refused. The drawing's own file is never written. A stencil is
    refused, and a macro project is left out with a note in the summary (`drawio_write_macros_left_out`).
- `compressed` of `file.save_as` and `file.export` (true or false, false when left out) chooses compressed
  pages, and `file.save` keeps the form of the last Save As.
  - `diacraft-cli convert` takes `--compressed` for a `.drawio`, `.dio`, `.drawio.svg` or `.drawio.png`, and refuses it for any
    other type.
  - The open's answer says how a file stored its drawing (`file.form`), so a frontend can ask for `compressed` when it saves a
    drawing that came from a compressed file.
- Every `.drawio` write answers `format: "drawio"`, `variant`, `pages` and **`written`**: `{name, pages,
  notes: [{class, count, cases}]}`. The key `name` is the file's name as the person typed it, and there is a class for each
  kind of thing the file cannot hold.
  - The summary's sentences are the first always, then one for each class counted, and none names the format. `convert` prints
    them to standard error, one a line, and the MCP server's `command_run` answer carries the field.
- Locks, text blocks, routes and glue, for Save and Copy alike.
  - **Locks.** `LockAspect` 1 is `aspect=fixed`, which the reader reads back as `LockAspect`. `movable=0`, `rotatable=0`,
    `deletable=0`, `editable=0`, `resizable=0` and `locked=1` are written on connectors as on shapes. The locks with no key
    are counted (`drawio_write_lock_dropped`).
  - **A text block** of a 2-D shape can stand level in the box but not in the default place: moved, or of another size, as a
    Basic Ellipse's text is. It is written as the margins (`spacing…`, negative past the box) that leave the text the same
    room.
    Flips and turn are counted, and it is not counted as moved.
  - **A negative margin** of a shape (`LeftMargin` and the others below 0) takes the text past the box in DiaCraft, and is
    written as the negative `spacing…` of the same size.
  - A block turned against the shape, or turned a quarter and not the size of the box, is counted
    (`drawio_write_text_moved`). A lane's heading stands where draw.io puts a lane's title, so it is not counted.
    A shape with no text writes its margins alone.
  - **A route** that was not all written, because its `Geometry` was past the rows read or it has more than 4,096 points, is
    straight or shortened. It is counted (`drawio_write_route_cut`: "1 connector was saved with a straight or shortened
    route, because its route could not be written whole.").
  - **A route's style.** A connector DiaCraft routes (it holds `User.DiaCraftRoute`, as every connector read from a `.drawio`
    or `.odg` file does) that draws at right angles is `edgeStyle=orthogonalEdgeStyle`. A curved one is `curved=1` with
    `edgeStyle=none`, and the rest are `edgeStyle=none`.
  - A route with a slanted leg is `edgeStyle=none` with its points, so that draw.io draws it straight between them.
  - Right angles means that its own `ShapeRouteStyle`, or the page's `RouteStyle` where that is 0, is neither straight (2) nor
    centre to centre (16), and its `ConLineRouteExt` is not 2. `ConLineRouteExt` 1 says nothing of it: the Connectors menu
    and the draw.io reader write it on right-angle and straight connectors alike.
  - **A floating end of a right-angle connector with waypoints stays floating**, where the connector has a bend. Waypoints
    are those of the file it was read from, or of a segment dragged by hand. The end is saved with no `exit` or `entry` keys,
    so that draw.io chooses its point again when the shape moves. A few such ends look a little different when the file opens.
  - **A floating end of a right-angle connector with an automatic bend**, one with no waypoints, is saved at its place on the
    shape's side. It gets `exitX`, `exitY`, `exitDx=0`, `exitDy=0` and `exitPerimeter=0` (the `entry` keys for the end), its
    place as shares of the shape's box to four decimals, the shape's turn and flips taken back.
  - So is a floating end of a loop, a connector with both ends on one shape, with waypoints or without.
  - **A loop with no line**, one with both ends at one place on its shape, is saved with `orthogonalLoop=1`, `exit` keys and
    no `entry` keys. draw.io and DiaCraft then show no line for it when the file opens.
  - So is a floating end of a right-angle route with no bend that runs beside the centre of a glued shape. "Beside" means more
    than 1/100 px off that centre. draw.io and DiaCraft would put such an end in line with the centre, or turn the route there.
  - So is a floating end of a curved connector when the leg at it, made longer into the shape, misses the centre by more than
    1/100 px. Each end is tested alone. A floating end would move along the outline, and the curve would change with it.
  - draw.io and DiaCraft both show such an end where DiaCraft drew it, and every corner stays. In draw.io the end is fixed
    there, so it does not slide along its side when the shape moves, and DiaCraft reads it back as glued to a point. After a
    shape is moved in draw.io, curved connectors and connectors with an automatic bend may need to be drawn again.
  - A right-angle route with no bend through the centres of its shapes reopens with its ends where they were. Its floating ends
    are saved with no place and stay floating. So do the floating ends of a straight connector, of a curved one whose leg runs
    toward the centre, and of one on a connector.
  - **Glue to a point of a 1-D shape** is a share of the box of the points of its cell (a line of no height has a box of no
    height). DiaCraft's reader reads it back as glue to a point added on that connector.
  - **An end on the middle of a connector's own path** (the row adds for a floating end) is written as a floating
    end on that connector, with no `exit` or `entry` keys.
  - **An end holds on a line**, known by its two formulas, is written as glue to the line, fixed at its shares of
    the box of the line's written points (`exitDx=0;exitDy=0;exitPerimeter=0`, the `entry` keys likewise). Any other formula
    of an end is written as its value.
  - **The drawing's rows.** Every `Geometry` row read for the shapes of one write comes out of one budget of 4,000,000 rows,
    beside the 100,000 of one shape. A shape past it is a rectangle (`drawio_write_outline_as_box`), and a connector straight
    (`drawio_write_route_cut`).
  - The connection points of one write share a budget of 4,000,000 `Connection` rows. A shape past it, or past its own 4,096, is
    written without a `points` key and counted (`drawio_write_points_dropped`). The shape data of shapes and pages share a
    budget of 4,000,000 `Prop` rows, and past it the save is refused in words.
- A name ending in `.drawio.svg` or `.drawio.png` (any case) is written as that picture with the whole file
  inside. This holds for `file.save_as`, `file.save` of a drawing whose own file is one, `file.export` and `diacraft-cli
  convert`. A plain `.svg` or `.png` stays the picture export.
  - A `.drawio.svg` is the SVG export of one page (the first that is not a background, or `file.export`'s `page`) whose root
    gets one more attribute, `content`, holding the file escaped.
  - A `.drawio.png` is the PNG export with one `tEXt` chunk `mxfile` right after `IHDR`, holding the file percent-encoded.
  - `content` is at most 64 MiB and the whole image at most 256 MiB. The writer reads the whole image back as an open reads it,
    and a refusal writes nothing.
  - A Save As makes the image the drawing's own file (`variant: "drawio_svg"` or `"drawio_png"`, in the answer and in
    `file.status`). A Save writes it again, in the form the Save As chose, the picture drawn as a plain export draws the first
    page: 96 pixels to the inch, white paper, text as text.
  - The save's answer has `written`, with the summary, and `skipped`, what the picture left out or drew by a stand-in.
  - An export is a copy. `page` chooses the page drawn, `dpi` and `transparent` act for a PNG, and `text` and `transparent` for
    an SVG. The answer is `{format: "drawio", variant, pages, page, width, height, written, bytes, skipped}`.
  - A stencil is refused, and a macro project is handled as for a `.drawio`. The window offers the two types after `.drawio` in
    Save As and Export, the browser too. For a drawing opened from an image it offers that image first, named
    `<stem>.drawio.svg` or `<stem>.drawio.png` in its folder.
- **A turned connector text.** draw.io does not turn a connector's own label. So a connector whose text lies
  turned on the page, more than 0.01 degree from level, is written as the edge with no `value` and one label cell under it.
  - The label cell is `s<ID>_label` in a saved file: `vertex="1" connectable="0"`, the text and its keys after `edgeLabel;`,
    and a relative geometry at the label's place. Its `rotation` is the heading as draw.io turns it: clockwise, above -180 up
    to 180, two decimals.
  - A level text is the edge's `value`. No edge is written with `horizontal=0`, which would turn the label again.
  - A reopened file reads the cell as the connector's text, and one that lies along its line is laid along it again.
    A field in such a text reopens as a copy of what it showed, because a label cell holds no property of its
    own.
- **Which 1-D groups are edges.** A 1-D shape with members, such as a block arrow, glued at neither end, is
  written as a draw.io group with its members, a vertex at its box, so it keeps its look.
  - Its connection points, and glue to them, are shares of that box, and its text is placed as a group's. Arrowheads on its own
    line, for which a group has no place, are counted with the effects (`drawio_write_effect_dropped`).
  - One glued at an end (a `Connect` row, or an end holds on a line; a glued control handle is no end) is an edge,
    which follows its ends in draw.io. Its members are not written.
  - The write counts it once (`drawio_write_group_as_line`: "1 one-dimensional group with a glued end was saved as a line,
    without its members, because a line has no place for them."). An end glued to one of its members is saved unglued and
    counted (`drawio_write_glue_dropped`).
  - Copy as draw.io Diagram writes both kinds the same way, and gives no note for the second.
  - **A 1-D shape with no members that an edge cannot show**, glued at no end, is a vertex of its path with a stencil, as an
    arc is. That is a shape that closes on itself (a polygon, or a curve that comes back to its start, such as a pie slice) or
    that draws several lines, such as a bus. A connector DiaCraft routes is one line, however its line jumps cut it, and so
    are sections that each go on where the straight line before them ends.
  - It is filled as a 2-D shape is, with the renderer's rounding of its corners, where it closes. Its label reads as it does on
    the page, and a level one is spaced in the cell to lie where DiaCraft has it. Glued at an end it stays an edge, which has
    one line, and the other lines are left out and counted (`drawio_write_runs_joined`). An outline of one line of straight
    legs that does not close is a line.
  - **An edge follows the line the shape shows.** A section with no line is not its route, and a path with no line at all is
    written `strokeColor=none`.
  - **A 2-D shape whose frame has no width or no height** and whose lines run outside it, glued or not, is a cell of the box of
    what it draws, with the path as a stencil. A 1-D one follows the edge rules above.
- An open makes a connector's second and later label cells text shapes tied to its route
  (`PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` and `PNTY(…)`, plus an offset). A save writes such a shape as
  a label cell under its connector's edge, so it follows the connector in draw.io and opens again tied.
  - The cell is `vertex="1" connectable="0"`, its text and keys after `edgeLabel;`, with a relative geometry `x` = 2*t* − 1 and
    `y` = *d* in px. It holds the offset, its width and height when it has them, and `rotation` when it is turned.
  - The side is taken from the connector as it shows: a mirrored connector writes *d* the other way. The label cells of a
    connector follow its own cell and its turned text, whatever the drawing order was, so a reader takes the connector's text
    first.
  - A **figure** on a connector is written back as a cell of it, with its size, place and style, and with its words or none.
    One that a person moved is written as a shape of the page. A hidden label cell is written hidden, and one with data, a link
    or a tooltip keeps its wrapper.
  - **A label's fill or line of its own is kept as an approximate box.** The fill is `labelBackgroundColor` and the line
    `labelBorderColor`. A dash pattern, weight, transparency, gradient or shadow of them is counted
    (`drawio_write_effect_dropped`).
  - With no fill, `labelBackgroundColor` stays the background of the words, so a label with a line and such a background opens
    again as a box filled with it. A box as big as its text is written with no size.
  - **The label is written as a shape** when its pin is not that formula (a person moved the label, or the page was past its
    2,000 tied labels). So it is when the connector is not written as an edge beside it, a connector is glued to it, or a label
    that is no figure has no text and no data.
  - A connector with no text of its own reopens with its first label cell that has no border as its text, at the same place.
- A save writes again what the open kept of a style that DiaCraft does not draw.
  - A connector whose `shape` was not `connector` is written as an edge with that `shape`, its widths and its fill. It is drawn
    plain in DiaCraft, and a `link` without arrowheads.
  - A table row is written as `shape=tableRow` with the sides it draws, while its outline is still a row's.
  - A picture's `opacity`, which DiaCraft does not draw, and the `labelBorderColor` round a label that has words are written
    back.
- A save, and Copy as draw.io Diagram, keep what hides nothing: the stacking, holes, lanes and the words of
  a group.
  - **The stacking.** draw.io draws a later layer over an earlier one. Where writing layer by layer would put a shape under one
    that it lies over in DiaCraft, the page has as many layer cells as its stacking needs. A further cell of a layer is named as
    the layer, with its id followed by `_2`, `_3` and so on (`1_2`, `L2_2`), and an open reads them as the one layer. Hiding or
    locking one of the parts in draw.io leaves the others as they are.
  - **What lies over what.** A shape lies over another when the box of a figure, a line's leg or a text block of one shares a
    point with one of the other. Shapes that only touch do not, and a hidden shape counts as a shown one.
  - **The limits of the stacking.** A page gets at most 200 further cells and compares at most 10,000,000 pairs of boxes. Past
    either, the shapes that are left go to their layer's last cell, and the page is counted once (`drawio_write_order_changed`).
  - **A hole** is one `path` of the stencil with several subpaths, each hole run the other way round than the figure round it.
    Filled figures that share area are written so, so draw.io shows the hole and does not paint it over.
  - **A lane or a pool** with its heading at the top or at the left is written as a `swimlane` (`horizontal=0` at the left,
    `startSize` the heading's size), its title in the header and its colours in `fillColor` and `swimlaneFillColor`. A heading
    at the right or the bottom of a group is written with one flip more, and its connection points and glue with it. A title
    longer than its side keeps `align` and `whiteSpace=nowrap`.
  - **The words of a group.** draw.io draws a group's own figure and words before its members. A group that draws them over a
    member gets a `group` cell that holds its place, data and locks, and one more cell after its members, the front cell,
    with its figure and words. draw.io fills no placeholder of a plain cell, so a field in those words is
    written as the text it shows (`drawio_write_field_as_text`), and is plain text when the file is opened again.
- **A tied label after its connector is deleted** keeps its value and shows `#REF!`, because `shape.delete` freezes no
  reference into its value.

## Exporting a picture

- `file.export` of a page as a PNG, an SVG or a PDF, a print of a sheet, and each page of a web page or a
  presentation have **a minute for the page**, and half of it for its text. A frame of the window leaves out what it has no time
  for and draws it in the next. A file has no next frame, so its counts are larger than the window's:

  | Count | In the window | In an export |
  |---|---|---|
  | Characters of text laid out | 400,000 | 4,000,000 |
  | Characters of the labels of placeholders | 100,000 | 1,000,000 |
  | Steps for the cells a theme answers | 32,000,000 | 1,000,000,000 |
  | Steps for the cells with a formula and no saved value | 32,000,000 | 1,000,000,000 |

  - The shapes, the rows of outline and the pictures of a page have the same counts in both.
  - **A file holds at most 512 MiB.** An SVG, a web page or a PDF that would hold more fails in words, and nothing is written. A
    PDF counts a picture's bytes once, however often the page shows it.
  - **Past the text, a text block is left out whole.** The answer's `skipped` names `TextCharBudget` for the count and
    `TextBudget` for the time, with how many blocks and the first of them.
  - **Past the steps, a shape is drawn without its theme**: a white box with a black line (`ThemeUnanswered`). A cell with no saved
    value reads as its default (`UnsavedUnanswered`). The clock is looked at between shapes, so one shape has at most 4,000,000
    steps of the first kind and 32,000,000 of the second. One that takes them all ends that working out for the page.
  - Text that was laid out is kept for the next frame in at most 64 MiB, and so are the outlines of letters.
- **A picture's `Transparency`** is drawn on the canvas, in a print and in each export. It takes that share off the picture's alpha
  after everything else, so the shape's fill shows through. The picture's other adjustments (Brightness, Contrast, Gamma, Blur,
  Sharpen and Denoise) are kept but not drawn: `skipped` names `PictureAdjustment` for each picture that sets one, with which of
  them. A metafile takes no adjustment and reports none.

## Exporting a web page or a presentation

- `file.export {path, pages?, page?, title?, details?, text?}` with a name that ends in `.html` or `.htm`
  (any case) writes the drawing as **one self-contained web page**, and no other file.
  - `pages` is `all` (the default: every page that is not a background, in the order the tabs number them) or a list of page
    ids, each once, in that same order. A background page named there is a page of its own.
  - `page` is one page, and `page` with `pages` is refused. A drawing whose pages are all backgrounds exports its first page, as
    a picture does.
  - `title` is the page's title and heading, at most 1,000 characters. Left out, it is the drawing's file name without its
    type, else the drawing's own title, else the first page's name.
  - `details` (true by default) adds the closed "Shape data" table. `text` is `text` (the default) or
    `outlines`. `dpi`, `transparent` and `compressed` are refused in words, whatever they hold.
  - Each page is the SVG export's picture of it as an inline `<svg>`: its background pages behind it, text as `<text>` that can
    be selected and found, and the alt text as `<title>` and `<desc>`.
  - The picture stands under an `<h2>` of the page's name in a `<section id="page-<id>">`. Before the pages come an `<h1>` of
    the title and, with more than one page, a `<nav>` that lists the pages as links to those sections.
  - **Nothing is fetched and nothing runs.** The file has `<meta http-equiv="Content-Security-Policy">` with `default-src
    'none'; img-src data:; style-src 'unsafe-inline'`, and one `<style>` of DiaCraft's own.
  - It has no `<script>`, no `on...` attribute, and no `<iframe>`, `<object>`, `<embed>` or `<link>`. Every `href` is a link
    of the drawing or an anchor of the file, and every picture is a PNG in a `data:` address.
  - Every text of the drawing is escaped for where it stands. The ids the file makes are numbers (`page-3`, `shape-3-17`) and a
    prefix per page (`p3-g1`), so no id is in the file twice.
  - The file is UTF-8 with no byte order mark, with `<html lang>` only when the drawing states a language. It is at most 512
    MiB: a page that would pass that fails the export in words, and nothing is written.
  - The whole export is held to ten minutes, as a print is, checked before each page is drawn. Past it the export fails in
    words (`the web page took more than 600 seconds`), and nothing is written.
  - The drawing is not changed: no undo step, no saved mark, no file for it. The file is written whole beside its place and
    renamed over it, and the drawing's own file is never written. The command starts no browser.
  - The answer is `{out, format: "html", bytes, pages: [{id, name}], links: {written, refused}, data_rows, data_rows_left_out,
    skipped}`, with `skipped` as a picture's.
  - `links.written` counts the links the file holds: a shape's own link, and its other links when the table holds their rows
    (none with `details` off). A link of a shape inside a linked shape is not written, and counts as refused. A shape whose
    data cannot be read counts as one row in `data_rows_left_out`.
  - `diacraft-cli export FILE --out x.html` writes the same page for every page, or for the one `--page N` counts. Its `--dpi`
    and `--transparent` are refused, and `diacraft-cli convert` writes no web page.
- A shape's drawing is wrapped, inside the page's `<svg>`, in an `<a>` for its **default** `Hyperlink` row.
  That is the row whose `Default` is true, else the first by `SortKey` among those not `Invisible` (then by row order), else
  the first.
  - The row is resolved by the rule a click follows. An address of the web, FTP or mail is written again from what was
    checked, and passes the window's last check. It gets `rel="noopener noreferrer"`, `target="_blank"` when the row's
    `NewWindow` is true, and the row's `Description` as the link's `title`.
  - A link of this drawing is `#page-<id>`, or for a shape `#shape-<page>-<id>` (the shape's group gets that id), **when that
    page is in the file**. Otherwise it is not written.
  - **Every other address is not written**: a file, a path, `javascript:` or another scheme, a link past the limits of,
    or a link to a page the file leaves out. The shape is drawn plain, and `links.refused` counts it.
  - The writer looks at each address once more before it writes it. It must be an anchor of the file, or `http`, `https`,
    `ftp`, `ftps` or `mailto`, with no space, quote, angle bracket, backslash or control character.
  - The shape's other `Hyperlink` rows that are not `Invisible` are rows of its "Shape data" table (Label `Link`, the value a
    link by the same rules), and count in `links` as the first does. A link is followed by a plain click in the page.
- With `details`, a page whose shapes have shown Shape Data rows gets a closed `<details>` "Shape data". A
  shown row is a `Property` row that is not `Invisible`, a master's too.
  - It holds a table of Shape, Label and Value. The shape is its alt text title, else its name, else the first 80 characters of
    its text, else `Sheet.<id>`. The label is the row's label, or its name when it has none.
  - The value is **the value the row shows**: through the row's `Format`, and a cell that holds a formula and no saved value as
    the picture reads it.
  - A cell is cut at 2,000 characters. The rows of one file are held to 100,000 and 64 MiB of text, past which a row is left
    out and counted in `data_rows_left_out`.
  - A shape whose layers are all hidden is left out of the table, as it is out of the drawing. A group's member goes by its own
    layers. The browser's own Find searches the drawing's text and this table.
- Export in the window lists **Web page (.html)** after PDF. Once the name is chosen (in the browser, the
  name card's kind), the **Save as Web Page** card asks for **Pages to publish**: All, Current page, or From and To by the
  numbers the tabs show, background pages apart.
  - It also asks for the **Page title** (the drawing's name), **Include shape data** (ticked), **Text** (As text, As outlines)
    and, on the desktop, **Open in browser after saving** (ticked). The choices other than the title are kept for the session.
  - OK runs `file.export` off the window's thread, with the work notice and "Exported <file name>.".
  - On the desktop with the tick, the window then hands the file to the system's browser as a `file:` address the app made from
    that path. It is never made from a text of the drawing, and not by the link opener, which follows only
    schemes. A browser that cannot be started is said in words, and the file stays as it is.
  - The browser version has no tick, and hands the page over as every export (`text/html`).
- `file.export {path, pages?, page?}` with a name that ends in `.pptx` (any case) writes the drawing as a
  presentation of 16:9 slides.
  - **The slides** are the pages that are not backgrounds, in the order the tabs number them, or the pages `pages` or `page`
    names, as for a web page. A page marked hidden (`UIVisibility` 1) gets a hidden slide: it stays in the file and is skipped
    when the deck is presented.
  - **A slide** has the page's name as a visible title, whole, in a smaller size from 32 characters on. Under it is the page as
    a PNG, 2,400 pixels on its longer side, on white paper with its background pages behind it, as large as fits and never
    stretched. The picture's alt text is the page's description, else its title, else its name.
  - **The document properties** are those a save as `.vsdx` writes, the custom ones included. The title is the drawing's own. A
    creation date that is no date gives way to the time of the export, and a last printing that is none is left out.
  - **Refused in words:** `title`, `details`, `dpi`, `text`, `transparent` and `compressed`, more than 1,000 slides, and a file
    past 512 MiB. A page that cannot be drawn ends the export and is named.
  - The whole export is held to ten minutes, checked before each page is drawn. Past it the export fails in words (`the
    presentation took more than 600 seconds`) and writes nothing. No count of pixels over the whole deck ends it.
  - **The answer** is `{out, format: "pptx", bytes, slides, pages, hidden, width, height, properties_left_out, skipped}`. The
    key `skipped` counts over all the pages, and `properties_left_out` names at most 20 custom properties that a presentation
    has no place for.
  - **The window** lists **Presentation (.pptx)** after the web page, shows no card, and exports every page off its thread. Its
    notice names at most two of the hidden pages.

## Printing

`file.print_preview` says what a print would put on paper, and `file.print` writes it as a PDF, a page for each sheet. The
engine has no printer: the window sends the job, with the PDF `file.print` writes. Neither command opens the Print view, and
neither changes the drawing.

- `file.print` and `file.print_preview` take **what to print** as `scope`, the Print view's Print What.
  - `all` (Print All Pages, the default) is every page that prints: the foreground pages in file order, without a hidden one.
    `current` with `page` (Print Current Page) is that page.
  - `custom` with `from` and `to` (Custom Print) is the pages numbered `from` to `to` among the pages `all` prints, counted from
    1, so 1 to their count is `all` (ours). A range that starts at 0, runs backwards or goes past them is refused in words
    (`the drawing has 3 pages to print, and page 4 is past them`).
  - `view` with `page` and `view` `{left, bottom, right, top}` (Current View) is the part of the page in view, in inches from
    its lower-left corner, cut to the page. A part that shows none of it is refused in words.
  - The view prints at the page's own print scale (ours), from the top-left corner of its paper, on as many sheets as it takes,
    with nothing outside it drawn. Only the part is cut into sheets, so a page too large to print whole prints its view.
  - `selection` with `page` and `shapes` (Print Selection) is those shapes at their places on the page and nothing else: no
    other shape and no background page. It prints on the page's sheets that the shapes' paths, line widths and frames reach,
    with half an inch round that (ours).
  - A member of a group prints with its group (ours). A selected shape prints wherever it stands in the page's order, also past
    the count of shapes a frame draws. No shape, or a shape the page lacks, is refused in words (`nothing is selected: select
    the shapes to print first`).
  - With no `scope`, `page` alone is `current` and nothing is `all`. A parameter the scope does not take is refused. The
    answer's `pages` say `area` for a view and `shapes` for a selection.
  - The window's `print.set {pages, from, to}` and its controls give the page on view, the drawing area's view and the
    selection on the page on view.
- The Print view's **Black and white** and `file.print {color: grayscale}` draw every colour of the print as
  **its grey**.
  - The grey is the luma `0.299 R + 0.587 G + 0.114 B`, the weights of ITU-R BT.601 on the sRGB-encoded values, as the theme
    transform `Gray` uses. It is in thousandths, rounded half up, with alpha kept.
  - It covers fills, lines, gradients, patterns, shadows, text, pictures (pixel by pixel) and the colours a theme gives. It is a
    plain grayscale, not pure black on white. The PDF options' **Color as black** is another setting, not built.
  - The preview draws the sheet again in greys the moment the choice changes. The PDF a printer is given, and the one Save as
    PDF writes, have the same greys. A job to a printer also asks the spooler for monochrome. In the PDF, a blur and a masked
    layer are made of the greys.
- **Headers and footers.** File, Print, **Edit Header & Footer** works on the drawing as a whole. OK sends one edit, and Cancel
  sends none. Headers and footers do not show in the drawing itself.
  - The preview and the PDF for a printer paint the header and footer over the drawing, in physical sheet inches, at their own
    distances from the paper's edges, on tiled sheets and when printing a selection too.
  - They move neither the print margins nor the page. Text taller than its box, which is that distance and a line and a half of
    its font, is clipped.
  - `file.set_print_header_footer` takes texts of at most 128 characters each, margins of 0 to 10 inches, and `font_points` of 1
    to 144. Settings left out stay as they are, an empty text clears a position, and the change is one undo step.
- **The fields** of a header or footer text are case-sensitive.
  - `&p` is the physical sheet number from 1, `&P` the number of sheets in the chosen job, and `&n` the drawing page's name.
    `&f` is the source file's stem, and `&e` its extension with the dot.
  - A drawing with no file prints the name the window's Save offers it: `Drawing1` and `.diacraft`. The engine alone, with no
    window (the command line, the MCP server), prints the drawing's title and no extension.
  - `&d` is the short date, `&D` the full date and `&t` the time with seconds, in the system's regional formats as CLDR has
    them. In the United States they are `12/12/26`, `Saturday, December 12, 2026` and `2:05:00 PM`.
  - `&T` is `14:05`, hours and minutes on the 24-hour clock in every region. Date and time are one snapshot of the computer's
    local time, or the browser's offset in the web app.
  - The region is Windows' regional format, macOS's current locale, Linux's `LC_ALL`, `LC_TIME` or `LANG`, or the browser's
    language. A pattern a person changed in the system's settings is not read, only the region and its clock. CLDR's narrow
    space before AM and PM is written as a plain space.
  - `&&` prints an ampersand. An ampersand with a character no code names prints nothing, and so does an ampersand at the end
    of a text.
- **How a header is saved.** The document's kept `HeaderFooter` is the source for VSDX, `.diacraft` and a packaged `.odg`. Only
  the settings an edit changed are written; other attributes and children stay as the reader held them.
  - DiaCraft writes the signed logical font height at 72 points per inch. A drawing holds no `HeaderFooter` until a setting is
    changed: a drawing made by `file.new` saves none, and an OK with nothing changed writes none. Such a drawing shows margins
    of 0.25 in.
  - A margin is read in inches, whatever its `Unit` says; `Unit` names the unit a dialog shows. A `HeaderFooter` DiaCraft makes
    holds both margins in inches, each with the drawing's measurement unit as `Unit`: the first foreground page's, `MM` on a
    millimetre page, the inch for a unit of time.
  - In one read from a file, a margin set is written in inches and keeps the file's `Unit` (the drawing's unit when it gave
    none). A margin not changed is written back as read, or stays absent. A flat `.fodg` has no place for an edited header or
    footer.

## Templates

`File > New` opens Featured, whose entries lead to the same templates as the category catalogue. Templates browses by category:
choose a drawing, its units and Create. A single-variant template offers its own units. A creation that fails leaves the
drawing on view and its open stencils in place.

- **The template search**, above Featured and Templates, looks through the whole built-in catalogue as words are typed. The box
  holds "Search templates" until something is typed, and a magnifier button ("Start searching") follows it.
  - Every typed word must start a word of the template's name, category, ID, description or keywords, without regard to case or
    accents, folded as the help's search folds them.
  - The magnifier, or Down in the box, goes to the first result, and Enter then opens that template's details. The magnifier
    with no words puts the keyboard in the box, and Escape clears a search.
- **The pictures of the templates.** Each template's tile and detail show a small drawing of the template's kind, made of its
  own masters and drawn with **no words**, in the window of the Quayside Folio frame.
  - They are pictures made once, not drawn by the window. Each template has a recipe in
    `crates/engine/src/template/previews.txt`: a few `drop`, `link`, `line`, `size`, `cell`, `name` and `run` steps, each an
    engine command on a blank drawing of the template.
  - The recipe's clock is pinned to 1 March 2027, so calendars, Gantt charts and timelines do not follow the day it runs.
  - `cargo xtask previews` draws every recipe with no text, fits it to 112 by 70 pixels and to 224 by 140, and lays it on the
    frame's paper. It writes one palette PNG of at most 64 colours per template into `crates/ui-egui/previews/`, with the table
    the window builds them from.
  - `cargo xtask previews --check`, a step of `ci`, fails on a picture that is missing or is not what its recipe draws. The
    pictures together are held under 600,000 bytes. The Blank drawing keeps its plain page, and a template with no recipe
    keeps the frame's own diagram.
  - To change one, change the recipe, run `cargo xtask previews`, and commit the recipes, the pictures and the table together.
- A tile opens its detail, with the template's name, description, preview, units and page size.
  `window.templateDetail` opens or closes it.
  - Create carries the selected units through the question about unsaved changes. Cancel keeps the drawing on view. Close or
    Escape returns to the gallery.
  - A detail opens on the units of the last drawing made from any template in this run of the program, where the template
    offers them; `file.new`'s answer says them. Before the first, it opens on the system's units.
  - A choice of units that no drawing follows is not kept.
  - A template with `variant_choices` shows a tile for each under its picture, the first marked when the detail opens. A press
    marks one and its name heads the detail, and Create passes it to `file.new`.
- The 93 descriptions are originals held in Rust. Each source-backed variant defines its pages, drawing
  extents and scale, routing, margins, grid, layers, theme, and ordered stencil list.
  - Social Distancing has two pages. A built-in template is written as VSTX and read back through the same reader as a template
    file. The C4 drawing keeps its Letter setup.
  - A template with kinds of its own, the Cross-Functional Flowchart alone, lists `variant_choices` (`[{id, name}]`, the first
    being the template's own drawing), and `file.new {variant}` takes one of their ids.
- A template starts an unsaved drawing: the template's content, with its page setup, styles and theme. The
  session keeps **no file's bytes and no path**, so `file.save` says to use `file.save_as`. The first save is `.diacraft`, or a
  VSDX type written from the model.
  - The drawing is **clean until it is edited**, has no undo step, and is untitled.
  - A template that cannot be started is refused in words and **leaves the open drawing, its history and the stencils as they
    were**. That is a name that is neither a template nor a path, a drawing or stencil in its place, a file that cannot be
    read, or one past a limit of the reader.
  - `template` is judged as an id first: in any case, with spaces and hyphens as underscores, or the template's name. Anything
    else is a path. A word with no `/`, `\` or `.` in it is told it is no template, and is not read as a file.
  - A path is read as `file.open` reads one. **`file.new` and `file.open` inside a batch are refused before any work**: no
    template is made, and no file is read.
  - **The window reads a template file on a thread**, as it reads a file to open. `engine.execute file.new {template: path}` on
    the control channel is answered when the reading ends. A template that is an id is made at once.
- A drawing made by `file.new`, blank or from any template (built-in, `.diacraft-template`, `.vstx`,
  `.vstm` or `.otg`), holds the time it is made, in UTC by the session's clock, as its creation date. The template's own date
  is not carried over.
  - It stays with the drawing, so `DOCCREATION()` shows it after any later refresh. Every file written from the drawing holds
    it: `created` of `docProps/core.xml` in a VSDX type, `meta:creation-date` in an `.odg`, and the model's date in
    `.diacraft`.
  - The VSDX writer writes the creation date the drawing holds, and the time of the save only for a drawing with no file that
    holds none. `file.open {edit_template: true}` opens the template itself, which keeps the date it holds.
- A template names the built-in stencils it opens in a child `stencils` of DiaCraft's own solution part
  (the part the Snap & Glue options live in). Its attribute `open` lists **built-in stencil ids** (`basic`,
  `flowchart`), separated by `;`, in the order the Shapes window lists them.
  - It is window state, not a ShapeSheet cell. The target app leaves the part alone. Data of a version this build does not read
    is kept as it is and not interpreted.
  - A template **with** the child opens exactly those; an empty list opens none. A template **without** it, as every template
    another application made, opens the stencils a fresh session has. **A list that names stencils and none that can be
    opened** gets those too, not an empty Shapes window.
  - **A name is never followed.** An entry that is not the id of a built-in stencil (a path, a stencil file's `file-1`, a
    repeat) is counted in `stencils.ignored` and in a warning, and nothing is read for it. A template is a file somebody sent,
    and opening what it names would let it choose which files are read.
  - **The stencil windows of the windows part are not read for this either**, as their `Document` is a file path. Only the first
    4 KiB of the text and the first 64 entries are looked at, whatever the attribute holds.
  - **A list that is the stencils a fresh session has is no child**, and a part with nothing else in it is no part. So a
    template with the default stencils is the file it would have been without this rule.
  - A stencil opened from a file stays open when a template narrows the built-in ones, because the session's open files are
    not the drawing's. **A drawing keeps the same list**.
- A drawing keeps the stencils it had open. The list, as a template has it, rides in DiaCraft's part of
  every format that carries it (`.diacraft`, VSDX and `.odg`), so a drawing made from a template carries its template's list.
  - **A save** as `.diacraft`, a VSDX type or an `.odg` writes the built-in stencils open at that moment, when they are not the
    ones the drawing's document implies. The document implies its own list or, with none, the stencils a fresh session has and
    those its masters came from.
  - The list goes into the copy that is written, not into the drawing, which stays as it was: not dirty, no undo step. A list
    that is the stencils a fresh session has takes the child out. So **an unedited save of a drawing whose stencils did not
    change writes the same file**.
  - **`file.open` opens exactly the stencils the file's list names**, by the same rules as a template's. A list that named more
    than the first 64 entries says so in the same warning (`the list of stencils in the file names more than DiaCraft looks
    at`). The answer carries `stencils` (`{open, ignored}`), so the Shapes window shows the first of them.
  - **The read of the file gives its memory back before these stencils are opened.** The drawing is installed and charged by
    then, and each stencil is read under a reservation of its own. So a large bundled stencil opens with the drawing that names
    it, and one that does not fit the memory left is said in the warning while the drawing opens.
  - **A drawing with no list opens the stencils a fresh session has and the built-in stencils its masters came from.** A master
    of a built-in stencil is known by its fixed `BaseID`, which every copy keeps. So an older file, one another program made,
    and an `.odg` whose save wrote no list still have their masters' shapes at hand.
  - The answer carries `stencils` only when that is more than a fresh session has, and a save writes no list for what the
    masters say.
  - **Stencils opened from files are never kept**: a file never names a path, and the session's stencil files stay open. A
    drawing whose DiaCraft data is of a version this build does not read is given no list, and a save with other stencils open
    says they were `not recorded`.
  - **A save takes from the list only what the person closed.** A stencil the drawing names that could not be opened (no
    memory, a damaged file) stays where the list had it, so an unedited save writes the same file.
  - An entry written as an id (letters, digits and hyphens) that names no built-in stencil of this build, such as a later
    release's, is written back too, unless the person closed every stencil. A stencil that was refused and then opened by
    hand, and then closed, leaves the list like any other.
  - **An `.odg` keeps the list too.** A save into the file writes the stencils open at that moment into the copy it splices,
    under the same rules. A drawing saved as an `.odg` from the model writes the stencils opened after its template, not the
    template's list. A template (`.otg`) keeps the behaviour of a template.
- `file.save_as` or `file.save` to a template (`.vstx` or `.vstm`) writes the built-in stencils open at
  that moment into the list in DiaCraft's part, **when they are not the ones the drawing's document implies**.
  - The list goes into **the copy that is written, not into the drawing**, which stays as it was: not dirty, no undo step.
  - **A list that is the stencils a fresh session has takes the child out of the copy**, and the part with it when nothing else
    is in it. So a template opened to be changed and saved again with its stencils as they opened, **whoever made it, is
    written as it was**, with only `docProps/app.xml` rewritten.
  - A template with no list is not given one for nothing, and a template saved after stencils were opened by hand
    (`stencil.open {id}`) has them in its list.
  - **A document whose DiaCraft data is of a version this build does not read** is saved with that data as it was, and the
    stencils are not recorded; the answer's first warning says so. Stencils opened from files are **not kept**, because a
    template never names a path.
  - A drawing made from a template keeps the list it came with in its own document, and is saved with it. Opening that drawing
    does not open the stencils; only a template does.
- A template may put shapes on its page. Cross-Functional Flowchart makes its lanes and phases by the
  lanes' commands.
  - Organization Chart drops one Executive (`orgchart.executive`) in the middle of the page, an inch below its top edge, before
    the page is written. So the drawing has a chart, the Org Chart tab shows, and there is a manager to drop positions on.
  - The Executive is an instance of a master, so that template holds that one master. Basic Diagram, Basic Flowchart and
    Cross-Functional Flowchart hold none.
- A template file from another application opens as a template does, and its stencils are those a fresh
  session has. A save that leaves its stencils as they opened gives it no list.
- DiaCraft's own. **Basic Diagram opens Basic Shapes and Arrow Shapes**, as Basic Shapes holds no
  arrows. `template.list`, `file.new {template}`, a template saved from such a drawing, and the model a Basic Diagram starts
  with say so.
  - Decorative Shapes, Basic Flowchart and Gane-Sarson are one choice away in More Shapes.
  - The Basic Flowchart template's stencil holds Start/End, Process, Decision, Subprocess, Document, Data, On-Page Reference
    and Off-Page Reference ([Basic Shapes and Basic Flowchart](stencils.md#basic-shapes-and-basic-flowchart)).
- **No theme is applied to a template that has none.** Basic Diagram is the plain start, and a shape dropped on its page
  follows no style until a theme is applied (`theme.apply`). A shape dropped on Basic Flowchart follows Fernwood.
- **In the browser**, `File > New` from a built-in template whose stencil files have not all come waits for them
  first. The window asks for each file the template and its seed's masters need (one that failed, once more).
  - It shows a card, "Loading 3 stencils for Office Layout…", with Cancel (Escape), and runs `file.new` once every one is ready
    or failed. Cancel makes nothing and keeps the drawing on view.
  - A `file.new` that answers `not_loaded`, however it was run (a program, the organization chart's Executive), waits the same
    way for the template's whole list and runs once more.
  - A failed stencil does not stop the drawing: it opens, and shows its failure in the Shapes window. A seed master from it is
    left out, and the warnings say so ("the shape `Executive` was not placed: Organization Chart Shapes could not be loaded:
    …", shown in the status bar).
  - A bundled stencil that failed is "the stencil `Vegetables` was not opened: …", and is not asked for again. The desktop, the
    command line and MCP read the files inside `file.new` and never wait.
- **Opening a drawing in the browser** reads no stencil file: its shapes draw from its own masters. The window then
  fetches the files of the drawing's stencil list, or of the stencils its masters came from when it has none.
  - It fetches one at a time, and only while fewer than four files are on their way, so a tile, a search result or a command
    never waits behind them.
  - A draw.io diagram whose library shapes need a stencil whose file has not come answers `not_loaded` and
    changes nothing. The file, read once from the page's memory, is put back, and the window waits with the same card
    ("Loading 1 stencil for notes.drawio…", Cancel) and opens it again. A stencil that failed leaves those shapes as
    stand-ins.

- **A sample** is `file.new {sample: id}`. `sample.list`, a query that needs no drawing, answers five samples in this
  order: `order_process`, `organization_chart`, `system_overview`, `office_network` and `office_floor_plan`.
  - Each is a command script in `samples/<id>.jsonl`, built into the program. Its first line is the header
    `{"sample": {name, description, stencils}}`, and every other line a step `{command, params}`.
  - That is the form of `diacraft-cli run --commands`, the parameters of `file.new` aside.
  - `file.new {sample}` takes `units` too, and not `template` or `wizard`. It reads the script under the command line's caps:
    100,000 steps, 64 MiB, and 16 MiB a line.
  - It refuses an unknown command and one a sample may not run: `file.*`, `window.*`, `app.*`, `command.batch`, `edit.undo`,
    `edit.redo`, and any `path`.
  - Its script runs in a session of its own, on a blank drawing of the units asked for, or the region's when none is. Only then
    is the drawing made: unsaved, with no file and nothing to undo, and with the script's stencils open.
  - A script that fails changes nothing and names its step, so the drawing on view stays as it was.
  - It answers as `file.new` does, with `sample: {id, name}`, `stencils` and `warnings`.

## Shape reports

Review, Reports, **Shape Reports** opens DiaCraft's own Reports dialog. The report masters of the floor-plan and process
stencils run a report when they are dropped. A report reads the shapes of one class on a page and lists their text and Shape
Data. **Inventory** counts every shape of the page by the name of its master. A run can place the list on the page as a table,
or write it as a CSV file; CSV is the one file type a report writes.

| Report (id) | Class read | Columns after the text |
|---|---|---|
| Inventory (`inventory`) | every shape of the page that comes from a master, and the connectors of the Connector tool | Master Name, Quantity: no text column, a row for each kind |
| Door schedule (`door-schedule`) | `Prop.ShapeType` Door | Door height, Door width, Door open percentage, Fire rating, Door number, Base elevation |
| Window schedule (`window-schedule`) | `Prop.ShapeType` Window | Window height, Window width, Window header height, Window within wall offset, Fire rating, Window number |
| Space report (`space-report`) | `Prop.ShapeType` Space | Name, Space ID, Department, Space use, Phone number, Occupancy, Capacity, Space height, Zones, Calculated area, Base elevation |
| Asset report (`asset-report`) | `Prop.ShapeClass` Asset, or `Prop.ShapeType` Asset, Computer or Printer | Name, Department, Asset number, Serial number, Manufacturer, Product number, Product description, Purchase date, Base elevation |
| Move report (`move-report`) | as the Asset report | Name, Department, Belongs to (read although the masters hold it hidden), Asset number |
| Equipment list (`equipment-list`) | `User.ShapeClass` Equipment | Description, Manufacturer, Material, Model; Displayed Text is the shape's text, else its tag |
| Pipeline list (`pipeline-list`) | `User.ShapeClass` Pipelines | Description, Line Size, Schedule, Design Pressure, Design Temperature, Quantity (1 for each row); Displayed Text is the shape's text, else its tag |
| Valve list (`valve-list`) | `User.ShapeClass` Valve | Description, Line Size, Valve Class, Manufacturer, Model; Displayed Text is the shape's text, else its tag, and nothing for the tag `V-0` |
| Instrument list (`instrument-list`) | `User.ShapeClass` Instrument | Description, Connection Size, Service, Manufacturer, Model, empty until a person adds rows of those names; Displayed Text is the shape's text, else its tag |

- Our rule, provisional. The ten definitions above are data in one table, Inventory first. Inventory's columns
  are the reference's, and its counting rules are provisional until the reference's own report is observed. The other five
  class reports' columns are provisional too; the four process lists' columns are the reference's.
  - A class value is compared without the blanks at its ends, in any letter case.
  - The columns are the shape's text (its own or its master's, with the fields' results in place), then the shown Shape Data
    rows of the class, matched by row name in any letter case.
  - **A row a shape holds hidden reads empty**, except the Move report's Belongs to, which the masters keep hidden.
- The Equipment, Pipeline and Instrument lists have the reference's columns, in its order and with its
  labels, and no Tag column. Their keys are `text`, `description`, `manufacturer`, `material`, `model`; `text`, `description`,
  `line_size`, `schedule`, `design_pressure`, `design_temperature`, `quantity`; and `text`, `description`, `connection_size`,
  `service`, `manufacturer`, `model`.
  - Their Displayed Text is always there, in the answer, the placed table and the CSV file. It is the shape's text, or where the
    shape has none, its component tag (`User.PEComponentTag`, such as `E-1`), because a component has no text on drop.
  - The Pipeline list's Quantity is 1 for each row, a row for each pipeline shape. An empty field stays empty: blank in a table,
    and empty in the CSV file, with no dash.
  - **The order of rows.** The rows of all four process lists, the Valve list too, go by Displayed Text, not by the page's
    order, in the answer, the placed table and the CSV file. The order is Inventory's names order, and rows of one Displayed
    Text keep the page's order.
  - Past 500 matches a list keeps the first 500 in this order, so a placed table holds the first 500 records of the CSV file.
    The other reports keep the page's order.
- The Valve list has six columns, in this order and with these labels: **Displayed Text**, Description,
  Line Size, Valve Class, Manufacturer and Model. The keys are `text`, `description`, `line_size`, `valve_class`,
  `manufacturer` and `model`.
  - Displayed Text is the valve's text or, where the valve has none, its tag, such as `V-3`. The tag `V-0` is the tag of a
    valve with no number, so a valve with no text and that tag shows nothing.
  - The column is always there, also when no valve has text. There is no Tag column (the tag stays on the valve) and
    no Valve type column. An empty field stays empty, with no dash, and a placed table leaves it blank.
- **Inventory** counts the shapes of a page that come from a master, and DiaCraft's own connectors, by
  the name of the master.
  - **A kind is the name of the shape's master**: the master's `Name`, else its `NameU`, as plain text. Masters of one name share
    a row, and names that differ in letter case are two rows.
  - **What counts** is a shape the walk of a report reads, top-level or a member of a group, whose `Master` names a master
    of the drawing that has a name. Report tables and deleted-member markers are passed over, and layers are not looked at.
  - **A connector of the Connector tool** (`connector.add`, and the connectors the importers make) counts in the row **Dynamic
    connector**, shared with the instances of every master of that exact name. It is told by its route marker: 1-D, no
    `Master`, no `MasterShape`, `User.DiaCraftRoute` set. A line of the Line tool holds none, and does not count.
  - **A shape with no master's name is not counted**, on the page, in the CSV file and in `matched`. That covers a `Master` the
    drawing does not hold, a master whose two names are empty, a shape drawn with a tool, a group made on the page, a guide, a
    text box and a picture.
  - **A part of a master's instance** (`MasterShape` and no `Master`) is not counted either, so an instance counts once; the
    walk goes on into its members.
  - **Order:** by the lowercase forms, then by the exact text, character by character; a digit is a character, so "16-Point
    Star" comes before "5-Point Star". Quantity is decimal digits, and there is no total row.
  - `report.run` keeps **500 kinds** and says "More than 500 kinds of shape are on the page: the report keeps the first 500.".
    The key `matched` is the shapes counted.
  - The CSV file has the header `Master Name,Quantity`, or `Page,Master Name,Quantity` with `scope: all`, with a record for each
    page and kind and none for a page where nothing counts. A name is guarded as any field and not cut at 160 characters, and a
    Quantity is never guarded.
  - **When nothing counts**, the three messages (`report.run`, and `report.export` for a page and for all pages) add "It counts
    the shapes that come from a master, and connectors." when the walk read at least one shape. The nine other reports keep
    their one sentence.
  - Inventory is not provisional in `report.list`. Its table is the with no title row, named `Inventory.<id>`, and
    the window says "Placed the Inventory: <n> rows." for `<n>` kinds. No report master runs it, and a background page is read
    only when named.
- Our rule. One walk of the page in document order, a group before its members, top-level shapes and members
  alike. It reads at most **20,000 shapes** and keeps at most **500 rows**: past either, the scan stops, keeps what it has, sets
  `cut`, and says so in `notes`.
  - A process list keeps the first 500 by Displayed Text. A definition holds at most **16 columns**.
  - A cell is **plain text**. Control characters, line and paragraph separators, the object replacement character, U+FFFE and
    U+FFFF become blanks, and the ends are trimmed. A text longer than **160 characters** is cut and ends in an ellipsis.
  - Markup is kept as the characters it is, and never read. A shape whose Shape Data cannot be read whole gives empty cells and
    a note.
- Our rule. The table is **one group on the page's top level**. Its frame member comes first: a white box with
  a line, covering the whole table, because the `.odg` reader takes a group's box from its members. Then come the heading row,
  bold on grey, and a row for each match, **one box per cell holding its text**.
  - Each member's pin and size are numbers in the group's frame. The size comes from the text: 8-point letters, and a
    character taken as 0.6 of that wide. A column is between 0.5 and 2.5 inches, and a cell as tall as its wrapped lines (at
    most 8), in paper inches times the page's drawing units per inch.
  - The group is locked against a resize (`LockWidth`, `LockHeight`, `LockAspect`), and its text stays editable. Its
    `User.DiaCraftReport` holds the report's id, and **a scan passes over such a group and its members**, so a report never
    lists a table.
  - The group is named `<report name>.<id>`. It saves through `.diacraft`, VSDX and `.odg` as any group does.
- Our rule for the table's place. A master whose catalogue entry declares a report is never placed. `shape.drop`
  runs its report on the page and places the table centred at the drop point, in one undo step, and answers the run with
  `master` null.
  - A drop that matches nothing changes nothing, records no undo step, and answers `matched: 0` and the message; the window
    shows the message in the status bar.
  - The window's drag, Ctrl+Enter and every program drop go through the same command, and a programmatic drop opens no dialog.
  - `stencil.list` and `stencil.search` give such a master `report` (the report's id). The window draws its tile from its own
    figure and never runs its report for it, and the sweeps that drop every built-in master pass report masters over.
- Our rule. `report.export` reads as `report.run` reads, with the same definitions, matching and columns. It
  writes one file with the workspace's one CSV writer, which Compare's Save Results uses too.
  - The file is **UTF-8 with the byte order mark** `EF BB BF`. It has a heading record of the columns' labels (a **Page** column
    first for `scope: all`), then a record for each match in the order the scan meets them, **every record ended by CR LF**,
    the last too.
  - A field is in double quotes when it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank, and
    a quote inside is doubled. Any other field is bare, and an empty one is empty.
  - **A cell is the plain text the table's cell holds, not cut at 160 characters.** It is cut at **32,767 characters**, the most
    a spreadsheet's cell holds, with an ellipsis, and counted. Numbers are not reformatted: a Shape Data value keeps the row's
    own format.
- Our rule. **A field a spreadsheet would run** gets a single quote `'` before it, and is then quoted by the rule
  above. That is a field whose first character after any blanks is `=`, `+`, `-`, `@` or a full-width form of them (U+FF1D,
  U+FF0B, U+FF0D, U+FF20), and that is not a plain number as a whole.
  - A field that begins with a tab, a CR or an LF is guarded too. A plain number (an optional sign, digits with at most one
    decimal point, an optional exponent) such as `-5` or `+3.25` is as it is. The guard's quote counts toward the 32,767.
  - The answer's `notes` says how many fields were so marked and how many were cut, and **a note is never written into the
    file**.
  - **Limits:** at most **20,000 shapes read on a page and 200,000 in all**, **100,000 records**, **16 columns** (and Page) and
    **64 MiB**. Past one the scan stops, the file holds the records kept, `cut` is true, and `notes` names the cap.
  - Each record goes into the writer as it is made, so the rows are never held twice. The command refuses a path of another
    type before anything is read, never writes the drawing's own file, and writes only where `file.export` may: a link is
    refused, and the automation roots in force are kept.
- **The Reports dialog** lists the ten reports by name, Inventory first, and opens on it. The list shows the ten without a scroll
  bar where the window is tall enough. The dialog shows the description and the columns of the one chosen, **Run** and
  **Close**.
  - **Run opens the Run Report step: Select report format.** **Table on the page** is the default: OK calls `report.run` with
    `place` on the page on view, so the table lands at the page's centre as one undo step, is selected, and a notice says what
    was placed.
  - **CSV file** has **Save report as** with **Browse**, a **Separator** of Comma, Semicolon or Tab, and **Pages** of This page
    or All pages. OK calls `report.export`, and the notice says "Exported <name>: <n> rows.".
  - A name typed with no folder goes beside the drawing's file, or in the folder last written to. A name with no type gets
    `.csv`, and another type is refused in words. A file that is there is replaced by a second OK. The system's Save dialog
    asked already for a file Browse chose with its `.csv`, and for no other name.
  - A report that matches nothing says so in the step, which stays open. The format, separator and pages are kept for the
    session.
  - Cancel leaves the step. Escape leaves the step, then the dialog. Enter is Run, and OK in the step. In the browser the file
    is made in the engine's memory and handed over as an export is. `window.shapeReports {run: true}` opens the step.

## Recent drawings

The list of recent drawings is the window's and is no engine command. The command line and the MCP server keep none, and the
browser version keeps none and says so on Home, so it has no menu and no bin.

- **Where it lives.** `recent.toml`, apart from `config.toml`, in the platform's folder for state: `$XDG_STATE_HOME/diacraft`
  (an absolute value only) or `~/.local/state/diacraft` on Linux, `%LOCALAPPDATA%\diacraft` on Windows, and
  `~/Library/Application Support/diacraft` on macOS.
  - It sits beside `config.toml` in portable mode and under `DIACRAFT_CONFIG_DIR`. There is **no list at all** under
    `DIACRAFT_NO_PREFS`, an empty `DIACRAFT_CONFIG_DIR`, and a profile in memory.
  - The folder is made `0700`, and the file written `0600` through an atomic write, whole. It is written at most once a second,
    and at once after Remove from list, Clear and a smaller number.
  - Two windows merge their changes by path under `recent.toml.lock`, taken as the settings' own lock is. Where the lock cannot
    be opened, the list is written without it. The list is read again each time the File view opens.
  - The cap of 100 favourites holds for the shared list: a favourite another window's list has no room for is refused, and the
    person is told. A write that fails is tried again after the second a write waits.
  - What waits is merged by path, but a change that a later change depends on is kept. That is a Clear before a mark, a mark
    or unmark before a Clear, or an unmark or removal that frees the place a later mark takes.
  - An opening is kept wherever a later change was made, because only it can have pushed a row off the full list. Two openings
    of one drawing in a row are one change, so the file gets the list the window shows.
  - At most 256 changes wait. Past that, changes of drawings the file never held go first, then openings; removals of drawings
    the file holds go last.
- **What an entry holds:** the path as the system gave it, the time it was last opened or saved (UTC), and the recent and
  favourite flags, as `[[drawing]]` tables with `version = 1`.
  - The file is hostile input, read up to 256 KiB. A larger file, one that is not text, and one that is not TOML is moved aside
    unread as `recent.broken-<time>.toml`: under the lock, only if it is still damaged then, and not while another window holds
    the lock.
  - At most 50 recent entries and 100 favourites are read. An entry whose path is not absolute, is longer than 4,096 bytes,
    holds a control character or repeats an earlier one is dropped. What was dropped is one sentence of the start's notice.
  - A file of a later version is read and never written over. No note names a path of the list.
- **What is recorded:** a drawing the person opens in the window, by the Open dialog, Browse, a row or the file given at the
  start. So is a Save or Save As by the person, of a drawing that has a file and is not a stencil.
  - Not recorded: a drawing never saved, a drawing made from a template, an import that has no file, an export, a print, and
    anything a program does. That covers `file.open`, `file.save` and `file.save_as` through the control channel or the MCP
    server, `window.recent open`, and the input the control channel hands the window.
  - A drawing has one row, its path compared as text, without case on Windows and macOS. Save As puts the path it saved to at
    the top, and keeps the old row.
- **Rows** show the name with its extension, the folder (`~` for the home folder on Linux and macOS), and the time it was last
  opened: the time of day for today, `Yesterday`, else the date (`2026-11-27`), **in the machine's time zone**.
  - The accessible name is the three, in that order. Showing the list reads no drawing's file.
- **Home and the Open page.** Home's Open section has the tabs Recent and Favorites, at most ten rows (fewer when the Options
  number is smaller), and More drawings, which stays at 0.
  - The Open page (`window.backstage {page: "Open"}`, `window.openView`, the rail's Open) has the places Recent, This PC (words
    and Browse) and Browse (the Open dialog). Recent's Drawings tab shows the favourites under a heading of their own, then the
    recent rows up to the number, in a list that scrolls.
  - **The favourites are listed by file name**, ascending, with case ignored. The recent rows are newest first, the same in both
    views, and a drawing opened again comes first in both.
  - **The Options number** caps the recent rows that show in both views, and keeps the rest. The list keeps up to 50 whatever
    it says, and nothing is written to `recent.toml` for it.
  - An empty Recent says `No recent drawings yet.`, and an empty Favorites `No favourites yet. Right-click a recent drawing to
    add it.`.
- **Using a row.** A click or Enter opens the drawing, through the question about unsaved changes, on the window's thread for
  opening. The row of the drawing on view only closes the File view. A drawing open in another DiaCraft process is opened here.
  - A missing file fails as an open does, with the words `{name} could not be opened: it is no longer in {folder}. It may
    have been moved, renamed or deleted.` and a **Remove from list** button (`window.recent remove`). The row stays until
    then. Another failure gives the reader's words and keeps the row.
- **Keys.** **Ctrl+O** (Cmd+O) is `window.openView`: the Open page with Recent chosen and the first row focused. **Ctrl+F12**
  (Cmd+F12) is `file.open`'s dialog.
  - KDE Plasma keeps Ctrl+F12 for its own Peek at Desktop by default, so DiaCraft never gets it there. Ctrl+O, then Browse,
    opens the same dialog.
  - Up and Down move between rows, Home and End go to the first and the last, and Enter opens. Shift+F10, the Menu key and
    Delete on a row open or act on the row's menu. In the browser version, Ctrl+O is the page's chooser.
- **A row's menu** opens on a right click on a recent row, or Shift+F10 or the Menu key on the row that has the keyboard. It
  holds **Open**, **Open a copy**, a divider, **Copy path to clipboard** and a divider. Then come **Add to Favorites** (**Remove
  from Favorites** on a favourite), **Remove from list**, **Clear non-favorite items**, a divider, and **Delete file**. There is
  no Share.
  - An entry that cannot run is quiet, and its tip says why. Open and Open a copy are quiet while a file is being opened, Clear
    when every drawing on the list is a favourite, and Delete file in a window that has no bin.
- **Favorites.** A favourite stays on the recent list while it is recent, and is listed under Favorites, by file name with case
  ignored, until it is removed there. That is on Home's Favorites tab, and on the Open page under a Favorites heading above
  the recent rows.
  - The number of recent drawings never caps the favourites. At most 100 favourites: the 101st is refused in words, and nothing
    is added.
- **Remove from list** takes the row off Recent and Favorites, and the list is written at once. The file is not touched.
- **Clear non-favorite items** asks first: "Clear the recent drawings that are not favourites?", with **Clear** and **Cancel**.
  Cancel has the keyboard, so Enter keeps the list, and Escape is Cancel.
  - Clear takes every row that is not a favourite off the list, keeps the favourites, writes the list at once, and cannot be
    undone. No file is touched.
- **Open a copy** is `file.open {path, as_copy: true}`. It reads the file into a drawing that has no file, clean and with
  nothing to undo, which Save As gives a file to; the file is only read.
  - The window names it **Copy of plan.vsdx** until another drawing replaces it or it is saved. It asks about unsaved changes
    first, and refuses in words while the window holds that very file with unsaved changes. Over the control channel the
    window's `file.open` takes `as_copy` too.
- **Copy path to clipboard** puts the path on the clipboard as text, through the window's clipboard for text.
- **The number of recent drawings** is a box on the Advanced page of File, Options, under Display: **Show this number of Recent
  Documents**, with Less and More beside it, 50 at first.
  - **A typed number keeps the longest run of its leading digits that is 50 at most**: 999 gives 9, 51 gives 5, and 120 gives
    12 (ours). A text that is not all digits is refused in words under the box, and the dialog stays open.
  - OK sends `window.recentNumber {count}`; a program gives 0 to 50 exactly. The number is one of the person's settings
    (`[interface] recent_count`), and a window with no settings keeps it for its run.
  - **It sets how many recent rows show, never how many are kept.** Home shows the first ten at most, or fewer when the number
    is smaller, and the Open page shows the number.
  - A number of 0 shows none in either, while Home keeps More drawings and says "The list of recent drawings is turned off in
    Options." It writes nothing to `recent.toml`, a number set back shows the same rows in the same order, and the favourites
    show whatever the number.
- **The title bar's search** lists up to five recent drawings, newest first, before anything is typed.
  With words typed, it lists those whose names hold every word in any case, after its commands and its Search help row.

### Delete file

- **Delete file moves the file to the system's bin.** It asks first: "Move plan.vsdx to the Trash?" (the Recycle Bin on
  Windows), with "It is in {folder}." under it, and **Move to Trash** and **Cancel**. Cancel has the keyboard, and Escape is
  Cancel.
  - The window checks before it asks, and again before it moves or deletes, and refuses in words, doing nothing ("plan.vsdx was
    not deleted: ..."). It refuses when the file has gone from its folder, or a folder or something else that is not a file
    has its name.
  - It also refuses when the file is the drawing open in the window (ours), with a master window or a stencil in front too. So
    it does when another file is on its way to the bin, and when the window has no bin. A program's yes is refused for a file
    outside the [write roots](../control-protocol.md#keeping-files-to-folders).
  - **A bin that cannot take the file warns and asks again**, where the host can tell before it moves anything (on Windows):
    "plan.vsdx cannot be moved to the Recycle Bin. Delete it permanently?", "It is in {folder}.", "It cannot be moved because
    {why}.", "It cannot be got back.", with **Delete permanently** and **Cancel**, Cancel by default.
  - Only that yes deletes the file, with the standard library's `remove_file` (a link, not what it leads to; never a folder),
    after the checks are made again. Then the row goes from Recent and Favorites, and the status bar says "plan.vsdx in
    {folder} was permanently deleted."
  - The move runs on a thread of its own. **A move or a delete that fails is a refusal in words** ("plan.vsdx was not deleted:
    ..."), and never leads to the second question: the file and its row stay.
  - Once the file is in the bin, its row goes from Recent and Favorites. There is no undo step: the bin is how the file comes
    back.
  - **Only a person says yes to a permanent delete.** A press of Delete permanently or Delete copy that the control channel's
    input made deletes nothing and says so, and the question stays.
  - Once such input has reached one of those questions, its yes takes a press of the pointer on the button, not a key, and the
    keyboard goes to the other button. A program cannot aim the person's Enter at the delete. There is no command for Delete
    file, so no program call deletes.
- **The desktop's bin** is the `trash` crate's call to each platform's own bin. On Windows it is the shell's
  `ITransferSource::RecycleItem`, which only recycles, and on macOS an AppleScript that asks Finder to delete.
  - On Linux it follows the freedesktop trash rules: the home trash, or the trash of the file's drive. Across drives the file is
    copied into the home trash, then taken from its folder. The adapter turns every error, and a panic, into a refusal.
- **On Windows the adapter decides first.** An error of the crate never leads to the second question, as it may be a permission or
  a busy file. So the adapter looks for a bin that cannot take the file before the crate is asked:

  | The file | What the window does | Why, in its words |
  |---|---|---|
  | on a network path (`\\server\share`, `\\?\UNC\...`), as chosen or once its folder is made whole, a mapped network drive among them | the second question | it is on a network path |
  | named by a device or volume path, or one that does not lead to a drive letter | the second question | its path does not lead to a drive letter |
  | on a path of 260 characters or more | the second question | its path is longer than 259 characters |
  | on a drive whose root holds no `$Recycle.Bin` folder (often a removable drive, and perhaps a drive nothing was ever deleted from) | the second question | no Recycle Bin was found on drive E: |
  | behind a folder that is still a link once the path is made whole, or cannot be read (a volume mounted in a folder) | the second question | a folder in its path leads to another volume |
  | in a folder that cannot be made whole, or the top of a drive | a refusal, with no second question | its folder could not be reached; it is the top of a drive |
  | under a policy that turns the Recycle Bin off (`NoRecycleFiles` 1) | the second question | a policy of this computer turns the Recycle Bin off |
  | on a drive whose bin the current user set to remove files at once (`NukeOnDelete` not 0) | the second question | the Recycle Bin of drive C: is set to remove files at once |
  | larger than the bin of its drive may hold (`MaxCapacity` MB, less 64 KB) | the second question | it is larger than the 16 MB the Recycle Bin of drive C: may hold |
  | any other | the safety copy, then the Recycle Bin | |

- **The current user's Recycle Bin settings** are read last, on the thread of the move, once the file has passed every check
  above. Each value is a `DWORD`.
  - `NoRecycleFiles` is read under `Software\Microsoft\Windows\CurrentVersion\Policies\Explorer`, in `HKEY_CURRENT_USER` and
    `HKEY_LOCAL_MACHINE`.
  - `NukeOnDelete` and `MaxCapacity` (in MB) are read under
    `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{GUID}`, the subkey whose volume path
    (`\\?\Volume{GUID}\`, made whole) is the file's drive root.
  - **A value that is missing or cannot be read says nothing**, and the safety copy and the move follow.
  - Assumed, not measured: that layout, and a MB of 1,048,576 bytes. Also assumed: that Windows makes room in a full bin by
    removing its oldest items and refuses only a file larger than the whole limit, so the bin's present size is not read.
    The bin's own record and the drive's clusters are taken as 64 KB. The `RecycleBinSize` policy, and the default size of a
    bin with no subkey, are not read.
- **The safety copy, on Windows**, covers what the check cannot see: settings that could not be read, a removable drive that
  carries a `$Recycle.Bin` folder from elsewhere, and anything not thought of.
  - Measured on Windows 11 (10.0.26300) with `trash` 5.4.2 called by itself, without the adapter's look. The terminal was in front
    or minimized, and Windows asked nothing in any row:

    | The file | The crate's answer | The file afterwards |
    |---|---|---|
    | on a drive with a bin | all is well | in the Recycle Bin |
    | on a network path (`\\localhost\C$\...`) | an error, 0x8027003A: the Recycle Bin could not be found or is unavailable | in its folder |
    | of 21,600,054 bytes, on a drive whose bin was set to 16 MB | an error, 0x80270037: the item is too large for the Recycle Bin | in its folder |
    | on a drive whose bin was set to remove files at once | an error, 0x80270036: the Recycle Bin is not available on this drive | in its folder |

  - The crate passes `RecycleItem` the flag `TSF_NORMAL` (0) and no window. That flag says nothing about a question. "Display delete
    confirmation dialog" was off on the test's drive, as Windows sets it at first, and what it changes when on was not measured.
  1. Before the move, the file is copied into `deleted-copies` in DiaCraft's folder for state, beside `recent.toml` (on Windows
     `%LOCALAPPDATA%\diacraft\deleted-copies`; beside the settings when they are portable or under `DIACRAFT_CONFIG_DIR`). It is
     never put beside the drawing.
  2. The copy's name is the UTC time, the file's name and eight hex digits of its folder, under 120 characters
     (`20261203T231500Z_plan_1a2b3c4d.vsdx`). A line of `index.txt` there holds the time, the file's full path and the copy's
     name.
  3. The status bar, and the message on the page of the list (which covers the status bar while the File view is open), say "A
     safety copy of plan.vsdx is in {place}." A link is moved with no copy, because what it leads to stays. The safety copy of a
     drawing encrypted with Windows EFS is a plain copy, not encrypted.
  4. A line of `index.txt` is added or taken out under a lock on `index.txt.lock`, as two windows may delete at once. A window
     that cannot have the lock within about a second leaves the line it was to take out, and still adds the line of a copy.
  5. **With no copy there is no move**: "plan.vsdx was not deleted: no safety copy could be made: {reason}." That covers no
     room, no folder, a file that cannot be read, and `DIACRAFT_NO_PREFS`, which gives DiaCraft no folder of its own.
  6. After the move, DiaCraft looks in the Recycle Bin's list for an item that was not there before, deleted at or after the
     move, with the file's name and folder, case ignored. Found: the copy and its line are removed, and the status bar says the
     file was moved to the Recycle Bin.
  7. Not found: "The Recycle Bin did not take plan.vsdx.", "A copy is kept in {place}.", "Delete the copy permanently?", with
     **Delete copy** and **Keep copy**, Keep copy by default. The row goes, because the file is not where it was.
  8. A move that fails with the file still in its folder removes the copy, as nothing was deleted. A move that fails with the
     file gone keeps it and asks as in step 7.
  9. A move that says all is well while something is still at the path (a sync program may have made a file there again) removes
     the copy only when a file there holds the copy's bytes. Otherwise the Recycle Bin's list decides, as in steps 6 and 7.
  10. At start, one line of the status bar says how many copies are left and where. **Nothing deletes a copy without the
      person's yes**: no limit of age or number.
- **A move that does not answer is told**, on every system. Once a move has gone a second of the window's time with no answer,
  the status bar and the page of the list show a message. It says `The Recycle Bin has not answered about plan.vsdx yet.
  Windows may be asking whether to delete it permanently, in a question that may be behind this window. A safety copy is kept
  in {place}, whatever the answer.`
  - `Windows` is `macOS` on a Mac and `The system` elsewhere, and the last sentence is left out when no copy was made.
  - The move goes on, and Delete file refuses another file until it ends. Nothing answers or cancels a question of the system. The
    answer to the move, when it comes, ends it as above, in words on the next frame, with no input from the person.
- **No safety copy on macOS or Linux.** Linux's crate takes a file from its folder only once it is in a trash, and the crate
  cannot list the Mac's Trash. On a FAT disk image with no `.Trashes` folder, macOS 26.7.3 made the folder and put the file there.
  What Finder does with a file on a share is not known, and there is no check there.
- **No test reaches the person's bin.** The window has a bin only when the app gives it one, and the tests give a folder of
  their own. Windows' check and the safety copy are tested on every platform with Windows-like path strings, temporary folders,
  and a bin and a list of the test's.

## Desktop recovery

The desktop program keeps recovery copies of a drawing with unsaved changes, so work is not lost when the program ends without
saving. The browser has no store: its Options dialog has no Save page, and the two window commands do nothing there.

- **The interval** is `window.recoveryInterval {minutes}`, a whole number from 0 to 120; 0 writes none, and it is 10 at first.
  It is one of the person's settings (`[interface] recovery_minutes`), set on the Save page of File, Options: its check box
  ticked with the box's number from 1 to 120, or clear for 0.
  - A number past 120 in the settings file is read as 120, and said. Anything else sent is refused in words. A window with no
    settings keeps the number for its run.
- **`window.recover`** opens the Recover drawings card with the copies no running window owns. It is refused in words when there
  are none, as the File view greys its Recover entry.
- **A checkpoint is not a save.** Every interval, by the window's clock, a drawing that has unsaved changes and has changed after
  the last checkpoint is written as a native `.diacraft` copy on a worker thread.
  - The copy never goes to the drawing's own file. The drawing is not bound to a file, is not marked saved, and gets no undo
    step. A drawing that was not changed is never copied, and an interval of 0 writes none and removes the copy there is.
  - **The copy is the drawing's, whichever document is active.** A master window's changes are the window's own until Update.
    So a master window with changes leaves a drawing with none without a copy, and one with none leaves the drawing's copy
    where it is.
  - The next attempt is asked for when an attempt starts. So one that fails (no slot could be made, or no worker could start)
    is tried again at the next interval, though the window is idle. A worker that could not start leaves the slot, and the
    copy in it, with the window.
- **Where the copies live.** In a `Recovery` folder beside the program's copies folder, in the program's own state folder, never
  the drawing's. One numbered folder for each window holds the copy and its details (the name, the file the drawing came from
  and the time), and a lock file marks the folder live while its window runs.
  - The limits are 32 folders, 256 entries in the folder, 64 MB for a drawing, 160 MB in all and 16 KB of details. Only folders
    the store itself lists under its root are ever deleted.
  - A copy that would not fit beside the copies of running windows takes no stale copy away for room it would not get. A folder
    that cannot be read (its marker or its files give an error that is not "not there") is left as it is, and a later scan
    offers it.
  - A scan, a read, a write and a removal wait for the store's lock for 30 seconds at most. A scan that fails is tried again 30
    seconds later, three scans in all, and the failure of the last is said.
- **Opening one.** At start, and with File, Recover Drawings, the card lists the copies no running window owns, newest first.
  Each shows the drawing's name, its file or Never saved, and when the copy was written, told as the recent list tells a time.
  - **Open** reads the copy as an unsaved drawing that the window names `<name> (Recovered)` until it has a file. Its own title,
    the file's Title property, stays as the copy holds it. It has no file, no undo step, and unsaved changes.
  - It opens in the place of a drawing that was not changed, so a start that brings back drawings shows those and no blank
    drawing beside them. Open is greyed while the drawing on view has unsaved changes, and the copy it opens leaves the list.
  - **Discard** deletes the copy. **Later** closes the card and the copies stay, and a Discard that ends after Later does not
    open it again.
  - A copy that cannot be read is listed as unreadable, and can still be discarded. A copy another window took away while its
    row was shown loses the row when Open or Discard is pressed, and the card closes when it was the last.
- **When a copy is retired.** Save and Save As, a deliberate close of the drawing, another drawing made or opened in its place,
  and closing the window retire the drawing's copy. **The window keeps the copy of a drawing with unsaved changes when no
  question was answered**, as after `app.quit`, and the next start offers it.
  - A marker in its folder retires it at once; the folder is synced before the retirement counts. The files are taken away on a
    thread of their own while the window goes on.
  - **Closing the window takes the copy away before the window's end returns**, because the process may end as soon as the
    window does. The window waits for the store's lock, and for any removal it began, for 2 seconds at most in all.
  - If the store is still locked then, the window ends all the same, the copy stays marked retired, and the next start removes
    it without offering it. A copy left by an unexpected end stays until it is opened or discarded.
