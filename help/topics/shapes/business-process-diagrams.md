---
id: business-process-diagrams
title: Draw business process diagrams
summary: Draw EPC, fault tree, cause and effect, audit, TQM, value stream, house of quality and work flow diagrams with the Business Process stencils.
keywords: business process, epc, fault tree, cause and effect, fishbone, ishikawa, audit, compliance, tqm, value stream, house of quality, qfd, work flow, drill-down, kanban
site: no
---
Twelve stencils in **More Shapes**, **Business**, **Business Process** hold the shapes of business process methods. The Drill-down Diagram Shapes stand in **Business**, **Drill-down Diagram**. Each stencil is closed in a new drawing: open it from **More Shapes**, or start from a template that opens it.

| Stencil | For |
|---|---|
| Compliance Shapes | risks, controls, assertions, inputs, outputs, reviewers and roles |
| EPC Diagram Shapes | event-driven process chains: events, functions and the AND, OR and XOR connectors |
| Fault Tree Analysis Shapes | the gates and events of a fault tree |
| Cause and Effect Diagram Shapes | a fishbone diagram: the effect, categories and causes |
| Audit Diagram Shapes | audit flowcharts, with checks, references and a title block |
| IT Service Management Shapes | people, desks, incidents, requests, changes and agreements of an IT service |
| Process Improvement Flowchart Shapes | flowchart steps that hold process improvement data |
| House of Quality Shapes | the matrices, labels and roof of a house of quality |
| TQM Diagram Shapes | total quality management charts, marks, lines and frames |
| Value Stream Map Shapes | the processes, inventory, arrows, kanban and timeline of a value stream map |
| Work Flow Diagram Shapes | the departments and people of a work flow diagram, each with its name below |
| Drill-down Diagram Shapes | the node of a drill-down diagram |

## Glue a cause to the line it feeds {#causes}

In a cause and effect diagram, each cause points at the line it feeds. A category points at the effect's spine, a primary cause at a category, and a secondary cause at a primary cause.

1. Drop **Effect** where the problem goes, and type the problem on it.
2. Drop a **Category** above or below the spine, with its arrowhead on the spine.
3. Drop causes the same way, each with its arrowhead on the line it feeds.

A cause whose arrowhead is glued to its line keeps its place along that line when the line moves. In this version a script or a program glues it, with the command `connector.reconnect`; a drag in the drawing window places the arrowhead on the line without glue. Only the effect, the categories and the primary causes take a cause's arrowhead.

## Grow a house of quality {#house}

A house of quality grows by whole cells: a cell keeps its size, and the matrix gets more rows or columns.

- Drag a side handle of a matrix outward or inward. The matrix takes the number of rows or columns nearest the size you dragged to.
- Right-click the matrix and choose **Add Row**, **Subtract Row**, **Add Column** or **Subtract Column**.

Each change is one step that [Ctrl+Z](key:Cmd+Z) takes back. Drop **Ratings**, **Value** or **Correlations** in a cell, then right-click it to choose its kind.

## Change a shape from its menu {#menus}

Many of these shapes have items of their own on the right-click menu:

- **Off-page reference** has **Outgoing**, **Incoming**, **Circle** and **Arrow**, which change its outline.
- A tagged step or document has **Untagged**, which hides its tag.
- The small TQM marks have **White Fill**, which makes a filled mark hollow.
- Value stream arrows have **Change Arrowhead...**, which opens the line ends.
- **Properties** opens the shape's data.

An item that DiaCraft does not carry out is shown greyed.

## Drill-down diagrams {#drill-down}

The Drill-down Diagram Shapes list one shape, **Pivot Node**. A node dropped on a page is one empty node. The diagram itself makes its other parts: the breakdown, the title, the information block and the connector. A program can drop them by their ids.
