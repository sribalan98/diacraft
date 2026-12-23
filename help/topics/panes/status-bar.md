---
id: status-bar
title: Read and use the status bar
summary: What each part of the status bar shows and does, from the page and Snap to the zoom, and how to choose the parts it shows.
keywords: status bar, customize status bar, page number, snap on, snap off, notes, size, width, height, length, angle, message, notice, language, presentation mode, switch windows, pan and zoom window, zoom, zoom slider, zoom to fit, zoom in, zoom out, hide, show, permissions
description: The status bar at the foot of DiaCraft's window: the page number, Snap, the notes mark, the shape's size, messages and the zoom, and how to choose its parts.
---
The status bar is the strip at the foot of the window. It tells you where you are and what is selected, carries DiaCraft's short messages, and holds the zoom controls. Right-click it to choose which parts it shows.

## At the left {#left}

From the left:

- **The page number**, such as *Page 2 of 3*: the page on view and how many pages the drawing has.
- **Snap on** or **Snap off**, with a magnet: whether shapes snap as you drag them. Click it to turn snapping on or off for the drawing, as the Snap box of the View tab does. See [Set what shapes snap and glue to](topic:snap-and-glue).
- **The notes mark**, a small mark with a number. It shows only when DiaCraft could not show part of the drawing exactly as its file says. Click it for the list of notes. See [Troubleshooting](topic:troubleshooting#looks).
- **The size** of the one shape selected: its width, its height and its angle. They change as you drag a handle. For a line or a connector, the bar shows its **length**, from one end to the other, and its angle.

## Messages {#messages}

DiaCraft writes short messages in the middle of the bar: why a command was refused, what a command did, or that a file is being read. A message stays for a while, then gives its room back. A message too long for the room ends in an ellipsis: rest the pointer on it to read it whole.

When DiaCraft could not start your browser to open a link, the message names the address. Click it to copy the address, then paste it into your browser.

While no message is shown, the bar shows the [language](#language) and the macro recorder's button. The macro recorder's button is greyed: DiaCraft does not record macros.

## The language {#language}

The bar names a language, such as **English (United States)**:

- While you type in a shape, the language of the text where the cursor is.
- With shapes selected, the language of the first selected shape's text.
- With nothing selected, the drawing's own language.

Text that is set to no language reads as the drawing's own language. Click the language to set it: see [Set the language of text](topic:set-the-language).

## At the right {#right}

- **Zoom to Fit**: fits the whole page in the window.
- **Pan & Zoom Window**, shown only once you tick it in the menu: opens and closes the [Pan & Zoom](topic:zoom-and-pan#pan-zoom) pane.
- **Switch Windows**: lists the windows of the drawing, with the one in front marked, and **Close Window**. Choose a name to show that window. See [Open a drawing in several windows](topic:windows-of-a-drawing).
- **Presentation Mode**: shows the drawing full screen, a page at a time, as [F5](key:F5) does. See [Present a drawing full screen](topic:present-a-drawing).
- **Zoom Out** and **Zoom In**, the minus and the plus, and the **zoom slider** between them: they zoom from 10% to 400%.
- **The zoom percentage**: click it to open the Zoom dialog. See [Zoom and move around the page](topic:zoom-and-pan#dialog).

A narrow window leaves out the view buttons first, then the zoom slider, whatever the menu says. Zoom to Fit stays. They come back when the window is wide enough.

The bar shows no tips for the controls you point at: a tip shows under the pointer.

## Choose the parts {#customize}

1. Right-click anywhere on the status bar. The Customize Status Bar menu opens.
2. Choose an item. A tick means its part is shown: choose a ticked item to hide its part, and an item with no tick to show it.

The menu stays open, so you can change several items one after another. Press [Esc](key:Escape) or click outside the menu to close it. Some items show a value at the right, such as the page, the language and the zoom.

| Item | The part of the status bar |
|---|---|
| Page Number | The page on view and how many pages there are |
| Width, Height | The width and the height of the one shape selected |
| Length | The length of the one line or connector selected, in place of the width and the height |
| Angle | The angle of the one shape, line or connector selected |
| Language | The language of the selected text, or the drawing's |
| Permissions | Nothing on the bar. DiaCraft restricts no drawing, so the menu says Off |
| Macro Recording | The macro recorder's button, which does nothing. The menu says Not Recording |
| Upload Status | Nothing on the bar. DiaCraft uploads nothing |
| Zoom to Fit | The button that fits the whole page in the window |
| Pan & Zoom Window | The button of the Pan & Zoom pane. It is not shown until you tick it |
| Switch Windows | The button that lists the windows of the drawing |
| View Shortcuts | The Presentation Mode button |
| Zoom Slider | The zoom slider with its minus and plus buttons |
| Zoom | The zoom percentage |

The Snap mark, the notes mark and the notices have no item: they are always shown when they have something to say.

Which parts the bar shows is one of your settings, kept for your next session and the same for every drawing. It changes nothing in the drawing, and adds nothing to the undo list. A program that drives DiaCraft does the same with the command [Customize Status Bar](cmd:window.statusBar).
