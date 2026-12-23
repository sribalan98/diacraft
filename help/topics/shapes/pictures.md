---
id: pictures
title: Add pictures and SVG drawings
summary: Put a picture or an SVG drawing on the page, by dropping a file or from Insert, and turn an SVG into shapes you can edit.
keywords: picture, image, photo, logo, insert, drop, drag, file, png, jpeg, gif, bmp, tiff, emf, wmf, svg, svgz, vector, convert to group, shapes, transparent, see-through, invisible
site: no
---
A picture becomes a shape on the page, which you can move, size and turn like other shapes. DiaCraft takes PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG and SVGZ files, and tells them apart by their bytes, not by their names.

## Insert a picture {#insert}

1. Choose Insert, Pictures, then [Pictures](ctl:PictureInsertFromFile).
2. Choose the file.

The picture goes to the middle of the page, selected, as one step of Undo. A bitmap is 96 pixels to the inch, and an SVG takes the size it states. A picture is made smaller when it would pass 80 percent of the page.

A GIF and a TIFF are kept as they are and shown as a placeholder.

A BMP whose pixels are all see-through shows nothing. In a 32-bit BMP the fourth byte of each pixel is how see-through it is. A file that leaves that byte at 0 everywhere has no visible pixels.

DiaCraft keeps such a picture as it is, and says so when you insert it, paste it or open a drawing that shows it.

The other rows of the Pictures menu, **Stock Images** and **Online Pictures**, are not available yet. Nor are **Icons**, **Chart** and **CAD Drawing** in the Illustrations group. For icons, use the icon stencils of the Shapes window: see [Add icons to a drawing](topic:icons).

## Drop a picture file {#drop}

Drag a picture file from your file manager onto the open drawing. DiaCraft places it on the page you see, selected, and asks nothing, since your drawing stays as it is. In the web app the picture goes where you let it go. In the desktop app it goes to the middle of the part of the page in view.

A drawing file you drop opens instead, after asking about unsaved changes, and so does a picture that holds a `.drawio` diagram. See [Open a recent drawing](topic:reopen-drawings).

## SVG drawings {#svg}

An SVG goes in as a picture, drawn as DiaCraft draws a pasted SVG. An SVGZ is unpacked, and your drawing holds the plain SVG. DiaCraft fetches nothing that an SVG names and runs none of its scripts.

An SVG that uses something DiaCraft does not draw, such as a filter or a mask, is kept as it is. It shows as a placeholder, and the status bar says why.

[Open](cmd:window.openView) also takes an `.svg` or `.svgz` file: it starts a new drawing with the picture in the middle of the page.

A copied SVG file pastes as a picture. SVG that a program puts on the clipboard pastes as shapes, as [Copy and paste with other programs](topic:paste-from-other-programs) says.

## Turn a picture into shapes {#convert}

An SVG, EMF or WMF picture holds lines, fills and text, so it can become shapes.

1. Select the pictures.
2. Choose Home, Arrange, Group, then [Convert to Group](ctl:ObjectsConvertToGroup), or right-click and choose Group, Convert to Group.

Each picture becomes a group of shapes where it stood, in one step of Undo. The groups of an SVG are kept inside. You can edit the shapes, or [Ungroup](ctl:ObjectsUngroup) them. Data, links, comments and glue that reached the picture reach the group.

Pictures of other types, such as PNG and JPEG, stay pictures, as does a locked one. The status bar says which and why.

- **An SVG** that holds content with no editable form, such as a picture inside it, a filter or a mask, stays a picture. Nothing changes, and DiaCraft names what it holds.
- **An EMF or a WMF** always converts when it draws something. Each line, fill, text and picture in it becomes a shape of its own. The status bar counts what looks different, such as a clip that was dropped or letters that moved.
- **An object** of another program, in a drawing you opened, becomes the shapes of the picture it shows. The object itself goes, and Undo brings it back.
