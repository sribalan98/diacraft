---
id: software-and-web
title: Draw programs, systems and web sites
summary: Use the COM and OLE, Enterprise Application, Language Level, Memory Objects, Conceptual Web Site and Web Site Map stencils, and what their shapes' menus do.
keywords: software, program, system, com, ole, component, interface, vtable, enterprise, server, mainframe, workstation, laptop, structure chart, function, invocation, memory, stack, heap, array, pointer, linked list, web site, web page, site map, node, hyperlink, applet
site: no
---
Six stencils under **More Shapes**, **Software and Database** draw programs, the machines they run on and web sites.

- The **Software** folder holds **COM and OLE**, **Enterprise Application**, **Language Level Shapes** and **Memory Objects**.
- The **Web Diagram** folder holds **Conceptual Web Site Shapes** and **Web Site Map Shapes**.

A new drawing does not open them. Open one from **More Shapes**, or start from a template that opens it.

## Components and objects {#com-ole}

- **COM object** is a box with up to eleven interfaces round it. Drag one of its yellow handles out of the box to show an interface there: a stem and a circle, with a connection point at the circle.
- On its right-click menu, **COM Style 1** puts the circles at the handles, and **Hide Control Handles** hides and shows the handles.
- **Reference** and **Weak reference** are lines with an arrowhead; drag their handle to bend them.
- **Vtable** is a column of cells. Its **No. of Cells** in the Shape Data window says how many, from 1 to 16. **Set Number of Cells...** on its menu asks for it, as a drop by hand does.

## Machines and their software {#enterprise}

- **Server**, **Mainframe**, **Workstation**, **Spare**, **Laptop** and **Datastore** hold ten Shape Data rows for an asset list (manufacturer, numbers, location, building, room, department) and go on the layer **Network**. Their name stands under the picture; drag the yellow handle to move it.
- **Servers**, **Mainframes**, **Workstations** and **Laptops** draw three machines for a group of them.
- **Communication Link** is a connector that finds its own way between machines.

## Structure charts {#language-level}

- **Function / subroutine** is a module with twelve connection points. **Invocation** draws a call from one module to another; **Invocation w / jump** hops over a line it crosses.
- **Data flow** and **Flag flow** are short arrows to set beside a call: drag their handles to move the arrow along the call and away from it.
- **Flowchart shapes** is one shape whose right-click menu chooses **Process**, **Decision**, **Document** or **Input/Output**; the outline changes and the item chosen is ticked. [Cmd+Z](key:Cmd+Z) takes a choice back.

## Memory {#memory}

- **3D stack top**, **3D stack middle**, **Data block** and **Data chunk** are drawn in depth; drag the yellow handle to set how deep.
- **Array** and **Stack or heap** are rows and columns of cells; drag the handle to set how wide or tall a cell is.
- **Pointer** and the list nodes draw an arrow to their yellow handle. Drag the handle to the item the pointer points at; the arrow does not follow the item when the item moves.

## Web sites and site maps {#web}

- **Conceptual Web Site Shapes** plans a site: pages, groups of pages, page elements, pop-ups and forms, a cloud for what lies outside, and lines between them.
- **Web Site Map Shapes** has a node for each kind of page or file a site holds, such as pages, scripts, style sheets, pictures and documents. It also has four coloured markers.
- Each node holds a hyperlink and the rows **Title**, **Error**, **File size** and **Last modification date**, and goes on the layer **Web Site Map Shapes**.
- A node's menu shows the site map's items greyed, and they do nothing. **Modify Shape Text...** opens the node's text, and **Properties** opens the Shape Data window.
- **Applet** is the node for a small program in a page. Searching for its older name finds it too.
