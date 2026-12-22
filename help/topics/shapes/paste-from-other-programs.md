---
id: paste-from-other-programs
title: Copy and paste with other programs
summary: What Paste makes of what you copied elsewhere, what other programs get when you copy shapes, and how a label's words keep their formatting.
keywords: paste, copy, other programs, clipboard, picture, image, screenshot, SVG, EMF, WMF, PNG, JPEG, BMP, TIFF, GIF, PDF, HTML, rich text, RTF, text, formatting, excalidraw, scene, files, file manager, word processor, labels, limits
site: no
---
In the desktop app, Paste puts on the page what you copied in another program: a drawing, a picture, text or files. When you copy shapes, other programs get a picture of them. When you copy a label's words, a word processor gets their formatting.

## Paste from other programs {#from-other}

DiaCraft takes the first of these that the clipboard holds:

1. DiaCraft shapes.
2. An SVG drawing, as shapes you can edit, at its size. One that uses a picture, a filter, a mask or another thing DiaCraft cannot make into shapes is passed over, and the next form is pasted.
3. A vector picture, EMF or WMF, as a picture shape at its size. On Windows this is the EMF picture other programs offer, pasted in place of the PNG beside it.
4. A bitmap, PNG, a Windows bitmap, BMP, TIFF or JPEG, as a picture shape at 96 pixels to the inch, kept within the page. A GIF comes after them: it is kept as it is and shown as a placeholder.
5. HTML: the picture inside it, else a diagram or a scene its text holds, else its text in a text box. DiaCraft fetches no picture the HTML names.
6. Rich text or plain text: a diagram or an Excalidraw scene the text holds, as shapes, else a text box with the text, without its formatting.
7. Files copied in a file manager: each picture among them, an SVG file as a picture too. A paste opens no drawing: when the files hold no picture, DiaCraft asks whether to open the first drawing.

A file manager on macOS or Linux may put the files' names there as text too, and then Paste makes a text box of them. For the diagram and scene texts, see [Diagram text](topic:copy-and-paste#diagram-text).

A paste from the right-click menu goes where you click, and so does a paste after a click on an empty part of the page. Otherwise it goes to the middle of the page, a step further for each paste of the same thing. Each paste is one step of Undo.

To paste another form, such as the picture instead of the shapes, use [Paste Special](topic:copy-and-paste#paste-special).

## Limits {#limits}

DiaCraft refuses a form that is broken or too large, says why and pastes nothing, even when the clipboard holds the same thing in another form.

The one exception is the EMF picture of Windows programs: when DiaCraft cannot read it, the next form is pasted instead. When no form can be pasted, DiaCraft says why for the first one it tried.

| What | At most |
|---|---|
| A picture | 64 MiB and 64 megapixels |
| A bitmap | 40 megapixels |
| Text | 100,000 characters |
| A scene | 64 MiB and 50,000 elements |
| A list of files | 64 files on this computer. Network addresses are not read. |

On Windows, an older Windows metafile that a program offers alone, without an EMF picture, is not read.

## Copy shapes to other programs {#other}

Other programs get a picture of the shapes you copied. A copy with nothing selected gives a picture of the whole page.

- The picture holds only the shapes you copied, on a clear background, even when other shapes lie between or over them. It shows them as they were when you copied them.
- It is offered as SVG, PNG and HTML. Windows adds an EMF picture and a bitmap, and macOS adds PDF and TIFF. The program you paste into takes the form it knows best.
- The labels travel in the picture's HTML and in DiaCraft's own copy, not as plain text. A program that asks for text gets none, so it takes the picture.
- A very large picture is left out in some forms, and DiaCraft names them and says why. When the EMF is left out, the status bar says "The EMF picture was left out:" and the reason.

[Copy Page as Picture](cmd:window.copyPagePicture) puts the picture of a whole page there, with no shapes and no labels: see [Copy a page as a picture](topic:copy-and-paste#page-picture).

Paste takes what the system clipboard holds, so shapes you copied before are not pasted in place of what you copied last in another program. If the system clipboard does not take a copy, does not answer, or changes while DiaCraft reads it, DiaCraft says so.

### The EMF picture {#emf}

The EMF picture holds two sets of drawing instructions, EMF+ and plain EMF, and a program draws the set it knows. Labels are text in both.

- **EMF+:** each line keeps its exact width, ends, corners and dashes, and a see-through fill stays see-through.
- **Plain EMF:** a see-through fill is drawn in solid pieces, mixed with what lies under it. A label under such a fill is drawn again over it, tinted. The picture is not see-through where it is pasted.
- **Lines in plain EMF:** a line with round ends and corners and no dashes stays a line. Any other line is drawn as the filled area it covers. A program that breaks the picture into shapes makes it a filled shape.

## The text of a label {#label-text}

While you edit a shape's text, select some of it and choose [Copy](ctl:Copy) or [Cut](ctl:Cut). The text stays open, so you can go on typing. With no words selected, the two buttons are greyed.

DiaCraft puts the words on the clipboard with their formatting, and as plain text beside it. A word processor keeps the formatting, and a plain editor takes the words. The desktop app writes Rich Text Format. The browser version writes HTML, since browsers carry no rich text format.

- The formatting kept is each run's font, size, colour, bold, italic and underline, and each line's alignment and reading direction. Bullets, indents, tab stops, strikethrough and the letter case are not kept.
- A field's value is copied when your selection covers its place.
- Cut takes the words out of the text. Undo brings them back with the rest of that edit.
- For a very long selection, or one with very many formats, only the plain text is copied, and DiaCraft says why. The same goes where the system clipboard holds only one form.
- A text box you are drawing, which is not a shape yet, and the other boxes you type in, copy plain text.

The [Copy Text](cmd:text.copy) command gives a program that drives DiaCraft the characters it names of a label, as plain text, Rich Text Format and HTML. It changes nothing and puts nothing on the system clipboard.
