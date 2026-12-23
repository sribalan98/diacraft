---
id: open-graph-files
title: Open a DOT, GraphML, BPMN or Mermaid file
summary: Open a DOT graph, a GraphML file, a BPMN 2.0 model or a Mermaid flowchart as an editable drawing, and see what is approximated or left out.
keywords: dot, gv, graphviz, graphml, yed, bpmn, process model, mermaid, mmd, flowchart, graph, open, import, paste, nodes, edges, links, layout, cluster, pool, lane, subgraph, shape data
site: no
---
DiaCraft opens four kinds of graph file as a new drawing, on the desktop and in the browser. Each node becomes a shape you can edit, and each edge or flow a connector glued to its shapes. The file stays as it was.

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose the type in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

DiaCraft tells the type by the end of the file's name. A file with another ending opens once you rename it.

| Type | List of types | Ends in |
|---|---|---|
| A DOT graph of Graphviz | **DOT graphs** | `.dot` or `.gv` |
| A GraphML file, such as one drawn in yEd | **GraphML graphs** | `.graphml` |
| A BPMN 2.0 process model | **BPMN process models** | `.bpmn` |
| A Mermaid flowchart | **Mermaid flowcharts** | `.mmd` or `.mermaid` |

DiaCraft never opens a picture, a file or an address that a graph names.

## Where the shapes go {#layout}

A file that holds a layout keeps it: the place and size of each node and the path of each edge.

- **DOT:** a graph that Graphviz laid out keeps its page and the place of each edge's label too.
- **GraphML:** a file that gives every node a place keeps it, as yEd writes it.
- **BPMN:** the diagram saved with the model is kept. Each diagram in the file becomes a page with the diagram's name.

A file with no layout is laid out when it opens. The page is fitted round it, with half an inch of white space on every side.

- **DOT:** in the direction the graph asks for (`rankdir`). The ranks stand at least `ranksep` apart, and farther where an edge's label needs the room.
- **GraphML:** down the page.
- **BPMN:** the steps run from left to right in the order of the flows. With pools and lanes, each step stands in its own lane. The card says so.
- **Mermaid:** the text holds no places, so it is always laid out, in the direction the text asks for. The result is not the picture another program draws.

When only some nodes of a DOT or GraphML file have a place, the whole graph is laid out again, and the card says so.

A BPMN diagram counts in units, and says how many make an inch. When it says nothing, or a number that cannot be right, DiaCraft takes 96. The card names the number it used.

Lay a page out again at any time with [Re-Layout Page](cmd:page.relayout).

## DOT graphs {#dot}

| In the graph | In the drawing |
|---|---|
| Node shapes | Boxes, ellipses, circles and diamonds. Any other shape opens as the nearest of these, and the card counts it. |
| Labels | Text you can edit, with its font, size, colour and alignment. A node with no label shows its name. |
| Colours and styles | Line, fill and text colours with their transparency, dashed, dotted and bold lines, and rounded corners. |
| Edges | Connectors with their arrowheads, line and label. An edge that names a side of a node, such as `a:n`, is glued to that side. |

- `\n` in a node's name starts a new line there.
- Edges between the same two nodes run beside each other.
- A loop from a side back to it keeps its arrowhead. With no path in the file, its end moves to the next free side of the node, and the card counts it. With a path, it gets a second connection point beside the first.
- Record and HTML-like labels open as plain text, a line for each field or cell. An edge to a field of a record is glued to the whole shape.
- Clusters open without their frames. Their nodes are there, and the card names the clusters.
- One graph opens from a file. When there are more, the first opens and the card counts the others.

## GraphML files {#graphml}

| In the file | In the drawing |
|---|---|
| Nodes | Shapes with the outline, colours, line and text the file gives. A node with no label shows its name. |
| Edges | Connectors with their path, line, arrowheads and label. A path keeps its bends when you move a shape it joins. |
| Groups | [Containers](topic:containers) with the group's label as the heading and its nodes as members. A closed group opens with its members shown. |
| Data | [Shape Data](topic:shape-data) fields on the node's or the edge's shape, as text, numbers or yes and no. |

- An outline DiaCraft has no match for opens as a box or a similar shape, and the card counts it.
- A curved path opens with straight lines.
- A loop that starts and ends at one connection point gets a second point beside it. The second point keeps the arrowhead.
- A file with several graphs opens with a page for each.
- Pictures are not drawn.

## BPMN models {#bpmn}

| In the model | In the drawing |
|---|---|
| Tasks, sub-processes and call activities | The shapes of the BPMN stencil, with their type, loop and other markers in Shape Data. |
| Events and gateways | The event or gateway with its trigger or type. An event on the edge of an activity stays behind when you move the activity. |
| Pools and lanes | Pools whose lanes hold their shapes. A pool with no process of its own is as long as the longest pool of the page. |
| Data objects, data stores, messages, groups and notes | Their BPMN shapes, with the text. |
| Sequence flows, message flows and associations | The BPMN connectors, with their names, conditions and the mark of a default flow. |

The id, the documentation and other details of an element are in the Shape Data of its shape.

- When lanes hold other lanes, the innermost ones become the lanes of the pool. The card names the others.
- A sub-process that the diagram shows closed opens closed, without the steps inside it.
- Conditions of loops, the settings of other programs and diagrams of a choreography are left out and counted.

## Mermaid flowcharts {#mermaid}

| In the text | In the drawing |
|---|---|
| Nodes | Flowchart shapes: boxes, decisions, circles, cylinders, documents and more, large enough for their labels. |
| Labels | Text you can edit. `<br>` and `\n` start a new line, and codes such as `#35;` become characters. |
| Links | Connectors with their arrowheads and labels, dotted, thick or invisible. |
| Classes and styles | Colours, line widths, dashes, and bold, italic and large text. |
| The accessible title and description | The [alt text](topic:page-setup#alt-text) of the page. |

Some things are read differently. The card counts each of them but the `\n`, and names the first few.

- A subgraph opens without its frame. Its nodes are there, and a link to the subgraph itself is not drawn.
- A shape DiaCraft does not have opens as a box or as the nearest shape.
- A cross at the end of a link opens as a slanted stroke.
- `\n` always starts a new line, so a label with a path such as `C:\new` breaks there.
- HTML tags and the names of icons stay in the label as text.
- Themes, settings, click actions, icons and pictures are left out.

### Paste a flowchart {#paste}

Copy the text of a flowchart from an editor or a web page, and choose [Paste](ctl:PasteMenu). The shapes are one step you can undo. The paste's message tells what was read differently.

The text must start with the flowchart's first line: `flowchart` or `graph`, with a direction such as `LR` or with nothing after it. Settings and comments may stand before that line. Any other text pastes as text.

A block of a Markdown page pastes as a flowchart when you copy the three backticks round it too. To paste a flowchart's words as text, use [Paste Special](topic:copy-and-paste#paste-special) and choose the text.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft does not write these four types. For a DOT graph or a GraphML file, Save asks for a new file too, and the card says so first. The file you opened stays as it is.

## When a file is refused {#refused}

A file that is not of its type, or has a mistake in it, is refused in words. The drawing you had open stays, and nothing is pasted.

- For a DOT graph, a GraphML file or a Mermaid flowchart, the message names the line of the mistake.
- A compressed GraphML file (`.graphmlz`) is refused. Save it as `.graphml` in the program that made it, and open that.
- DiaCraft opens Mermaid flowcharts only. A sequence diagram, for example, is refused by its name.
