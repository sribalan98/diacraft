---
id: callouts
title: Callouts and callout designs
summary: Add a callout from Insert, Callout, tie it to a shape, type in it, and choose a basic tile or one of 18 decorative designs.
keywords: callout, annotation, note, label, leader, speech bubble, tag, pointer, bracket, flag
site: no
---
A callout is a short note that can point at a shape. It moves with the shape it points at and is deleted with it.

## Add a callout {#add}

1. Select the shape the callout is about, or select nothing.
2. On the Insert tab, choose [Callout](ctl:CalloutGallery).
3. Choose a tile. The 14 tiles at the top take the page's theme. The 18 tiles under **Decorative** keep their own colours. Rest the pointer on a tile to [see the callout on the page](topic:align-and-space-shapes#preview).

With a shape selected the callout is added beside it and points at it. With nothing selected it appears in the middle of the view and points at nothing. Adding a callout is one step that [Cmd+Z](key:Cmd+Z) takes back.

A callout of one of the 14 basic tiles goes on the layer **Callout**, which is made when the page has none. A connector glues to the whole of it, as it has no connection point. A locked layer takes no new callout.

The tile of the callout you have selected is marked. Choosing a tile always adds a new callout and never changes the one selected.

With the gallery open, [Up](key:Up) and [Down](key:Down) move from tile to tile, and [Enter](key:Enter) chooses the tile that has the keyboard's ring. A tile list longer than the window scrolls.

## Point it at a shape, or let it go {#tie}

- Select the callout. A yellow handle shows at the end of its pointer.
- Drag the handle onto a shape to point the callout at it, or onto bare page to let it go.
- A moved shape takes its callouts with it, and the end of each stays at the shape's edge.
- Salt Bracket, Folded Husk, Pearl Slip and Crease Flag draw no pointer. Their handle still points them at a shape, and they follow it.

## Data callouts {#data}

A data callout shows the shape data of the shape it points at. Custom callout 1, 2 and 3 are in the **Callouts** stencil, which More Shapes lists under **Drawing Aids**.

1. Drag a Custom callout from the stencil onto the page.
2. Drag its yellow handle onto the shape it is about.
3. Right-click the callout and choose **Configure Callout...**.
4. Tick the rows the callout shows. Clear **Show labels** to show the values alone, or change what stands between a label and its value. Choose **OK**.

The callout shows one line for each row, in the order you ticked them, and follows a change of the shape's data. A program or a script uses [callout.fields](cmd:callout.fields), which opens no dialog.

## Type and resize {#edit}

- Double-click a callout to type in it, then press [Escape](key:Escape).
- Drag its handles to resize it. The figure is drawn again in the new box. Anchors, rounded corners that have a fixed size and line widths keep their size.
- A design with more than one colour is a group of shapes. A second click on the selected callout selects one part, so that you can change its colour on the Home tab.

## What a saved file keeps {#files}

A DiaCraft drawing, a `.vsdx` drawing and an `.odg` drawing keep a callout, its text and its link to the shape. An `.odg` drawing that you opened saves a callout that points at a shape the file already held. The file keeps the shape's number, so the callout still points at that shape when you open the file again.

A program or a script can add a callout with [callout.insert](cmd:callout.insert). For a decorative group, [callout.list](cmd:callout.list) identifies the member holding its words in `text_shape`. Give that member’s id to [shape.set_text](cmd:shape.set_text) to edit the label.

## Limits

A callout cannot point at a shape inside a group. When you put a shape into a group, its callouts let go of it, and their pointers end where they were.
