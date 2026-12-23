---
id: layers
title: Put shapes on layers
summary: Use a page's layers to show, hide, lock, print or colour groups of shapes together, and put shapes on them with Assign to Layer.
keywords: layers, layer, assign to layer, layer properties, new layer, rename layer, remove layer, unreferenced, hide, show, visible, lock, print, active, snap, glue, colour, color, transparency, group member layers, overlay
aliases: layer-properties
description: Put shapes on a page's layers in DiaCraft, then show or hide, lock, print or colour all the shapes of a layer at once from Home, Editing, Layers.
---
A layer is a named set of shapes on a page, such as walls, furniture and wiring on a floor plan. The shapes of a layer can be hidden, locked or left off the printout together, while the rest of the page stays as it is.

Each page has layers of its own, and a shape can be on several layers or on none.

Some stencils put the shapes you drop on layers of their own: the page gets those layers the first time. Both dialogs below are on the Home tab, in the Editing group, under [Layers](ctl:LayersMenu).

## Put shapes on a layer {#assign}

1. Select the shapes.
2. Choose [Assign to Layer](ctl:LayerDialog). The dialog is titled **Layer**, and the list **On layer(s):** has a box for each layer of the page.
3. Tick the layers the shapes should be on, and clear the others.
4. Choose **OK**.

- A tick means every shape selected is on the layer, an empty box none, and a dash only some. A box with a dash that you leave alone changes nothing.
- **All** and **None** tick or clear every box. They are greyed while the list is empty.
- **New...** opens [New Layer](#new), and the layer it names is ticked. On a page with no layer, New Layer opens at once.
- A locked layer's box is greyed, since a locked layer takes no new shapes.
- **Preserve group member layers**, ticked, changes only a group's own layers. Clear it to put the shapes inside the group on its layers too.

**OK** makes all the changes in one step of Undo, and **Cancel** or [Esc](key:Escape) makes none.

## Set what a layer does {#properties}

[Layer Properties](ctl:LayerPropertiesDialog) lists the layers of the page on view, one row each:

| Column | When it is ticked |
|---|---|
| **Name** and **#** | The layer's name, and how many shapes are on it. |
| **Visible** | The layer's shapes are drawn. A shape is hidden only when every layer it is on is hidden. |
| **Print** | The layer's shapes print. |
| **Active** | New shapes you draw, drop or connect go on this layer. |
| **Lock** | The layer's shapes cannot be selected, moved or changed, and no new shape joins the layer. |
| **Snap**, **Glue** | Other shapes snap to the layer's shapes, and connectors glue to them. |
| **Color** | The layer's shapes are drawn in the layer's colour, at its transparency. |

A locked layer cannot be active: ticking **Lock** clears **Active**, and the Active box of a locked row is greyed.

Under the list:

- **New...** opens [New Layer](#new). **Rename...** lets you type over the selected row's name, until you press [Enter](key:Enter).
- **Remove** takes the selected layer away. When shapes are on it, DiaCraft asks first: **Delete the layer and its shapes**, **Delete the layer, keep the shapes** or **Cancel**.
- **Layer color** is a row of sixteen swatches and **None**, for the selected layer. Ticking **Color** gives the layer the swatch last chosen. **Transparency** sets how much of the colour shows, from 0 to 100 percent.
- **Remove unreferenced layers** takes away, on **OK**, every layer of the page that no shape is on.

Nothing changes until **Apply** or **OK**, which make all your changes as one step that [Undo](cmd:edit.undo) takes back. **Apply** is greyed until you change something, and keeps the dialog open. **Cancel** or [Esc](key:Escape) changes nothing.

## New Layer {#new}

**New...** in either dialog opens **New Layer**. Type a name in **Layer name** and choose **OK**, or press [Enter](key:Enter). The layer joins the list of the dialog under it, and that dialog makes it with its own **OK** or **Apply**.

A name that is empty, the name of another layer of the page, or a name DiaCraft keeps for its own use is refused in words. The dialog stays open. **Cancel** or [Esc](key:Escape) adds nothing. Rename refuses the same names.

## What a locked or hidden layer does {#effects}

- A click, a box dragged round shapes and Select All pass over a shape on a locked layer, and over one that is only on hidden layers.
- A command refuses to change a shape on a locked layer, and says which layer to unlock. See [Lock and protect shapes](topic:locked-shapes).
- A group with a shape on a locked layer inside it is not deleted or ungrouped.
- A connector on a locked layer keeps its route when the shapes it joins move.

**Select by Type** can select the shapes of chosen layers: see [Select shapes by type, role or layer](topic:select-by-type).

A drawing keeps its layers when you save it as a .diacraft, .vsdx or .odg file.

A shape's right-click menu has no Assign to Layer, and a layer's colour has no other colour box than the swatches.
