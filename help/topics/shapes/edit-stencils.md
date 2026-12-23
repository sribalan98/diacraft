---
id: edit-stencils
title: The Document Stencil and master names
summary: The masters of your drawing as a stencil, and how to add, rename, delete, move, cut and paste masters there or in a stencil of your own.
keywords: document stencil, masters, drawing masters, rename master, delete master, master in use, unused master, hidden master, pattern, line end, shapes, stencil, edit stencil, new stencil, save stencil, save stencil as, close stencil, copy of a stencil, undo in a stencil, universal name, new master, add master, master from shapes, copy master, cut master, paste master, move master
site: no
---
Every shape you drop from a stencil is an instance of a master that the drawing keeps. The Document Stencil lists those masters, and two commands rename or delete one. The same commands change the masters of a stencil of your own, which you make, edit, save and close with the commands further down.

These are commands for the command line and for agents. The window has no menus for them: see [Run the commands](#not-yet).

## The Document Stencil {#document}

The Document Stencil is the stencil of the masters your drawing holds. It is made from the drawing each time it is asked for, so it follows every drop, undo and delete at once.

- It lists the masters in the order the drawing keeps them.
- A hidden master is left out. A hidden master that a shape uses as a fill pattern, a line pattern or a line end is listed, because you can choose it.
- Its id is `document`. Give that id to the commands that take a stencil. [Drop Shape](cmd:shape.drop) then drops an instance of one of its masters, and brings in or matches no master.
- A list of stencils shows it only when you ask for it, and shows it first. With no drawing open it is not listed.

The Document Stencil is always open for editing. A stencil that comes with DiaCraft cannot be changed. Save As makes a copy of it that you can edit.

## Rename a master {#rename}

[Rename Master](cmd:master.rename) gives a master of the drawing a new name. It is one undo step, named **Rename Master**.

- A name is 1 to 255 characters, with no control character such as a tab or a new line.
- No other master of the stencil may have the name, in any case. **star** is taken when the drawing has a master **Star**. A hidden master counts.
- The new name is written as the master's name, and as its universal name too when the two were the same. A master whose universal name differs keeps that name.
- A master keeps its universal name when something names the master by it, such as a custom fill, line, line end or colour set. Renaming it would break that link, so only the name you see changes.
- A `USE` can find a master by its name when the master has no universal name. DiaCraft then writes the old name as the universal name, so the `USE` still finds the master. Another master that holds that name stops this, and the rename is refused.
- A master with another universal name that a `USE` finds by its name is refused. Change that `USE` to the universal name, then rename the master.
- Shapes that are instances of the master keep their own names.

If the name breaks a rule, DiaCraft says which one and changes nothing.

## Delete a master {#delete}

[Delete Master](cmd:master.delete) takes masters out of the drawing. Name one or up to 256 in one call. The call is one undo step, named **Delete Master**, and undo brings the masters back as they were.

A master that is used stays. DiaCraft says what uses it, as in "Box is used by 12 shapes in this drawing: delete them first".

- The count includes shapes in groups and on every page, and shapes inside other masters.
- A style, a page, another master or the drawing's own sheet that names the master counts too. It may name it as a pattern, a line end, a page's colour set or a data graphic.
- So does any cell that holds a `USE` of it, in any letter case and inside a longer formula.

If one master of the call is used, or is not in the drawing, nothing is deleted. The saved file holds no part for a master that was deleted. A call that names many masters lists the drawing once, not once for each master.

## Add a master {#add}

[New Master](cmd:master.new) adds an empty master to the Document Stencil or to a stencil open for editing. [Add Master](cmd:master.from_shapes) makes one from shapes on a page.

- A new master has no shapes. Its page sheet has the size and the scale of the stencil's page.
- Without a name it is called **Master.0**, then **Master.1**, and so on. A name another master holds is refused, in any case.
- Give a prompt, search words, an icon size, a name alignment and a match-by-name flag to set them at once. [Master Properties](cmd:master.properties) changes them later.
- Add Master copies the shapes you name, a group with its members, into one master. A shape that was an instance becomes a plain shape, so the master takes from no other master.
- The lower-left corner of the shapes' joint box goes to the origin of the master's page, and the page takes the size of that box. The shapes on your page do not change.
- The master is named after the master its first shape stood for, or **Master.0** and on.

[Copy Master](cmd:master.copy_to) adds copies of masters of another stencil. The source is the Document Stencil, one of DiaCraft's own stencils, an open stencil file, or a stencil you edit.

- A copy is always added, even when the stencil holds the master already. A name the stencil holds gets **.1**, then **.2**.
- A copy keeps the master's identity, so a drawing that took the master before still finds it. Its unique id is renewed when the stencil holds one that starts the same.
- Give `at` to put the first copy at a place. Counting starts at 0, and a place past the end is last.

Each command is one undo step in the document that holds the master: the drawing for the Document Stencil, and the stencil for a stencil. A stencil file that is open to read only is refused, as [Rename Master](cmd:master.rename) refuses it, and so is a stencil that comes with DiaCraft. A stencil holds at most 4,096 masters.

## Cut and paste masters {#cut-paste}

[Cut](cmd:master.cut) puts masters on the clipboard and deletes them in one step. A master that something uses is refused, as [Delete Master](cmd:master.delete) refuses it. Then nothing is cut and the clipboard stays as it was.

[Paste](cmd:master.paste) adds what the clipboard holds as masters. Masters that [Copy Master](cmd:stencil.copy) or Cut left there come back as copies, in order. Any other shapes you copied become one new master, as Add Master makes it. A paste adds no shape to your page.

## Move masters {#move}

[Move Master](cmd:master.move) puts masters at a place among the others. Give `to` from 0, and a place past the end puts them last. The moved masters keep their order in the stencil. A move that changes nothing is no undo step.

## Make a stencil {#new}

[New Stencil](cmd:stencil.new) makes an empty stencil that is open for editing. It is called **Stencil1**, and the next one **Stencil2**, and so on in the session. Give `units` as `metric` or `us` to choose millimetres or inches for its page sheet. Without it the stencil takes the units of your system's measurement region.

- The new stencil has no file and no unsaved mark. It is listed in the Shapes window's list of stencils at once.
- Make its file with [Save Stencil As](cmd:stencil.save_as). The type offered first is `.diacraft-stencil`.
- At most 16 stencils are open at once, files and new ones together. DiaCraft says so and asks you to close one.

## Edit a stencil file {#edit}

A stencil file that is open is read only. [Edit Stencil](cmd:stencil.edit) reads the file again as a document that you can change, so that a save writes into the file as it is. Give it the stencil's id, as the list of stencils shows it.

- If the file changed on the disk since DiaCraft opened it, the file is read as it is now, and the answer says so.
- The stencil's masters are renamed and deleted with [Rename Master](cmd:master.rename) and [Delete Master](cmd:master.delete), which take the stencil's id as `stencil`. The list of stencils shows each change at once, and so does a drop from it.
- A master that something in the same stencil uses stays, as in a drawing: DiaCraft says what uses it.
- A stencil that comes with DiaCraft is not edited: see "Copies of DiaCraft's stencils" below.

Edit Stencil with `on` set to false ends the editing, and the stencil is read only again. With unsaved changes DiaCraft refuses and says to save them or to give `discard` as true, which drops them and lists the file as it is. A new stencil has no file to go back to: close it instead.

## Save a stencil {#save}

[Save Stencil](cmd:stencil.save) writes a stencil that is open for editing to its own file.

- A `.vssx` or `.vssm` file is changed where the stencil changed: a renamed master changes its row in the list, and a deleted master's part leaves the file. Parts that DiaCraft does not read stay as they were.
- A `.diacraft-stencil` file is written from the stencil, and keeps what did not change.
- If something else changed the file since you opened it, DiaCraft says so and writes nothing. Give `force` as true to write over it.
- A new stencil has no file, so Save says to use Save As.

## Save a stencil as a file {#save-as}

[Save Stencil As](cmd:stencil.save_as) writes the stencil to a file you name, and that file is the stencil's file from then on. Its title is the file's name without its type. The types are `.diacraft-stencil`, `.vssx` and `.vssm`. A stencil is not saved as an OpenDocument drawing or as a diagram file: DiaCraft says so, and writes nothing.

If another open stencil stands on that file, DiaCraft asks you to close it first or to choose another name.

## Copies of DiaCraft's stencils {#copies}

A stencil that comes with DiaCraft cannot be changed, but Save Stencil As makes a copy of it that you can edit. Give it the stencil's id and a path. A stencil file that is open and read only is copied the same way.

- The copy holds the masters a drop would make, in the units of your drawing. Masters that are not a shape, such as a report or a swimlane, are left out, and the answer counts them.
- The copy then opens as a stencil file, read only, called by the original's title. The original stays open. Edit Stencil makes the copy editable.
- A stencil with more than 4,096 masters you can see is not copied: DiaCraft says so and writes no file.

## Close a stencil {#close}

[Close Stencil](cmd:stencil.close) closes a stencil. A stencil with unsaved changes is refused, and says so. Give `discard` as true to close it and drop the changes. A stencil with a master window open is refused until the window is closed.

Closing the DiaCraft window asks about each stencil you edit that has unsaved changes: **Save**, **Don't Save** or **Cancel**. See [Save a drawing](topic:save-a-drawing#unsaved).

## Undo in a stencil {#undo}

Each stencil that is open for editing has its own undo history. A master command in it is a step of that history, and not of the drawing's.

To undo or redo, run [Run in Document](cmd:document.run) with the document `stencil:` and the stencil's id, and the command `edit.undo` or `edit.redo`. The list of stencils is made again after the step, so a renamed master has its old name back at once.

A new drawing or another drawing opened leaves the stencils you are editing open, with their unsaved changes.

## Stencils that are not yours to change {#shipped}

A stencil file that is open is not open for editing until you run Edit Stencil on it. Until then DiaCraft says that it is not open for editing, and changes nothing. A stencil that comes with DiaCraft says that it cannot be changed, and offers Save As for a copy.

## Run the commands {#not-yet}

The window has no menu for the Document Stencil or for these commands. Run them from the command line, the control channel or an agent: see [Run DiaCraft from the command line](topic:use-diacraft-cli) and [Connect an AI agent over MCP](topic:agents-and-mcp).
