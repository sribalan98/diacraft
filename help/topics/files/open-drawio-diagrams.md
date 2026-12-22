---
id: open-drawio-diagrams
title: Open a .drawio diagram
summary: Open a .drawio or .dio diagram, or one inside an SVG or PNG picture, as a new drawing, see what was left out, and save it again.
keywords: drawio, dio, open, import, diagram, convert, file, svg, png, picture, image
site: no
---
DiaCraft opens a diagram saved as `.drawio` or `.dio`, or inside a picture as `.drawio.svg` or `.drawio.png`, as a new drawing. Opening reads the file and does not change it.

## Open a diagram

1. Open the File view and choose [Open](cmd:file.open).
2. Choose a file that ends in `.drawio` or `.dio`. The list of file types has an entry for them. A diagram that has another name, such as `.xml`, opens from All files: DiaCraft reads what is in the file, not its name.

In the desktop app you can also drop the file onto the drawing window. If the open drawing has changes, DiaCraft asks whether to save them first. Cancel keeps the drawing and its changes. Don't Save opens the dropped file and leaves the drawing on disk as it was.

If there is too little memory to calculate the diagram or route its connectors, DiaCraft tells you and keeps your current drawing open.

The drawing takes the file's name. It has no file of its own, so it shows no unsaved mark until you change it.

A file that DiaCraft saved keeps the measurement units of each page, and opens in them. A file from elsewhere says nothing about units, so each page is measured by its paper size:

- an ISO size such as A4 or A3 in millimetres;
- a US size such as Letter, Legal or Tabloid in inches;
- any other size, or no paper size, in the measurement region of your system, as a new drawing.

A shape whose aspect ratio the diagram holds fixed opens with that lock.

## Diagrams inside pictures {#pictures}

Some programs save a diagram inside a picture: an SVG or a PNG that shows the drawing and also holds the whole diagram. DiaCraft opens such a file as the diagram, whether you choose it in Open or drop it on the window.

- DiaCraft looks at what is in the file, not at its name. Open lists these files under All files, and a `.drawio.svg` also among the SVG files.
- The drawing is made from the diagram inside, and the picture around it is not kept.
- The drawing takes the file's name without its picture type, so `flow.drawio.png` is `flow`.
- A picture that holds no diagram is not opened as a diagram.

## What opens

- Every page, with its layers.
- Shapes with their fill, line, shadow, locks and groups. A shape drawn by a stencil that the file holds keeps that outline and its connection points. Colours, line styles, text and pictures inside the stencil are not kept.
- What a container, a swimlane or a table holds, in front of it. Where a shape's words and its picture overlap, the picture covers the words.
- Connectors, glued to their shapes, with their line ends and labels. A connector that ends on another connector is glued to a connection point DiaCraft adds there, so its end follows.
- DiaCraft routes a right-angle connector that has no bends of its own. A curved connector opens as the curve DiaCraft draws for its route, so it keeps its look when it is routed again.
- Labels in their places. When a connector moves, its label stays as far along the line as the diagram had it, and as far to the side. A label you drag with [Text Block](ctl:TextBlockTool) stays where you put it. A label with a border keeps it as a box round its words.
- The text of shapes and connectors, and their data, links and tooltips. A link to a page follows that page when you rename it, as a link made in DiaCraft does.
- Turned connector labels. A label turned within 3 degrees of its connector's line is laid exactly along the line, and follows it. A label turned further keeps its angle on the page, and a label with no turn stays level.
- Pictures that the diagram holds itself, page colours and background pages. A page colour becomes a background page of its own.

A picture that the diagram only names by a web address is not downloaded. It opens as an empty box that keeps the address as a link. GIF pictures are kept and saved but drawn as a placeholder.

SVG and WebP pictures are shown, and stay SVG and WebP when you save the drawing as an OpenDocument or a VSDX file. Such a file also holds a PNG copy of each, which other programs can show.

## Library shapes {#libraries}

Most shapes from the stencil libraries of the program that made the file open as a rectangle that keeps its name. The libraries below are the exception. Their shapes open as DiaCraft's own shapes, drawn DiaCraft's way, and are saved back as the same library shape.

**Flowchart.** Each shape, such as a decision, a database or a document, opens as DiaCraft's flowchart shape of the same kind. It keeps the box, line, fill, text and turn the file gives it.

- The two start shapes open as ellipses.
- The flowchart annotation, the open bracket beside a note, opens as DiaCraft's Text Annotation. The note of the second annotation stays right of the bracket, as the file has it, also after a save and reopen.
- Six symbols open as rectangles: loop limit, sequential data, paper tape, parallel mode, card and transfer.

**Basic shapes and arrows.** Most shapes of the basic library are drawn the same way, such as a star, a cube, a heart or a moon. So are its block arrows, each pointing the way the file points it, and a chevron.

- A notched arrow and a striped arrow open as DiaCraft's Notched Arrow and Striped Arrow, which you stretch by their two ends. Each is as long as in the file and as thick as DiaCraft draws it.
- Shapes DiaCraft has no figure of open as rectangles: the document and the speech callouts, or an arrow with a point and no head. An arrow that opens as a rectangle is saved back as the same arrow.

**BPMN and C4.** The BPMN library's events, gateways, tasks, collapsed sub-processes, call activities and data objects open as DiaCraft's BPMN shapes. The C4 person, web browser and mobile device open as DiaCraft's C4 Person and Container, without the browser or phone frame.

- The label and colors are the file's.
- An event's marker, such as a timer, and a gateway's type are not read. The shape shows DiaCraft's default, which you can change in its menu or Shape Data.
- Other BPMN shapes, such as a transaction or a conversation, open as rectangles and are saved back as they were.

**Cloud icons.** The shapes of its two cloud icon libraries open as DiaCraft's cloud shapes of the same kind, such as a function, a queue or a security group.

- The tile takes the file's fill color and the glyph its line color. The label is the file's, below the shape when the file puts it there.
- A group frame with nothing inside opens as DiaCraft's cloud group. A group frame that holds shapes stays a group, with a rectangle as its frame.
- A service DiaCraft has no cloud shape of opens as a rectangle and is saved back as it was.

**Kubernetes.** Its icons open as DiaCraft's Icons for Kubernetes of the same name, such as a pod, a deployment, a service or a role.

- The icon keeps DiaCraft's own colors, and the label is the file's. A save writes the file's colors back.
- An icon DiaCraft has no Kubernetes icon for opens as a rectangle.
- A few services of its other cloud libraries open as DiaCraft's cloud and computer shapes, such as a laptop, a router or a build service. The rest open as rectangles.

In the browser version, a diagram with such shapes first waits for any of their stencils that is not loaded, with a card and **Cancel**. See [Start a drawing from a template](topic:start-from-template#browser). If a stencil cannot be loaded, its shapes open as rectangles.

## Read the card

A card over the new drawing says what was left out, drawn plainly or routed again, with counts. It also says how many library shapes were drawn with DiaCraft's shapes, and which libraries the shapes it drew as rectangles came from. Close it with its button. It goes when you make or open another drawing.

## Save the drawing

Choose [Save](cmd:file.save). DiaCraft asks for a name and offers the `.drawio` type first, with the diagram's name, in the folder it came from. A diagram that came inside a picture is offered as that picture first, then as `.drawio`.

You may choose `.diacraft`, a VSDX or an OpenDocument type instead. The diagram you opened stays as it was unless you save over it and agree to that. [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams) says what the file keeps.

## From the command line

The command line converts a diagram without the window:

```sh
diacraft-cli convert flow.drawio --out flow.diacraft
```
