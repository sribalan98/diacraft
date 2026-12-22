---
id: accessibility-check
title: Check a drawing's accessibility
summary: Find the shapes and pages a screen reader cannot describe, give them alt text, and fix the page names and links the Accessibility Assistant points out.
keywords: accessibility, accessible, check accessibility, accessibility checker, accessibility assistant, alt text, alternative text, screen reader, title, description, errors, warnings, recheck, page name, hyperlink, fix, a11y
aliases: accessibility-assistant
description: Find the shapes and pages a screen reader cannot describe, give them alt text, and fix the page names and links that the Accessibility Assistant points out.
---
A person who uses a screen reader hears a drawing through its alternative text: a title and a description for each shape and page. The Accessibility Assistant finds what is missing, and takes you to each place to put it right.

## Run the check {#check}

On the Review tab, choose [Check Accessibility](ctl:AccessibilityChecker). The **Accessibility Assistant** pane opens with the other panes at the right of the drawing area: see [Open and arrange the task panes](topic:task-panes).

At the top, a line counts the errors and warnings, such as *4 errors, 1 warning*. The findings stand under **Errors** and **Warnings**, which you can fold. Each finding has a count and, under it, the shapes and pages it concerns, such as *Rectangle (Page-1)*. When the check finds nothing, the pane says so.

## What the check looks for {#rules}

| Finding | Kind | Why it matters |
|---|---|---|
| A shape with no alt text | Error | A screen reader says a shape's alt text in place of the shape |
| A page with no alt text | Error | A screen reader says a page's alt text when it reaches the page |
| Alt text that is only a file name or a web address | Error | It says nothing about what is shown |
| A page that keeps its default name, such as Page-1 | Warning | The name does not say what the page holds |
| A link whose description is empty or only repeats the address | Warning | It tells a reader nothing about where the link leads |

The check looks at every foreground page, in order, and at the shapes at the top of each page. A group answers for its members. Connectors, guides and shapes on hidden layers are left out.

Background pages are left out too, since their shapes show on the pages that use them. A line names each one left out.

## Fix a finding {#fix}

1. Click an item. DiaCraft shows its page and selects its shape.
2. Read **Additional Information**: why the finding matters and how to put it right.
3. Choose the fix the pane offers.

- **Add Alt Text** opens the Alt Text tab of the Format Shape pane for a shape, or of Page Setup for a page.
- **Rename Page** opens Page Setup on Page Properties, where you give the page a name that says what it shows.
- **Edit Hyperlink** opens the Hyperlinks dialog, where you give the link a description. See [Add hyperlinks to shapes](topic:add-hyperlinks).

The pane only finds and points: nothing in it changes the drawing. Each fix is made in the place it opens, as a step that [Undo](cmd:edit.undo) takes back.

## When it checks {#when}

The pane checks the drawing when it opens, after each change to the drawing, and when you choose **Recheck**. A line under the button says how many pages and shapes it checked.

On a very large drawing, the check stops after many findings or many shapes. The pane then says the list is cut, and does not check again by itself after each change: choose **Recheck**. The pane lists at most 200 items under a finding.

## Give a shape alt text {#alt-text}

1. Select the shape, or several shapes.
2. Right-click and choose **Edit Alt Text...**, or open the Format Shape pane and its **Alt Text** tab.
3. Type a short **Title** and, if it helps, a longer **Description**. Each takes up to 255 characters.

The text is kept when you press [Enter](key:Enter) in the Title box or leave the box. [Esc](key:Escape) puts the old text back. **Clear Alt Text** empties both boxes. See [Format shapes in the Format Shape pane](topic:format-shape#alt-text).

A shape dropped from a stencil may show its master's text in grey: the text it has until you type its own. **Use master's title** or **Use master's description** brings the master's back.

A page's alt text is on the Alt Text tab of [Page Setup](topic:page-setup#alt-text).

## Where alt text goes {#exports}

Alt text is saved with the drawing. An SVG export writes each shape's title and description into the picture, where a screen reader finds them.

## What the check leaves out {#not-yet}

The check does not look at the contrast of text, the reading order of shapes, or two shapes with the same alt text. A master's alt text cannot be changed in the window.
