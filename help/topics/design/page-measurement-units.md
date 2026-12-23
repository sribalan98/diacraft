---
id: page-measurement-units
title: Choose the units a page measures in
summary: Show a page's rulers, sizes and positions in inches, feet and inches, millimetres, points, days or another of twenty units, without changing its scale.
keywords: units, measurement units, measure, inches, feet, millimeters, metric, points, picas, ciceros, didots, weeks, days, hours, ruler, size and position, timeline, gantt
site: no
---
Each page has measurement units. The rulers count in them, the Size & Position pane shows and takes lengths in them, and so do the labels of the snap marks and the status bar. Choosing other units changes how lengths read. It changes no shape and not the drawing scale.

## Choose the units

1. Show the page.
2. Open Page Setup on its Page Properties tab: on the Design tab choose the Page Setup group's launcher, or use [window.pageSetup](cmd:window.pageSetup).
3. Open the Measurement units list and choose a unit.
4. Choose OK. Choose Cancel, or press [Escape](key:Escape), to keep the units the page has.

The change is one step that [Cmd+Z](key:Cmd+Z) takes back. A script sets the units with [page.units](cmd:page.units), which takes a unit's name or its code.

## The twenty units

| Units | Shown as |
|---|---|
| Inches, Inches (decimal) | `2.5 in` |
| Feet and Inches | `3 ft. 6 in.` |
| Feet (decimal), Yards | `1.5 ft`, `0.5 yd` |
| Miles, Miles (decimal) | `0.5 mi` |
| Millimeters, Centimeters, Meters, Kilometers | `25.4 mm`, `2.54 cm`, `1 m`, `1 km` |
| Picas, Points, Ciceros, Didots | `6 p`, `72 pt`, `2 c`, `10 d` |
| Weeks, Days, Hours, Minutes, Seconds | `2 ew.`, `1.5 ed.`, `24 eh.`, `720 em.`, `30 es.` |

The grid of a page in Inches or Miles is divided in halves, and its rulers count in eighths; in the decimal forms both count in tenths. A new US drawing, and every US template, is in Inches. A drawing you open keeps the units it was saved with.

## Typing a length

A number with no unit is in the page's units: on a page in Feet and Inches, it is feet. You can always write a unit, such as `2 cm` or `1 ft. 5 in.`, and add or subtract lengths.

## Units of time

The units of time are for timelines and schedules. On such a page a drawing inch stands for one day. A shape 14 inches wide on a page in Weeks is 2 weeks wide, and the ruler marks days, hours or weeks along the page. You can type `3 days` or `12 hours` on such a page.

## Units and the drawing scale

The Drawing Scale tab sets how a length on paper stands for a length in the drawing. A scale chosen there gives the page the units of that scale, and the Measurement units list shows them. Units you choose in the list are applied after the scale, so they win.

A page keeps its units in the file: a DiaCraft drawing, a `.vsdx` drawing and an `.odg` drawing all keep them.

## Limits

A field in a shape's text that shows a length with no unit of its own shows inches.
