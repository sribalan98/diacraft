---
id: shape-operations
title: Combine and cut shapes with the shape operations
summary: Unite, combine, fragment, intersect, subtract, join and trim shapes, offset and smooth their paths, and fit a shape's box to what it draws.
keywords: operations, shape operations, update alignment box, union, unite, merge, combine, fragment, intersect, subtract, cut out, hole, join, trim, offset, outline, fit curve, smooth, simplify, boolean
description: Build new shapes from the outlines of others in DiaCraft: unite, combine, fragment, intersect, subtract, join and trim, offset a path, or smooth it.
---
The shape operations make new shapes out of the outlines of the shapes you select. They are under [Operations](ctl:DrawShapeOperations) on the Draw tab, and under Operations in the Shape Design group of the Developer tab.

## Before you start {#before}

- **The first shape you select counts.** A new shape takes the text and the format of the first shape, and Subtract cuts the others out of it. Click it first, then hold Shift and click the others.
- The shapes must all be on the page, or all inside the same group.
- Groups, pictures, guides, connectors, containers and lists cannot take part, nor a shape on a locked layer.
- Each operation is one step of Undo. Afterwards nothing is selected.

When an operation cannot be done, the status bar says why and nothing changes.

## Operations on areas {#areas}

- [Union](ctl:ShapesObjectUnion) makes one shape of the outline round all the shapes, and deletes them.
- [Combine](ctl:ShapesObjectCombine) makes one shape of all their outlines. Where the shapes overlap there is a hole.
- [Fragment](ctl:ShapesObjectFragment) cuts the shapes into a new shape for each area their outlines make. Lines cut the areas they cross. The pieces have no text.
- [Intersect](ctl:ShapesObjectIntersect) keeps only the area every shape covers, and deletes the rest.
- [Subtract](ctl:ShapesObjectSubtract) cuts the other shapes out of the first one. The first shape stays, with its text, data and connectors; the others are deleted.

## Operations on lines {#lines}

- [Join](ctl:ShapesObjectJoin) makes one shape of lines whose ends meet: each chain of joined lines is one path of the new shape.
- [Trim](ctl:ShapesObjectTrim) cuts lines and outlines where they cross, touch or meet themselves, into a new shape for each piece, so that you can delete the pieces you do not want.

## Offset {#offset}

[Offset](ctl:ShapesObjectOffset) draws new lines a distance away from the outlines of the shapes selected: one outside and one inside a closed outline, one on each side of a line. The shapes you selected stay, and the new lines have their line format and no fill.

1. Choose Offset. The **Offset** dialog opens.
2. Type the **Distance**, in the units of the page: 0.25 inch, or 6 mm on a metric page, at first.
3. Choose **OK**.

An inside line that would vanish, because the distance is more than half the shape is wide, is not made. A line that crosses itself has no two sides, and is refused.

## Fit Curve {#fit-curve}

[Fit Curve](ctl:FitCurveDialog) redraws the paths of the shapes selected with fewer, smoother pieces, for example a pencil stroke drawn by hand. Each shape stays the same shape, with its text and data.

1. Choose Fit Curve. The **Fit Curve** dialog opens.
2. Type the **Tolerance**: how far the new path may be from the old one, in the units of the page. A larger tolerance gives fewer pieces.
3. Tick **Periodic splines** to let a closed path be smooth where it closes. Tick **Circular arcs** to draw what is round as arcs, and **Break at abrupt changes** to keep sharp corners.
4. Choose **OK**.

A tolerance of 0 changes nothing. Fit Curve is on the Draw tab only.

In both dialogs nothing changes until **OK**. When the operation is refused, the dialog says why and stays open. **Cancel** or [Esc](key:Escape) closes it.

## Update Alignment Box {#alignment-box}

[Update Alignment Box](ctl:ShapesObjectUpdateAlignmentBox) makes the box of each shape the box of what it draws. Use it after you change a shape's points, or when a shape draws past its box. Nothing you see moves. Only the box, its handles and the pin change.

1. Select one or more shapes. A group takes the box of its members and of its own lines.
2. Choose **Update Alignment Box**, the last row of Operations. The shapes stay selected.

Some shapes are left as they are, and the status bar says why:

- a shape whose size is locked against this (`LockCalcWH`);
- a line or a connector, whose box runs between its ends;
- a guide or a picture;
- a shape whose formulas would move a point.

A shape whose `UpdateAlignBox` cell is 1 is fitted again when you let go of one of its control handles. The `NoAlignBox` cell hides the box line of a selected shape, and `NoObjHandles` hides its handles.
