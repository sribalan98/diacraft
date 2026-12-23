---
id: export-a-drawing
title: Export a drawing
summary: Write a page as a PNG, SVG or PDF file, or the drawing as a web page, a presentation or another format, without changing the drawing.
keywords: export, picture, image, png, svg, pdf, vector, web page, html, htm, presentation, pptx, slides, drawio, excalidraw, share, publish, resolution, dpi, transparent, outlines, open in browser, shape data, hidden page
aliases: export-a-picture, export-a-presentation, export-a-web-page
description: Export a DiaCraft page as a PNG, SVG or PDF file, or the whole drawing as a web page or a presentation. The drawing and its own file stay as they were.
---
Export writes a copy of your drawing for people who do not use DiaCraft: a picture, a web page or the slides of a presentation. The drawing, its file and its unsaved changes stay as they were.

## Export {#export}

1. Show the page you want to export.
2. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
3. In the Export dialog, choose a type, give a name, and choose **Save**.

A name typed with no ending is saved as a PNG picture. While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name.

## The types {#types}

| Type | What you get |
|---|---|
| PNG image (.png) | A picture of the page on view, at 96 pixels to the inch of paper, on white paper. |
| SVG drawing (.svg) | The page on view as lines and shapes that stay sharp at any size. Each shape keeps its alt text. |
| PDF document (.pdf) | The page on view at its size, as lines and shapes. Shadows, glows and other effects are drawn. |
| Web page (.html) | Every page as one web page, with working links and shape data. See [Web page](#web-page). |
| Presentation (.pptx) | Every page as a wide slide, with the page's name as its title. See [Presentation](#presentation). |
| The `.drawio` types | The whole drawing as a diagram, alone or inside an SVG or PNG picture. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams#export). |
| The Excalidraw types | The page on view as an Excalidraw scene, alone or inside a PNG or SVG picture. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes#export). |

In an SVG or a PDF, letters are text where the font allows it, so you can select and search them. The SVG keeps the page's alt text too.

A picture shows one page, the page on view, whole. To export another page, show it first.

## When something is left out {#left-out}

A few things cannot always be drawn exactly, such as an EMF or WMF picture that DiaCraft cannot read in full. The message then says how many kinds of things on the page were left out or drawn approximately. The status bar's notes say what the drawing area cannot show either: see [Troubleshooting](topic:troubleshooting#looks).

## Replace a file {#replace}

When the name you chose is a file that is there already, the Export dialog asks before it replaces it. If DiaCraft adds the ending to a name you typed and a file of that name is there, DiaCraft asks: **Replace** or **Cancel**.

If an export cannot be written, the message says why. A file that was there stays as it was.

## Web page {#web-page}

A web page is one file that opens in any browser. Each page is a section with its name, the shapes keep their links, and the file needs nothing else: no script, no folder of pictures, nothing fetched from anywhere.

1. In the Export dialog, choose **Web page (.html)** and give a name. A name that ends in .html or .htm is a web page.
2. On the **Save as Web Page** card, choose what to publish, then choose **OK**. **Cancel** writes nothing.

On the desktop, with **Open in browser after saving** ticked, the page then opens in your web browser. If the browser cannot be started, the window says so, and the file stays where you saved it.

### The card {#card}

| Choice | What it does |
|---|---|
| **All**, **Current page**, **From** and **To** | Which pages go in the file. All is every page but the background pages. From and To take the page tabs' numbers. |
| **Page title** | The title of the page and its first heading. It starts as the drawing's name. |
| **Include shape data** | A closed **Shape data** table under each page that has shape data to show. Ticked at first. |
| **As text**, **As outlines** | As text, the letters stay text you can select and find. As outlines, they look the same on any computer. |
| **Open in browser after saving** | The desktop only. Ticked at first. |

The card keeps your choices, except the title, until you close DiaCraft.

### What is in the web page {#what}

- A heading with the title and, when there is more than one page, a list of links to the pages.
- Each page as a picture that shrinks to fit the window, with its background pages behind it. The alt text of the page and its shapes stays for screen readers.
- Links. A shape's default link works with a click when it goes to a web, FTP or mail address, a page of this drawing or a shape of it. Any other address is left out. See [Add hyperlinks](topic:add-hyperlinks).
- Under each page, the closed Shape data table with the shape, the label and the value of each row that is shown. Hidden rows, and the shapes on hidden layers, are left out.

The page has no reports, no search box, no style sheet of your own and no other picture formats, and a click on a shape shows no details. The browser's own Find searches the text and the table.

## Presentation {#presentation}

A presentation is a .pptx file that presentation programs open. Choose **Presentation (.pptx)** in the Export dialog.

- **One slide for each page**, in the order of the page tabs, whichever page is on view. A page with nothing on it has a slide too.
- **The title** is the page's name. A long name is set smaller, so that it fits above the picture.
- **The picture** is the page on white paper, as large as fits under the title and never stretched. Its background pages are drawn behind it, and have no slides of their own.
- **The alt text** of the picture is the page's alt text, or its name when it has none. See [Alt Text](topic:page-setup#alt-text).
- **A page marked hidden** by the `UIVisibility` cell of its ShapeSheet has a hidden slide, which a slide show skips. The window names such pages when it is done.

Each slide is a picture: its shapes, links and shape data cannot be used in the presentation program. Keep the drawing to make changes, and export it again. DiaCraft writes presentations and does not open them.

The presentation holds the drawing's document properties. They are its title, subject, author, last editor, manager, company, category, keywords, comments, dates and custom properties. A few kinds of custom property have no place in it, and the window says how many were left out.

> Read the properties before you send the file to other people. See [Edit the drawing's properties](topic:reopen-drawings#properties).

## Print to a PDF {#pdf}

A PDF made by Export holds the page at its own size, on one sheet. To get what a printer would put on paper, sheet by sheet, use Print and choose **Save as PDF** as the printer. See [Print a drawing](topic:print-a-drawing#printer).

## From the command line {#command-line}

The window exports at one size and on white paper. The command line takes more choices:

- the page, by its number;
- the pixels to the inch of a PNG;
- letters as outlines in an SVG or a PDF;
- no white paper under the drawing.

It writes the same web pages and presentations, of every page or of one.

```sh
diacraft-cli export plan.diacraft --page 2 --dpi 300 --out plan-page2.png
diacraft-cli export plan.diacraft --text outlines --transparent --out plan.svg
diacraft-cli export plan.diacraft --out plan.html
diacraft-cli export plan.diacraft --page 2 --out page2.pptx
```

See [Run DiaCraft from the command line](topic:use-diacraft-cli#export) and [Convert drawings from the command line](topic:command-line#export-a-page).

In the browser version, the file is written where you choose, or downloaded. The web page card has no tick for opening it. See [Files in the browser version](topic:files-in-the-browser#export).
