---
id: save-a-drawing
title: Save a drawing
summary: Save a drawing to its file or under a new name and type, and answer the questions DiaCraft asks before it replaces a file or throws changes away.
keywords: save, save as, file, type, format, name, keep, store, write, unsaved, changes, replace, overwrite, changed on the disk, macros, ctrl+s, ctrl+shift+s
description: Save a drawing in DiaCraft with Save or Save As, choose its file type, and answer the questions about unsaved changes, replaced files and macros.
---
DiaCraft does not save on its own. A star in front of the drawing's name in the title bar means it has changes that are not saved yet. Save often.

## Save {#save}

[Save](cmd:file.save) writes the drawing to its own file, in the type the file already has. It is the first button of the Quick Access Toolbar, and **Save** in the File view runs it too. When the save is done, the star goes and the status bar says *Saved* and the file's name.

A drawing that has no file yet asks for a name and a type first, as Save As does. That is a new drawing, a drawing made from a template, a diagram or an SVG drawing you opened, and a copy opened from the list of recent drawings.

## Save As {#save-as}

[Save As](cmd:file.save_as) always asks for a name and a type, also for a drawing that has a file. It is in the File view too.

1. Choose Save As.
2. Choose the folder and type a name.
3. Choose the type in the list of types. The name's ending follows the type you choose.
4. Choose **Save**.

The list starts with the drawing's own type, the one it was opened as or last saved as. A new drawing's own type is `.diacraft`. Then come the other types DiaCraft can write for this drawing: DiaCraft's own, the OpenDocument types, the `.drawio` types and the VSDX types. A stencil is offered only the stencil types.

After Save As, the new file is the drawing's own file: Save writes to it from then on, and the file you had stays as it was.

A name typed with no ending gets the drawing's own type. If DiaCraft adds the ending and a file of that name is already there, it asks before it replaces it: **Replace** or **Cancel**.

Which type to choose:

| Type | Use it to |
|---|---|
| `.diacraft` | Keep working in DiaCraft. It keeps everything. See [DiaCraft's own files](topic:diacraft-files). |
| `.vsdx` and the other VSDX types | Share with programs that read VSDX files. See [VSDX drawings, stencils and templates](topic:vsdx-files). |
| `.odg` or `.otg` | Share as an OpenDocument drawing or template. See [OpenDocument drawings](topic:opendocument-drawings). |
| `.drawio`, `.drawio.svg` or `.drawio.png` | Share as a diagram. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams). |
| `.excalidraw` | Share one page as an Excalidraw scene. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes). |
| `.diacraft-template`, `.vstx`, `.vstm` or `.otg` | Make a template. See [Make and change a template](topic:make-a-template). |

A picture or a PDF is not a Save As type: use [Export a drawing](topic:export-a-drawing). [Save in another format](topic:save-across-formats) says what a type keeps of a drawing that came from another one.

## Unsaved changes {#unsaved}

Before [New](cmd:file.new), Open or closing the window would throw changes away, DiaCraft asks *Do you want to save changes to* and the name:

- **Save** saves first, and then goes on. If the save does not happen, for example when you cancel the Save dialog, nothing else happens either.
- **Don't Save** goes on and leaves the file as it was on the disk.
- **Cancel**, or [Esc](key:Escape), goes back to your drawing as it was.

A label you are typing counts as part of the drawing when DiaCraft asks.

Closing the window also asks about each stencil you are editing that has changes not saved, and about each master window with changes behind the window in front. The questions come one after another: those master windows first, then the drawing, then the stencils in the order you started to edit them.

- **Save** writes the stencil to its file. A new stencil has no file, so DiaCraft asks for a name first.
- **Cancel** keeps the window and every change.
- In the browser version, **Save** downloads the stencil, and a stencil of My Shapes is saved in My Shapes.

See [The Document Stencil and master names](topic:edit-stencils#close).

New and Open ask about each master window of the drawing that has changes, in front or behind, before they ask about the drawing. The new drawing or the file you open takes the place of the drawing and of its master windows.

- **Save** puts the window's changes into the master, and then DiaCraft asks about the drawing.
- **Don't Save** drops them, and **Cancel** keeps everything.
- The stencils you are editing stay open, with their changes and their master windows.

The card for a stencil or a master window says *Do you want to save changes to* and its title, such as *Stencil1* or *Master.0 (Document Stencil)*. The buttons are **Save**, **Don't Save** and **Cancel**.

Below the title, the card says why it asks, such as *DiaCraft is closing.* or *The file you chose replaces this drawing.* Then it says *Changes that are not saved will be lost.*

A master window is opened by a command: see [Edit a master](topic:edit-masters). When you close the window with a master window in front, DiaCraft asks about the drawing. Close a master window in front that has changes, with Update or without it, before you choose **Save**.

## When the file changed on the disk {#changed}

DiaCraft notes the file as it opens or saves it. If something else has changed the file since, perhaps another program or another copy of DiaCraft, Save does not write over it at once. It says that the file has changed on the disk, and asks:

- **Overwrite** replaces the file with your drawing, and the other changes are lost.
- **Save As...** keeps both: give your drawing another name.
- **Cancel** writes nothing.

A file that is no longer there is simply written again.

## Macros {#macros}

A drawing from a `.vsdm`, `.vssm` or `.vstm` file can hold a macro project. DiaCraft keeps it and never runs it. When you save such a drawing as a type that cannot hold macros, DiaCraft asks *Leave the macros out?*:

- **Save without macros** writes the file without them. The drawing keeps them.
- **Save as .vsdm** (or `.vssm`, `.vstm`) writes the type that holds them instead.
- **Cancel** writes nothing.

## When a save does not work {#refused}

A file is written whole or not at all: DiaCraft writes a new file beside the old one and puts it in its place only when it is complete.

When a save cannot be made, a message says why, and the file that was there stays as it was. Your drawing stays open with its changes, so you can save it under another name or type. [Troubleshooting](topic:troubleshooting#save) lists the common causes.

A very large drawing can be too large for one type of file. The message then begins with the types that take it, so choose Save As and one of those types.

To have the memory to save a very large drawing, DiaCraft can let go of the undo steps. The save then works, a message says so, and what you did before the save cannot be undone.

After some saves into another format, a card over the drawing says what the file keeps in DiaCraft's own way. Close it with its button. See [Save in another format](topic:save-across-formats#note).
