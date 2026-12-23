---
id: custom-patterns
title: Fill and line patterns from stencils
summary: Fill a shape with a tile from a pattern stencil, or draw a line with a line pattern, and how the patterns print and save.
keywords: pattern, fill pattern, hatch, tile, bricks, line pattern, custom pattern, texture, material, dash, stencil
site: no
---
Some stencils hold patterns instead of shapes. A fill pattern is a tile that fills a shape. A line pattern is a short piece of line that repeats along a line. While such a stencil is open, its patterns are listed at the end of the pattern lists of the Format Shape pane.

## Fill a shape with a pattern {#fill}

1. Open the stencil that holds the pattern, from More Shapes in the Shapes window.
2. Select the shapes to fill.
3. Open the Format Shape pane and choose **Pattern fill**.
4. Under the numbered patterns, choose a tile from the open stencil. Each tile shows the pattern's own drawing.

The pattern's tile is drawn with its own colours, and the shape's fill transparency fades it. What lies between the parts of the tile is not painted, so the page or the shapes behind show through.

A tile is copied into the drawing the first time you use it, and every shape that uses it shares that copy. The pattern is one undo step.

## How a fill pattern covers the shape {#cover}

Each pattern says how it covers a shape:

- **Repeated**: copies of the tile are laid side by side from the shape's lower-left corner. They move and turn with the shape.
- **Centred**: one copy sits in the middle of the shape.
- **Stretched**: one copy is stretched to fill the shape.

A pattern that **scales with the drawing** is measured in the drawing's own units, so on a plan at 1:50 a brick is a brick's size at 1:50. Any other pattern keeps its size on paper whatever the drawing's scale. Either way the tile is cut to the shape's outline.

## Draw a line with a line pattern {#line}

1. Select the line or the shape whose outline you want to change.
2. In the Format Shape pane, open **Dash type**.
3. Choose a line pattern from the end of the list.

Copies of the pattern run along the line from its start, each turned to the way the line runs, so they follow curves and corners. On a tiled pattern the last copy is cut where the line ends. A stretched pattern fits a whole number of copies to the line.

The pattern takes the line's colour, transparency and weight, so a colour you choose afterwards colours the pattern. To put a plain line back, choose **Solid** in **Dash type**.

## When a pattern is drawn plain {#plain}

DiaCraft draws a fill in its foreground colour, or a line solid, and says so in the list of what a picture left out, when:

- the drawing names a pattern that is not in it;
- the pattern is too complex, or its tile so small that it would need more than 10,000 copies in the part of the shape you see;
- a line pattern is of the annotated kind, which DiaCraft does not draw.

Zooming in on a very large shape can show the tiles that the whole page draws plain.

## Print, export and save {#save}

- Printing, PNG, SVG and PDF draw the same tiles as the window. SVG and PDF keep them as shapes, cut to the outline, and not as pictures.
- DiaCraft's own format and VSDX files keep the patterns, and the drawing shows them again when it is opened.
- In an OpenDocument drawing (`.odg`) a fill pattern is written as a picture of the tile that other programs show, and DiaCraft reads its own pattern back. A line pattern is written there as a solid line, and the save says so; DiaCraft keeps the pattern in its own data and shows it again.

To stop using a fill pattern, choose **Solid fill** or another pattern. A fill colour alone leaves the pattern in place. To stop using a line pattern, choose another row of **Dash type**. The pattern's tile stays in the drawing until no shape uses it and you delete it.
