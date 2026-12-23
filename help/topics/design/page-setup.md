---
id: page-setup
title: Set a page's size and printer paper
summary: Each tab of Page Setup: the page's size and paper, its drawing scale, name and type, connector routing and line jumps, and alt text, with a preview.
keywords: page setup, page size, paper, printer paper, letter, a4, ansi, custom size, orientation, landscape, portrait, auto size, preview, print zoom, fit to drawing, margins, drawing scale, page properties, background page, layout and routing, routing, line jumps, spacing, alt text, units
aliases: page-setup-dialog
description: Set a page's size, printer paper, drawing scale, name, connector routing and alt text in DiaCraft's Page Setup dialog, and fit a page to its drawing.
---
Page Setup holds the settings of the page on view: its paper, size and scale, its name and type, its connectors' routing and its alt text. Each page has its own settings. A background page is set up on its own: show it, then open Page Setup.

## Open Page Setup {#open}

- On the Design tab, choose [Page Setup](ctl:PageSetupDialog), the launcher of the Page Setup group, or **Page Setup...** in a page tab's menu.
- [More Page Sizes...](ctl:MorePageSizes) and [Shift+F5](key:Shift+F5) open it on Page Size.
- [Layout & Routing](ctl:PageSetupLayoutAndRoutingDialog), the launcher of the Layout group, opens it on Layout and Routing.
- [Background Page...](ctl:BackgroundPageInsert) opens it on Page Properties for a new background page, made only when you choose **OK**.

Nothing changes until **OK** or **Apply**. **OK** applies the changes of every tab as one step that [Undo](cmd:edit.undo) takes back, and closes the dialog. **Apply** does the same and keeps the dialog open. It is greyed until you change something. **Cancel** or [Esc](key:Escape) changes nothing more: what **Apply** sent stays.

## Choose the page's size {#size}

The Page Size tab has five choices, one under the other.

- **Let DiaCraft expand the page as needed**: the page grows when you put a shape past its edge. It grows by as much as one more sheet of its paper prints, the paper less two margins, so that it keeps to whole sheets. This is [Auto Size](ctl:AutoSizePage).
- **Pre-defined size**: choose a family in the first box, then a size in the second. A family you choose picks its smallest size.
- **Custom size**: type a width and a height, such as 210 mm. See [Units](#units).
- **Same as printer paper size**: the page takes the size of its paper, held the way the paper is held.
- **Size to fit drawing contents**: the page takes the size of its shapes, with the page's margins round them. See [Fit the page to its drawing](#fit). This choice is greyed on a page with no shapes.

Choosing a size turns Auto Size off. The width and height boxes show the size your choice gives the page. They are greyed until you choose **Custom size**.

**Page orientation** turns the page upright (Portrait) or on its side (Landscape). It is greyed under the first, fourth and fifth choices, where the page, the paper or the shapes decide.

### Units {#units}

The Custom size boxes are in the page's measurement unit when that is inches, millimeters, centimeters, points, picas, ciceros or didots. Otherwise they are in inches on a page measured in feet, yards or miles, and in millimeters on a page measured in meters or kilometers.

A number with no unit is in that unit, so 250 on a metric page is 250 mm. To use another unit, type it after the number: 10 in, 250 mm or 25 cm. A width above the height chooses Landscape at once.

### The families {#families}

| Family | Sizes |
|---|---|
| Standard | Letter, Legal, Tabloid, Folio, Executive and Statement |
| Metric (ISO) | A0 to A6 |
| JIS | B4 and B5 |
| ANSI Engineering | A to E |
| ANSI Architectural | 9 by 12 inches up to 36 by 48 inches |

The second box writes each size width first while the page is upright, and height first while it is on its side. When you open the tab, it shows the family and the size of the page. A page whose size is in no family opens on Custom size, and a page that grows by itself on the first choice.

A size that is also a paper, such as Letter or A4, sets the printer paper too, so the page prints on one sheet of it.

## Resize with the pointer {#drag}

With the Pointer Tool active, hold Ctrl, or Command on a Mac, and point at a page edge or corner. When the resize cursor appears, drag to change the page's size. The preview shows its width and height in the unit of the Custom size boxes.

Release to keep the size and turn Auto Size off, or press [Esc](key:Escape) to cancel.

- The opposite edge stays put. Dragging the left or bottom edge moves the page's origin without moving the shapes on screen.
- Undo puts back the size and the Auto Size setting.
- A shape that lies across the edge keeps the press: Ctrl and a drag from the shape copies the shape. The handles of the selected shapes keep it too.

## Fit the page to its drawing {#fit}

On the Design tab, choose [Size](ctl:PageSize), then [Fit to Drawing](ctl:PageFitToDrawing). Or choose **Size to fit drawing contents** on the Page Size tab.

- The page takes the size of the box round the shapes it shows, with the widths of their lines. Guides, and shapes on hidden layers, do not count.
- The page's print margins are kept as white space round the shapes. A new drawing's margins are a quarter of an inch (6.35 mm).
- The shapes move together so that they sit inside the margins. Connectors keep their routes and stay glued.
- Auto Size turns off, so the page keeps the size it was given.
- A background page is not changed. To fit it to its own shapes, show it and fit it.

It is one step that Undo takes back. On a page with no shapes nothing changes, and the status bar says so.

## Choose the printer paper {#paper}

On the Print Setup tab, choose a paper under **Printer paper**, and **Portrait** or **Landscape** under **Paper is held**. The page keeps its own size. A page that names no paper prints on Letter. A page that names a paper the list does not hold, such as A2 or an envelope, prints on a sheet of that size.

The print zoom, the margins, the centring and **Print grid lines** show what the page holds. They are greyed: the dialog does not change them.

## The preview {#preview}

The Print Setup, Page Size and Drawing Scale tabs show a preview: the printer paper, with the page on it at the size it prints. A page larger than the paper takes several sheets, which share a band as wide as the two margins. Lines show where the next sheet begins.

The preview follows your choices before you choose **OK**.

Under it, three lines say what the page will be after **OK**. On a scaled page they give the size on paper.

- **Printer paper**: the paper, its size and the way it is held.
- **Drawing page**: the page's size on paper and the way it is held.
- **Print zoom**: None when the page prints at its own size, else the zoom or the sheets it is fitted to.

## Drawing Scale {#drawing-scale}

Choose **No scale (1:1)**, **Pre-defined scale** with a family and a scale, or **Custom scale**. A custom scale is a length on paper and the length in the drawing it stands for, each with its unit.

**Page size (in measurement units)** shows the page's width and height at that scale, and is greyed under No scale. A new scale keeps the page's size on paper, and the shapes stay as they are. See [Set a page's drawing scale](topic:drawing-scales).

## Page Properties {#page-properties}

- **Name**: the name the page tab shows, kept as you type it.
- **Type**: **Foreground** or **Background**. A drawing keeps one page that is not a background.
- **Background**: the background page shown behind this page's shapes, or **None**. See [Page backgrounds, borders and titles](topic:page-backgrounds-and-borders#add-a-background-page).
- **Measurement units**: the units of the rulers, Size & Position and the page's measurements. They do not change the scale. See [Choose the units a page measures in](topic:page-measurement-units).

**Open page in new window** is greyed: DiaCraft shows a drawing in one window.

## Layout and Routing {#layout-and-routing}

**Routing** sets how the page's connectors run. A new style routes again the connectors that follow the page.

- **Style**, such as Right Angle, Straight, Flowchart or Tree, and **Direction** for the styles that have one.
- **Separate** and **Overlap**: which lines may run apart or on top of one another.
- **Appearance**: **Straight** or **Curved**.

**Line jumps** sets where one line hops over another. Its boxes are **Add line jumps to**, such as Horizontal Lines or None, the **Line jump style**, and a **Vertical size** and **Horizontal size** from 0 to 10. The styles are Arc, Gap, Square and 2 to 7 Sides. See [Connector styles and line jumps](topic:connectors-and-line-jumps#jumps).

Under **Other**, **Enable connector splitting** lets a shape dropped onto a connector split it in two: see [Drop a shape on a connector to split it](topic:connector-splitting#off). **Move other shapes away on drop** is kept with the page, but DiaCraft does not move shapes aside.

The picture beside the lists routes a connector round a shape with your choices, so you can see a style before **OK**.

### The Spacing dialog {#spacing}

**Spacing...** opens **Layout and Routing Spacing**. It has a **Horizontal** and a **Vertical** length for each of **Space between shapes**, **Connector to connector**, **Average shape size** and **Connector to shape**. The lengths are on paper. **Defaults** fills in DiaCraft's own values. Its **OK** keeps the lengths for Page Setup, whose **OK** applies them.

## Alt Text {#alt-text}

A **Title** and a **Description** for the page: what a screen reader says in place of the page. Each takes at most 255 characters, and a count under the Title says how many it holds. For the alt text of shapes, see [Format shapes in the Format Shape pane](topic:format-shape#alt-text).

## From a program {#program}

A program sets the size with [page.size](cmd:page.size), the paper with [page.paper](cmd:page.paper), the way the page is held with [page.orientation](cmd:page.orientation) and Auto Size with [page.auto_size](cmd:page.auto_size). It fits the page to its shapes with [page.fit_to_drawing](cmd:page.fit_to_drawing), and reads all of it with [page.setup](cmd:page.setup).
