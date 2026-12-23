---
id: next-shape-formatting
title: Format the next shapes you draw
summary: With nothing selected, the Font, Paragraph and Shape Styles controls set the fill, line and text that the next shapes you draw take.
keywords: default formatting, next shape, new shape, nothing selected, bold, font size, fill colour, fill color, line colour, drawing tools, rectangle, undo
site: no
---
The Font, Paragraph and Shape Styles controls of the Home tab format the shapes you select. With nothing selected they still work: they set what the next shapes you draw take. A shape already on the page does not change.

## Set the formatting of the next shapes {#set}

1. Click an empty part of the page, or press Escape, so that nothing is selected.
2. On the Home tab, choose the formatting. For example, press [Bold](ctl:Bold), choose a colour from [Fill](ctl:FillColorGallery), and choose 18 in [Font Size](ctl:FontSize).
3. Draw a shape with a tool of [Drawing Tools](ctl:DrawingToolsMenu), such as the Rectangle.

The rectangle has the red fill, and the text you type in it is bold and 18 points.

While nothing is selected, the controls show what the next shape will be. The Font Size box shows the size it will have, and Bold shows pressed when its text will be bold. A press toggles from what the controls show, so a second press of Bold turns bold off again for the next shapes.

## What the controls set {#controls}

- From the Font group: the font, the size and its steps up and down, Bold, Italic, Underline, Strikethrough, Change Case and the font colour.
- From the Paragraph group: the alignments, Bullets, the indents, the reading direction and vertical text.
- From the Shape Styles group: the fill and the line, with the line's weight, dashes and arrows.

Rotate Text, Quick Styles, Effects and the Format Shape pane still need a shape selected.

## Undo {#undo}

Each press is one step of the undo list, named after its control: Bold, Fill Color, Font Size. Undo takes a press back, and the next shapes are drawn as they were before it.

## Which shapes take it {#which}

The shapes drawn with the tools of [Drawing Tools](ctl:DrawingToolsMenu) take it: Rectangle, Ellipse, Line, Freeform, Arc and Pencil. Shapes dropped from a stencil, pasted or inserted, and text boxes and connectors, do not take it: they keep the formatting they come with.

## Saving {#saving}

The formatting of the next shapes is saved with the drawing, in DiaCraft's own data in the file, and it is there again when you open the file in DiaCraft. This works in DiaCraft drawings (.diacraft), in .vsdx files and in .odg files. It adds no style to the drawing's list of styles.

From a script or an agent, use [document.next_format](cmd:document.next_format) to set it and [document.next_formatting](cmd:document.next_formatting) to read it. Neither opens a dialog.
