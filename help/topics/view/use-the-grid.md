---
id: use-the-grid
title: Use the drawing grid and the rulers
summary: Show or hide the grid, read its lines, snap shapes to it at any zoom, and set the grid's spacing and the rulers in the Ruler & Grid dialog.
keywords: grid, gridlines, grid lines, snap to grid, spacing, subdivisions, zoom, fine, normal, coarse, fixed, origin, units, ruler and grid, ruler, rulers, tick marks, ruler zero, zero point, minimum spacing
site: no
---
The grid is a set of thin grey lines over the page that help you place shapes. It is drawn under the shapes, on the page only. It is not part of the drawing: exported pictures show no grid and no rulers.

## Show or hide the grid {#show}

On the View tab, turn [Grid](ctl:ShowGrid) on or off. The choice is kept with the drawing, so the drawing opens with the grid as you left it.

## From the drawing area {#grid-menu}

Right-click a blank part of the drawing area and open **Grid**.

- [Show Grid](ctl:CanvasShowGrid) turns the lines on or off without changing snapping.
- [Snap to Grid](ctl:CanvasSnapToGrid) turns grid snapping on or off. The main [Snap](ctl:SnapToggle) switch must also be on for shapes to snap.
- [Grid Settings...](ctl:CanvasGridSettings) opens [Ruler & Grid](#ruler-grid) for the page on view.

## Read the lines {#lines}

The darkest lines are the major lines. Lighter lines divide the space between two major lines, in up to three lighter greys:

- the line half way between two major lines is the darkest of them;
- then the lines that divide the space into fifths, or quarters on a page in fractions of an inch or in feet and inches;
- then the rest.

Every line is one pixel of the screen wide, whatever your display's scaling. The greys are the same in the light and the dark theme.

The lines are counted in the page's own units:

- **Decimal inches:** tenths, fifths or halves of an inch.
- **Millimetres or centimetres:** steps such as 1, 2, 2.5, 5 and 10.
- **Fractions of an inch,** as in a new US drawing: halves, quarters, eighths and finer halves.
- **Feet and inches:** 6, 3 and 1 inch, and halves of an inch.
- **A scaled drawing:** the units of the drawing. A page drawn at 1 inch to 1 foot in decimal feet shows tenths and halves of a foot.

The rulers count in the same units. On a page in fractions of an inch they count in eighths, and halves and quarters as you zoom out. On a page in decimal inches or in metric units they count in tenths, fifths and halves.

## The grid changes as you zoom {#zoom}

Zoom in and finer lines appear; zoom out and they go, so the lines never crowd together. The change happens at once, from one zoom step to the next. On a display set to a larger scaling, such as 125%, the next finer lines appear at a slightly lower zoom.

The page's grid settings decide how close the lines may come. A fine grid shows the most lines, a normal one fewer and a coarse one the fewest. A fixed grid keeps the same spacing at every zoom. When you zoom far out, it draws only some of its lines, so that they stay apart.

## Snap shapes to the grid {#snap}

With [Snap](ctl:SnapToggle) and [Snap to Grid](ctl:SnapToGrid) on, a shape you drag or draw comes to the nearest line of the grid that you see. The lightest lines count as well as the major ones. Hold Alt while you drag to place a shape without snapping.

An arrow key moves the selected shape to the next line in that direction, or to the next place it can snap to when one is nearer. Each press is one move and one step to undo, however quickly you press.

Because the grid follows the zoom, the lines a shape snaps to change with it. Zoom in to place shapes more finely, and zoom out to place them on larger steps.

## The Ruler & Grid dialog {#ruler-grid}

The Ruler & Grid dialog sets how the rulers and the grid of a page look. The settings belong to the page and are saved with the drawing. They never move a shape.

1. On the View tab, choose the small arrow at the corner of the Show group, [Ruler & Grid](ctl:RulerAndGridDialog). You can also choose **Grid**, **Grid Settings...** on the right-click menu of the drawing area.
2. Change what you need. Each setting has a Horizontal and a Vertical column, so the two directions can differ.
3. Choose **OK**.

| Setting | What it does |
|---|---|
| Subdivisions | How many tick marks a ruler shows: Fine, Normal or Coarse. |
| Ruler zero | Where a ruler reads 0, from the page's left edge, or up from its bottom edge. |
| Grid spacing | Fine, Normal and Coarse change the lines as you zoom. Fixed keeps them the same distance apart at every zoom. |
| Minimum spacing | The smallest gap between two lines. For a fixed grid it is the gap itself, and it must be more than 0. |
| Grid origin | Where the grid starts, from the page's left edge, or up from its bottom edge. |

A blank drawing starts with Fine grids, Fine rulers and every length at 0. Some templates start with a fixed grid. Lengths are shown in the page's units: type a number alone to use them, or add a unit such as in, mm or cm. Moving the ruler zero does not move the grid origin: set each one.

**OK** changes only the settings you changed, in one step that Undo takes back. The grid and the rulers are drawn again at once. A value the dialog cannot use, such as a negative spacing or a fixed grid with no spacing, is explained in the dialog, which stays open. **Cancel**, or [Escape](key:Escape), changes nothing.

A program sets the same values with [page.ruler_grid](cmd:page.ruler_grid), and reads them with [page.ruler_grid_settings](cmd:page.ruler_grid_settings).
