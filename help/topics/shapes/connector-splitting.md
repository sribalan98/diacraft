---
id: connector-splitting
title: Drop a shape on a connector to split it
summary: Drop or move a shape onto a connector to put it between the two shapes the connector joined, and turn splitting off for a page or a shape.
keywords: split, connector, insert, between, drop on line, break line, add step, flowchart, page setup, enable connector splitting, shapesplit, shapesplittable
site: no
---
When you drop a shape on a connector, DiaCraft puts the shape between the two shapes that the connector joined. The connector splits in two: one part runs to the new shape, and the other runs on from it. This is the quick way to add a step in the middle of a flowchart.

## Split a connector {#split}

1. Draw a connector between two shapes, for example with the Connector tool.
2. Drag a shape from the Shapes window and drop it so that its middle is on the connector.
3. Let go. The connector now ends at the new shape, and a second connector runs from the new shape to where the first one ended.

The drop and the split are one step that [Ctrl+Z](key:Cmd+Z) takes back.

Moving one shape onto a connector splits it in the same way. Moving several shapes together onto a connector splits nothing.

## Where the shape goes {#place}

DiaCraft puts the middle of the shape on the line, so you need not drop it exactly. Along the line, the shape stays where you let go.

If the shape is nearer to the first shape than its own length, DiaCraft moves it along the line. The gap to the first shape then becomes the page's spacing between shapes, 0.375 inch on a new US drawing. [Spacing Options...](ctl:SpacingOptionsDialog) changes it.

Only a straight line, level or upright, is placed this way. On a line with bends, the shape stays where you dropped it. A shape locked against moving stays on its locked axis.

## What the two parts keep {#parts}

- The first part keeps its start and the shape it was glued to there. It keeps its text.
- The second part is a copy of the connector: the same line, arrowheads, layer and Shape Data, but no text. It keeps the end of the first connector and the shape it was glued to there.
- Each part is glued to the whole of the new shape, not to one of its connection points.

## When a connector is not split {#not-split}

- The shape is a line or a connector. Only a two-dimensional shape splits a connector.
- The middle of the shape is not on the connector. The connector must pass within a quarter of the shape's shorter side of its middle.
- An end of the connector is inside the shape, or the connector is already glued to the shape.
- The shape sits in the line, as a door sits in a wall. A wall or a dimension line is never split.
- The connector is on a locked layer, or it is part of a group.
- Splitting is turned off for the page, for the shape or for the connector.

## Turn splitting off {#off}

Splitting is on in a new drawing. To turn it off for a page, choose Design, then Page Setup, and on the Layout and Routing tab clear **Enable connector splitting**. The page keeps the setting when you save it.

To keep one shape from splitting connectors, set its `ShapeSplit` cell to 0 in the ShapeSheet. To keep one connector from being split, set its `ShapeSplittable` cell to 0.

The shapes of the built-in stencils and the connectors you draw hold 1, and a drawing you save keeps the cells. A drawing opened from a file follows the cells its shapes and masters hold.

A script turns the page's setting on or off with [page.set_routing](cmd:page.set_routing) and its `split` value.
