---
id: hand-drawn
title: Draw a whole drawing as if by hand
summary: Switch the hand-drawn sketch look on or off for every page of a drawing, with one command and one undo step.
keywords: hand-drawn, hand drawn, sketch, sketched, rough, pencil, whiteboard, wobbly, look, style, design
site: no
---
DiaCraft can draw lines and fills as if by hand. The switch acts on the whole drawing: every page, and the shapes you add later. The look is DiaCraft's own.

The ribbon has no button for it. Run the command from a program that drives DiaCraft: the command line, the control channel or the MCP server. For the sketch of single shapes, see [Shape effects](topic:shape-effects#sketch).

## With a command

[Hand-Drawn](cmd:document.sketch) takes `on`, `true` or `false`. It is one undo step.

With `true` it can also take these values:

- `amount`, from 0 to 25: the curve of the sketch.
- `line` and `fill`, from 0 to 100: how far the line and the fill wander.
- `weight`, from 0 to 50 points: what a sketched line adds to its weight.

## What keeps its own setting

The command changes the styles of the drawing, not its shapes. A shape whose sketch is set on the shape itself, or on its master, keeps it, and the status bar says how many shapes do.

The shapes of a page background are drawn by hand too. The sheet that fills the page stays straight, so it still covers the page to its edges, and [Sketch Paper](topic:page-backgrounds-and-borders) keeps its own look. In a drawing of an earlier version, apply the design again to have its background drawn by hand too.
