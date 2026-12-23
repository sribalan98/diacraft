---
id: edit-masters
title: Edit a master
summary: Open a master in a window of its own, change its shapes, and put the changes back into the master and every shape that uses it.
keywords: edit master, master window, update master, master properties, prompt, search words, keywords, master parts, instances, connection points, close master window, icon size
site: no
---
A master is the pattern that the shapes dropped from a stencil are made from. You change a master in a window of its own, and you decide whether the changes go back into the master and into every shape that uses it.

These are commands for the command line and for agents. The window has no menu that opens a master window: see [Run the commands](#not-yet).

## Open a master {#edit}

[Edit Master](cmd:master.edit) opens a master in a master window. Give `master` as the master's id or its name. Leave out `stencil` to edit a master of the drawing, or give the id of a stencil that is open for editing.

- The window is a document of its own with one page. The page holds the master's shapes, with the ids they have in the master. The window becomes the active document.
- A master that is open in a window already is made the active document, and no second window is made. At most 8 master windows are open at once.
- The commands that work on shapes work in the window. The commands that add, copy, move or delete pages are refused, because the window has one page.
- A master window is not a file. [Save](cmd:file.save) is refused in it, because the window is saved with its drawing. An export or a print from it never writes over the drawing's file.

## Put the changes back {#update}

[Close Master Window](cmd:master.close) ends a window. It needs `update`, which is true or false. Give `document` to close a window that is not the active one, as the list of documents names it.

- With `update` true, the window's shapes, page sheet and connection points go into the master, and the shapes that use the master follow. It is one undo step of the master's document, named **Edit Master**. Undo brings back the master and the shapes as they were.
- With `update` false, the changes are dropped. Nothing changes and there is no undo step.
- Without `update`, DiaCraft refuses and the window stays open.
- An update that is refused leaves the window open and the document as it was.

## What an update changes {#changes}

- Each shape that uses the master gets a member for each shape you added to the master, and loses the member of each shape you deleted. A member keeps what it holds, even when you moved its shape into another group.
- A shape keeps what you set on it, such as a fill of its own. A shape you put into an instance by hand stays at the end of it.
- A cell of the master that now holds another number reaches each shape that kept the old number as its inherited value. A shape with a number of its own keeps it.
- A connector that was glued to a connection point the master lost is glued to the whole shape. A connector glued to a point that only moved follows it.
- A shape you delete from the master is taken away from each shape that uses it, as a delete takes a shape. A connector glued to it stays, and its glued end becomes a plain point where it was. The answer counts these ends as `ends_unglued`. Comments on the shape and its links to data go with it.
- A shape you dropped into the window from another master is made a plain shape of this master. Its look stays as it was.
- Styles, colours and fonts that you used in the window are added to the drawing.
- The master's icon stays as it is.
- When the master belongs to a stencil open for editing, the update is a step of the stencil's undo history. A drawing that took the master earlier keeps its own copy as it was.

DiaCraft refuses an update, and changes nothing, in three cases. The update would reach more than 100,000 shapes, or add and take away more than 1,000,000 members. A shape that uses the master holds another shape that uses it. The window holds no shape.

## Master properties {#properties}

[Master Properties](cmd:master.properties) changes the master's own settings in one undo step, named **Master Properties**. Give `master`, and at least one of these.

- `name`: the new name. The rules are those of [Rename Master](cmd:master.rename).
- `prompt`: the tooltip of the master's tile, up to 512 characters.
- `keywords`: the words a shape search finds the master by, up to 1,000 characters. An empty text takes them away.
- `icon_size`: a whole number from 0 to 4, as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double.
- `align_name`: a whole number from 0 to 3, as the file keeps it: where the name stands under the icon, 1 left, 2 centre, 3 right.
- `match_by_name`: true or false, whether a shape is matched to the master by its name.

A master that is open in a master window is refused. Close the window first. [Rename Master](cmd:master.rename) and [Delete Master](cmd:master.delete) refuse such a master too.

## List the shapes of a window {#parts}

[Master Parts](cmd:master.parts) lists the shapes of the active master window as a tree. Each shape has an id, a name and a type, which is shape, group, guide or foreign. A group lists its members.

At most 5,000 rows are listed, and the answer says when more were left out. It is refused when the active document is not a master window.

## Run the commands {#not-yet}

The window has no menu that opens a master window, and no control that closes one. Run the commands from the command line, the control channel or an agent: see [Run DiaCraft from the command line](topic:use-diacraft-cli) and [Connect an AI agent over MCP](topic:agents-and-mcp).
