---
id: snap-and-glue
title: Set what shapes snap and glue to
summary: The Snap & Glue dialog: turn snapping and gluing on or off, choose what shapes snap to and what connectors glue to, and set how strongly each pulls.
keywords: snap, glue, snap & glue, snap and glue, snap to grid, guides, connection points, vertices, shape outlines, alignment box, extensions, extension lines, tangent, isometric angles, intersections, snap strength, pixels, alt+f9, dialog
description: The Snap & Glue dialog of DiaCraft: turn snapping and gluing on or off, choose what a shape snaps to and a connector glues to, and set each pull's strength.
---
As you drag a shape, it snaps: it jumps to a nearby line of the grid, a guide or a point of another shape, so that shapes line up. As you drag a connector's end onto a shape, it glues: the end stays on the shape when the shape moves. The Snap & Glue dialog says what does each.

## Open the dialog {#open}

Choose the launcher of the Visual Aids group on the View tab, [Snap & Glue](ctl:SnapAndGlueDialog). The dialog opens on its General tab with the drawing's settings.

The dialog changes nothing until you choose **OK**, which applies what you changed. **Cancel** or [Esc](key:Escape) closes it with no change. The settings are the drawing's own: they are saved with the drawing, and a change marks it as changed, but it is not a step of the undo list.

## General {#general}

Two columns, each headed by its switch:

- **Snap** turns snapping on or off for the whole drawing. Under it, **Snap to** lists what a shape snaps to: Ruler subdivisions, Grid, Guides, Selection handles, Vertices, Connection points, Shape outlines, Alignment box, Shape extensions and Intersections.
- **Glue** turns gluing on or off. Under it, **Glue to** lists what a connector's end glues to: Guides, Shape handles, Shape vertices, Connection points and Shape geometry.

Tick the boxes you want and clear the others. Some boxes are saved and not acted on, and a line under the columns says which. An end pulled to a shape handle, a vertex or a shape's geometry is left there without glue. **Shape extensions** turns on the lines of the Advanced tab.

The **Snap** box of the Visual Aids group and the **Snap on** or **Snap off** mark of the status bar turn the same switch. See [Use the drawing grid and the rulers](topic:use-the-grid) for the grid itself.

## Advanced {#advanced}

**Shape extension lines** lists the dotted lines a drawing tool can follow out of a shape on the page. Examples are Center axes, Linear extension and Tangents inside curves. The next section shows how to draw along one.

**Isometric angles (deg)** takes the angles of the isometric lines once **Isometric angle lines** is ticked. Type up to 10 numbers from -360 to 360, separated by commas, such as `30, 90, 150`. An angle turns counterclockwise from level. **OK** names an entry that is no such number.

**Snap strength** has six rows: Rulers, Grid, Guides, Points, Geometry and Extensions. Each has a slider from **Weak** to **Strong** and a box of **Pixels**. They set how far, in pixels of the screen, that kind of target pulls a shape.

A low number makes that kind pull only when the shape is close; a high number makes it pull from farther away. The slider and the box move together. The box takes a whole number from 0 to 999; past the slider's end, the slider stays at Strong.

Extensions also sets how far the alignment lines of the dynamic grid pull. A box that does not hold a whole number from 0 to 999 is marked, and **OK** says which row to correct.

**Which kind wins.** When several kinds pull at once, the order is fixed. Connection points, vertices, handles, crossings and outlines come first, then guides, alignment lines, the grid and the rulers. A kind that reaches the shape wins over every kind after it, even a nearer one. A slider changes only how far its kind reaches.

## Draw along an extension line {#extension-lines}

1. On the General tab, tick **Shape extensions**. On the Advanced tab, tick the lines you want. Center axes and Linear extension are ticked at first.
2. Choose a [drawing tool](topic:draw-shapes), such as Line or Arc.
3. Move the pointer near a side or a curve of a shape. Short dotted lines show where it can go on.
4. Move along one of them. The line runs to the pointer, and the point you draw lands on it.

The lines of the last three sides you went near stay, so you can draw to the place where two of them cross. With **Intersections** ticked, a line also stops where it crosses another shape.

A line you draw turns red while its end is on the tangent of a curve. Hold Alt to draw without any snapping. The end of a line that you drag with the Pointer Tool follows the same lines.

The lines run from the end of a side that is nearer to the pointer. Segment end points, Segment midpoints and Ellipse center points are places and not lines: the point you draw jumps to them.

## From a program {#program}

A program reads the settings with [Snap & Glue Settings](cmd:snap.settings) and changes them with the same command the dialog's **OK** sends, which opens no dialog.
