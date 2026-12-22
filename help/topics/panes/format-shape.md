---
id: format-shape
title: Format shapes in the Format Shape pane
summary: The Format Shape pane sets the fill, the line, the effects and the alt text of the shapes selected, and shows each change on the page at once.
keywords: format shape, format pane, fill, line, gradient, pattern, transparency, weight, dash, arrows, rounding, compound, cap, effects, shadow, reflection, glow, soft edges, 3-d, alt text, f3
description: Use DiaCraft's Format Shape pane to set the fill, line, effects and alt text of the shapes you select, with each change shown on the page as you make it.
---
The Format Shape pane holds every setting of a shape's look in one place: its fill, its line, its effects and its alt text. It formats the shapes selected, and each change shows on the page at once.

## Open the pane {#open}

Select one or more shapes, then press [F3](key:F3) or choose **Format Shape** in a shape's right-click menu. With nothing selected, the pane says to select a shape.

The menus of the Home tab open it too:

- [Fill Options...](ctl:FillDialog) at the foot of the Fill menu;
- [Line Options...](ctl:LineDialog) at the foot of the Line menu;
- the Options rows of the Effects menu, which open it on their section.

The pane has three tabs along its top: **Fill & Line**, **Effects** and **Alt Text**. Choosing a tab changes nothing in the drawing.

## Fill & Line {#fill-line}

The tab has two sections, **Fill** and **Line**. Click a heading to fold its section or open it again. Both start open, and what you choose stays while DiaCraft runs. **Fill Options...**, **Line Options...**, **More Lines...** and **More Arrows...** open their own section and leave the other as it was.

Under **Fill**, choose **No fill**, **Solid fill**, **Gradient fill** or **Pattern fill**:

- A solid fill has a colour and a **Transparency**.
- A gradient has a kind, Linear, Radial, Rectangular or Path, and its stops, each with a colour, a position and a transparency. **Add stop** and **Remove stop** change them. **Rotate with shape** keeps the gradient turning with the shape.
- A linear gradient has a **Direction** list and an **Angle** box. The directions go from To the right, To the bottom right and so on round to To the top right. Another angle shows as Custom.
- A pattern has one of 24 patterns, such as Grid or Light speckle, with a colour for its marks and one for between them.

Under **Line**, choose **No line**, **Solid line** or **Gradient line**, then:

- The **Color** and the **Transparency**.
- **Width**, the line's weight in points. The buttons under the box make it thinner or thicker by a quarter point.
- **Compound type** (such as Double or Thick-thin), **Dash type** and **Cap type** (Round, Flat or Square).
- **Rounding presets**, six lengths for the corners: None, then 1/16, 1/8, 1/4, 3/8 and 1/2 inch, or 1, 2, 4, 6 and 10 mm on a metric page. **Rounding size** takes any length.
- **Begin Arrow type**, **Begin Arrow size**, **End Arrow type** and **End Arrow size**, with sizes from Very Small to Colossal.

A **Transparency** box, and the Position of a gradient stop, have a minus and a plus button under them. Each press changes the number by 1 and is one step of Undo. They stop at 0 and at 100. With several shapes that differ, the box is empty and the buttons are not shown.

The colour buttons open the same palettes as the Home tab, with **More Colors...** at their foot: see [Choose any colour with More Colors](topic:more-colors).

## Effects {#effects}

The tab has six sections: **Shadow**, **Reflection**, **Glow**, **Soft Edges**, **3-D Format** and **3-D Rotation**. Click a heading to open or close its section. Shadow, for example, holds Presets, Color, Transparency, Size, Blur, Angle and Distance. See [Shape effects](topic:shape-effects) for what each one does.

Which sections are open belongs to DiaCraft, not to the drawing. A new drawing keeps them as they are, and DiaCraft starts with Shadow open.

## Alt Text {#alt-text}

What a screen reader says in place of the shape: a short **Title** first, then a longer **Description**. Each takes at most 255 characters.

- A text the shape takes from its master shows in grey in the empty box, with a line that says where it comes from. Type to give the shape its own; **Use master's text** goes back to the master's.
- With several shapes selected, a box shows the text they share, or **(multiple values)** where they differ, and what you type goes to all of them.
- **Clear Alt Text** empties both texts of every shape selected.

A text is sent when you press [Enter](key:Enter) in the Title box or leave a box; [Esc](key:Escape) puts the old text back. The alt text of a page is on Page Setup's Alt Text tab: see [Set a page's size and printer paper](topic:page-setup#alt-text).

## Changes and undo {#undo}

Each change is one step that [Undo](cmd:edit.undo) takes back. A weight or a rounding you type goes to the shapes the box showed when you clicked it. A value out of range, such as a weight of nothing, is refused in words.

A shape whose format is protected, or on a locked layer, is left as it is: see [Lock and protect shapes](topic:locked-shapes#format).
