---
id: org-chart-styles
title: Organization chart styles
summary: Put one of twelve styles on every position of an organization chart, keep the names, links and pictures, and go back to the default look.
keywords: org chart, organization chart, organisation chart, style, card, family, change style, position, hierarchy, photo, portrait, reporting
site: no
---
A style changes how the positions of a chart look. It does not change who reports to whom, the names, the data or the places of the shapes. DiaCraft has twelve styles and the default look.

## Change the style

1. Show the page that holds the chart. The Org Chart tab shows while the drawing holds a position.
2. On the Org Chart tab, choose [Card Styles](ctl:OrgChartCardStyles).
3. Choose a style. The style that the chart wears has a mark.

The style goes on every position of the page and on the lines that join them. One [Cmd+Z](key:Cmd+Z) takes it back. Use the arrow keys to walk through the styles and press [Enter](key:Enter) to apply the one that has the outline.

## Go back to the default look

Choose **Default** at the top of the gallery. The positions look as they did before the first style. If you changed the format of a card after you chose a style, a new style or the default replaces your change. A text size that you set yourself is the exception: it stays.

## Names, pictures and sizes

- The name and the title of a position stay the shape's data. Type them in the Shape Data window or give them to a program.
- A style makes the name and the title 8.25 points, or smaller, down to 5 points, where a card needs that to hold its words whole. A larger card does not get larger words. A size that you set yourself stays.
- A very long name that no card holds is broken within a word or drawn past the card. Nothing is cut. Make the card larger, shorten the text, or set a size yourself.
- The sizes are chosen when you choose the style. If you rename a position or resize a card, choose the style again.
- A picture on a position stays. Some styles have a place for it: Shell Locket, Pebble Ledge, Estuary Pair, Quay Badge and Salt Pillar. The other styles keep the picture and do not show it, and the status bar says so.
- Reed Post makes a wide card tall. It makes the card a quarter higher and as wide as it was high, in the same place. The next style gives the size back, unless you changed the size yourself.
- A position that you add to a styled chart has the default look. Choose the style again to put it on the new position.
- A position can be a group of shapes: a card, bands and a picture frame. A style draws the card on the group and hides the bands of the old look. It moves the picture frame into the style's place for a picture.
- The default gives every part of a group back as it was. A position of more than 16 parts does not take a style.
- Click a position that is a group once to select the whole position. Click it again to select the part under the pointer, and once more for a part inside that part, such as the name inside its band.
- The Org Chart tab works on the position whichever is selected. Right-click the position while it is selected whole to see its own commands.
- A Vacancy has a picture frame of no size. A picture that you put on it is kept and not shown, and the status bar says so.

## When a style is refused

A style is not applied at all when a position, a part of one or a line has one of these:

- it is on a locked layer;
- its format is protected;
- it holds a protected cell.

It is also not applied if it would replace a fill gradient of more than 256 stops. A message names the shape, and the position for a part. Unlock the layer, or remove the protection, and choose the style again.

## What a saved file keeps

- A DiaCraft drawing, a `.vsdx` drawing and an `.odg` drawing keep the style and the pictures, and you can change the style again.
- In a drawing that you opened from an `.odg`, a picture that you add to a position, change or delete cannot be saved into an `.odg`. A message says so and the file is not changed. Use Save As to save the drawing as a DiaCraft drawing or as `.vsdx`.
- In a chart made with DiaCraft 0.2.5 or earlier, each position is one shape. An `.odg` cannot hold such a position with a picture. Delete the picture, or save the drawing as a DiaCraft drawing or as `.vsdx`.

A program or a script can use [orgchart.change_style](cmd:orgchart.change_style), and [orgchart.styles](cmd:orgchart.styles) lists the styles.
