# Stencil commands

<!-- generated: commands stencils -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `master.add_to_my_shapes` | Add to My Shapes | Home > Shapes |  | stencil: text, optional, the id of the stencil the masters are copied from. It is `document` or left out for the drawing's own masters, a built-in or bundled stencil, an open stencil file, or a stencil open for editing, as shape.drop takes it; masters: array of the masters to copy, 1 to 256. Each is the master's id (a whole number or its text) or its name; to: where they go. It is `favorites` for the stencil called Favorites, made as Favorites.diacraft-stencil the first time, or the name of a file of My Shapes with its type (see stencil.my_shapes). It may also be `{new: name}` for a stencil made with that name, which gets .diacraft-stencil when the name says no type and is refused when the file is there. Every master is added as a copy that is never matched with one the stencil holds, and a name the stencil holds gains .1, .2 and so on. A target that is open for editing keeps the change unsaved, in one undo step named Add to My Shapes. Any other target is read, changed and written at once, and a stencil open from it to read only is listed again. Nothing is changed when any master cannot be copied | edit |
| `master.close` | Close Master Window |  |  | update: true or false, which the call must give. With true the page sheet, shapes and connection points of the window go into the master and the shapes that use it are updated, in one undo step of the master's document named Edit Master. With false the window's changes are dropped and nothing changes. An update that would reach more than 100000 shapes that use the master or change more than 1000000 of their members is refused, and so is one for a master that has gone. Nothing is then changed and the window stays open; document: text, optional, the id of the window to close (master:N, see document.list), the active master window when left out | edit |
| `master.copy_to` | Copy Master | Home > Shapes |  | from: text, the id of the stencil the masters are copied from. It is `document` for the drawing's own masters, a built-in or bundled stencil, a stencil file that is open, or a stencil open for editing, which may be the one copied into; masters: array of the masters to copy. They are 1 to 256, each the master's id (a whole number or its text) or its name as shape.drop takes it; stencil: text, optional, as master.new takes it; at: whole number, optional. The place of the first copy among the stencil's masters counted from 0, past the end is last (default: last). Each copy is added, whatever the stencil holds, and keeps its name where the stencil holds none like it, else the name with .1, .2 and so on. It keeps its BaseID and has a UniqueID of its own when the stencil holds one that starts as it does. One undo step named Add Master in the stencil's document. The answer is {stencil, added: [{id, name}], notes} | edit |
| `master.cut` | Cut | Home > Shapes |  | stencil: text, optional, as master.new takes it; masters: array of the masters to cut, 1 to 256, each the master's id (a whole number or its text) or its name. The masters are put on the session's clipboard as stencil.copy puts them, and deleted as master.delete deletes them, so that a master something uses is refused and nothing is cut. One undo step named Cut in the stencil's document. The answer is {stencil, cut: [{id, name}]} | edit |
| `master.delete` | Delete Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose masters go, as master.rename takes it; masters: array of the masters to delete, 1 to 256, each the master's id (a whole number or its text) or its name. A master is refused, with what uses it, when a shape uses it as an instance or a data graphic uses it. So is one that a formula names by USE in a shape, a style, a page or another master (a pattern, a line end or a colour set). One that is refused refuses the call, and nothing is deleted. The masters go in one undo step named Delete Master, and undo brings them back with their ids | edit |
| `master.edit` | Edit Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is edited. It is `document` or left out for the drawing's own masters (the Document Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master. Opens the master in a master window, a document of its own with the master's shapes on one page, and makes it the active document (see document.list). A master that is open in a window already is made active and no second window is made, and at most 8 windows are open at once. The window is closed with master.close, which says whether the changes go into the master | edit |
| `master.from_shapes` | Add Master | Home > Shapes |  | stencil: text, optional, as master.new takes it; page: whole number. The id of the page the shapes are on, in the document that is active; shapes: array of whole numbers, 1 to 5000 ids of the shapes, each a group with its members; name: text, optional, as master.new takes it. The default is the name of the master the first shape stands for, else Master.n; at: whole number, optional. The place among the stencil's masters counted from 0, past the end is last (default: last). The shapes are copied into one master made for them, plain (a master's shapes name no master). The lower-left corner of their joint box is at the origin of the master's page and the page is the size of that box, and the styles, colours and faces they use are brought into the stencil. The shapes on the page are not changed. One undo step named Add Master in the stencil's document. The answer is {stencil, id, name} | edit |
| `master.move` | Move Master | Home > Shapes |  | stencil: text, optional, as master.new takes it; masters: array of the masters to move, 1 to 256. Each is the master's id (a whole number or its text) or its name; to: whole number, the place the first of them is put at among the stencil's other masters counted from 0, past the end is last. The masters keep their order in the stencil, whatever order they are named in. A move that changes nothing is no undo step, and a move is one named Move Master in the stencil's document. The answer is {stencil, moved, changed} | edit |
| `master.new` | New Master | Home > Shapes |  | stencil: text, optional, the id of the stencil that gets the master. It is `document` or left out for the drawing's own masters (the Document Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; name: text, optional, 1 to 255 characters with no control character. No other master of the stencil holds it in any case (default: Master.n, the first of Master.0, Master.1 and so on that no master holds); prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell); icon_size: whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true or false, optional, whether a shape is matched to the master by name. The master has no shapes and a page sheet with the size and the scale of the stencil's page, goes last, and is one undo step named `New Master` in the stencil's document. The answer is {stencil, id, name} | edit |
| `master.parts` | Master Parts |  |  | none | query |
| `master.paste` | Paste | Home > Shapes |  | stencil: text, optional, as master.new takes it; at: whole number, optional, the place of the first master among the stencil's masters counted from 0, past the end is last (default: last). When every shape on the clipboard is an instance of a master that holds nothing of its own but its place, as stencil.copy leaves them, the masters they stand for are added. That is one for each, in order, as master.copy_to adds them. Any other copy of shapes becomes one master made for it, as master.from_shapes makes it. One undo step named Paste in the stencil's document. The answer is {stencil, added: [{id, name}]} | edit |
| `master.properties` | Master Properties | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is changed, as master.rename takes it; master: the master's id (a whole number or its text) or its name; name: text, optional. The name it takes, written as master.rename writes it; prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell), an empty text for none; icon_size: whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true or false, optional, whether a shape is matched to the master by name. At least one of them is given. One undo step named Master Properties. A master that is open in a master window is refused, as an update would write its page sheet over the changes | edit |
| `master.rename` | Rename Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is renamed. It is `document` or left out for the drawing's own masters (the Document Stencil), which are always open for editing. It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; name: text. The name it takes, 1 to 255 characters with no control character, which no other master of the stencil holds in any case. Name is written, and NameU too where the two were equal, in one undo step named Rename Master. NameU is left when a USE in the drawing finds the master by NameU, or a formula reads an instance of it that has no name of its own by its stem and ID (Disc.7!). Instances keep their own names | edit |
| `stencil.add_quick` | Add to Quick Shapes | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list, built in, bundled (open or closed) or opened from a file; master: text or whole number, the master's id or its name in that stencil; at: whole number, optional. The place in the stencil's Quick Shapes from 0 (the end when it is left out, and a master that is there already is moved to it) | edit |
| `stencil.close` | Close Stencil | Home > Shapes > More Shapes |  | id: text, the id of an open stencil (see stencil.list), a built-in one or a stencil file. It leaves the list, and stencil.open {id} opens a built-in one again; discard: true or false, optional (default false), for a stencil open for editing (stencil.new, stencil.edit). It is refused with unsaved changes unless discard is true, which drops them | edit |
| `stencil.copy` | Copy Master | Home > Shapes |  | masters: array of objects {master, stencil}, the masters to copy, at least one and at most 256. In each, master is the id or name that shape.drop takes, and stencil, which may be left out, the id of the stencil it is in as shape.drop takes it (`document` for the drawing's own masters); page: whole number, optional. The id of the page the copy is made for, whose scale and theme it takes (default: the first page that is not a background). The session's clipboard holds the shapes a drop of each master would make, for edit.paste, and the drawing is not changed | edit |
| `stencil.edit` | Edit Stencil | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil file that is open (see stencil.list), whose file is read again as a document so that a save splices into it. A stencil that comes with DiaCraft is refused (Save As makes a copy you can edit); on: true or false, optional (default true). With false the editing ends, and it is refused while the stencil has unsaved changes, unless discard is true; discard: true or false, optional (default false). With on false it drops the unsaved changes and lists the file as it is | edit |
| `stencil.icon` | Master Icon |  |  | stencil: text, the id of an opened stencil, or of a bundled stencil, open or closed, or `document` for the drawing's own masters; master: the master's id (a whole number or its text) or its name | query |
| `stencil.my_shapes` | My Shapes | Home > Shapes > More Shapes |  | none | query |
| `stencil.new` | New Stencil | Home > Shapes > More Shapes |  | units: text, optional, metric or us: the units of the stencil's page sheet, millimetres or inches (default: those of the system's measurement region). The stencil is empty, open for editing, titled Stencil1, Stencil2 and so on in the session, and listed at once, and it has no file and no unsaved mark until a master is added: save it with stencil.save_as | edit |
| `stencil.open` | Open Stencil | Home > Shapes > More Shapes |  | path: the stencil file to open (.diacraft-stencil, .vssx or .vssm), and not a drawing or a template; id: text, the id of a built-in stencil to open, one of the stable ids stencil.list gives. Its `available` lists those not open, such as uml-class or network, and `stencils` the open ones, such as flowchart, which answer already_open; my_shapes: text, the name of a file of My Shapes with its type, as stencil.my_shapes lists it. It is read through the session's store and saves back through it. Give path or id or my_shapes, and not more than one | edit |
| `stencil.quick` | Quick Shapes | Home > Shapes |  | stencil: text, optional, the id of a stencil in stencil.list, and `quick` or nothing for the Quick Shapes stencil, which gathers the groups of every open stencil; page: whole number, optional. A page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list | query |
| `stencil.remove_quick` | Remove from Quick Shapes | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list; master: text or whole number, the master's id or its name in that stencil, which goes below the divider again | edit |
| `stencil.reset` | Reset Stencil | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list: its Quick Shapes are the stencil's own again | edit |
| `stencil.save` | Save Stencil | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil open for editing (see stencil.list). It is written to its own file, a .vssx or .vssm spliced into the file and a .diacraft-stencil written whole. A stencil that has no file is refused (use stencil.save_as); force: true to save over the file even if something else has changed it on the disk after it was read or last saved (false when left out) | edit |
| `stencil.save_as` | Save Stencil As | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil in stencil.list. One open for editing is written to path, and the file written becomes its file, titled by the file's name. A stencil that comes with DiaCraft or is open to read only is copied: its masters are written to path as a stencil of their own, which then opens read only after the original's title, and the original stays. A copy of a stencil that holds more than 4,096 masters a person sees is refused in words, and no file is written; path: where to write it. It is .diacraft-stencil, .vssx or .vssm and no other type; my_shapes: text, instead of path, a name in My Shapes, which gets .diacraft-stencil when it says no type. It is written through the session's store (see stencil.my_shapes) and not to a path of the disk; force: true to save over the file. It does so even if something else has changed it on the disk after it was read or last saved (false when left out) | edit |
| `stencil.search` | Search for Shapes | Home > Shapes > More Shapes |  | text: text, the words to look for, at most 256 characters and 16 different words of at most 64 characters (a word is a run of letters and digits and case does not matter). A word matches a whole word of a master's name or of its search words (a stencil file's `ShapeKeywords`) and never a part of one. Every built-in and bundled stencil, open or not, and every open stencil file is searched (a stencil's own name is not, and no file is read). The answer has one group for each stencil with a match, the groups in the order of the stencils' names and the masters of each in the order of theirs. A master that is hidden is not found. At most 100,000 masters and 16 MiB of names and search words are read (the answer's `complete` says whether the search reached the end), and at most 500 masters are listed (`matches` counts them all); mode: text, optional. It is `all` (the default: a master must have every word, AND) or `any` (one word is enough, OR); page: whole number, optional. A page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `master.add_to_my_shapes` | `{to, title, created, added: [{id, name, from, brought, notes}], open, unsaved}`: the masters copied into Favorites, a stencil of My Shapes or one made for them. A stencil holds at most 4,096 masters, and when one master cannot be copied nothing is added |
| `master.close` | `{document, owner, master, updated}`; with `update` true also `changed`, `instances`, `updated_instances`, `members_added`, `members_removed`, `ends_on_whole_shape` and `ends_unglued`, and `connection_points_not_followed` where some were not |
| `master.copy_to` | `{stencil, added: [{id, name}], notes}` |
| `master.cut` | `{stencil, cut: [{id, name}]}` |
| `master.delete` | `{stencil, deleted: [{id, name}]}` |
| `master.edit` | `{document, owner, master, name, already_open, switched}`: `document` is the master window's id |
| `master.from_shapes` | `{stencil, id, name}` |
| `master.move` | `{stencil, moved, changed}` |
| `master.new` | `{stencil, id, name}` |
| `master.parts` | `{document, master, shapes, rows, truncated}`: the shapes of the active master window as a tree, each with its id, name and type (shape, group, guide or foreign), a group's members under it. At most 5,000 rows are listed. It is refused when the active document is no master window |
| `master.paste` | `{stencil, added: [{id, name}]}`, and `notes` about the copies when the shapes pasted are copies of masters |
| `master.properties` | `{stencil, master, name, changed}` |
| `master.rename` | `{stencil, id, name, was}` |
| `stencil.add_quick` | The group as `stencil.quick` gives it, and `changed` |
| `stencil.close` | `{id, closed}` |
| `stencil.copy` | `{page, copied}` |
| `stencil.edit` | The stencil's entry as `stencil.list` gives it, with `document_id`, `editable` true and `unsaved`; with `on` false, `editable` false and `discarded` |
| `stencil.icon` | `{format, bytes, data}`: the icon as base64 text and its kind (`ico`, `png`, `bmp`, `gif`, `jpeg`, `emf`, `wmf` or `unknown`) |
| `stencil.my_shapes` | `{kept_in, files: [{name, title, type, bytes, open, editable}], count, more}`: Favorites first, then by name. At most 256 files are listed, and `more` counts the rest |
| `stencil.new` | The stencil's entry, as `stencil.edit` gives it |
| `stencil.open` | `{id, name, already_open, masters, masters_total, file: {variant, bytes, warnings, warning_count, skipped_count}}`, `masters` as `stencil.list` has them. For an `id`, `{id, name, builtin, already_open, masters_total}`, with `bundled: true` for a bundled stencil |
| `stencil.quick` | `{stencils: [{stencil, name, builtin, customized, masters}], offer: {stencil, masters}, readable}` |
| `stencil.remove_quick` | The group and `changed`, false when the master was not in it |
| `stencil.reset` | The group and `changed` |
| `stencil.save` | The answer of a save (`{bytes, variant, dirty, parts, warnings, warning_count, ...}`), with `stencil` |
| `stencil.save_as` | For a stencil open for editing, the answer of a save with `stencil`. For a copy, `{copy_of, path, masters, left_out, stencil}`, `stencil` being the answer of the copy's `stencil.open` |
| `stencil.search` | `{text, mode, words, matches, listed, truncated, searched, total, complete, results: [{id, name, builtin, open, masters}], notes?}` |

The master commands and the commands that make, edit and save a stencil run from the command line, the control channel and MCP.
The window draws their menu items greyed: My Shapes, Add to My Shapes, the items that make a stencil, Edit Stencil, Show
Document Stencil, and a master menu's Edit Master. The window renames a master in Drawing Explorer only.

## Built-in stencils that are open

`stencil.list` lists the built-in stencils that are **open**, in the order the Shapes window lists them,
then the stencil files. Its `available` holds the built-in stencils that are not open.

* A session starts with the stencils open by default open: the seven of the first batches, Basic Shapes first. A stencil of the
  later batches stays closed until a template or `stencil.open` opens it.
* `file.open` of a stencil file opens them again. `file.new` without a template opens Basic Shapes and no other.
* A template sets the list to the stencils it names, and a drawing to the ones it names or its masters came from.
* `stencil.open {id}` opens a built-in stencil at the end of the list, and one open already answers `already_open`. So a drawing
  from Basic Diagram can open the flowchart stencil from More Shapes.
* **A stencil that is not open still drops by name**: `shape.drop` searches every built-in stencil.
* **`stencil.close` closes a built-in stencil too**, as a title's **Close** does in the window. More Shapes or `stencil.open {id}`
  opens it again, and a template decides which are open at the start.
* The list belongs to the session, a plain list of ids as long as the catalogue. It goes back with the session when a command
  fails, so a failed batch puts it back.
* **The Shapes window keys the list it read on the open built-in stencils as well as the stencil files.** It forgets the list
  when another drawing or a file begins, so a drawing from a template lists the stencils the template opened.
* **A template's answer, which carries `stencils`, also clears the stencil shown**, so the template's first stencil is shown. A
  blank `file.new` and a file that is not a template leave it as it was. A template opened as a file counts as another unnamed
  drawing (Drawing3), as `file.new` does.

## Stencil files

`stencil.open` reads a stencil file. The session keeps it with the other **open stencils**, which are no part of the drawing,
its history or its file, and stay when the drawing is replaced. `shape.drop {stencil: "file-1", master: ...}` puts one of its
masters on a page.

**The path.** The file is read by the one reading path of `file.open`.

* A folder, a device and a pipe are refused before a byte is read. A pipe swapped in later is opened without waiting and
  refused.
* A file over the cap `file.open` takes is refused from its size and from the bytes that came, and the reader's own limits
  apply.
* A link is read through to the file it leads to. With automation roots in force (`--automation-read-root`), the real path must
  lie in a read root, and that real path is what is opened. With none, a program names any path the user can read.
* A refusal says in words what is wrong, and holds neither the path nor text of the file: no such file, not a file, not a
  drawing file, damaged, too big, and **not a stencil**. A drawing or a template is no stencil, judged by the package's content
  type and not its name; an extension that disagrees is a warning.
* **Macros never run.** The reader does not take a `.vssm`'s project.

**Open stencils** are numbered `file-1`, `file-2` and so on for the session, and an id is not given again after its stencil is
closed. A VSDX stencil's name is the title its core properties state, else the file's name without its type.

* At most **16** are open. Together they hold at most what the reader allows one file: 512 MiB of XML parsed, 12 million items
  kept and 512 MiB of pictures.
* Each stencil is charged what its model took, not the size of its file: a file of a few megabytes may inflate to
  hundreds. A refusal says so and names `stencil.close`.
* **The same file opened again** (by the file a link leads to) is the stencil that is open, `already_open`, and is not read
  again.
* A command or batch that fails puts the open stencils back as it found them, so a batch that opened one and then failed leaves
  it closed.

**A listing.** `stencil.list` gives the built-in stencils, each with `builtin: true`, then each opened stencil as
`{id, name, builtin: false, masters, masters_total}`. A master is `{id, name, width, height, connection_points, one_d, hidden,
icon}`.

* `id` is the master's `ID` as text, as a built-in master's is, so a window sends it back as `master`.
* `width` and `height` are the master shape's `Width` and `Height` in inches. For a master of several shapes they are the box
  of the first 8. At most 10,000 shapes of a stencil are sized; a master past that share is listed at 0 by 0, and its drop reads
  the size from the master.
* `connection_points`, `one_d` and the count of top-level shapes leave out the master's deleted shapes (`Del`). `one_d` says
  whether the shape has `BeginX`, `BeginY`, `EndX` and `EndY`.
* `hidden` is the `Hidden` flag: a window may leave such a master out, and it is listed all the same.
* `icon` is `null` or `{format, bytes}`. An icon that is not base64 or is too large gives `icon: null` and `icon_refused`
  with the reason.
* **At most 2,048 masters of a stencil are listed.** `masters_total` says how many there are, and a master past the list
  drops by its `ID` or name all the same. A master whose `ID` an earlier one holds cannot be told from it and is left out, and
  `masters_ignored` counts those.
* `stencil.icon` answers an icon's bytes; a window draws the master itself where there is none. An icon is read by its letters
  only: over 400,000 characters of text or 256 KiB decoded it is refused, and a stencil's icons together are read to 32 MiB of
  text. The file's `IconSize` is never read.

**Which master `master` means.** A whole number, or text that is one, is a master's `ID`. Any other text is a
name, in any case, with spaces, hyphens and underscores alike, matched against `Name` and `NameU`; of two masters of one name
the first is taken. An `ID` wins over a name.

**A master the drawing holds.** `BaseID` names a master across drawings and `UniqueID` names it in one. The same rule
serves a drop from an opened stencil, a built-in stencil's masters and a paste from one drawing into another. A master `M` of
the stencil is **the same** as a master `D` of the drawing when:

1. `M`'s `UniqueID` is on no other master of the stencil and `D` has it, their `BaseID`s equal where both have one; or else
2. `M`'s `BaseID` is on no other master of the stencil and `D` has it. Of several such, `D` is the one with `M`'s `NameU`, else
   the first.

* A copy keeps its `BaseID` and its `UniqueID`. When the first three groups of its `UniqueID` are another master's in the
  drawing, it takes a `UniqueID` of DiaCraft's own, a version 4 hash of the one it had, and `notes` says so. So no two masters a
  drawing gets from DiaCraft are one master there.
* A built-in master the drawing holds under another `UniqueID` is found by rule 2, and its `UniqueID` is kept.
* An id that two masters of the stencil hold says nothing about either. A master whose two ids are both shared, or that has
  none, is matched by what it holds. The drawing's master must share an id with it, or have none and the same name. It must
  also be exactly what would be added. Else a copy is added.
* The drawing's master is used as it is, for `BaseID` is the identity: a master edited in the drawing stays what the drawing
  made it.

**What a copy brings.** The master is copied under the next `ID` after the drawing's highest, or 1. A shape
that nothing below changes is shared with the stencil's model, not copied.

| What | Done |
|---|---|
| **Styles** of every shape and of the master's page sheet, and the styles they link to | Each style is looked for in the drawing by name and by definition, and used where found. One not found is added under a free `ID`, with its name; a style with the same `ID` and another definition is not the drawing's. The root style is the drawing's root |
| Style links | Only the copy's links are rewritten, and their old text goes with them, so a copy keeps no `ID` of the stencil's. A link to a style the stencil lacks is dropped, and a cycle of styles is cut where it closes. Names are not made unique, so a drawing can end with two styles of one name |
| **Colour table** entries named by a colour cell that holds a whole number above 23 | Found in the drawing by colour, else added under the same number when free, else under the lowest free number up to 253, and the cells rewritten. A number the stencil's table lacks is left as it is. A cell with a formula, such as `THEMEVAL` or `RGB`, is not touched |
| **Face names** of a `Character` row | Named by `NameU`, so no cell changes. A face the drawing lacks is added to its table with its attributes |
| **Theme parts** | Not copied. A master has no theme of its own, its custom colours ride in `User` rows, and its themed cells read the drawing's theme, or the root style where the drawing has none |
| **Pictures, objects, embedded packages** and anything else that names a relationship of the stencil's file | **The master is refused**, in words that count them: the saved drawing could not write the relationship |
| **Other masters named by `USE()`** | Not followed. `notes` says the master holds such formulas |
| **Data connections and recordsets** | Not copied. The shape's own data rows come along as cells and text |
| **The icon** | The text, as the file had it |
| **Macros** | Never read, never copied |

A relationship is found by its namespace, not by its prefix.

* A prefix that the kept text binds to the relationships namespace, in either form of the standard (`http://schemas.openxmlformats.org/officeDocument/2006/relationships`
  or the Strict `http://purl.oclc.org/ooxml/officeDocument/relationships`), makes every attribute under it a relationship.
* Within one sheet, the declarations on the elements above a kept node are in scope: the shape, style or master the sheet
  belongs to, the sheet, the section, the row and the cell. A sibling's binding is not seen, and the shapes above and the
  part's root are not followed.
* An outer binding only adds: one to another namespace is not believed, and its prefix is judged as unbound.
* A prefix bound out of sight is judged closed. `r` makes every attribute under it a relationship. Any other such prefix makes a
  relationship of each attribute named `id`, `embed`, `link`, `dm`, `lo`, `qs`, `cs`, `blip`, `pict`, `href`, `topLeft`,
  `topRight`, `bottomLeft` or `bottomRight`.
* The `Connect` rows, the `Raw` elements of a text and the styles the master reaches are looked at too.
* The bindings in scope are capped at 64 on one element and 256 at once; past either, the master is refused in words. Every
  node is charged to the meter before it is walked, so a wide element is refused before its children are stacked. The drawing
  is left as it was.

**The instance.** Everything about the instance is read from the drawing's master it names, which may
find to differ from the stencil's. That is its pose, whether it is a line, its `Type` and its members. The master is brought in
first, and a refusal after that leaves the drawing as it was.

* The instance holds only what differs: `PinX` and `PinY`, or for a one-dimensional master `BeginX`, `BeginY`, `EndX` and `EndY`.
  Where a master shape lists layers, the shape that stands for it also holds a `LayerMember` of its own (in
  [page.md](page.md)).
* A line is dropped with its ends where the master's are, moved so that their middle is the place. A pin the master holds as a
  number is set at `begin + (LocPinX / Width) * (end - begin)`, which is the middle only when `LocPinX` is half the width.
* Its `Type` is the master shape's. Its name is the master's alone for the first instance on the page (`Process`), and with
  the `ID` for a later one (`Process.5`).
* **The place is the centre of the shape's box**: the pin goes where the centre lands once `LocPinX`, `LocPinY`, `Angle`,
  `FlipX` and `FlipY` are applied. What reads a cell the instance holds is worked out again.
* A drop is **one undo step**, which takes the master and everything copied with it away too. The session's id mark goes above
  the instance's `ID` and its last member's.
* **A master of no shape is refused.** A master of one shape that is a group drops with that shape's members, and a master of
  several top-level shapes drops as a group.

**The members of a group master.** The instance lists every descendant of the master's shape, each standing
for its own by `MasterShape`, in the master's order: a reader other than DiaCraft draws nothing for a member that is not
listed.

* Each member has an `ID` of its own on the page, above the instance's, depth first, with its master's `Type` and
  `MasterShape`.
* It holds no cell of its own but a local copy of its master shape's `Geometry`, and no size or pin.
* **A master of more than 5,000 descendants drops without its members below the top level listed.** The format lets an
  instance leave them out, and the resolver and the renderer take them from the master.

**A master of several top-level shapes.** Its instance is a `Group` with a member for each top-level shape of
the master, each standing for it by `MasterShape`.

* **The frame is the joint box of the members on the master's page**, each member's box carried through its own pin, turn and
  flips. The group's `Width` and `Height` are the box's, its local pin the box's middle, and its pin the place. The group is
  neither turned nor flipped.
* A member's pin is in the group's frame: its master shape's pin less the box's lower-left corner, held as an override, or the
  four end cells of a line.
* A member that is not a line holds `PinX`, `PinY`, `Width` and `Height` as formulas of the group. Every other
  cell is its master shape's.
* The members' own descendants are listed under them when the whole tree is within 5,000 shapes. **A master of more than 5,000
  top-level shapes is refused** in words.
* A line member's pin held as a number is set where its ends in the group's frame and its `LocPinX` put it, once what reads the
  ends is worked out. A pin that is a formula is left to that recalculation.
* `connection_points` counts the `Connection` rows of every top-level shape, so a connector glues to a member, and its end
  follows when the group moves.
* The group moves, turns, flips, resizes, saves and reads back as any group. A deleted master shape (`Del`) is
  no shape of the master.

### Stencil files in the window


* **More Shapes, Open Stencil** shows the native file chooser (`.vssx` and `.vssm`, and every file as a second filter) on a
  thread of its own, and sends `stencil.open` with the path. It does nothing where the app has no chooser (the web), and while
  one is open.
* The stencil gets **a title row of its own**, named for its title or its file, and becomes the stencil the Shapes window shows.
  The same file chosen again is the same stencil.
* A refusal (not a stencil, damaged, past a limit, no such file) is told in the status bar, and nothing changes.
* **Close on the title's menu** sends `stencil.close`. The Shapes window then shows the first stencil if it showed this one, and
  a drawing that took masters from it keeps them.
* **A tile for each master that is not hidden**, at most 2,048 of a stencil, in the file's order.
* **A tile is drawn from the master's icon** when it is an ICO, a PNG or a BMP (sides to 256 pixels, every offset checked).
  Else it is drawn from the master's own outline, read in a session of its own from the same path, so the person's drawing is
  never used. Else it is a box of the master's size.
* A built-in one-dimensional master's tile has its line ends and pattern, and a group master's tile its members. Figures and
  icons are read for the tiles in view only.
* A tile's figure or icon is clipped to its card and to the gallery, so a sharply turning outline cannot draw over the pane or
  another card.
* A tile is dragged onto the page, or selected and inserted with Ctrl+Enter, and sends `shape.drop` with `stencil`. A master
  the engine refuses is told in the status bar in the engine's words, and the drawing is as it was.
* The window commands are `shapes.openStencil {path?}`, the chooser when `path` is left out, and `shapes.closeStencil {id}`.

The file is read on the window's thread: `stencil.open` is the engine's command on the window's session.
A very large stencil holds the window while it is read, up to the most a drawing file may be.

* **A drawing read from a file is a session of its own.** The thread that reads it opens the window's stencils again in it, by
  the paths they came from.
* A stencil may be gone, changed into something else, or too large for the memory a read may use beside the drawing. It is
  then left out of the list, and named in the status bar and in `stencil_notes` of the open's answer. The ids are numbered again
  from `file-1`.
* A stencil a program opened through the control channel is kept by its path too.

### Stencils that come with DiaCraft

A **bundled** stencil is one whose file the program reads from its stencil folder like any other stencil's: the five crop
stencils and `residential-electrical-clipart`.

* **A built-in stencil file that cannot be used** is the error `stencil_unavailable`, in words that name the stencil
  first. The folder or file is missing, the file is from another version of DiaCraft or damaged, memory is short, or the reader
  refused it. `shape.drop`, `shape.change`, `shape.format` with a pattern master and every other command that needs a master of it
  answer the same and change nothing.
* `stencil.close` closes a built-in stencil too. It leaves the window's list, More Shapes opens it again, and a drawing that took
  masters from it keeps them.
* `stencil.open` refuses a drawing, a template and a file that cannot be read, in words. A file that would be read alone but not
  beside the open drawings and stencils is `out_of_memory`. So is a stencil past its slice of 192 MiB while another file is
  being read, which is over about 4,500 masters of a typical shape.
* `stencil.open` does not wait for a read that is running, as `file.open` does for up to 30 seconds. A file that the memory a
  read may use (2.6 GB for the process) cannot hold alone is `too_big`.
* A `.diacraft-stencil` is read a master at a time and keeps none parsed.

**In the browser** the page fetches a stencil's file. A command that needs a master of a stencil whose file has not
come answers `not_loaded` before it changes anything; the stencil's id is in `stencil`.

* The error text reads `shape.drop failed (not_loaded): Arrow Shapes is not loaded yet.`
* The commands that wait are a drop, Change Shape, AutoConnect, the format painter with a pattern master, and an action that adds
  a master. So are `stencil.open` of a bundled stencil and a `command.batch` that holds one of them, which answers `not_loaded`
  whole.
* The window runs the command again when the file has come, saying "Loading Arrow Shapes…" in the status bar meanwhile. If the
  stencil fails, the status bar gives the failure ("Arrow Shapes could not be loaded: the server answered 404.") and nothing
  changes.
* `stencil.open {id}` of a built-in stencil, `stencil.list`, `stencil.search` and More Shapes read no file and never answer
  `not_loaded`.
* **A bundled stencil that waits for its file is listed by the window at once**, by the title the index holds, with
  Loading or the failure. That is one `stencil.open` was asked for, and one a drawing, a template or a sample lists, whose open
  warns `the stencil Flowers was not opened: Flowers is not loaded yet.`
* The engine opens each waiting stencil in its place in the list when its file is here, and the window takes that warning back.
  `stencil.list` lists only the open ones. A waiting stencil closes too: it is not opened when its file comes, and a save does
  not list it.
* A program that reads the files itself (the desktop, the command line, MCP) never waits.

## Basic Shapes and Basic Flowchart

**Basic Shapes** holds 58 geometric figures, which DiaCraft draws in code. Regular figures are plain trigonometry, and every
other figure is built from the words about its look and the connection points, handles and locks its specification records.
Nothing is traced from, or measured on, another application's drawing.

- Each figure's geometry and text block are formulas of `Width` and `Height`.
- A figure with a handle reads it through a `User` cell that holds it to its limits, so a handle written beyond the box still
  draws a figure.

**Basic Flowchart** holds twenty-three symbols, in the order of the Shapes window. The drawings are plain geometry, DiaCraft's
own: nothing is traced from another application's stencil.

- **The names** are the generic ones of the public notation. Thirteen come from the symbol tables of
  [Flowchart (Wikipedia)](https://en.wikipedia.org/wiki/Flowchart), which names ISO 5807.
- Delay, display, internal storage, summing junction and or are the other symbols that general descriptions of ISO 5807
  flowcharts list, and the article does not name them.
- Two take the reference application's names, as its stencil's specification gives them: **Start/End** (`terminator`) and
  **Subprocess** (`predefined_process`). Their other names, Terminator and Predefined Process, and their ids still find them.
- The article's annotation symbol is not a master: it has one place to join.
- **The fourteen masters that are not marked extra** take the facts of the stencil's specification. Those are the metric
  file's sizes (US sizes for Process and Decision), the connection points as shares of the box, and the text block.
- They hold 8 pt text with 2 pt margins, a 0.24 pt line, the stencil's quick style, `ObjType` 1, and the layer Flowchart. The
  two references are on the layers Connector and Flowchart.
- They hold the data and menu rows of [the catalogue of a master](#the-catalogue-of-a-master), and the `User` rows
  `DefaultWidth`, `DefaultHeight` and `ResizeTxtHeight`.
- The Quick Shapes of the stencil are Process, Decision, Subprocess, Start/End, Document and Data.
- The reference application's Dynamic connector, hidden in its stencil, is DiaCraft's connector: `connector.add` and the
  Connector tool.

| Id | Name | Size | Drawn as |
|---|---|---|---|
| `process` | Process | 1 × 0.75 in US, 25 × 15 mm metric | rectangle |
| `decision` | Decision | 1 × 0.75 in US, 25 × 15 mm metric | diamond; the text block is 0.833 of its width by 0.75 of its height |
| `terminator` | Start/End | 25 × 10 mm | stadium: half circles of radius half the height at the two ends |
| `data` | Data | 25 × 15 mm | parallelogram leaning right, the slant a quarter of the height; the side points on the box's sides |
| `document` | Document | 25 × 15 mm | rectangle with a wavy bottom through an eighth of the height |
| `multiple_documents` | Multiple Documents (extra) | 1.5 × 1.0 in | three stepped sheets: a document in front, and the two strips that show above and beside it |
| `predefined_process` | Subprocess | 25 × 15 mm | rectangle with a line 0.12 of the width in from each end, which one control handle moves |
| `manual_input` | Manual Input (extra) | 1.5 × 0.8 in | rectangle whose top slopes up to the right from four fifths of the height |
| `manual_operation` | Manual Operation (extra) | 1.5 × 0.8 in | trapezoid, wide at the top, slanting in by a quarter of the height |
| `preparation` | Preparation (extra) | 1.5 × 0.8 in | elongated hexagon, points at the two ends |
| `on_page_reference` | On-Page Reference | 9 × 9 mm | circle, aspect locked |
| `off_page_reference` | Off-Page Reference | 12 × 12 mm | pentagon pointing down; `User.ShapeAppearance` (1 outgoing, 2 incoming, 3 circle, 4 arrow) chooses its form, as the menu's four rows declare |
| `database` | Database | 25 × 15 mm | cylinder on its side, ends an eighth of the height deep; five points, one 0.075 of the width outside the right side |
| `internal_storage` | Internal Storage (extra) | 1.0 × 1.0 in | rectangle with a vertical and a horizontal line, 0.15 in from the left and the top |
| `delay` | Delay (extra) | 1.2 × 0.8 in | rectangle with a half circle for its right end |
| `display` | Display (extra) | 1.5 × 0.8 in | a point at the left, a half circle at the right |
| `summing_junction` | Summing Junction (extra) | 0.5 × 0.5 in | circle crossed by its two diagonals |
| `or` | Or (extra) | 0.5 × 0.5 in | circle crossed by its horizontal and vertical diameters |
| `external_data` | External Data | 25 × 15 mm | left end bowed out, right end bowed in to 0.925 of the width |
| `custom_1` | Custom 1 | 25 × 15 mm | rectangle whose top dips to 0.8 of the height at its middle |
| `custom_2` | Custom 2 | 25 × 15 mm | box whose sides bow in to 0.12 and 0.88 of the width |
| `custom_3` | Custom 3 | 25 × 15 mm | rectangle with its top-right corner cut at 45 degrees, a fifth of the height deep |
| `custom_4` | Custom 4 | 25 × 15 mm | rectangle with a band across its top, a fifth of the height deep |

- **Arcs** are `EllipticalArcTo` rows through three points: a circle, or a half-ellipse whose ratio `D` is a formula of the
  box. So no sign convention for a bow is relied on.
- **A slant or a round end is a share of the height**, so widening a symbol keeps its angles and its round ends
  (`Width-Height*0.25`). Narrowing a terminator, delay or display below its height turns its round ends past each other.
- **Strokes inside a fill** are `Geometry` sections of their own with `NoFill` 1, so that they do not punch the fill (a
  project rule). Such strokes are the lines of a subprocess, the end of a database and the cross of a summing junction.
- **Connection points of the nine extras** are the middle of each side, moved onto the outline where a side is slanted or
  curved. The specification's masters take its own places, two of Data's and one of Database's off the drawn stroke.

## The catalogue of a master

A built-in master carries more than its figure: its sizes, Shape Data, menu rows and the words of its labels. The Basic
Flowchart masters that serve a reference master hold them, and each stencil adds its own. No size, data row, menu item or
prompt is invented for a master whose stencil has not been specified.

* **The two sizes** of Process and Decision are 1 by 0.75 inch (US) and 25 by 15 mm (metric). Neither is the other rounded: the
  metric master holds 25/25.4 and 15/25.4 inch with every digit and shows millimetres. The other Basic Flowchart masters drop at
  the size observed in the metric file on every page; their US sizes are not known.
* A drop uses the size of the units of **the page it is dropped on**. That is metric when the unit the page's
  drawing scale shows (`DrawingScale`'s `U`) is `MM`, `CM`, `M` or `KM`, else the unit its page scale shows, else US. A drawing
  begins with a US page. `shape.drop`, `connector.autoconnect`, `shape.change` and the window's drag preview take the same rule.
  `stencil.list`, `stencil.quick` and `stencil.search` answer the size for the page named by `page`, else the drawing's first
  page that is not a background, else US.
* Each of the two sizes is a master of its own in a drawing, with its own `BaseID` and `UniqueID`. A drawing
  with a page of each kind holds both, each reused by later drops on its pages. **A drawing an older version made keeps its
  master and its shapes**: a later drop of Process or Decision copies the current master beside it, and the old one is not
  rewritten. A drop of a master with one size uses the drawing's own master. The drawing's edits of its master, such
  as a label or alt text, stand for every shape of it, later drops included.
* **Shape data.** The twelve main masters, Process to Custom 4 but the two references, hold seven rows in this order: `Cost`
  (currency), `ProcessNumber` (number), `Owner` and `Function` (string), `StartDate` and `EndDate` (date), and `Status`. `Status`
  is a variable list whose items are an empty one, Not Started, In Progress, Completed, Deferred and Waiting on Input. The Shape
  Data commands handle them as any rows. No default value and no prompt is known, so a dropped shape holds none: an empty text,
  an empty amount and a date never set (a plain 0, which shows nothing).
* The twelve main masters hold three `Actions` rows. `Row_1` (Properties, whose `Menu` text `%Properties` puts it
  at the bottom) holds `DOCMD(1312)` and opens the Shape Data window. `SetDefaultSize` (Set to Default Size) and
  `ResizeWithText` (Resize with Text) are `Invisible` on a fresh drop, as the reference application's are. When they show is
  not known, and neither holds an `Action` formula.
* The On-Page Reference holds Properties alone. The Off-Page Reference holds Outgoing (ticked), Incoming, Circle, Arrow and
  Properties; the first four change nothing and are drawn greyed.
* **Words of a master.** A master's name is keyed by its id in the one name table of stencil names. The words that table lacks
  have keys of their own: `master.<master id>.data.<row>.label` and `.prompt`, and `master.<master id>.action.<row>.menu`. Keys
  hold ids and row names, never a displayed word, and no table translates them. The catalogue writes no master `Prompt`. A saved
  stencil gives each master its authored alt text as its prompt, else its name, and a file's own `Prompt` and alt text stand.
* **Not known**, and said in words by the master's description: the rows' default values and prompts, and when the two resize
  rows show. Nor are what Resize with Text does, the US sizes but for Process and Decision, what each control handle does, or
  the theme's colours.
* **Saved and read again.** A US and a metric Decision, edited and saved as `.diacraft`, `.vsdx` and `.odg`, keep their size,
  connection points, seven rows with types, choices and values, and three menu rows. They stay editable through a second save.
  In an `.odg` the rows and the menu are DiaCraft's own data, which other programs do not read.
* An `.odg` reads some lengths back in other units, equal in length. A metric Decision's local pin and geometry cells come back
  shown in inches, and so do the `Width` and `Height` a save into the file added. Its connection points come back as they were.

**The dialog of a person's drop.** A built-in master may declare one dialog for a drop: the Shape Data card for
named fields, the line options of the Format Shape pane, or a dialog of its stencil's.

* The window opens it after a drag from the Shapes window and after a master dropped on an AutoConnect arrow. After Ctrl+Enter
  it opens one dialog, for the first inserted shape that declares one. A copy or a join asks nothing.
* With no declared dialog, the window asks for the fields marked Ask on drop, after an AutoConnect
  drop too.
* A dialog that waits is not replaced. Cancel keeps the dropped shape as it fell and records no step.
* `shape.drop`, `connector.autoconnect` and `shape.run_action` open nothing: a program sends the command the dialog sends.

The menu rows of a built-in master, and what choosing one does, are on [the shapes page](shapes.md).

## Stencil families

A **family** registers a batch of built-in stencils in one table: its stencils, their display names, its series, what it knows
of masters, aliases, search words and a finisher. Adding any of them edits no shared table. The series bands are 256 to 279
(core Flowchart), 280 to 319 (work flow), 320 to 351 (General) and 352 to 383 (connectors, callouts and galleries). A series or a
GUID used twice fails a test.

* **What a master's entry says**: its sizes, its Shape Data, its menu rows (`Invisible`, `Disabled` and `Checked` as separate
  cells), its `User` rows, its layers, its connection-point rule and what is not known. Sizes are a US and a metric **variant**,
  each a master of its own, or sizes **observed** that make no variant. A `User` row holds a text, a formula, or the width or
  height the master is built at. A drop puts the shape on the layers of the entry (in
  [page.md](page.md)).
* **Only a variant pair makes another identity**: metadata alone changes no GUID. A listing gives observed sizes as `observed`,
  apart from `variants`.
* A `User` row that holds the width or height the master is built at holds
  `<length>*IF(DropOnPageScale>0,DropOnPageScale,1)`: the length on the master's paper times the factor a drop beyond the range
  of eight writes. A dropped shape keeps its default size on paper at every drawing scale. A resize leaves the row, and a value a
  person types replaces the formula. A family scales any other length it writes in a `User` formula, its finisher or a member's
  cells.
* **The finisher.** A family may change every master it owns as the master is built: geometry, connection points,
  sections, locks and members. It runs after the dress and the catalogue's rows, and before string units and value settling. A
  formula it writes is settled with the rest, and the result is held to a master's caps. A master whose finisher makes members
  drops as a group, at the size of the page's units, and so does a connector with a variant pair.
* A master is also found by the names a family keeps for it: an imported or former display name, which is also a
  search word, or a former id. An alias holds everywhere or in one stencil, and one held for a stencil finds nothing outside it.
  A saved Quick Shape under an alias is read.
* A lookup tries the shown ids and names, then the aliases, then the hidden masters. A key of more than 128 bytes names nothing
  and is never cut.
* A family may keep former or reference titles of a stencil, compared as a master's name is (128 bytes at
  most). `stencil.open`, `stencil.close`, `stencil.quick` and its changes, `window.stencil` and a template's stencil list take
  one. So does the `stencil` of `shape.drop`, `shape.change` and `connector.autoconnect`.
* A title is **input only**: no listing, search or saved data holds it. A title two stencils are given names neither, and an
  unknown one is refused as an unknown id is. No drawing import reads a stencil's title.
* A stencil may stand in more folders. It is the same stencil by any path, listed, searched and opened once,
  and More Shapes shows it in each folder. **Arrow Shapes** stands under Flowchart and under Business > Business Process.
* A stencil may list a master another stencil defines, and its own, in an order it names. It is one definition,
  one identity and one master in a drawing. What differs in the listing stencil is the membership's: layers, observed sizes,
  unknown fields and the cells the dropped instance holds of its own.
* `shape.drop` with that `stencil` writes the membership's cells, and the window sends it for such a tile. `connector.autoconnect`
  and `shape.change` write none. A search lists the master under each stencil that lists it, and a drawing's masters name the
  home stencil.
* **Hidden masters.** The default Quick Shapes and the AutoConnect strip take no hidden master of a built-in stencil, and
  `masters_total` counts the masters a person sees. A choice a person saved stands as it was.
* **Effects and drop dialogs.** A menu row may declare an effect of DiaCraft's own, and a master
  the dialog of a person's drop. The Extras stencils declare menu effects, and no shipped master declares a drop
  dialog.

## Dropping a master on a page of another drawing scale

A master carries a drawing scale of its own on its page sheet, `PageScale` over `DrawingScale`, and the page it is dropped on
carries another. A master built into DiaCraft is drawn at 1:1, unless its stencil is in [the scale table](#the-scale-of-a-built-in-master).
A master of a stencil file has the scale its file gave it.

**The range of eight.** *r* is the master's scale over the page's, and *k* the greater of *r* and 1/*r*.

| The drop | Written on the shape | Text size, line weight and other constants |
|---|---|---|
| Within the range (*k* up to 8) | Nothing: the shape keeps the master's size in drawing units, so on paper it is the master's divided by *r* | Nothing |
| Beyond it (*k* above 8) | `DropOnPageScale` = *r* (a plain value with all its digits, no unit), and `Width` and `Height` the master's times *r*, so on paper it is the master's size | Nothing: never written |

**Every way of dropping follows it**: `shape.drop` from the window, the command line, the control channel and MCP, a stencil
file's master, a one-dimensional master, a group master and a master of several top-level shapes. So do the shape AutoConnect
drops, the master a template puts on its first page, and the window's ghost. **Paste, duplicate, a move and Change Shape are not
drops** and keep the cells a shape has. A later `page.scale` changes no shape's cells. One undo step takes the drop back whole.

* The edge is eight inclusive, and a relative 1E-9 above it still counts as within. So 1:12 against 1:96,
  whose ratio is 8 exactly and a hair above it after the division, is within. A ratio that is not a finite number above 0 is
  within.
* A scaled master on a scaled page is antiscaled as an unscaled one is: 1:24 on a page at 1:240 follows
  the documentation's worked example.
* A size cell that a `GUARD` protects stays inherited and is recalculated. So does one the shape's lock
  keeps: `LockWidth` or `LockHeight` set and the cell a formula, as the height of a group of compartments, which a resize keeps
  too. A plain value or an unguarded formula is replaced by the scaled value, as a resize replaces it. For a one-dimensional
  master only a plain `Width` or `Height` is replaced, and a `Width` that is a formula of the ends follows them.
* **DROPSCALE-1D-1.** A one-dimensional master's ends lie along its direction, its length times *r* apart, centred on the drop
  point. Its `Width` follows the ends by its formula, and `DropOnPageScale` is written beside them.
* Only the instance's top-level shape is written. The members of a group master follow by the formulas
  they inherit, such as `Sheet.<group>!Width*0.4375` or `Sheet.<group>!DropOnPageScale`. A member whose size is a plain value
  keeps it, and no member holds a factor of its own.
* A master of several top-level shapes drops as a group whose frame is the master's
  times *r*. So is each member that stands for a top-level shape: its pin in the frame, or the ends of a line, its `Width` and
  `Height`, and its own `DropOnPageScale` *r*. The offsets of the members from the group's local pin are the master's times *r*,
  and the arrangement keeps its look on paper.
* A `PageScale` or `DrawingScale` of the master's page sheet or of the page that is absent, 0, negative
  or not a number reads as one inch, each by itself. The cells are kept as they are.
* Paste, duplicate, moves and Change Shape write no scale. Change Shape's trial drop of the master it
  changes to is not scaled, so the size that [Change Shape](shapes.md) gives is not scaled.
* Changing a page's scale rewrites no shape's `DropOnPageScale`.
* A master whose own shape holds a `DropOnPageScale` other than 1 is inherited as it is at its own scale.
  Beyond the range it gets *r*, the factor of this drop, and not *r* times its own.
* A ratio that is not a finite number above 0 makes the drop one within the range. So does a written
  size, end, offset or factor that would not be finite or would pass 1,000,000 drawing units. Nothing is scaled and nothing is
  refused, and `notes` says in words that the master was dropped at its own size, and why.

**The least height of a compartment follows the scale.** A compartment is as tall as its text needs,
and at least a least height. The formula takes the factor a drop writes:
`MAX(0.4*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1),TEXTHEIGHT(TheText,Width))`, inside the member's `GUARD`.

* `Sheet.5` is the group, the master's top-level shape, which holds *r* for a drop beyond the range; no member holds a factor of
  its own. So the least height is *r* times the master's.
* **Seven masters have compartments**: UML Class's `class`, `interface`, `enumeration`, `data-type` and `object`, and Crow's
  Foot's `entity` and `entity-with-keys`. Dropped at 1:1, 1:20 and 1:100, each is as tall on paper as its master, as is each
  compartment.
* On paper a class is 1.2 inches tall, an interface 1.24, an enumeration and a data type 0.96, an object 0.8, an entity 1.2 and
  an entity with keys 1.5.
* A compartment that its text makes taller is as tall on paper at every scale, for a text keeps its size and its margins
  (4 points above and below the block). The least height decides only where the text is shorter.
* **Within the range, and for a shape no drop scaled**, the group holds no factor and reads the root's, 1, so nothing changes.
* **A drawing whose root holds no `DropOnPageScale`** reads a cell found nowhere as 0, and the `IF` takes 1: such a drawing keeps
  the heights it had. A master a file holds is the file's, with its own formulas.
* A shape changed to one of the seven by Change Shape reads the shape's factor, as its text does. A `.vsdx`, `.diacraft` or
  `.odg` save holds the formula, in an `.odg` among DiaCraft's own cells.
* The least thickness of a lane and a phase is worked out in code, on paper, times the page's scale.

**A fixed length of a figure follows the scale.** A built-in shape looks the same on paper as it does at
1:1. Its fixed inner lengths, such as the head of a lifeline, the tag of a fragment, the markers of BPMN, the corner of a
rounded box or the tab of a package, follow the scale. The master writes each as `<length>*IF(DropOnPageScale>0,DropOnPageScale,1)`.

* **Where the factor is read.** A shape of one piece reads its own `DropOnPageScale`; a one-dimensional master holds it beside
  its ends. A member of a group master reads the group's, `Sheet.5!DropOnPageScale`. The top-level shape of a group, which
  holds the group's connection points, reads its own.
* **What is scaled** is a length, in whatever cell it stands. That is a fixed distance in a `Geometry` or `Connection` row, the
  radius of a corner, the height of a tab and the frame of a member. So are the spacing of a row of markers (BPMN's 0.2 and 0.1
  inch) and the margin a container leaves round what it holds.
* A corner or a tab still gives way on a small box: `MIN(0.1*IF(...),MIN(Width,Height)*0.25)`.
* **What is not scaled**: a share of the box, a ratio, an angle, a count, a text block, a text size, a line weight, a line end's
  size and a text margin. These stay on paper at every scale and are never scaled twice. Nor are the figures code makes on
  paper: BPMN's Pool and Lane, and the Cross-Functional Flowchart's Swimlane and Separator. The Pool drops at the master's size
  by the range of eight alone.
* **The masters that change** are 41, besides the seven:
  - UML Class: `package` and `note`. UML Use Case: `subject` and `note`.
  - UML Sequence: `lifeline`, `actor-lifeline`, `fragment`, `interaction-use`, `note` and `self-message`.
  - BPMN: `task`, `sub-process`, `call-activity`, `expanded-sub-process`, `intermediate-event`, `data-object`, `group` and
    `pool`.
  - C4: `person`, `software-system`, `container`, `component`, `boundary`, `deployment-node` and `key`.
  - Network Devices: `wireless-access-point` and `comm-link`.
  - Computers and Devices: `desktop`, `laptop`, `tablet`, `mobile-phone`, `printer`, `database-server`, `web-server`,
    `file-server`, `mail-server`, `application-server` and `print-server`.
  - Crow's Foot: `note`. Chen: `weak-entity` and `multivalued-attribute`.
* **Within the range, and for a shape no drop scaled**, no factor is held, and the root's 1 changes nothing. A drawing whose
  root holds none reads 0, which the `IF` turns into 1, so it keeps the lengths it had.
* **Files.** A `.vsdx` and a `.diacraft` hold the formulas, and a shape read from either is worked out by them. An `.odg` holds
  each master with its formulas in DiaCraft's own data, and a shape of one piece read from it holds its own copy of them.
* **A group read from an `.odg`** is its members at their places, shapes of their own. A formula a copy takes from the master
  names `Sheet.5` for the master's group, and the save writes each `Sheet.<id>` as the `ID` of the shape that stands for it.
  That holds in the `Geometry` rows, the sections' flags, the text block and the rows of the text.
* A member's frame that its master gives it is a value in the file's attributes and the master's formula in DiaCraft's data.
  So a group resized after the reopen keeps its markers, tags and inner rings at their lengths. A formula that names a master
  shape nothing stands for is the constant of its value.
* **What is left of the limit.** A group whose own size is a formula of its master, a group of compartments, is read back as
  the box of its members, so its members' frames stay values. A member's own formula of its frame is a value. A shape dropped
  from the master after the reopen is right.

**Where the box lands.** The drop point is where the middle of the box goes. A master's local pin is its own formula and is never
written, so once the sizes are worked out the pin is put where the box has its middle at the point. That holds for a pin at a
corner, a plain local pin, a turn and a flip.

**What reads the cells.** The cells written are worked out as any write is, through the master's formulas too. A connection
point, a geometry row or a size that names `Width` or `DropOnPageScale` has its result, and a constant in a formula stays what it
is. A page too large to recalculate refuses the drop in words and is left as it was.

**The root style of a drawing DiaCraft makes holds `DropOnPageScale` 1**, as the root style of every corpus file does. So a shape
no drop scaled reads 1, and a master's formula that names the cell gives the master's own size.

* **A root that comes from a file is the file's**, and is never given the cell. A VSDX file whose root has none is saved as it
  is, and as `.diacraft` with none. One that holds 1 keeps it, and one that holds another number keeps that.
* An `.odg` has no root style, so the root a reader makes for one is DiaCraft's, with the cell. No save writes the factor into
  the file.
* A drawing an earlier build saved, a `.diacraft` file included, has no cell in its root. It reads 0 where a formula names the
  cell, until a drop beyond the range writes the cell on the shape.

**The answer** holds `drop_on_page_scale`, the factor, only when one was written, and `notes`. `width` and `height` are the shape's
size on paper, so beyond the range they are the master's.

**Files.** A drop saved and read back as `.diacraft`, VSDX and `.odg` has the same `Width`, `Height` and `DropOnPageScale`, to the
bit, and a second save and read changes nothing. An `.odg` states a size for every shape, so a shape dropped within the range
holds its size as a cell there and reads the same number.

**The window's ghost is the shape the drop makes.** The engine drops the master on a copy of the document, which is not changed,
and reads off the shape what `shape.drop` reads: the box's size on paper and the connection points.

* The window draws the ghost at that size, snaps that box and pulls those places, moved with the pointer.
* A master whose drop is no one shape, as BPMN's Pool, has its size by the range of eight alone. So has a drop that cannot be
  made on a copy, such as a full page or a master with no shape.
* **A title block's page-sized master** fills the page when dropped, and its ghost is a plain square 4 inches on paper.
* The ghost is worked out **once for a drag**, keyed by the master, the page and the drawing's revision, and never for a frame.
  A change of the page's scale during a drag is an edit, and makes it again.
* The ghost is the drop on bare paper. A Lane let go over a Pool, a Swimlane or a Separator over its structure, and an
  organization chart position inside another are put in their structure by the release, which the ghost does not show.
* A master of a stencil file dropped inside a group is dropped on the page that holds the group. No command drops into a
  group.

## The scale of a built-in master

Floor-plan, site and plant masters stand for real objects and are drawn to scale; plan symbols and drawing aids matter by their
size on paper. **One table per stencil** gives the scale its masters are built at, and is the one place to correct a scale. A
family writes a master's size as its source gives it, and never a scale.

The table holds the 46 stencils of Maps and Floor Plans and the five drawing aids those templates open: Annotations,
Dimensioning - Architectural, Dimensioning - Engineering, Drawing Tool Shapes and Title Blocks. It also holds Rack-mounted
Equipment and five sampled assembly stencils. Each row gives:

* **the metric and the US scale**, each with what it rests on, and how a size reads (the basis). The grounds are `measured`,
  drops on template pages that the scale reproduces, and `lists`, the stencil's own size lists. The others are `sample`, a public
  sample's master page sheets; `plausible`; `rule`, a provisional rule such as 1:50 and 1:48 for symbols; and `unknown`;
* **the masters that differ**, by their id within the stencil, compared as a lookup compares: their own scale, and the size the
  sources give them where it is no blank-page size on paper;
* **the sizes measured on pages**, 81 blank-page sizes and 176 drops on the pages of 13 templates, each with its source, and
  those no scale explains marked as such;
* **what is not known**, in words.

* A master whose stencil has a row is built at the row's scale, or at its own where the row gives one. Its
  page sheet's `PageScale` and `DrawingScale` hold it: 1:100 is 10 mm to 1,000 mm, and 1:48 a quarter inch to a foot. Every drop
  follows the range of eight against it. A master's stencil is the first part of its id (`walls-shell-structure.door`), and a
  row can also hold for an older stencil id. Every other built-in master is built at 1:1.
* The row's **basis** says how a size reads. A **size on paper**, the metric rows' blank-page size, is
  multiplied once, as the master is built, by the scale's denominator: the Door's 9 by 1.5 mm at 1:100 is a master of 900 by
  150 mm. A **size in drawing units**, the US rows' and that of a master sized from its data such as the Elevator, is kept.
* The listing (`stencil.list`, `stencil.search`) gives a scaled master's size in drawing units. A drop then follows the range of
  eight, which scales nothing within the range, so no length is scaled twice.
* A master with one identity is one master in a drawing, whichever page it lands on first, so it takes the
  row's **metric** scale on every page. A master with two sizes takes the scale of each size's units. A master of the US file
  only, such as the US Track light, gives both its entries the US scale.
* Where no source gives a stencil's US scale, which is most of them, the US variant is built at the metric
  ratio and the row grades it `unknown`.
* A drawing keeps the masters it holds, and a drop of one it holds reuses it. A corrected table reaches
  later drawings and the masters a drawing does not hold, and never changes a saved drawing, its masters, its shapes or its
  units.
* A scale that is not a finite number above 0 reads as 1:1. A size on paper that would give a size in
  drawing units past 1,000,000, or not finite, keeps the family's size at 1:1, so a master's scale and its size always agree.

**For a family**: give each master its size as its specification gives it, a metric size on paper or a US size in drawing units,
and nothing of its scale. A finisher reads the master's size in drawing units for the page's units. A fixed length of a scaled
master's figure, points or rows is a length in drawing units: write a length on paper through the master's scale, or use shares
of the box. Text sizes and line weights stay lengths on paper. A corrected scale, or a master that differs, is a row of the
table. The table's tests hold every measured size to the scale the table gives, by the range of eight.

**What the table does not know**, each row saying it:

* No master's own `PageScale` and `DrawingScale` was read, so every scale is a reading that reproduces the measured drops.
* The instances' `DropOnPageScale` and size rows after a drop, and most US scales.
* The sizes no scale explains: the US Telephone on the crime-scene page, the Power connection on the control-logic page, and the
  Masonry fence's blank-page height.
* Where several scales reproduce the drops, the table takes the one that holds the measured size in drawing units. A symbol of
  5 mm on paper at 1:1 and one of 250 mm at 1:50 drop alike on a 1:50 page.

## The Shapes window

The pane follows the reference application's as a tester saw it, with two choices of DiaCraft's own: a tile shows only the
shape, and a tile's tip is the shape's name alone, whether the master has a prompt or not. Colours stay DiaCraft's own.

* **Layout.** The pane starts 3 points from the window's left edge and is 258 points wide (3.2 and 262.4 at 125% scaling), less
  only in a window too narrow for a third of it.
* Its right divider makes it 120 to 560 points wide, which gives one to six columns of 72-point tiles; 96, 174, 252 and 330
  points give one to four. In a window narrower than 1,160 points it is no wider than the larger of a third of the window and
  the window less 600 points.
* From the top: the heading **Shapes** with a **<** that minimises, and the search box with an arrow that does nothing and a
  magnifier. The box is 245 by 26 points, 252 by 25.6 at 125%. Then come **More Shapes**, the stencil titles, a divider and the
  masters of the stencil on view.
* **Titles.** Quick Shapes comes first, then a row for each open stencil, 24 points apart. The list starts 120 points tall (96 at
  125%, about 120 pixels at both) and scrolls, and dragging the divider makes it taller. While a search is on, its results take
  the place of the whole list, and Stop search brings it back as it was.
* The stencil on view is bold in a rounded border. A title cut for room ends in an ellipsis, with the whole title in a tooltip.
  A click shows a stencil, and a click on the one on view changes nothing. A stencil file's title is the one its core properties
  state, else its file's name.
* A row dragged up or down takes the place it is let go at, and `shapes.moveStencil {id, to? | by?}` does the same. The order is the
  window's, and the Quick Shapes stencil and the AutoConnect flyout follow it.
* **Selecting.** A click selects a master and places nothing. Ctrl+click adds or takes out, and Shift+click adds the clicked
  master only.
* A drag shows the shape's outline, dashed, at the size the drop makes it, and a drop places one shape. **A primary drag makes
  its master the only one selected** as it starts, and the keyboard ring moves to it, whether the drag ends in a drop, over the
  pane or with Escape. Ctrl and Shift change nothing there.
* **Ctrl+Enter** (`shapes.insertSelected`) puts the selected masters in the middle of the view, a grid step apart, in one undo
  step. It is one `command.batch`, so more than 256 selected masters are refused. Enter and a double click add nothing.
* A tile's tooltip is the master's name, shown by Options, Advanced, **Show Shapes window ScreenTips** (`window.shapesTips
  {shown?}`). A master's prompt is its accessible description.
* **Keyboard.** F6 goes into the pane and out of it. Tab and Shift+Tab go through the minimise arrow, the search box, More
  Shapes, the title list and the gallery. Alt+Space opens the pane's menu, Float Window.
* In the titles, Up and Down move, Enter or Space shows a stencil, and Shift+F10 opens its menu.
* In the gallery the arrows, Home, End, Page Up and Page Down move, and the master moved to is the only one selected. Shift+Enter
  selects or deselects, Ctrl+A selects all, Esc cancels, and no key reaches the page's shapes.
* **A master dropped on the drawing, or a primary drag that started on it, gives the keyboard back to the drawing**, from the
  search box, a tile or another part of the pane. The search box keeps its words and results, and Ctrl+Z, Delete and the
  drawing's other keys act on the drawing with no click.
* A drag that is cancelled, or one that stays over the pane, leaves the keyboard where it was. The search box keeps its words
  and its focus, and a text editor that has the focus keeps it.
* **A title's menu**: Edit Stencil, Save, Save As, Properties, Order (Move Up, Move Down), Reset Stencil, Float Window and Close.
  What DiaCraft lacks is drawn disabled.
* **A master's menu**: Cut, Copy, Paste, Paste Shortcut, Add to My Shapes, Add to or Remove from Quick Shapes, the item that
  makes a master, Delete Master, Rename Master, Edit Master and Help. Copy, the Quick Shapes item and Help (`window.masterHelp`) work, and the rest are
  drawn disabled.
* **More Shapes**: My Shapes (disabled), then the categories of the built-in stencils in alphabetical order, the drawing aids'
  category last. Each category is a submenu of its folders in alphabetical order, then its stencils, the open ones first with a
  check mark. A folder opens a submenu of its own.
* Below the categories come Open Stencil, the two items that make a stencil (Metric and US Units) and Show Document Stencil;
  the last three are disabled.
* **A stencil's row opens the stencil and shows it, or closes it when it is checked, and the menu and its open submenus stay
  open.** While they stay open the rows keep their places, the check marks change at once, and the open stencils come first the
  next time it opens.
* A click outside the menu or Escape closes it. So do Open Stencil and a title row of the minimised strip's menu.
* **A category's row, and a folder's at every depth, carries a dot while any stencil under it is open**, where the reference
  marks only the stencils. A stencil in two folders marks both paths.
* With the keys: Enter on More Shapes opens the menu, Up and Down move between its rows, Right opens a category or folder and
  goes into it, and Left goes back. Enter or Space on a stencil's row opens or closes it and leaves the keyboard on the row, and
  Escape closes. The row with the keyboard has a ring.
* **Close** on a title's menu (`shapes.closeStencil {id}`, `stencil.close`) takes a stencil file or a built-in stencil out of the
  list, and More Shapes opens a built-in one again. A saved drawing records the built-in stencils open at the time.
* **Minimise.** The **<** leaves a strip 55 points wide (53.6 at 125%) with the arrow that expands, the More Shapes icon and one
  column of the masters of the stencil on view. Behind the icon are the open stencils and More Shapes, folders and all. The
  strip's masters select, drag and have their menus as in the gallery, and expanding gives the pane back its width.
* **Float.** The heading dragged out over the drawing, **Float Window** or `window.paneFloat {pane: "shapes", floating?}` floats
  the pane at its docked size. Its heading moves it, its edges size it, and a double click on the heading docks it again. Every
  window that floats follows [the window page](window.md).
* **Window state.** `window_state` has `shapesFloating`, `shapesSelection` (master ids in the order chosen), `shapesFocus`,
  `stencilOrder` (the stencil ids as listed) and `shapesTips`. `shapesFocus` is `collapse`, `expand`, `search`, `more`,
  `title:<id>`, `tile:<id>` or null.
* **Not built**: the five master views, the search arrow's list, Cut and Paste of masters in a stencil, and the window's side of
  My Shapes, of editing, saving and making stencils, of Edit Master and of the Document Stencil.

### Copy of a master

A master menu's **Copy** and **Ctrl+C** in the gallery run `shapes.copy`, which runs `stencil.copy {masters: [{master, stencil?}],
page?}`.

The session's clipboard takes **what a drop of each master would make**, so `edit.paste` places it.

* The drops are made aside, on an empty copy of the page's cells with the drawing's masters, styles, themes, colours and faces.
  The first lands at the middle of the page, and each later one a paste's step right and down.
* The copy counts as one from another drawing, so a paste brings the master and what it uses,
  and the first paste lands where the drops were.
* The drawing, its history and its revision are not changed. No picture of the shapes goes to the system clipboard.
* It is refused, with the clipboard as it was, for no master or more than 256, an unknown one, and a drop the engine refuses. So
  are a master that places no shape on an empty page, such as a report master that matches nothing, and shapes the shapes
  format cannot hold.

The menu's Copy takes every selected master when the tile right-clicked is one of them, else that master
alone, and the selection stays. Ctrl+C takes the selected masters.

## Search for shapes

`stencil.search` finds masters in every stencil by the whole words of their names and search words.

**What matches.** A *word* is a run of letters and digits, and everything else parts words, so `Pump-House` is two.

* A master matches a query word when the word is **a whole word, in any case,** of the master's name or of its search words.
  `Air Cond` finds no `Air Conditioner`, and `air` does. The same word twice is one word.
* With **AND** (`mode: "all"`, the default) a master needs every word of the query, and with **OR** (`"any"`) one of them. The
  window command `shapes.search {mode}` chooses, and the choice is not saved.
* **A stencil's name is not searched.** A shape is found only by its own name and search words. A built-in shape's search words
  include its stencil's subject words.

**Search words.** A stencil file's master has its name (`Name`, else `NameU`) and the text of its
`ShapeKeywords` cell. The cell is read on the master's page sheet and on the sheets of its first eight shapes, as a `V` or as the
element's text.

* A built-in master's words are a table by id: plain English words for what the figure is called elsewhere or used for. A
  diamond is also a rhombus, and a decision a branch. They are written from the figures and general knowledge, copied from no
  stencil, and not written into a drawing.
* A hidden master is not found.

**A stencil's subject words.** Every stencil DiaCraft ships has a few **subject words**: the words a person
types for the kind of shape it holds. Examples are `plumbing`; `breaker`, `box` and `panel` for Residential Equipment; and
`valve` for each stencil of valves.

* A search reads them as search words of each of the stencil's shapes. So `plumbing` lists the 22 shapes of Plumbing, though
  none has the word in its name, and `plumbing boiler` lists its Boiler.
* One table holds them, a line for each of the 276 stencils: the 270 made in code and the six bundled files, which have their
  words whether open or closed.
* A shape that two stencils list has under each that stencil's words. **A stencil file a person opens has none**, whatever it is
  named.
* Only the search reads them: no drawing and no stencil file is written with them. They count toward the bytes with
  the shape's other words, at most 100 a shape.

**Which stencils.** Every **built-in stencil, open or not**, every **bundled stencil, open or not**, and every
**open stencil file**. A template that left the flowchart closed does not hide it, and the answer says `open`.

* They are read in this order, which decides what is read when the budget runs out: the open built-in stencils in the
  window's order, then the others in the catalogue's, then the closed bundled stencils, then the open files.
* A built-in master's name and search words are in the stencil index. So a shape of a closed stencil is found without reading a
  file; in the browser, also before its file is fetched.
* In the window its tile shows at once as a plain box, the shape's name in its tooltip, and the file is fetched as the tile
  comes into view.
* The Online group and Download are not built.

**Closed bundled stencils.** The six bundled files are searched while closed too, so `flower` lists the Flowers
shapes before the stencil is opened.

* The stencil index holds a row for each of their 261 masters: the master's `ID`, name, size, connection points, tile picture
  and `ShapeKeywords` words, which is what opening the file lists. So the search reads and fetches no file.
* A closed one's group is a stencil file's, `builtin: false` with `open: false`, and its masters are named by `stencil` and `id`
  as an open file's are.
* **A command that takes such a master reads the file and does not open the stencil.** That holds for `shape.drop`,
  `shape.change`, `connector.autoconnect`, `stencil.copy`, `stencil.icon`, `stencil.add_quick`, `stencil.remove_quick` and the
  window's `window.masterHelp`.
* The session keeps the read beside the open stencils, in no list and no drawing's list, so the file is read once.
  `stencil.open` takes that read, and starting another drawing lets it go.
* In the browser the file is fetched first. The command answers `not_loaded` and runs again when the file has come, and a
  search result's tile is a box with the name until then.

**The order of the answer.** **One group for each stencil** that holds a match, whatever found its shapes.

* **The groups of the open stencils come first, then those of the closed ones, each run in the order of the stencils' names.
  The masters of a group go in the order of theirs.**
* Names are compared in lower case, character by character, by Unicode code point. A space and punctuation come before digits,
  digits before letters, and a name that begins another before it: `Bath` before `Bath(side)`, `Gadget 10` before `Gadget 2`.
* Of two open stencils of one name, a stencil DiaCraft ships comes first, then the stencil files in the order they were opened.
  Two masters of one name keep the stencil's order. A stencil's place in the title list changes nothing.

**The budget.** A query is refused in words past 256 characters, 16 different words or a word of 64 characters.
Dropping a word from an AND would find more, not fewer.

* The search looks at **at most 100,000 masters and reads at most 16 MiB of names and search words**. Each master is charged for
  its text before it is read, a search word text is read to 4,096 bytes and no further, and a master stops being read once it is
  decided.
* **A search that meets either limit stops and says so**: `complete` is false, `searched` and `total` say how far it got, and a
  note in words names the limit. A limit reached never lets more through.
* At most **500** masters are listed (`listed`, `truncated`). **First come those that matched by their own name and search
  words**, the names an alias keeps among them. **Then, as far as places are left, come those that needed their stencil's subject
  words.**
* Each kind is taken in the order, and the list stands in that order. `matches` counts them all.

### The search box

The box at the top has the prompt **Search shapes** and a magnifier at its right.

* **Typing narrows the masters of the stencil on view by name.** **Enter or the magnifier searches every stencil**, through the
  window command `shapes.search {text, mode?}`. No `text` searches the words of the last search again, and blank text clears
  the search.
* **While a search is on, the results are the view**, the stencil `search`, with no title row and no Close. They take the place
  of the title list, its divider and the open stencil's tiles; the box and More Shapes stay.
* Each stencil's matches stand under its name, the open stencils first and each run in the order of the names,
  whatever order the titles are in.
* **A heading shows its first four masters.** One that holds more has **More results...** under them, which shows all of them:
  the window command `shapes.moreResults {stencil}`, element `shapes.moreResults.<stencil id>`. It takes the keyboard in the Tab
  order after the tiles, and Enter or Space presses it. A search, or a change of mode, starts every heading at four again.
* The minimised strip shows every result. When nothing is found the results say **No matches**.
* **While a search is on, the magnifier is Stop search**, a cross; the element keeps the name `shapes.search.button`. It takes
  the results away, empties the box, brings the title list back as it was and shows the stencil shown before. The box has no
  clear cross of its own.
* The box keeps the words. Taking them out resets the search and shows the stencil shown before it.
* Putting another stencil on view, by `window.stencil` or by More Shapes opening one, ends the search and shows it. A refused
  query is told in the status bar, and the results stay as they were.
* `window_state` has `shapeSearch` (`text`, `mode`, `matches`, `listed`, `complete`).
* The search writes nothing.
* **Not built**: the Online group and Download, the Options page for the AND or OR choice and the option that hides the box, and
  what the box's drop-down arrow opens.

## Quick Shapes

`stencil.quick`, `stencil.add_quick`, `stencil.remove_quick` and `stencil.reset` read and change the Quick Shapes of each stencil:
the masters above its divider, which feed the AutoConnect flyout.

Quick Shapes are the masters above the thin divider in a stencil, typically two to six. A master is added by dragging
it across the divider or with Add to Quick Shapes, and taken away the same way.

* A stencil called Quick Shapes gathers those of every open stencil, each stencil's group under its name when there are several.
* **The AutoConnect strip shows at most four**, the first four of the stencil that is selected.
* Reset Stencil gives the stencil its own back.

**The group of a stencil.** **A built-in stencil with nothing set has its first four masters that are neither connectors
nor hidden**, unless its family names its own default. That is the masters the family names, in its order, connectors
among them, or an empty list for none. **A stencil file with nothing set has none**, and shows an empty group with its hint.

* **The group is the drawing's**, as the AutoConnect box is. It is kept in DiaCraft's own extension data, so **every format
  carries it**: `.diacraft`, VSDX and `.odg`. A VSDX stencil file does not, and no stencil file is written to by a choice.
* The data is a child `quick_shapes` whose attribute `v` is JSON: `[["b", "basic", ["rectangle", ...]], ["f",
  "Mine/0c1d2e3f4a5b6c7d", ["5", ...]]]`. A built-in stencil goes by its id, a stencil file by the file's name and a hash of its
  path, and a master by its id.
* A drawing whose groups are all the stencils' own holds none of it.
* **A change is no undo step and makes the drawing unsaved**, as a setting does. Undo and redo carry it across.
* The group keeps the order the masters were added in. A master added again moves to the place asked, `at`, from 0.
* The masters below the divider keep the stencil's own order.
* A group may be **empty** when the drawing set it so; the strip then offers the stencil's first four masters, so no stencil is
  one the arrows cannot use.
* **The strip offers the first four masters of the group that it may offer**, fewer when there are fewer.
  It is not filled from the rest.
* **Caps.** A group names at most **24** masters, a drawing holds the groups of at most **32** stencils, a key is at most 128
  bytes and the data at most 64 KiB.
* Data past the caps, or that is not what this build writes, is **unreadable**. The stencils' own groups are shown, `readable` is
  false, the data is **kept as it is**, and a change is refused in words.
* An entry for a stencil that is not open stays in the data. One for a master that is gone is passed over when the group is
  read.
* Two stencil files of one name in two folders, or a renamed copy, have groups of their own. The drawing holds a hash of the
  path and no text of it.
* The browser's files in memory have no lasting path, and are kept by name. A group the drawing holds by a file's name alone,
  as the browser writes it, is read for a file of that name that has none of its own. So a group set in the browser shows on the
  desktop for the same stencil file.
* Reset Stencil on such a file gives it an empty group and leaves the others theirs.
* **What is written always reads back the same.** A file's name with a control character, or past 128 bytes, is kept with each
  control character as U+FFFD and cut at a character boundary at 128 bytes. So two names that differ only past the cut, or only
  in their control characters, share a group.
* A key the data cannot hold at all, a file with no name, is refused in words. So is a change whose data would not read back as
  it is held, past 64 KiB: the text is read back before it is written, and nothing is written.
* A stencil file that is not open when the drawing is reopened keeps its entry.

**What feeds the strip.** **A master feeds the strip** when it is no connector and **no part of a
structure**, and its stencil feeds the strip. **Every built-in stencil but Arrow Shapes, and every stencil file**, feed it.

* A part of a structure is a Swimlane or a Separator, whose drop goes in a list of lanes or phases. So is a stencil file's master
  whose shape is typed `Container` or `List`, and a built-in master of the container role, a package or a subject.
* **A built-in master that no connector joins feeds nothing either**, as the C4 Model's title and key, which have no connection
  point. The strip adds a shape and joins it to the one it came from.
* Such masters stay Quick Shapes where they are, for the group is the person's choice and the Quick Shapes stencil gathers them.
  The strip passes over them.
* **A stencil that feeds the strip nothing**, such as Arrow Shapes, the Cross-Functional Flowchart Shapes or a file of parts,
  gives it what the first open stencil that feeds it offers, in the window's order. `stencil.quick`'s `offer.stencil` says which.
* With no open stencil that feeds it, the arrows still show and a click on one still joins or copies, and no flyout opens.
* `stencil.list` marks a part `part: true` and `autoconnect: false`, and a master of Arrow Shapes `autoconnect: false`. A built-in
  container master has `autoconnect: false` and no `part`, for its drop is a shape of its outline.
* **A part that reaches the strip from a file**, a stencil file's container or list master or a group that names one, is passed
  over by the flyout and by the Quick Shapes stencil's strip.
* **Let go on an AutoConnect arrow, such a part is dropped as a drop of it is**, and joined to nothing. A Swimlane on a page with
  lanes is inserted in the list, and on a page with none it is the shape it is drawn as.
* **`connector.autoconnect` naming one is refused in words**, with nothing changed: "a part of a structure ... drop it with
  shape.drop".

**`stencil.quick`** needs no drawing. Without `stencil`, or as `quick`, it is **the Quick Shapes stencil**: the group of every
open stencil in the window's order, and `offer` the first four among them the strip may offer. With a stencil's id it is that
stencil's group and the strip it offers. A master of a stencil file carries `stencil`, the id a drop takes.

**`stencil.add_quick`, `stencil.remove_quick` and `stencil.reset`** answer the group and `changed`. A call that changes nothing is
no edit. The first change of a stencil that had nothing set copies its default group in, so a change is a change of what is
shown. A stencil that is not there, a master not in it and an `at` that is not a whole number are refused in words.

**In the window**, a stencil's gallery is its Quick Shapes above a thin divider and the rest below it. A group the drawing emptied
shows the hint **Drop Quick Shapes here**.

* **The Quick Shapes stencil** (`window.stencil quick`) has the groups of the open stencils under their names, in the order of
  the title list.
* **Right-click on a tile** offers **Add to Quick Shapes** or **Remove from Quick Shapes**. **Reset Stencil** is on the stencil
  title's menu.
* **A tile dragged and let go inside the window** changes its group, and is not dropped on the page. Above the divider it becomes
  a Quick Shape at the tile it was let go on; below it, it is one no more.
* The flyout of the AutoConnect arrows offers the strip of the stencil on view, the same as `stencil.quick`'s `offer`. A
  gathering shows the first four it may offer. Where the stencil on view feeds the strip nothing, the flyout offers that of the
  first stencil of the window's list that feeds it.

## The catalogue at thousands of masters

The built-in catalogue grows to thousands of masters. What a listing, a search, a lookup and the Shapes window cost is held by
counts on a synthetic catalogue of 6,072 masters, built only for tests.

* A master's description is static data. `stencil.list`, `stencil.search` and `stencil.quick` read
  descriptions and **make no master and no geometry**. A master is made when it is dropped, or drawn as a tile or a ghost on a
  scratch drawing or a copy.
* A listing or a search reads each listed description once. A master that two stencils list is listed, searched and
  counted under each, and is one master.
* **No listing or search looks a master up by its id.** The listings of the stencils that name their members are resolved once
  for the catalogue, by one walk in its order that stops at the last master they name. A master with a US and a metric size
  gives both (`variants`) and is sized from them.
* A lookup of a master by id or name reads one description from an index made once, by the first lookup.
  That serves `shape.drop`, `shape.change`, `connector.autoconnect` and the window. The index takes about 134 bytes a master.
* It holds at most 65,536 masters; a larger catalogue is walked, with the same answer. A name two masters share is the first
  one's in the catalogue's order. A lookup within one named stencil walks that stencil.
* The index holds nothing of a stencil file: an opened file keeps its own, which goes when the file is closed.
* The Shapes window keeps at most **1,024 figures**, masters' outlines read for tiles, in **128 MiB** of
  points and triangles. It keeps at most **512 icon textures** in **64 MiB** of pixels, giving up those looked at longest ago.
* The caps hold a view of the largest figures and icons, a figure being at most 20,000 points and an icon 256 pixels a side, so
  what is on view is not read again for each frame.
* A figure is read when its tile first comes into view. A stencil file that is closed gives up its figures and icons.
* **Unchanged by the size**: the search's rules and budgets, the order and fields of every answer, the window's 2,048 masters of
  a stencil and the 500 listed matches of a search. The window holds up to 1,024 stencils, and a built-in stencil's entry gives
  `category_path`.
* **Opening More Shapes** builds the menu, its categories and its folders from the stencils the window holds. It reads no
  description, makes no entry, looks no master up and makes no master. Choosing a closed family lists the open stencils again.

## Control handles

A shape's **control handles** are the rows of its `Control` section; a formula spells the section `Controls`. Each is a point a
person drags to reshape the shape, whose `X` and `Y` other formulas read. A yellow handle runs a shape's own change, and hovering
it shows what it does. `shape.controls` lists them and `shape.move_control` drags one ([the draw page](draw.md) gives their
answers). **Every shape is dragged by the one path**: the window's gesture sends `shape.move_control`, and a stencil family that
wants more from a handle gives its master a construction the same command calls.

* `shape.controls` lists the shape's own `Control` rows in the section's order, `index` from 0. Its `row` is the name a formula
  spells (`Length`, `Row_1`); `x` and `y` are the place on the page in inches, and `local_x` and `local_y` in the shape's frame.
* It gives the two behaviours as the cells hold them, null for a value that is no whole number. It also gives `visible`, the
  axes the handle moves on, `CanGlue` and the tip (`Prompt`).
* `shown` is false when `NoCtlHandles` is 1. A member's rows are its own, and a group's listing has none of its members'. At most
  1,024 rows are read, and a shape with more is refused in words.
* `shape.move_control` takes `row` as a name in any letter case or a place from 0, and the place to go to as `x` and `y` or as
  `dx` and `dy`. It is one undo step, none when nothing moved.
* Its answer's `guarded` lists the cells a `GUARD` kept (`X`, `Y`), and `law` names the master whose own construction answered
  the drag, else null.
* It refuses in words, changing nothing: a hidden handle, a shape whose `NoCtlHandles` is 1, a row the shape lacks, a place past
  1,000,000 inches, and a shape on a locked layer.
* Both are **enabled** with a document open, as every editing command is. The window never asks a question: a refusal is a line
  in the status bar.

**The handles.** The rows are read after inheritance, once for each revision. `X` and `Y` are carried to the page
through the shape's pose and the poses of the groups it is in, turns and flips included. They are divided by the page's drawing
units to a paper inch, so a page drawn at 1:2 has the handle at half the drawing's place.

`X Behavior` and `Y Behavior` (`XCon`, `YCon`) read:

* 0 proportional, and 1 proportional and held, where the handle does not move on that axis;
* 2 a distance from the left or bottom edge, 3 from the middle, and 4 from the right or top edge;
* 5 to 9 the same with the handle hidden, which either cell can hide.

Any other value, such as the 11 some files hold, is kept and read as 0.

No handle is offered for a hidden row, for a shape whose `NoCtlHandles` is 1, or for a row whose place is not
a number within 1,000,000 inches; a file may hold `1E295`. `CanGlue` and `Prompt` are read and told, and the window shows the tip
on hover.

The handle goes to the place asked, carried into the shape's frame and **held on each axis its behaviour holds**.

* An axis that moves is written so that its behaviour holds through a resize. That is a share of `Width` or `Height` for 0
  (`Width*0.25`), and `Width*0.5` plus the distance from the middle for 3 (`Width*0.5+0.5 in`).
* For 4 it is `Width` less the distance from the edge (`Width-0.5 in`). For 2, and for a share of a size of 0 such as a line's
  height, it is a length. Numbers keep every digit.
* A `BOUND` or `SETATREF` formula is kept and takes the number.
* **A cell `GUARD` protects stays where it is**, for a drag is a drawing write. The other axis still moves, and the answer names
  the cell kept.
* The drag is not snapped. What the shape's other formulas then do is the shape's own: the page is worked out again, as after
  any cell write.

**A master's own construction.** A stencil family gives a built-in master a drag of its own in one place.

* Given the page, the shape, the row's name and the distance asked in the shape's frame, not held to the row's axes, it answers
  one `sheet.set_cells` request. The drag makes it in its place, by the ShapeSheet's write rules, in the same undo step.
* With no such answer, the row is left. A member of a group, a master that is not built in and a row the
  construction does not name go the generic way.
* **Silt Chain's Length** is one. It adds the local x to `X` and changes the guarded `Height` by the signed length of the drag,
  which raises the outer height that an ordinary resize keeps.

A shape on a locked layer is refused. No `Protection` lock names a control
handle, and the ordinary resize locks do not stop one.

**In the window**, the one shape selected with the Pointer Tool shows a yellow diamond at each handle it offers, at most 256. It
may be a top-level shape, a group, or a member chosen by a second click. The theme token is `control_handle`, and each handle is
the element `shape.control.<n>`, `n` the row's place from 0.

* The pointer over a handle shows the crosshair and the row's tip.
* A press within reach takes the nearest handle when it is as near as the shape's nearest sizing handle or nearer, for it is
  drawn over them.
* The callout's yellow handle and the rotation handle keep their presses. A connector's leg handle keeps its press from a
  control handle on it, and over a connector's end the control handle is taken before the end.
* A locked shape has no rotation handle, so a control handle at its place is offered.
* The drag draws the handle where it would go, held to its axes, with a dashed line from where it was. **The release sends one
  `shape.move_control` with the pointer's travel** (`dx`, `dy`).
* A press with no drag, and a drag back to where it began, send nothing, and Escape drops it. The window state's `controls`
  gives the handles and the drag ([the control protocol](../control-protocol.md)).

**For a stencil family**: give the master's `Control` rows their behaviours and tips, and the window offers them with no code of
the family's. Where the handle must do more than move its row, give the master a construction and test it through
`shape.move_control`. Apply only measured effects: an unchanged sample, a whole-shape motion and a row with no distinct marker
establish none.

**Measured and designed.** The commands are tested against measured effects: Silt Chain's height, its first handle's x and its
first member's width, and Pebble Sill's positive first handle x from 1.0 mm. Everything else here is DiaCraft's design: the
axes held, the formulas written, a guard kept, a hidden handle refused and the four frames' thickness handles.

**Not built.**

* A dragged handle is not glued to another shape: `CanGlue` is read and kept. `CtrlAsInput` is not read.
* A row whose place a file holds as a value, and that was never dragged, is not moved by a resize of its shape.
* The drag previews the handle and not the reshaped outline: no preview reads `UpdateAlignBox`, `XDyn` or `YDyn`.
* A hidden handle is offered for a drag by no other way.

## Custom fill and line patterns

A `FillPattern` or a `LinePattern` of 254 whose formula is `USE("<name>")` paints a **pattern master**. That is a master of the
drawing found by its `NameU` or `UniqueID`, as a custom line end's is. The stencils of patterns, such as the Extras' Custom
Patterns and Custom Line Patterns and the garden tiles, declare their masters.

`shape.format` takes `fill_pattern_master`, the id or name of a built-in fill pattern master, and `line_pattern_master`, a line
pattern master. The master is copied into the drawing once, and `FillPattern` or `LinePattern` becomes `USE("<NameU>")` with the
value 254, in the same undo step as the rest.

* A family declares a pattern master as a fill (a tiling and whether it scales) or a line (a mode and
  whether it scales). The build writes the master's `PatternFlags` by the bits.
* A fill is 4, with `&H1000` for one centred copy, `&H2000` for one stretched copy, and `&H4000` to scale with the page.
* A line is 1, with 16 tiled, 32 stretched, 48 annotated and 64 scaled. No bit is `Repeat` or `Deformed`.
* Every other master keeps its flags: 2 for a hidden line end, else 0.
* `stencil.list` and `stencil.search` give `pattern: "fill"` or `"line"` for such a master, so the window lists it without
  building it. A tile is the master's page: give the master the tile's size, and draw what repeats on it.
* The renderer reads every value by its bits. 4 is a fill pattern repeated, 4100 one copy centred, 16388
  repeated and scaled, 20484 centred and scaled, and 8196 stretched. Both `&H1000` and `&H2000` is centred.
* 1 and 17 are a tiled line, 33 stretched and 49 annotated, and 65, 81 and 113 the same scaled. A master whose flags lack the bit
  is no pattern of that kind.
* The tile is the master's page, `PageWidth` by `PageHeight` of its own drawing units, or the box of its
  drawing when the page has no size. Every shape of the master is on it as the master places them.
* A tile is as big on paper as the master's page is under its own `PageScale` over `DrawingScale`. One that **scales with the
  page** (`&H4000`, 64) takes a unit of the master as a unit of the drawing, which the page's scale sizes.
* The tile's shapes are drawn **with their own formats**. A section that fills paints its shape's foreground,
  a gradient its first stop and a hatch its marks, and an outline is stroked solid in its line colour at its weight.
* Nothing is painted between them: the shape's own foreground and ground are not. The copies are **clipped to the fill path**,
  and the shape's `FillForegndTrans` is laid over each colour of the tile.
* A repeated tile begins at **the shape's own origin**, the lower-left corner of its box in its own frame.
  Its grid turns and flips with the shape, so the tiles move with the shape and line up between shapes of the same frame.
* One centred copy sits on the middle of the fill's box, and a stretched one fills that box.
* Copies of the tile are laid along the line from its start: the shaft, after any line end has trimmed it.
  Each is the master's length along the line, with the page's middle on the line.
* **Each copy is turned to the direction of its own stretch of the line**, the chord, and stretched to meet the next, so copies
  follow curves and corners.
* A copy that covers the whole of a closed outline (a tile longer than the outline, or stretched to one copy) has no chord.
  The outline is cut at its corners and each piece of the copy is laid along its own edge. A curve's edges are the straight
  stretches it is drawn as.
* Mode 16 (tiled) and mode 0 (tiled and deformed) are drawn so, the last copy cut where the subpath ends. Mode 32 (stretched)
  lays the master's length into the line a whole number of times, rounded and at least once, each copy stretched to the same
  share.
* **Mode 48 (annotated) is a solid line with the note.**
* The tile's shapes take **the line's colour, transparency and weight**, as a custom line end's do; a sample stroke's own weight
  is 0. Each subpath begins its copies again, and a compound line draws a line pattern once.
* A pattern master is counted before it is built: at most 64 sections, 1,024 rows, 64 shapes and 4 levels of
  groups.
* One shape draws at most **10,000 copies** and 250,000 rows of tiles, and a frame at most 1,000,000 rows of tiles. The copies
  counted are those that reach the part of the fill the target shows, so a window zoomed in on a large fill draws tiles the whole
  page draws plain.
* The copies of a custom line end are counted the same way and in the same counts. A line of several pieces has
  one at the end of each piece. A line with more pieces than the copies allow has line end number 4 at each, with the note.
* A row counts for the path it makes: one row for every 8 pieces of path, and at least one. A line or an arc is
  one row, and a circle two or three. A `PolylineTo` or a `NURBSTo` of thousands of points counts for hundreds, here and in the
  4,000,000 rows of a frame.
* Each build and each copy is charged as work before it is done.
* **The fill paints its foreground and the line is solid** for a `USE` that finds no master, or a master that
  is not that kind of pattern. So it is for one past the caps or with nothing to draw, a tile with no size, a fill or line past the
  copies, and an annotated line.
* The frame says why, in a picture's and an export's `skipped`. The cell keeps 254 and its formula on every save. **A `USE`
  inside a pattern master is not followed**: that shape paints its own foreground.
* The window, the PNG and printing are one walk, and give the same pixels. SVG and PDF draw the tiles **as
  vector paths through the same walk**, clipped to the fill with a clip path and never as a raster tile. Past a cap the fill is
  solid there too, and the skip is in `skipped`.
* In an `.odg` file a fill pattern is a `draw:fill="bitmap"` fill: the tile drawn once to a PNG in the
  package's `Pictures/`, named by a `draw:fill-image` of DiaCraft's own.
* Its `style:repeat` is `repeat` (repeated), `no-repeat` (centred) or `stretch` (stretched). The `USE` formula and the master
  travel in DiaCraft's own data, so DiaCraft reads its pattern back and another program shows the tile.
* A line pattern is written as a solid stroke in the line's colour, the pattern kept in DiaCraft's data, and the save says so in
  words. A bitmap fill another program wrote is read and kept.
* A master whose name is longer than 1,024 bytes has no tile, so its fill is written as any fill with none: its cells in
  DiaCraft's data alone.
* `shape.format` with a pattern master is one undo step with everything else it sets. A master the drawing
  holds already, the same identity, is used again and never copied twice.
* A pattern master that is not a built-in master of that kind is refused. So are one given with `fill_pattern`, or with `pattern`
  or `dash_style` for a line, and anything else the command refuses; nothing changes.
* A fill pattern master turns a gradient off. A colour picked after it leaves the master in place:
  the colour is the shape's foreground, and the tile keeps its own colours.
* A numbered pattern picked after a pattern master ends it, on a fill and on a line. So does a dash style on a line.
* Copy and paste carries the pattern masters a shape's formulas name.
* **The window.** While a stencil of DiaCraft's own that holds pattern masters is open, its fill patterns are
  tiles at the end of the Format Shape pane's **Pattern fill** grid. Its line patterns are rows at the end of the pane's **Dash
  type** list. Each is drawn from the master, and they leave the lists when the stencil is closed.
* The tile of the pattern every selected shape has is marked (`shape.formatting`'s `fill_pattern_master` and
  `line_pattern_master`).
* **Not built**: the annotate mode (48). The masters of a stencil opened from a file are not offered, for the command names a
  built-in master. The ribbon's Home > Line dash menu does not list line patterns, as the pane does. An `.odg` line pattern is
  solid in other programs.
