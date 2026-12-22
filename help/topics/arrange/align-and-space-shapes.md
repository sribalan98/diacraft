---
id: align-and-space-shapes
title: Align and space shapes
summary: Line shapes up with Align or Auto Align, space them with Auto Space or Distribute, turn a diagram with Rotate Diagram, and keep shapes off the page breaks.
keywords: align, alignment, line up, left, center, centre, right, top, middle, bottom, auto align, straight connectors, auto space, space, spacing, distribute, distribute shapes, guides, glue, even, gap, page breaks, position, arrange, rotate diagram, flip diagram, turn diagram, direction
description: Line shapes up with Align or Auto Align in DiaCraft, space joined shapes evenly with Auto Space, set the space between them, and keep shapes off page breaks.
---
The Arrange group of the Home tab moves shapes into order. [Align](ctl:AlignGallery) lines shapes up with one of them. [Position](ctl:PositionMenu) spaces them out, turns a diagram so that it runs another way and keeps shapes off the edges of the printed sheets. Each command is one step of Undo, and connectors glued to the shapes follow them.

## See it before you press {#preview}

Rest the pointer on a row or a tile, and the page shows what a press would make. Nothing is changed: the drawing is not marked unsaved, and Undo has no step. The selection's box and handles are hidden meanwhile.

- The page goes back when the pointer leaves, when the menu closes, or when you press.
- This works for Align, Auto Align, Auto Space, Auto Align & Space, Distribute, Quick Styles, Container, Callout and Re-Layout Page.
- A greyed row, and a row that opens a dialog, shows nothing.
- A menu that you open with the keys shows nothing until the pointer moves.
- On a big page the preview takes a moment to come. The window goes on meanwhile, and the page shows the preview when it is ready. If you move to another row first, the page shows the preview of that row.
- A page with more than 5,000 shapes has no preview. The status bar says so, and a press still works.

## Align shapes {#align}

1. Click the shape the others should line up with.
2. Hold Shift and click the shapes to move.
3. Open [Align](ctl:AlignGallery) and choose a row.

The shape you selected first stays where it is, and the others move to it:

- [Align Left](ctl:AlignShapesLeft), [Align Center](ctl:AlignShapesCenter) and [Align Right](ctl:AlignShapesRight) line up the left sides, the middles across or the right sides.
- [Align Top](ctl:AlignShapesTop), [Align Middle](ctl:AlignShapesMiddle) and [Align Bottom](ctl:AlignShapesBottom) line up the tops, the middles up and down or the bottoms.

These rows are greyed until two shapes or more are selected. A shape locked against moving stays where it is.

## Straighten the connectors {#auto-align}

[Auto Align](ctl:AutoAlign), the last row of [Align](ctl:AlignGallery), moves joined shapes into line so that the connectors between them run straight. It makes small moves: draw the diagram roughly right first.

- **With nothing selected,** it lines up every shape of the page that a connector joins to another shape. The first shape of each chain stays.
- **With shapes selected,** it lines up each of them with the shape its connector comes from. The shapes after it in the chain go along as they are.

A shape beside the one before it moves up or down, and a shape over or under it moves left or right, so that their middles line up. The two must overlap across the connector: a shape on a slant keeps its place in the diagram. So does one that would come to lie on another shape.

With nothing selected, a shape further than four times the space set in [Spacing Options...](ctl:SpacingOptionsDialog) from the one before it also keeps its place and goes along with it. Shapes that stand in a column or a row after one shape line up with the one beside it, or with the one nearest its middle line.

[Auto Align & Space](ctl:AutoAlignAndSpace) in the [Position](ctl:PositionMenu) menu lines the shapes up. It puts each one space from the shape before it, in one step of Undo.

The first shape of each chain stays, and separate chains do not move against one another. A shape on a slant moves one space along both axes. With nothing selected, a gap of more than four spaces is kept.

Both work along connectors. When no connector joins the shapes you selected, nothing moves, and the status bar says so.

## Space shapes evenly {#auto-space}

[Auto Space](ctl:AutoSpace) spaces shapes so that the gaps between them are the same:

- **With shapes selected,** it spaces them. When one of them is joined to another shape by a connector, it spaces the chains of joined shapes instead.
- **With nothing selected,** it spaces the shapes of the page that connectors join, and leaves loose shapes where they are.

Shapes are taken in columns and rows. The first column and the top row stay, and each next one moves so that the gap to the one before is the page's space. Shapes in a column or a row keep their places in it.

A shape's data graphic counts as part of it. Callouts and the members of a container go with their shapes. When nothing needs to move, nothing changes and Undo has no step.

## Set the space {#spacing}

[Spacing Options...](ctl:SpacingOptionsDialog) opens a dialog with the space between shapes across, **Horizontal**, and up and down, **Vertical**, in inches. **Use same spacing for both** gives Vertical the space of Horizontal. The page keeps the space, and Auto Space uses it, as Re-Layout Page on the Design tab does.

## Distribute shapes {#distribute}

Distribute spaces three or more shapes evenly between the outermost two. The shapes at the two ends stay where they are, and the others move between them. The order you select them in does not matter.

- [Distribute Horizontally](ctl:DistributeCenter) makes the gaps between the shapes equal across the page.
- [Distribute Vertically](ctl:DistributeMiddle) makes the gaps equal up and down.
- [More Distribute Options...](ctl:DistributeShapesDialog) opens the Distribute Shapes dialog.

The three are greyed, with the reason, until three shapes or more are selected that Distribute counts. A group counts as one shape. A connector or a line glued at both ends, and a guide, are not counted and do not move. A shape locked against moving stays where it is.

### The Distribute Shapes dialog {#distribute-dialog}

The dialog has two groups of four buttons: **Vertical distribution** above and **Horizontal distribution** below. Press one button of the eight: it releases the one pressed before, in either group. Horizontal **Space** is pressed when the dialog opens, so **OK** at once makes the gaps equal across the page. Rest the pointer on a button to see what it makes.

| Horizontal button | Vertical button | What stays even |
|---|---|---|
| Space | Space | The gap between neighbouring shapes |
| Left | Top | The distance from one left or top edge to the next |
| Center | Center | The distance from one middle to the next |
| Right | Bottom | The distance from one right or bottom edge to the next |

Boxes can overlap. The gaps are then even and below zero.

### Guides that hold the shapes {#distribute-guides}

Tick **Create guides and glue shapes to them** and DiaCraft adds one guide for each shape, along the edge or middle that is even. For equal gaps the guide runs through the middle of each shape. Each shape is glued to its guide.

- Drag the first or the last guide, and the shapes between them move so that they stay evenly spaced.
- Drag a guide between them, and its shape follows that guide alone. The others stay as they are.
- Delete the first or the last guide, and the guides between them stay where they are.

A turned or flipped shape, a line and a shape inside a group are not glued. They stay where they are, and the status bar names them.

## Page breaks {#page-breaks}

When a page is bigger than the printer paper, it prints on several sheets. Neighbouring sheets share a band as wide as the page's two margins, and a shape across the line where the next sheet begins may be split between them. To see those lines, tick **Page Breaks** on the View tab.

- [Move off Page Breaks](ctl:ShapesMoveOffPageBreaks) moves the shapes selected, or every shape of the page with nothing selected, off the edges of the sheets. A shape bigger than a sheet stays.
- [Avoid Page Breaks](ctl:AvoidPageBreaks) is a setting of the page. While it is ticked, Auto Space and Auto Align do not leave a shape across a page break.

## Rotate Diagram {#rotate-diagram}

[Rotate Diagram](ctl:RotateDiagram), in the [Position](ctl:PositionMenu) menu, turns a diagram so that it runs another way, such as down the page and not across it. The shapes that connectors join move to new places. No shape turns or changes size.

- [Rotate Right](ctl:DiagramRotateRight) and [Rotate Left](ctl:DiagramRotateLeft) turn the diagram a quarter turn, clockwise or counterclockwise.
- [Flip Vertical](ctl:DiagramFlipVertical) mirrors it top to bottom, and [Flip Horizontal](ctl:DiagramFlipHorizontal) left to right.

The gap between each pair of joined shapes stays the same. A shape that no connector joins to another shape stays where it is.

- **With nothing selected,** every set of joined shapes turns, each about its own middle. If a turned set would cover a shape that stays, such as a shape no connector joins, the set moves on until it is clear of that shape.
- **With two or more shapes selected,** each one turns about the shape before it, the one its connector comes from. The first shape of a chain stays where it is. Shapes further along the chain that are not selected go along without turning. If the turned shapes would cover another shape, they move on until they are clear of it.
- **With one shape selected,** it turns about the shape before it, and the shapes after it go along without turning. If it is the first shape of a chain, nothing moves.

Connectors are drawn again, and none is glued again. A connector glued to a connection point stays on that point, even when the shape now faces the other way, so a connector can loop round. A connector glued to a whole shape stays glued to the whole shape and is drawn between the sides that now face each other.

A right-angle connector takes one bend when the two shapes stand apart on a slant, and runs straight across when they stand side by side. Its ends then lie on the outlines the shapes draw, so it meets a diamond or a circle at its edge.

Each of the four is one step of Undo, even when nothing moves. To turn single shapes, see [Rotate and flip shapes](topic:rotate-and-flip-shapes).
