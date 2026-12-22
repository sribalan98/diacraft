---
id: drawing-explorer
title: See what a drawing holds in Drawing Explorer
summary: Drawing Explorer lists a drawing's pages, shapes, layers, masters, styles and patterns as a tree, selects a shape, renames with F2 and opens the ShapeSheet.
keywords: drawing explorer, explorer, tree, pages, background pages, shapes, layers, groups, members, masters, styles, fill patterns, line patterns, line ends, rename, F2, select, find shape, document, shapesheet, developer
description: Drawing Explorer shows a DiaCraft drawing as a tree of pages, shapes, layers, masters, styles and patterns; select a shape, rename with F2, open a ShapeSheet.
---
Drawing Explorer shows what a drawing holds, as a tree. It lists the pages with their shapes and layers, the masters, the styles and the patterns. It is the place to find a shape, to rename things, and to see what came in with a file.

## Open the pane {#open}

On the Developer tab, choose [Drawing Explorer](ctl:DrawingExplorer). When the Developer tab is not showing, tick it in File, Options, Customize Ribbon: see [Set DiaCraft's options](topic:options#customize-ribbon). The pane opens at the right of the drawing area, like the other panes: see [Open and arrange the task panes](topic:task-panes).

## The tree {#tree}

The first row is the drawing, by its name, such as Drawing1. Under it, a branch for each of:

- **Foreground Pages** and **Background Pages**. Each page has a **Shapes** folder and a **Layers** folder.
- **Styles** and **Masters**.
- **Fill Patterns**, **Line Patterns** and **Line Ends**, the masters that draw a pattern or a line end.

Click a branch or a folder to open or close it. A page and a group open with the arrow at their left, or with a double-click. A group has its own **Shapes** folder with its members.

Shapes, layers, styles and masters are listed by name, as text: `Sheet.10` stands before `Sheet.2`. Pages keep their own order. A shape with no name shows as `Sheet.` and its ID. A branch with nothing in it is not shown.

## Go to a page or a shape {#select}

- Click a page: the drawing area shows it, as a click on its page tab does.
- Click a shape: DiaCraft shows its page, selects the shape alone and brings it into view. A member of a group is selected inside its group, also when the group is set to Group only.

The row of a shape you select on the page is marked, when its folder is open. A shape locked against selection is not selected, and the status bar says so.

## Rename with F2 {#rename}

Click a page, a shape, a layer, a master or a style you made, and press F2. Type the name and press Enter, or press Esc to leave it.

- A shape takes a new name, not new text.
- Formulas and links that read the shape by its old name read it by `Sheet.` and its ID, so no value changes.
- Folders, patterns and built-in styles keep their names.
- Two shapes of one level cannot have one name.

## Open a ShapeSheet {#shapesheet}

Right-click the first row, a page, a shape, a style or a master, and choose **Show ShapeSheet**:

- The drawing's row opens the drawing's own sheet.
- A page, a shape or a style opens its own sheet.
- A master opens the sheet of the master's first shape, where its cells are.

The sheet opens in the ShapeSheet window, under the drawing area. See [The ShapeSheet window](topic:shapesheet-window).

## Limits {#not-yet}

An item cannot be deleted or added from the tree. The tree has no Protect Document or Define Styles rows.
