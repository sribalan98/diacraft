---
id: control-handles
title: Reshape a shape with its control handles
summary: Drag the yellow handle of a selected shape to change its depth, length or thickness, see what the handle does, and undo the change.
keywords: control handle, yellow handle, handle, diamond, reshape, adjust, thickness, depth, length, border, frame, ornament, controls, shapesheet
site: no
---
Some shapes have yellow handles of their own. A handle changes one part of the shape: the depth of a plinth, the length of a border, the thickness of a frame. The shape's other handles still size and turn it.

## Use a control handle {#drag}

1. Select the shape with the Pointer Tool. Each control handle shows as a yellow diamond.
2. Rest the pointer on a handle. The pointer becomes a cross, and a tip says what the handle does, such as **Border length**.
3. Drag the handle. A dashed line shows where it goes.
4. Let go. The shape changes, in one step that [Ctrl+Z](key:Cmd+Z) takes back.

Press [Esc](key:Escape) before you let go to leave the shape as it was. A click on a handle changes nothing.

## Which way a handle moves {#axes}

A handle may move along one direction only. For example, the handles of the Embellishments frames and borders move along the length of the shape and stay on its edge. Dragging up or down then changes nothing on that side.

A handle moves with the shape. When the shape is turned, the handle is turned with it, and a drag works along the shape's own sides. A later resize keeps the handle's place as the shape says: in proportion to the size, or at a fixed distance from an edge or the middle.

## When a shape shows no handle {#none}

- Only the one shape selected shows its handles. Select one shape.
- A group shows its own handles. To use a handle of a part of a group, click the group, then click the part.
- Some handles are hidden by the shape. Drift Knot, in **Embellishments**, has one that you change in the ShapeSheet instead.
- A shape on a locked layer cannot be changed.
- A shape can hide all its handles with the ShapeSheet cell `NoCtlHandles`.

Where a handle sits right on a sizing handle, it is drawn on top and the press takes it. Zoom in to reach the sizing handle.

On a right-angle connector, a yellow handle that moves the label can lie on other handles. Where it lies on the round handle in the middle of a leg, a drag moves the leg. Where it lies on an end of the connector, a drag moves the label.

## Change a handle without the mouse {#sheet}

Each handle is a row of the **Controls** section in the ShapeSheet. Type a new X or Y there to move it. A program can list the handles with [List control handles](cmd:shape.controls) and drag one with [Move Control Handle](cmd:shape.move_control).

## Limits {#later}

A dragged handle does not glue to another shape. The drag does not snap to the grid, and the outline of the shape is shown in its new form only when you let go.
