---
id: drawing-scales
title: Set a page's drawing scale
summary: Draw at a scale: choose no scale, a pre-defined scale of one of four families, or a custom scale, on the Drawing Scale tab of Page Setup.
keywords: drawing scale, scale, page setup, architectural, civil engineering, metric, mechanical engineering, custom scale, ratio, units, feet, millimetres, floor plan, plan, 1:100
site: no
---
A drawing scale lets a page stand for something larger or smaller than the paper, such as a room, a site or a machine part. At 1/4" = 1' 0", a quarter of an inch on the page stands for one foot. The rulers, the grid and the sizes of shapes are then given in the units of the drawing.

## Open the Drawing Scale tab

1. Show the page.
2. On the Design tab, choose [Page Setup](ctl:PageSetupDialog).
3. Choose the **Drawing Scale** tab.

Each page has its own scale. A background page is set up on its own: show it, then open Page Setup.

## Choose a scale {#choose}

The tab has three choices, one under the other.

- **No scale (1:1)**: a length on the page is the same length in the drawing. A new drawing starts with no scale.
- **Pre-defined scale**: choose a family in the first box, then a scale of that family in the second box. Choosing a family puts its first scale in the second box, so you can choose OK at once or pick another scale of the family.
- **Custom scale**: type a length on paper and the length it stands for, and choose the unit of each. A custom ratio that one of the listed scales has shows as that scale the next time you open the tab.

The boxes of a choice you have not made are greyed.

### The families {#families}

| Family | Scales | First scale |
|---|---|---|
| Architectural | a length in inches to one foot, from 3/32" to 3", then 1' to one foot | 3/32" = 1' 0" |
| Civil Engineering | 1" = 1", then one inch to 10 feet and on in steps of 10 to 100 feet | 1" = 1" |
| Metric | 1 : 1000 down to 1 : 1, then 10 : 1, 20 : 1 and 50 : 1 | 1 : 1000 |
| Mechanical Engineering | 1/32 : 1 up to 10 : 1 | 1/32 : 1 |

When you choose Pre-defined scale on a page that has no scale, or a custom one, the boxes show Metric and 1 : 1000, whatever units the page uses.

While Pre-defined scale is chosen, the greyed Custom scale boxes show the scale you chose, such as 1 mm on paper = 1 m in the drawing. Cancel keeps the scale the page had, a custom one too.

## Give the page's size in the drawing {#page-size}

Under the scale, **Page size (in measurement units)** shows how big the page is in the drawing. It gives the width and height at the scale, in the units the page measures in. At 1/4" = 1' 0", a page of 8.5 by 11 inches is 34 by 44 feet.

To make the page as big as what you draw, type its real size in the two boxes. A number with no unit is in the units the box shows. The page then has a custom size, which the Page Size tab shows.

- At 1/4" = 1' 0", typing 144 ft and 96 ft makes a page of 36 by 24 inches on paper.
- At 1 : 25, typing 7425 mm and 5250 mm makes a page of 297 by 210 mm.

The boxes are greyed under **No scale (1:1)**. They follow a scale or a size you choose on the other tabs. A length a box cannot read goes back to the page's size when you leave the box.

The preview at the side shows the drawing page on its printer paper ([the preview](topic:page-setup#preview)).

## Apply the scale

Choose OK, or **Apply** to keep the dialog open. The dialog sends what you changed on every tab as one step, so [Cmd+Z](key:Cmd+Z) takes it back. Cancel or [Escape](key:Escape) closes the dialog and changes nothing more. If you choose a family and then come back to the scale the page already has, OK changes nothing.

A new scale keeps the page's size on paper. A page of 11 by 8.5 inches stays that size, and at 1/4" = 1' 0" it holds 44 by 34 feet. The shapes already on the page keep their size on paper.

## From a program

A program or a script sets a scale with [page.scale](cmd:page.scale), by the id of a listed scale or by two lengths and their units. It reads the page's scale with [page.setup](cmd:page.setup).
