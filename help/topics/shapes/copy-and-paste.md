---
id: copy-and-paste
title: Copy and paste shapes
summary: Copy, cut and paste shapes within a drawing, between drawings and windows, choose one form with Paste Special, paste a link, and copy a page as a picture.
keywords: copy, cut, paste, clipboard, duplicate, paste special, paste as hyperlink, hyperlink, format, another drawing, another window, browser, diagram text, drawio, excalidraw, XML, ctrl+c, ctrl+x, ctrl+v, copy page as picture, page tab, masters, layers
site: no
---
Copy or cut the shapes you select, and paste them where you want them: in the same drawing, in another drawing or in another DiaCraft window. A diagram or a scene copied in another editor as text pastes as shapes too.

## Copy and paste {#copy}

1. Select the shapes.
2. Choose [Copy](ctl:Copy) or [Cut](ctl:Cut).
3. Choose [Paste](ctl:PasteMenu).

With nothing selected, [Copy](ctl:Copy) copies every shape of the page you see. Cut needs a selection. While you edit a shape's text, the two buttons take the words you select instead: see [The text of a label](topic:paste-from-other-programs#label-text).

[Undo](cmd:edit.undo) after a cut or a delete gives the shapes back, and selects what was selected before it. If you went to another page, DiaCraft shows the page of those shapes again.

A right click on a blank part of the page has Cut, Copy, Paste and **Paste Special...** too, after a **Grid** menu for the grid. See [Use the drawing grid and the rulers](topic:use-the-grid).

## Where a paste goes {#place}

- In the drawing the shapes came from, a paste puts the copies a step right and down. Each further paste goes a step right and down of the copies before. The step is 3 % of the page's width.
- Select the original again before you paste, and the copy goes a step from the original, not two.
- Paste on the right-click menu puts the copies where you click.
- Click an empty part of the page, with nothing selected, and paste: the middle of the copies goes where you clicked. Selecting something, going to another page or the paste itself forgets the click.

[Duplicate](ctl:PasteDuplicate), in the Paste menu, copies what is selected without the clipboard, a step right and down. It works while you type a shape's text too: DiaCraft keeps what you typed, closes the text and copies the shape. One [Undo](cmd:edit.undo) takes the copy away and opens the text again, so you can go on typing.

## Another drawing or window {#between}

In the desktop app, Copy and Cut put the shapes on the system clipboard. Paste in another drawing or DiaCraft window makes the same shapes, where they were on their first page.

- Glue between the copied shapes stays. An end glued to a shape you did not copy becomes a plain point.
- The masters, styles, colours, fonts and pictures the shapes use come with them. A master the drawing has already is used as it is.
- A shape joins the layer of the same name, which is made when the page has none. A locked layer takes no new shape.
- A formula that read a shape you did not copy holds its last value.
- Themes are not copied: a themed colour follows the theme of the page you paste on.

Cut takes the shapes off the page only once the system clipboard has them. If it does not take them, takes only their text, or has not answered within three seconds, the shapes stay and DiaCraft says why.

## In the browser {#web}

In the browser version, Copy and Cut put the shapes and their picture on the browser's clipboard. Paste takes the first of DiaCraft shapes, a picture and text.

A copy of shapes carries no plain text: the labels travel in the HTML and in DiaCraft's own form. A text box's Copy carries its text, with the formatting of the selected words as HTML.

- [Paste](key:Cmd+V) from the keyboard pastes without the browser asking. Shapes copied in another tab or in the desktop app are read from the browser's clipboard, and the browser may ask you first.
- [Paste](ctl:PasteMenu) on the ribbon or a menu always reads the browser's clipboard, and the browser may ask you first. If it refuses, DiaCraft says so, and the keyboard's Paste still works.
- Some browsers carry DiaCraft shapes only within the tab that copied them. Another tab then gets their picture.
- A page opened over plain HTTP, or a browser without the newer clipboard, gets the picture and the labels as HTML only. There the shapes paste only in the tab they came from.

## Where shapes stay {#limits}

- A desktop whose system clipboard DiaCraft cannot reach pastes shapes only into the drawing they came from.
- A selection with an embedded object, or one larger than 64 MiB, stays in the window that copied it. DiaCraft says so, and another window is told when it tries to paste it.
- A copy or a paste asked for over the control channel stays with the window's own copy, and puts no shapes on the system clipboard. The shapes still paste inside DiaCraft.
- Such a copy asks for the labels' text on the system clipboard. On a Wayland desktop without data-control, and with no recent key or click, that cannot set the system selection. Another program's text then stays there.

## Paste Special {#paste-special}

A program often puts a copy on the clipboard in several forms at once: a drawing as SVG and as PNG, a web page as HTML and as plain text. [Paste](ctl:PasteMenu) takes the first form DiaCraft reads. Paste Special lists every form DiaCraft reads, and lets you choose one.

1. Copy something in another program, or in DiaCraft.
2. Choose [Paste Special...](ctl:PasteSpecialDialog) in the Paste menu. You can also right-click an empty part of the page, or a picture, and choose **Paste Special...**.
3. In the **As** list, choose a form. The **Result** line says what you get: shapes you can edit, a picture or a text box.
4. Choose **OK**.

The list shows the forms in the order Paste tries them, and selects the first: the one Paste would take. A form is listed once, however many names the clipboard gives it. The names are DiaCraft Shapes, SVG, Enhanced Metafile, Windows Metafile, PNG, Bitmap, BMP, TIFF, JPEG, GIF, HTML, Rich Text, Excalidraw Scene, Unformatted Unicode Text and Files.

A scene copied in Excalidraw is listed as **Excalidraw Scene**, which pastes its shapes, before **Unformatted Unicode Text**, which pastes its words.

What you paste goes where Paste would put it. It is one step of Undo, and it is selected afterwards. **Cancel**, or [Esc](key:Escape), changes nothing.

- If the form you chose is broken or too large, DiaCraft says why and pastes nothing. It never pastes another form in its place.
- If the clipboard changed after the dialog listed it, nothing is pasted. The dialog says so and lists what the clipboard holds now.
- If the clipboard holds nothing DiaCraft reads, the list is empty and **OK** stays unavailable.
- **Paste link** and **Display as icon** are always unavailable: DiaCraft does not link to another program's data or embed it as an object.

## Paste as Hyperlink {#paste-hyperlink}

[Paste as Hyperlink](ctl:PasteAsHyperlink), in the Paste menu, makes a new text shape with one hyperlink, from what you copied.

- **An address:** copy a web address (`http` or `https`), an FTP address, a mail address (`mailto:`) or a file address (`file:`). The new shape shows the address and links to it. The clipboard must hold one address and nothing else: two words or a line of text make no link.
- **A drawing:** copy shapes in a drawing you have saved, and choose Paste as Hyperlink in another drawing. The new shape shows the file's name, and links to its full path. The shapes are not pasted.

Shapes copied from a drawing that was never saved name no file: DiaCraft says so and pastes nothing. Save the drawing, then copy the shapes again. The drawing's path goes only into DiaCraft's own form of the copy, never into its text, its pictures or its HTML.

The new shape goes to the middle of the page, a step further for each link to the same address, and it is selected. Each paste is one step of Undo. While the Paste menu is open, the command is unavailable when the clipboard holds neither text nor DiaCraft shapes.

Paste Special and Paste as Hyperlink work in the desktop app, not in the browser version. A program's call over the control channel does not read the system clipboard. A program makes the same link with the `edit.paste_hyperlink` command.

## Diagram text {#diagram-text}

A diagram copied in draw.io pastes as shapes you can edit. DiaCraft reads the diagram's text in the encoded form such a copy writes, as plain XML, and in HTML that holds it.

- Each shape keeps its size, its label, its colours and its link. Groups stay groups, and connectors stay glued to the shapes they join.
- A copy made in the editor's desktop app pastes as shapes too, on every system. DiaCraft reads the shapes from the HTML the app puts on the clipboard, up to 16 MiB.
- Only the first page of a diagram of several pages is pasted, and DiaCraft says how many pages it left out.
- What DiaCraft draws in another way is said in the same words as when such a diagram is opened as a file.
- Text that only looks like a diagram is pasted as text. A broken diagram, or one over 16 MiB or 50,000 shapes, is refused, and nothing is pasted.

The text of a Mermaid flowchart pastes as shapes too: see [Paste a flowchart](topic:open-graph-files#paste).

[Copy as draw.io Diagram](ctl:CanvasCopyDrawio), on the right-click menu of the shapes, puts the shapes you selected on the clipboard as diagram text. With none selected, it puts the page you see. Paste it in that editor. It holds:

- Rectangles, ellipses, diamonds, triangles, text boxes, groups and connectors, with their labels, colours, line widths, dashes, shadows, protection, connection points, links and glue. A locked aspect ratio is kept too.
- Pictures in PNG, JPEG, GIF, BMP, WebP and SVG. A text that is not in the middle of its shape keeps its place.
- The labels with their bold, italic, size, colour, alignment and bullets, the shape data, the tooltip, and fields of data, page and file names as the editor's own placeholders.
- Only a shape's first link, and only a web or mail address. DiaCraft says how many links it left out.
- Any other outline as a shape drawn from its own path.
- A picture of another kind, or an outline too large to write, as a rectangle. A connector whose route is too long to write is made straight or shorter. DiaCraft says how many of each.

The clipboard then holds the diagram text, and Paste in DiaCraft makes the same shapes from it.

## Copy a page as a picture {#page-picture}

Right-click a page's tab and choose [Copy Page as Picture](cmd:window.copyPagePicture). It puts a picture of the whole page on the clipboard, for a word processor, a slide or an image editor.

- It copies the page of the tab you right-clicked. A background page can be copied too, and a page with no shapes gives a white page.
- The picture is the whole page on white paper, with its backgrounds behind it. It has no guides and no grid. Shapes on a layer that does not print are left out.
- Only the picture goes on the clipboard: SVG and PNG, with EMF and a bitmap on Windows, and PDF and TIFF on macOS. A paste in DiaCraft makes one picture shape the size of the page.
- The picture is at 96 pixels to the inch. A page past 16,384 pixels a side gets no bitmap, and the status bar says so. Its SVG and EMF are still copied.
- The drawing does not change, and there is no step to undo. The status bar says "Copied page" and the page's name.

A program that drives DiaCraft runs the command on an open window. To write a page's picture to a file, use [Export](cmd:file.export).

## Copy to Excalidraw {#excalidraw}

[Copy as Excalidraw](ctl:CanvasCopyExcalidraw), on the right-click menu of the shapes, puts the selected shapes on the clipboard as an Excalidraw scene. [Copy Page as Excalidraw](ctl:CanvasCopyPageExcalidraw), on the right-click menu of empty paper, puts the whole page there. Paste in Excalidraw. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes) for what a scene keeps.

A scene copied in Excalidraw pastes in DiaCraft as shapes you can edit. Its notes say what was changed. A broken scene, or one over 64 MiB or 50,000 elements, is refused, and nothing is pasted.

To copy shapes and text into other programs, and for what Paste reads from them, see [Copy and paste with other programs](topic:paste-from-other-programs).
