---
id: open-scene-json
title: Open an Excalidraw drawing
summary: Open an Excalidraw scene as an editable drawing, read its import notes and save a DiaCraft file.
keywords: excalidraw, scene, json, open, import, drawing, clipboard
site: no
---
An Excalidraw scene opens as a new drawing on the desktop or in the browser. Its rectangles, ellipses, diamonds and text become editable shapes. The file you open stays as it was.

A `.json` file that holds shapes copied in Excalidraw opens the same way. To add shapes to the drawing that is open, copy them in Excalidraw and [paste them](topic:copy-and-paste#excalidraw).

## Open the file

1. Choose [Open](cmd:file.open) from the File view.
2. On the desktop, choose **Excalidraw scenes** (`.excalidraw` and `.json`), or **All files** for another name. In the browser, choose Drawings, stencils and templates; some browser choosers show no named filter.
3. Read the card over the drawing. It lists appearances that were approximated or left out, with counts.

## How shapes and text look {#look}

The scene's positions and rotations set the drawing's layout. Camera zoom and scroll settings do not change it.

- Text stays editable, but its font may be replaced when that font is unavailable.
- Sketch lines use clean geometry, and patterned fills use a solid background colour.
- Colours keep their transparency. A line with no width given is two pixels wide. Dashed and dotted lines are half a pixel wider than their width.
- Rounded rectangles and diamonds keep rounded corners, drawn as circular arcs. An ellipse cut to a slice opens as that slice.
- Files that older versions of Excalidraw wrote keep their rounded corners, fonts and text sizes.
- Embedded elements appear as labelled rectangles. A sticky note appears as a filled rectangle whose label stays a separate text.
- An element of a type DiaCraft does not know is left out and counted.

## Repairs {#repairs}

DiaCraft repairs a damaged or unusual file as it opens it, and the card counts each repair:

- a scene with no elements is an empty drawing;
- an element with a missing or repeated id gets a new one;
- a missing position or size is 0, and a negative size is turned positive;
- a line with fewer than two points gets two.

## Groups, lines and labels {#structure}

- Locked shapes cannot be selected or edited.
- Contiguous groups with consistent membership stay grouped. Conflicting or interleaved groups are left ungrouped to keep the drawing order, and the card reports them.
- Lines and arrows keep their saved path points. Curved routes use straight segments.
- Only the ends of arrows attach to shapes. Supported targets use native connection points, so attached ends follow edits. Binding movement may differ, and missing targets leave free ends.
- Bound text stays editable and follows its rectangle, ellipse, diamond or arrow through native formulas. Unresolved labels stay free text, and the card reports layout differences.
- Freehand strokes and closed line polygons become editable vector paths. A stroke or line with a fill colour that ends near its start is closed and filled.
- A freehand stroke is as thick as in Excalidraw, but its smoothing and pressure use one fixed width, reported in the card.

## Pictures, frames and pages {#pictures}

- Embedded PNG and JPEG pictures keep their placement and flips. Reused pictures share their embedded data.
- Cropped pictures are shown whole, and missing or unsupported pictures use editable placeholders. Remote addresses are never fetched.
- Picture opacity beyond its embedded alpha is reported as an approximation.
- Frames become editable named boundaries with a thin grey outline, named Frame or AI Frame when the scene gives no name.
- Contiguous frame members with no conflicting groups move together. Other memberships stay separate to keep the drawing order.
- Frame clipping is approximated: all outside content stays visible.
- Page colours use a background page. A duplicated page keeps its colour when either page is resized. Transparent backgrounds use normal paper and export settings.

## Save the drawing

Choose [Save As](cmd:file.save_as) to give the new drawing a file. The first type offered is the Excalidraw scene, with the name of the file you opened: see [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes).

Choose `.diacraft` to keep everything you add in DiaCraft. The file you opened is written only when you agree to replace it. A refused import keeps your current drawing, its changes and its undo history.

## Use the command line

Use `diacraft-cli convert scene.json --out drawing.diacraft` to write a native drawing. A `.vsdx` target also works. Use `diacraft-cli export scene.json --out page.svg` for a picture; PNG and PDF are available too. The result keeps the import notes so you can review approximations before using the output.

