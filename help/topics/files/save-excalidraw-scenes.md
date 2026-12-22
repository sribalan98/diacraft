---
id: save-excalidraw-scenes
title: Save a page as an Excalidraw scene
summary: Save or export one page as an .excalidraw scene, alone or inside a PNG or SVG picture, copy shapes as Excalidraw, and read what the file could not keep.
keywords: excalidraw, scene, save, save as, export, copy, clipboard, convert, png, svg, picture, page, summary, json
site: no
---
DiaCraft writes one page of a drawing as an Excalidraw scene: its rectangles, ellipses and diamonds, texts, connectors and their glue, groups, pictures, colours and links. Open the file in Excalidraw or in DiaCraft.

A scene has no pages. Save the drawing as a `.diacraft` file too when it has more than one.

## Save As {#save-as}

1. Go to the page you want.
2. Choose [Save As](cmd:file.save_as).
3. Choose the type **Excalidraw scene**. It comes after the `.drawio` types.
4. Give a name and save.

The file becomes the drawing's own, and [Save](cmd:file.save) writes the same page into it again, whichever page is on view. If you delete that page, Save writes the first page.

While the drawing has a page that the file does not hold, the drawing stays unsaved. DiaCraft asks before it closes such a drawing, and you can save it as another type of file to keep every page.

A stencil is not offered this type. If the drawing holds a macro project, DiaCraft asks before it saves, since the file cannot hold one.

A drawing you opened from a scene is a new drawing with no file. Save offers the Excalidraw type first for it. The shapes that came from the scene keep their identity in the file. They do not keep the hand-drawn look: DiaCraft writes clean lines and plain fills.

## Export a copy {#export}

1. Go to the page you want.
2. Choose [Export](cmd:file.export), in the File view or on the View tab.
3. Choose one of the three types:
  - **Excalidraw scene** writes the scene alone.
  - **Excalidraw picture with scene (PNG)** and **(SVG)** write a picture of the page with the scene inside it, to open in Excalidraw.
4. Give a name. The pictures end in `.excalidraw.png` and `.excalidraw.svg`.

An export is a copy. The drawing, its file and its unsaved changes stay as they were.

## Copy shapes to Excalidraw {#copy}

1. Select the shapes.
2. Right-click one of them and choose [Copy as Excalidraw](ctl:CanvasCopyExcalidraw).
3. Paste in Excalidraw.

To copy a whole page with the background pages it shows, right-click empty paper and choose [Copy Page as Excalidraw](ctl:CanvasCopyPageExcalidraw). It takes the page whatever is selected.

A connector stays attached only to a shape that is copied with it. The status bar says what the copy could not keep. The drawing does not change.

## Read the card {#card}

After each save or export of a scene, a card over the drawing says what the file could not keep, with counts. Its first sentence is always there: formulas, master shapes, shape data and layers are not in the file. Close the card with its button.

## What the file keeps {#kept}

- A rectangle, an ellipse and a diamond stay shapes of those kinds. Any other shape is saved as its outline, so it looks the same and edits as lines. A curve becomes short straight pieces, and a hole in a shape is filled.
- A connector stays an arrow or a line through the same points. An end glued to a rectangle, an ellipse, a diamond, a picture or a text stays attached. Any other end is free.
- The text of a shape stays in the shape when it stands in its middle, and the text of a connector stays on its line. Any other text is an element of its own, in a group with its shape.
- A text keeps its first size, colour and font. Excalidraw has its own fonts, and a text in any other font is saved in Liberation Sans. Bold, italic and underline are not kept.
- Pictures (PNG, JPEG, GIF, WebP, BMP and SVG) are kept in the file, with their crop. Any other picture is a grey rectangle.
- A gradient and a pattern become one colour, and shadows and other effects are left out.
- The background pages that the page shows are behind it, and locked. A background page of one colour becomes the colour of the scene.
- A shape on a hidden layer is not saved. The card says how many there are.

A page that DiaCraft could not open again, such as one with very many shapes, is not written. The message says why, and a file that was there stays as it was.

## From the command line {#command-line}

The command line converts a drawing without the window. The page is the first, or the one you give with `--page`:

```sh
diacraft-cli convert plan.diacraft --out plan.excalidraw --page 2
diacraft-cli export plan.diacraft --out plan.excalidraw.png
```

To open a scene, see [Open an Excalidraw drawing](topic:open-scene-json).
