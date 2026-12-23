---
id: comments
title: Add and review comments
summary: Comment on a shape or a page, reply, edit and delete comments in the Comments pane, step from one to the next, and show or hide the markers.
keywords: comments, comment, comments pane, review, note, reply, thread, markup, show markup, reveal tags, markers, filter by, next comment, previous comment, author, initials, commenting as, delete comment, edit comment, feedback
aliases: comments-pane
description: Leave a comment on a shape or a page, reply to it, edit or delete it in the Comments pane, step through the comments and show or hide their markers.
---
A comment is a note about a shape or a page: a question for a colleague, a reminder, a change to make. It stays with its shape when the shape moves. Comments are saved with the drawing, but they are never printed, and an exported picture leaves them out.

## Add a comment {#add}

1. Select the shape the comment is about, or select nothing to comment on the page.
2. On the Review tab, choose [New Comment](ctl:ReviewNewComment). The shape's right-click menu has **Add Comment** too, and the pane has **New Comment** at its top.
3. The Comments pane opens with a box for the comment. Type it and choose **Post**.

A marker appears at the top right of the shape, or of the page. Posting is one step, so [Ctrl+Z](key:Cmd+Z) takes it back. [Esc](key:Escape) or **Cancel** leaves the box and posts nothing.

## The Comments pane {#pane}

[Comments Pane](ctl:CommentsPaneSplitButton) on the Review tab opens and closes the pane. So does **Comments** at the right of the title bar, whose number says how many comments the drawing holds. The pane opens with the other panes at the right of the drawing area: see [Open and arrange the task panes](topic:task-panes).

The pane lists the comments as cards, page by page. On each page, the comments on the page itself come before those on its shapes.

A card is headed by the start of its shape's text, or **Page** for a comment on the page. Under it are the author, the date and time in UTC, the text and the replies. A card says *(edited)* after a comment that was changed.

Click a card's head, or a marker on the page, to go to the comment: its page comes into view and its shape is selected.

The card then shows its comment in a box, so you can change it right there, then **Save** or **Cancel**. **Expand Comment** shows the comment as text, in full, and **Collapse Comment** brings the box back.

At the top of the pane, **Filter by** chooses the comments the pane lists:

- **All**, chosen at first: every comment of the drawing.
- **Page**: the comments of the page on view.
- **Recent**: every comment, with the page of the newest one brought into view.
- **Collapsed**: no comment, since none counts as collapsed. **Expanded** lists every comment.
- The name of each person who commented: the comments and replies that person wrote.

## Reply, edit and delete {#reply}

- **Reply** under a card opens a box for an answer. **Post** adds it to the comment's thread.
- **Edit** opens the comment's text to change it. **Save** keeps the change, and **Cancel** drops it.
- The **X** on a card deletes the comment with its replies. The **X** on a reply deletes only the reply.

Each is one step that [Undo](cmd:edit.undo) takes back. A shape you delete takes its comments with it, and undoing the delete brings them back.

A box that holds text stays open. **New Comment**, **Reply** or **Edit** then brings that box into view, with the cursor in it, instead of opening another one.

## Go from one comment to the next {#step}

**Previous** and **Next** at the top of the pane go to the comment before or after the one open. They go through the threads page by page, in the order of the pages, and from the last back to the first.

## Markers on the page {#markers}

A comment shows on the page as a small speech bubble with its author's initial. It stands at the top right corner of its shape, or of the page for a page's comment. A thread with replies is one marker, and the marker of the comment that is open has a ring. Click a marker to open its comment.

**Show Markup** at the top of the pane shows or hides the markers. So does [Reveal Tags](ctl:ShowTags) in the menu under the Comments Pane button, which has a tick while they show. [Comments Pane](ctl:CommentingPane) in that menu opens and closes the pane. Adding a comment turns the markers on.

## Your name {#author}

**Commenting as** in the pane gives the name and the initials of your new comments: **Author** and **A** until you change them. Choose **Change**, type a name and up to eight letters of initials, and choose **OK**.

The name is yours for this session. It goes into the drawing only with a comment, and it changes no comment already written.

## In saved files {#files}

A `.diacraft` drawing keeps every comment and reply. VSDX and OpenDocument drawings keep the comments too. VSDX has no replies of its own, so DiaCraft adds a note of which comment each reply answers. Another program may show a thread's comments one after another.

DiaCraft does not mark a comment as done.
