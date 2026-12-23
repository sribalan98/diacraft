---
id: the-process-tab
title: The Process tab
summary: The Process tab's Diagram Validation group checks a drawing against rules. Its subprocess, workflow and export controls are greyed.
keywords: process tab, process, subprocess, sub-process, link to page, check diagram, validate, validation, rules, issues window, workflow, stage outline, export to document, not available
description: The Process tab's Diagram Validation group checks a drawing against its rules. Its subprocess, workflow and export controls are greyed, with ways round them.
---
The Process tab is for work on process diagrams across pages and files. Its Diagram Validation group works: see [Check a diagram](topic:check-diagram).

The controls of its other groups are greyed, and each tip says "Not available yet". This topic says what DiaCraft offers in their place. To draw a process, see [Draw business process diagrams](topic:business-process-diagrams) and [Cross-functional flowcharts](topic:cross-functional-flowcharts).

## Subprocess {#subprocess}

**Create New**, **Link to Existing** and **Create from Selection** are greyed. DiaCraft does not move part of a process to a page of its own by itself.

Instead, put the steps on another page yourself and link the shape to that page. Select the shape, choose [Link](ctl:HyperlinkInsert) on the Insert tab, and choose the page in the **Page** list.

With no shape selected, hold Ctrl and click the shape to show the page. See [Add hyperlinks to shapes](topic:add-hyperlinks).

## Diagram Validation {#validation}

[Check Diagram](ctl:DiagramCheckMenu) checks a diagram against the rules of its kind, such as a decision with one way out. It lists what breaks them in the Issues pane. [Ignore This Issue](ctl:IgnoreThisIssueMenu) hides an issue or a rule you accept, and [Issues Window](ctl:IssuesWindow) shows or hides the pane. See [Check a diagram](topic:check-diagram).

Whether a drawing can be read with a screen reader is a separate check: see [Check a drawing's accessibility](topic:accessibility-check).

## Workflow {#workflow}

The workflow group's **Import**, **Export**, **Stage Outline** and **Create Workflow** are greyed. DiaCraft does not exchange a process with a workflow server.

## Export {#export}

The Export group's one button is greyed. DiaCraft does not write the process's steps into a text document. To put the diagram in a document, export it as a picture: see [The View tab](topic:the-view-tab#export).
