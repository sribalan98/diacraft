---
id: re-layout-a-page
title: Lay out a diagram again
summary: Let DiaCraft place the shapes of a page, or of a selection, as a flowchart, a hierarchy, a compact tree, a ring or a circle, and route the connectors again.
keywords: re-layout, relayout, layout, lay out, arrange, tidy, flowchart, hierarchy, tree, compact tree, radial, circular, spacing, direction, configure layout, design, layout and routing
description: Let DiaCraft place the shapes of a page or a selection again as a flowchart, a hierarchy, a compact tree, a ring or a circle, and route the connectors anew.
---
When a diagram has grown untidy, DiaCraft can place its shapes for you. It follows the connectors from shape to shape, sets the shapes out in the style you choose, and routes the connectors again. The shapes keep their sizes and no two overlap.

## Lay out the page {#relayout}

1. Select the shapes to lay out, or select nothing to lay out the whole page.
2. On the Design tab, choose [Re-Layout Page](ctl:PageRelayoutGallery).
3. Choose a tile. Each tile is a picture of the layout it makes.

The tiles come in five groups:

| Group | Tiles |
|---|---|
| Flowchart | Top to bottom, bottom to top, left to right and right to left. The shapes stand in steps along the flow, with few crossings |
| Hierarchy | The same four directions: each shape above or beside the shapes it leads to |
| Compact Tree | Down and right, up and right, right and down, left and down: an outline, each level set off from the one before |
| Radial | One shape at the middle and the others on rings round it |
| Circular | Every shape on one circle |

Rest the pointer on a tile to [see the layout on the page](topic:align-and-space-shapes#preview) before you press it. With the keyboard, [Down](key:Down) moves through the tiles and [Enter](key:Enter) runs the tile that has the focus.

The layout is one step, called Lay Out Shapes: [Ctrl+Z](key:Cmd+Z) puts every shape back. The top-left corner of the diagram stays where it was. Re-Layout Page and More Layout Options are greyed while the drawing has no shapes to lay out.

## What moves and what stays {#what-moves}

- The shapes joined by connectors glued at both ends make the diagram. A flow follows the way the connectors point.
- Separate parts of a diagram are laid out each by itself and set out in rows, in the order they have now.
- Shapes inside a container move with the container, and a callout tied to a shape moves with the shape.
- A shape that lands inside a container joins it, and one that lands outside its container leaves it, as when you move it by hand.
- A shape on a locked layer stays where it is. A connector on a locked layer keeps its glue and its route.
- Other connectors are glued again at the points that face each other, and routed again.
- With [Auto Size](ctl:AutoSizePage) on, or **Enlarge page to fit drawing** ticked in Configure Layout, the page grows to hold the diagram.

## More choices {#options}

[More Layout Options...](ctl:LayoutMoreOptions), at the foot of the gallery, opens the **Configure Layout** dialog. There you choose:

- the style and the direction;
- the alignment of a parent over the shapes under it;
- the spacing between shapes;
- the style and look of the connectors;
- whether the page grows to fit the drawing;
- whether the settings go to the selection or the page.

A preview shows the result before you choose **OK** or **Apply**.

The page keeps the style you chose, so a later layout starts from it.

The arrow at the lower right of the Layout group, [Layout & Routing](ctl:PageSetupLayoutAndRoutingDialog), opens Page Setup on its **Layout and Routing** tab. The tab sets how the page's connectors are routed and where they jump.

## The connectors {#connectors}

[Connectors](ctl:ConnectorsGallery) beside Re-Layout Page sets the style of the connectors selected, or of new connectors on the page, and turns line jumps on and off. See [Connector styles and line jumps](topic:connectors-and-line-jumps).

## Limits {#not-yet}

A tile does not show its layout on the page while the pointer rests on it.
