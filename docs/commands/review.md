# Review commands

<!-- generated: commands review -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `comment.add` | New Comment | Review > Comments |  | text: text, the comment: at most 65536 bytes, not blank, no control character but a line break or a tab; id: whole number, optional, the shape the comment is on (default: the page); page: whole number, optional. The id of the page (default: the first page with the shape, else the first page that is not a background). The author is the one `comment.author` says, and the date and time are those of the call, in UTC. A comment on a shape stays with it when it moves, and adding one turns the markers on. A drawing holds at most 100000 comments and 32 MiB of their text. One undo step | edit |
| `comment.author` | Comment Author | Review > Comments |  | name: text, optional. The author's name that comments added are given (not blank, at most 255 characters, no control character); initials: text, optional. The author's initials (at most 8 characters; default: the first letters of the words of the name, at most three, in capitals). It is a setting of the session and not of the drawing: it says what it is, and the name is written into a drawing only by a comment | query |
| `comment.delete` | Delete Comment | Review > Comments |  | comment: whole number, the comment or reply to take away. The replies to a comment go with it. One undo step | edit |
| `comment.edit` | Edit Comment | Review > Comments |  | comment: whole number, the comment or reply to change; text: text, the text that replaces it, as for comment.add. Its edit date is the call's, and at least a second after the date the comment was written. One undo step | edit |
| `comment.list` | Comments | Review > Comments |  | page: whole number, optional, only the comments of this page; id: whole number, optional, only the comments on this shape (with page, else the first page holding it); details: true or false, optional (default false). With true it adds each comment's `anchor` ({x, y}: where its marker is, in paper inches) and `shape_text` (the head of its card: the start of the shape's text). It also adds `shape_gone` (the shape is not on the page: the marker is the page's); after: whole number, optional. Only the comments after this one in the list; limit: whole number, optional, from 1 to 10000 (default 1000), at most this many. Says `markers` (whether the markers show), `total` (how many match) and `more` | query |
| `comment.markers` | Show Markup | Review > Comments |  | show: true or false, optional, whether the comments' markers show on the page (default: the other of what it is). It is a setting of the drawing and no undo step, as the View settings are | edit |
| `comment.next` | Next Comment | Review > Comments |  | from: whole number, optional, the comment to step from (a reply stands for its thread; default: before the first). Answers the next thread's first comment, by page order and then by number, and `wrapped` when it went round from the last to the first. The window shows its page and shape. `comment` is null when the drawing has none | query |
| `comment.previous` | Previous Comment | Review > Comments |  | from: whole number, optional, the comment to step from (a reply stands for its thread; default: after the last). Answers the previous thread's first comment, as comment.next does | query |
| `comment.reply` | Reply | Review > Comments |  | comment: whole number, the comment to answer (a reply to a reply joins the thread of the comment it answers); text: text, as for comment.add. The reply sits where its comment sits. Its date is the call's, in UTC, and at least a second after the latest comment of that place, as a file that holds no thread orders its comments by their dates. One undo step | edit |
| `drawing.compare` | Compare Drawings | Review > Compare |  | other: text, the path of the other drawing, any file that file.open reads, which is read in a session of its own and is never changed; this_is: text, optional. It is newer (the default: this drawing is the newer of the two and the answer says what was changed in it). It may be older: it is the older one and the answer says what was changed in the other; pages: array of whole numbers, optional. The ids of the pages of this drawing to compare (default: every page); kinds: array of text, optional. The ids of the kinds of change to keep, such as moved, text or shape_added (default: every kind); formulas: true or false, optional. Whether a formula that gives the same value is a change of the kind formula (default false); limit: whole number, optional, from 1 to 10000. It is the most items to list (default 10000, and counts holds every change that was found); scope: text, optional. It is drawing (the default) or org, where only the positions of an organization chart are compared, with the kinds position_added, position_removed, name, title, data, reports_to and position_type; results: text, optional. The path of a file that ends in .csv, which the listed items are also written to as CSV, with the header `Page, Shape ID, Shape name, Shape text, Kind, Item, Was, Now`. Its `Was` is always the older drawing's value. It is written whole or not at all, and never over a link, a folder or a file the folder rules do not let a program write. Answers {this, other, this_is, same, total, counts, items, cut, notes}. Its this and other are {name, pages, shapes}, same is true when nothing differs, total is the number of changes found and counts the number of each kind. Its items are at most limit of `{kind, words, page, shape, other, item, was, now}` in the page order and the shape order of this drawing, then the shapes only the other drawing holds. In them `was` is the older drawing's value and `now` the newer one's as plain text. Its cut says whether the walk or the list stopped at a limit, and notes what a person is told besides. It changes nothing in either drawing, records no undo step and opens no dialog | query |
| `master.alt_text` | Master Alt Text | Developer > Shape Design |  | id: whole number, the id of the master, whose shape carries the alt text its instances inherit; shape: whole number, optional. The id of a shape of the master (default: the master's one top-level shape, and a master with none or several is refused naming them); title: text, optional, the title. It is at most 32768 characters, kept character for character, and the empty text clears it; description: text, optional, the longer description, as title; clear: true or false, optional. It sets both texts to the empty text, and is not given with a title or a description. With no title, description or clear the call only reads. The master's page sheet is not read or written. Answers {kind, id, shape, title, description, title_from, description_from, title_master, description_master, title_length, description_length, title_formula, description_formula, title_protected, description_protected, has_alt_text, changed}, as shape.alt_text | edit |
| `page.alt_text` | Page Alt Text | Design > Page Setup |  | page: whole number, optional, the id of the page (default: the first page that is not a background); title: text, optional, the page's title. It is at most 32768 characters, kept character for character, and the empty text clears it; description: text, optional, the longer description, as title; clear: true or false, optional. It sets both texts to the empty text, and is not given with a title or a description. With no title, description or clear the call only reads. Answers {kind, page, title, description, title_from, description_from, title_master, description_master, title_length, description_length, title_formula, description_formula, title_protected, description_protected, has_alt_text, changed}, as shape.alt_text | edit |
| `review.check_accessibility` | Check Accessibility | Review > Accessibility |  | page: whole number, optional, the id of a page to check (default: every page that is not a background). Looks for alt text missing on a shape or a page and alt text that is a file name or a web address (errors), and for a page with a default name and a hyperlink with no description (warnings). It looks at the top-level shapes of each page but its connectors, guides and shapes on hidden layers. Answers {findings, errors, warnings, pages_checked, shapes_checked, shapes_skipped, cut, cut_reason, notes, rules}. Each finding is {rule, severity, page, shape, row, field, name, message, fix}, in the order of the pages and their drawing order, with the fix {action, command, params} that puts it right (add_alt_text, rename_page or edit_hyperlink). There are at most 10000 findings, and cut says the list is cut, as does the check's walk of at most 400000 shapes. Its rules lists the five rules with their severity, title, advice and the count of findings | query |
| `shape.alt_text` | Alt Text | Home > Shape Styles > Alt Text |  | id: whole number, the shape (a group, a member of a group and an instance too), whose alt text is read, set or cleared; title: text, optional, the shape's title, the text a screen reader says first. It is at most 32768 characters, kept character for character, and the empty text clears it; description: text, optional, the longer description, as title; clear: true or false, optional. It sets both texts to the empty text, and is not given with a title or a description; page: whole number, optional, the id of the page (default: the first page with the shape). With no title, description or clear the call only reads, and it reads a shape on a locked layer too (a call that writes is refused there). A text is written to the shape's own row, never to its master's, and clearing writes the empty text and keeps the row, so an instance shows none of its master's. A text that is the shape's own already writes nothing, and a cell a GUARD protects is refused. Both texts are one undo step. Answers {kind, page, id, title, description, title_from, description_from, title_master, description_master, title_length, description_length, title_formula, description_formula, title_protected, description_protected, has_alt_text, changed}. Its title_from and description_from are own, master or none, and the master is the id of the master a text comes from. The formula is the text of a formula that is no string constant (the text above is its result), and a text longer than 32768 characters is answered cut, with its length | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `comment.add` | `{comment}`: a comment by the author `comment.author` says, dated in UTC when it is made. With no `id` it is the page's. It turns the markers on ([Comments](#comments)) |
| `comment.author` | `{name, initials}`: the session's setting, not journaled, and not the drawing's |
| `comment.delete` | `{deleted}`: the comment and the replies to it. A reply alone goes alone |
| `comment.edit` | `{comment}`: the text given, and an edit date after the comment's date. The same text is no step |
| `comment.list` | A query: `{comments, markers, total, more}`, each comment `{id, parent, page, shape, author, initials, author_id, text, date, edit_date, done}`. `details` adds `anchor` (`{x, y}` in paper inches), `shape_text` and `shape_gone`. At most `limit` comments, 1 to 10,000, 1,000 by default |
| `comment.markers` | `{markers}`: Show Markup (Reveal Tags on the Review tab), a setting of the drawing that is **no undo step**, as the View settings are. Without `show` it toggles |
| `comment.next` | A query: `{comment, wrapped}`, the next thread's first comment |
| `comment.previous` | A query: `{comment, wrapped}`, the previous thread's first comment |
| `comment.reply` | `{comment}`: a reply that sits where its comment sits, dated after every comment of that place. A reply to a reply joins the thread of the comment it answers |
| `drawing.compare` | A query: `{this: {name, pages, shapes}, other, this_is, same, total, counts: {kind: n}, items, cut, notes}`. An item is `{kind, words, page?, shape?, other?, item?, was?, now?, mark?}`. With `results`, the items are written to a CSV file |
| `master.alt_text` | `{kind: "master", id, shape, ...}`, as `shape.alt_text` answers: the texts of the master's shape. The master's page sheet is not read or written |
| `page.alt_text` | `{kind: "page", page, ...}`, as `shape.alt_text` answers, for a page: the first that is not a background when `page` is left out |
| `review.check_accessibility` | A query: `{findings, errors, warnings, pages_checked, shapes_checked, shapes_skipped, cut, cut_reason, notes, rules}`. Each finding is `{rule, severity, page, shape, row, field, name, message, fix}`, with the `fix` `{action, command, params}` that puts it right. `rules` lists the five rules with their `severity`, `title`, `advice` and the `count` of findings |
| `shape.alt_text` | `{kind: "shape", page, id, title, description, title_from, description_from, title_master, description_master, title_length, description_length, title_formula, description_formula, title_protected, description_protected, has_alt_text, changed}`: reads, sets and clears the texts of a shape, a group, a member of a group and an instance too ([Alt text](#alt-text-and-the-accessibility-check)) |

## Compare Drawings

Review, Compare, **Compare Drawings** lists the changes between the drawing on view and another drawing file. The command is DiaCraft's
own: the reference application's Review tab has no control that compares two drawings, and its only compare is the org chart's, which
DiaCraft wires to the same walk.

* `drawing.compare` is a **query**: no undo step, no unsaved mark, and no file written but the results file a caller names.
* The window's `window.compareDrawings` opens the dialog. With `other` it compares at once on a copy of the drawing, off the window's
  thread, and opens the Compare pane.
* The command line compares two files with `diacraft-cli compare --changes OLDER NEWER` ([the command line](../cli.md)).

**What `drawing.compare` takes.** `other` is the path of any file `file.open` reads. It is read in a session of its own, on the same
memory budget and under the same folder roots. A file that does not open is `failed` in words, and nothing is compared.

* `this_is` is `newer` (the default) or `older`.
* `pages` names pages of this drawing by `ID`, and `kinds` keeps only the kinds named.
* `formulas` makes a formula that works out alike a change of kind `formula`.
* `limit` is 1 to 10,000, and `scope` is `drawing` or `org`.

**What is paired with what, and nothing by guess.**

* Pages: foreground with foreground and background with background, by `ID`, then by name without regard to case, then by place among
  those left.
* Shapes of a pair of pages, and the members of a pair of groups: by `ID`, then by `UniqueID`. **Two shapes of one `ID` that carry
  two different `UniqueID`s are no pair**: they were given one number, and both are listed, one removed and one added.
* Masters by `UniqueID`, then by universal name. Styles by name.
* The layers of a pair of pages: by name, and then by number for a name that only one of them holds. Those two are one layer that was
  **renamed**.
* A number can move only when an earlier layer is removed. So a layer is paired by its number only when the newer page has no fewer
  layers and each layer paired by name kept its number. Else the one name is listed as removed and the other as added.
* A shape left over is `shape_added` or `shape_removed`. A group left over is one item, whatever it holds.
* The shapes of an `.odg` are numbered by their place, which the answer's `notes` says when either file is one.

**What counts as a change.** Each change has a stable kind:

```text
page_added, page_removed, page_renamed, page_order, page_setup, shape_added, shape_removed, moved, resized,
rotated, flipped, text, text_format, format, geometry, data, user, connections, hyperlinks, layers, master,
order, protection, comments, other
```

For the drawing, the kinds are `masters`, `styles`, `layer_list`, `properties`, `macros`, `pictures` and `formula`. The organization
chart's scope has `position_added`, `position_removed`, `name`, `title`, `data`, `reports_to` and `position_type`.

* A cell is compared **where the drawing's sheets give it** (the shape's own, else its master's or its style's) and **by value**, by
  the rules of the check after a save.
* So a length in another unit, a colour in another spelling, and a value a style gives where the other drawing held it on the shape
  are no change. A formula that works out alike is a change only when `formulas` is true.
* **A cell with the same formula on both sides that works out to another value is derived.** Its cause is listed and not the cell.
* The exception is a shape's frame (`PinX`, `PinY`, `Width`, `Height`, `Angle`, `FlipX`, `FlipY` and a connector's ends), which is
  always judged by value. A connector the routing moved is `moved`.
* **A member of a group is compared in the group's own coordinates**, so a group moved as a whole is one `moved`, and its members none.
* One shape that differs in several kinds gives one item for each. It also gives one for each row of Shape Data, User cells and
  hyperlinks, in the order of the kinds above.
* Items are in the page order and shape order of this drawing, then the shapes only the other drawing holds.
* `was` is the older drawing's value, and `now` the newer one's, whichever is on view.
* A shape's layers are compared **by their names**, whether or not the numbers differ. A deleted layer leaves its number to another, so
  a shape that holds the same number may be on another layer.
* A renamed layer is one `layer_list` item, with its older name and its newer name. The shapes on it are not listed for it: their layers follow
  the page's, which is the cause.
* The drawing's title is one of its `properties`, with the fields of the Properties dialog.
* The cells of the document's own sheet are `properties` too, one item each under the cell's name, such as `User.Tint`. A shape that
  follows such a cell (`TheDoc!User.Tint`) has a derived value, so the item of the document's cell is the one listed.
* What the drawing holds beside its pages, masters and style sheets is listed as items of kind `other`, one for each thing that changed:
  * **Header and footer** (the printed one), **Shape data sets** and **Check Diagram rule sets**;
  * **Data sets** (the imported ones), with their columns' order, width and visibility and the time of their last refresh;
  * **Snap & Glue options**, **Dynamic Grid** and **Default styles** (the styles a drawn shape takes, by name);
  * **Themes** and **Protect Document**.
* **View and bookkeeping are no change:**
  * the selection, the zoom, the open windows and the page on view;
  * Show Markup, and the document sheet's `ViewMarkup`, `AddMarkup`, `LockPreview`, `PreviewQuality` and `PreviewScope` cells;
  * the thumbnail and the results of the last check;
  * the dates a file was saved or printed, who saved it last, and the program that did.

The walk is **charged in steps**, before the work is done, against the budget of the check after a save for the
two drawings.

* Every lookup of a pair costs one probe in a table made once, so no input makes it quadratic.
* A name that many shapes follow (a layer's, a style's, a master's) is charged as long as it is each time a shape reads it.
* Past the budget it stops, with `cut` true and a note in words.
* At most `limit` (10,000) items are listed, and `counts` holds every change that was found.
* The other file is held to `file.open`'s limits, and the reader refuses a hostile file.
* The window runs it on a copy of the drawing, off its own thread, with the work notice shown.

`results` writes the items as a CSV file, one record for each item in the answer's order, with this header:

```text
Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now
```

* `Was` is always the older drawing's value.
* It is written by the writer of the shape reports' CSV, in its dialect: a byte order mark, comma, CRLF, quoting by RFC 4180, and the
  formula guard.
* The file is the items the answer lists: `limit` cuts it as it cuts the list. It is made whole in memory (at most 64 MiB, else
  `failed` in words and no file), and written whole or not at all, by a temporary file in its folder and then a rename.
* A name that does not end in `.csv`, a link, a folder, and a path the folder roots in force do not let a program write are refused in
  words **before the other drawing is read**.
* The pane's Save Results adds `.csv` to a name that lacks it, and asks before it replaces a file of that name.
  The question goes when the pane is closed or another drawing replaces the one compared.
* So the drawing's own file and the other drawing, whose types are none of them `.csv`, are never written. A comparison that fails
  writes nothing.
* The answer's `notes` say the file was saved. When there were any, they say how many values got a quote before them, because a
  spreadsheet would run them, and how many were cut at 32,767 characters.
* `Shape text`, `Was` and `Now` are the answer's own plain texts, at most 80 and 160 characters, as the list shows them.

**The Compare pane.** It docks like the Comments pane.

* Its head names both drawings, and which is the newer. Under it are a legend, and filters by kind with their counts: Added, Removed,
  Moved or resized, Text, Format, Data, Connections, Other.
* Then come the list, under the page of each line, and **Compare Again**, **Save Results** and **Close**.
* **Close** ends a comparison that is still running or waiting, and so does **Cancel** in the dialog for one its OK started: the
  pane does not open again by itself. A comparison that saves its results still writes the file and says so.
* Choosing a line goes to its page and selects its shape. A shape only the other drawing holds selects nothing.
* The **marks** are an outline round each shape with a change: `mark: {page, box, style}` of an item, `box` in paper inches, left,
  bottom, right and top.
* A mark is solid for a shape that changed or that only this drawing holds, and dashed where a shape stood that only the other drawing
  holds, in the theme's colours.
* The window paints them over the page as it paints comment markers, so **they are in no print, export or save**. They go when the
  pane closes.

Org Chart, Organization Data, **Compare** opens the same dialog, titled *Compare Organization Data*, with the
reference application's two Compare type sentences. It runs `drawing.compare` with `scope: "org"`.

* Only the positions of org charts are compared, and the connectors are no items.
* `name` and `title` are the position's Shape Data `Name` and `Title`, `reports_to` the position's manager told by name, and
  `position_type` its kind.
* The reference application's Report type choice is not read. The result is the Compare pane limited to these kinds.

**Not built.** Track Markup overlays, version history, and a merge of two drawings (accept or reject a change). The pairing of shapes
by guess is not built either.

## Alt text and the accessibility check

A shape, a page and a master each carry a **title** and a **description** that a screen reader speaks in place of the picture. The
reference application keeps them in two rows of the sheet's `User` section: `User.visAltText` (the title) and `User.visAltDescription`
(the description). Its Accessibility Checker checks for missing ones.

The engine has the texts and the check. The window has the Format Shape pane's Alt Text tab, the Page Setup dialog's Alt Text tab, the
shape menu's Edit Alt Text row and the Accessibility pane ([below](#what-the-window-does-with-alt-text)). The rules are DiaCraft's own
where no reference says, and each says so. Every command that writes is one undo step, and one that is refused changes nothing.

**What `shape.alt_text` takes and answers.** With no `title`, `description` or `clear` it only reads. `clear` sets both texts to the
empty text.

* `title_from` and `description_from` are `own`, `master` or `none`, and `*_master` the id of the master a text comes from.
* `*_formula` is the text of a formula that is no string constant: the text is its result.
* A text of more than 32,768 characters is answered cut, with its length.
* `page.alt_text` and `master.alt_text` take and answer the same for a page and for a master.

**Where the texts are.** DiaCraft's own, built on what files were seen to hold.

* A sheet's **title** is the `Value` of `User.visAltText`, and its **description** the `Value` of `User.visAltDescription`, found by
  inheritance: the sheet's own row, else its master shape's (an instance, and a member of an instance), else nothing.
* A master's page sheet is **not** a master shape, so an instance never inherits from it. A row deleted on an instance hides the
  master's.
* A text is the cell's value as it is, with no trimming. An error counts as empty.
* **A sheet has alt text** when its title or its description holds a character that is not white space (Unicode `White_Space`).
* Only these two row names are alt text: `visDescription` and a Shape Data row `Description` are not.
* One lookup serves the commands, the check and the exports.

A set writes **the sheet's own row, and never its master's**. DiaCraft's own.

* An own `Value` cell becomes a string constant, with no formula. A sheet with none gets a row made for it, with an empty `Prompt`
  beside it: the form the files hold.
* A text equal to the own value writes nothing: no undo step, and the drawing is not made unsaved.
* **Clearing** sets the own row to the empty text, and never deletes it. So an instance whose master has a title shows none once its
  own is cleared. Clearing a sheet that has no text writes nothing.
* Both texts are one undo step.

A typed text replaces a formula of the cell with the constant. **A cell a `GUARD` protects, on the sheet or by
inheritance, is refused in words**, and nothing changes.

A text given to a command is at most **32,768** characters, and holds none of the controls XML 1.0 cannot hold: a
control other than tab, line feed and carriage return, U+FFFE and U+FFFF. Past that it is refused in words.

* It is kept **character for character**, with no trimming or change of a line break.
* A value of a file that is longer is read whole, and answered cut.

A master is named with its shape: `shape`, or, left out, the master's one top-level shape that is not deleted. A
master with none, or with several, is refused in words that name them.

**The alt text of a shape on a locked layer can be read, and not written**.

* A call of `shape.alt_text` that gives no `title`, `description` or `clear` only reads. The keys given as `null`, and `clear` as
  `false`, give nothing.
* The lock rule asks only of a call that changes the drawing. So the read answers for a shape on a locked layer, as the window's Alt
  Text tab reads one, for the command line, the control channel and the MCP server.
* A call that writes (a title, a description, `clear: true`) is refused in the words of the lock, with nothing changed.
* `page.alt_text` names no shape, and is never stopped by a locked layer.
* **`master.alt_text`'s `id` is a master's, not a shape's**, as the page and stencil commands' are. So a master is read and written
  whatever the layers of the page say: master 1 is not shape 1 of the page.
* The commands that read and write in one call are one list. Every other command reads in a query of its own, as `shape.behavior` and
  `shape.set_behavior` do. A test walks every command with a call that only reads and a call that writes.

**What the check looks at.** Every page that is not a background, in page order, and on each its own findings, then
its **top-level shapes** in drawing order. DiaCraft's own.

* A shape is left out when it is deleted from its master, a guide, on layers that are all hidden, or a connector.
* A connector is a one-dimensional shape whose effective `ObjType` has the routable flag and not the flag that outranks it. It is also
  **one DiaCraft takes for a connector with no `ObjType`**, such as one the `.odg` reader read: a
  one-dimensional shape with an end glued, or a route DiaCraft wrote. That is how the routing takes a connector.
* A group answers for itself, and its members are not looked at. A shape with text and no alt text is still a finding.

**The five rules.** DiaCraft's own.

* `alt_text_missing_on_shape` and `alt_text_missing_on_page` are errors: no alt text.
* `alt_text_is_file_name` is an error, with one finding for each sheet, its `field` saying `title`, `description` or `both`. It finds a
  word of the title or the description that begins with `http://`, `https://`, `ftp://`, `file:` or `www.`. It also finds one that
  ends in a dot and a file type, with a character before the dot.
* The word is compared without case, with its trailing `.,;:!?)]}"'` taken off. The file types are:

  ```text
  png jpg jpeg jpe jfif gif bmp dib tif tiff svg svgz emf wmf webp ico heic pdf vsd vsdx vsdm vss vssx vst vstx odg fodg diacraft
  ```

* `page_has_default_name` and `hyperlink_has_no_description` are warnings.
* Duplicate text is not checked: no source says what it compares.

**A default page name.** DiaCraft's own.

* A page has a default name when its `Name` is `Page-` and digits, with more hyphen and digit groups after: `Page-3`, `Page-1-2`. That
  is the reference application's English default, and a name an older DiaCraft file may hold for a copy of a page.
* It also has one when its universal name is `Page-` and digits, and its `Name` is one word with no space or digit, a hyphen and
  digits: `Seite-4`, a default of another language.

**A link with no description.** DiaCraft's own. A `Hyperlink` row of a checked shape, its own or its master's, with an
address or a sub-address, whose description is empty, white space, or equal to the address. Both are trimmed and compared without
case. One finding comes for each row.

**The cost.** DiaCraft's own.

* The check stops at **10,000 findings**, or when it has walked **400,000** top-level shapes (the most a frame of an export draws), and
  says so (`cut`, `cut_reason`).
* One resolver serves the whole check, and a text is read without a copy.
* A hyperlink's text is compared to 4,096 characters, and a shape with more than 4,096 hyperlink rows has none of them read.
* A page asked for that is a background is left out, and `notes` says why.

**SVG.** DiaCraft writes the SVG standard's own title and description. It writes more than the specification asks, which
writes no group and no name for a shape with no alt text.

* A shape that is drawn is a `<g>` whose first child is a `<title>` holding its alt text's title, and next a `<desc>` holding its
  description, written as they are and escaped. They come around its drawing and, for a group, its members' groups.
* **A shape with no alt text at all has its name as the `<title>`**, and one with no name writes no group.
* The root `<svg>` has the page's title as its `<title>` when the page has one, else the export's title option. It has the page's
  description as its `<desc>`.
* A title or description of white space only is never written.

**OpenDocument Drawing.** In an `.odg` file the title is `svg:title`, and the description `svg:desc`, of the shape's
element. DiaCraft's own.

* **Reading** takes the first plain element of each kind among a shape's own children (character data and nothing else, at least one
  character) as a row of the form the files hold, with every space and line break kept.
* An element that is anything else, and the second of its kind, stays kept markup, and **an element that became a row is not kept**.
  A page's elements are read the same way, and stay in the page's markup.
* **A shape the model made** is written with the elements its **effective** texts need: `.odg` has no masters, so an instance is
  written with its master's. They go before its text and the other children the schema puts before it, and after a frame's content.
  Read again, a text that is still the master's is no row of the shape.
* **A group the model writes** holds one `svg:title` and one `svg:desc`: what its rows say, or else the element the file kept
  that no row reads. The save says which shape lost an element.
* **A save into the file** keeps an element while its row is unchanged, replaces the text of one whose row changed, and takes one out
  when its row is empty.
* It puts one where the schema says when a row has none: a title first, a description after it. A shape written empty is opened for
  them.
* A row in the form the files hold is the file's own markup, and DiaCraft's data carries none of it. A row of another form (a formula
  in a title) is written as its result, and carried whole with the rest of the `User` section.
* **What another program edited stands**: where a carried row says another text than its element, the element's does.
* **A group of the file with no name that has a title and a description may be written from the model alone**, after a visit through
  `.diacraft` or a VSDX file. It is then written with the two elements and no entry of the document file. It has no key to find an
  entry by, and the elements say what its rows say.
* A `User` section of such a group that holds anything beside the two rows, in the form the files hold, is data, and is refused in
  words. A title changed on such a group and saved into the file is refused in words too, as the save leaves a group's elements as
  they are.
* **Not built:** an element is written for a group only when the model made the group, as a group's rows are carried by the document
  file. An element of an instance is not written again when only its master's text changes. A page is written no element, and
  `draw:decorative` is kept and not mapped.

**Files.** The rows are a `User` section like any other. `.diacraft` holds them as the model, and VSDX writes them as they are: a row
read from a file keeps its cells verbatim. A value of 300 characters is saved unchanged, whatever is edited beside it.

### What the window does with alt text

The window sends the commands above, and holds no text of its own. What it shows is read once for each revision of the drawing, page
and selection, through the engine's own lookup, so a box and `shape.alt_text` never disagree.

**The Format Shape pane has a third tab, Alt Text** (`format.options {tab: "Alt Text"}`). DiaCraft's own.

* `Size & Properties`, the name the reference application's documentation gives the tab that holds the section, opens it too. The tab
  holds that section alone, as Size & Position is a pane of its own here.
* It has a **Title** box (one line), a **Description** box (five lines), how many of 255 characters each holds, and **Clear Alt
  Text**.
* **A value is sent when the Title box is ended with Enter, or either box lets go of the keyboard** (Tab, or a click elsewhere). Esc
  puts the old text back.
* It sends one `shape.alt_text` for one shape, and one `command.batch` of them for several: **one undo step**. A box passed through,
  or left with the text it showed, sends nothing. A value goes to the shapes the box showed, as for the other fields.
* Tab goes Title, Description, then the buttons. The boxes are named *Alt text title* and *Alt text description* for a screen reader,
  and are disabled in its tree when quiet.

**A text a shape inherits is ghost text in the empty box**, under a line that says it comes from the master (its
name). DiaCraft's own.

* Typing writes the shape's own row, and never the master's.
* **Use master's title** and **Use master's description** appear for a shape that has a row of its own over a master that has text.
  One press is one `sheet.set_cell` with an empty formula for each such shape, in one undo step, which takes the shape's own text away
  so that it inherits again.
* A title cleared in the box is an empty own text, and hides the master's. It shows no ghost.

**Several shapes.** DiaCraft's own: the specification greys the boxes for several shapes.

* Up to 256 shapes, a batch's limit, show the text they share, and "(multiple values)" as ghost text where they differ. Past 256 it is
  refused in words.
* An edit writes all of them.
* **Clear Alt Text** empties both texts of every shape, which is also the way to blank a text the shapes disagree on.

**Both boxes take at most 255 characters, typed or pasted.** The reference application's Description box does, and the
Title box's own limit is not published. The count says "the box takes no more" at 255.

* A line break pasted into the Title is a space. The Description keeps its line feeds, and a carriage return is a line break too.
* Nothing else is trimmed or changed, so spaces, right-to-left text and combining marks are kept character for character.
* A text a formula makes is shown as the formula's text, and typing replaces it with the text typed.
* **These take no typing**, and the boxes are drawn quiet with the words under them:
  * a text a `GUARD` protects;
  * a text a file made longer than 255 characters, shown cut with its length (a save keeps all of it);
  * a shape on a locked layer, with the engine's words;
  * more than 256 shapes, and no shape selected.
* A text the engine refuses (a control character, or a layer locked while typing) is said under the box in the engine's words, and
  nothing changes.
* Protection cells (`LockFormat` and the others) do not stop alt text: no command of the engine reads them for a `User` row.

**Edit Alt Text...** is a row of the shape's right-click menu, and of a lane's or a phase's. The Format Shape pane opens
at the Alt Text tab, with the Title box ready for typing. DiaCraft's own: the specification's shape menu has no such row, and its place
after Format Shape is a design choice.

* `window.altText {of?, id?, page?}` does the same for the shape `id` on its page, shown and selected. Left out, it takes the shapes
  selected, and with none it refuses in words.
* With `of: page` it opens Page Setup on its Alt Text tab, with the Title box ready.
* A connector's menu has no such row.

**Page Setup's Alt Text tab** (`window.pageSetup {tab: "Alt Text"}`) holds the page's Title and Description in the
dialog's draft.

* OK adds one `page.alt_text`, with only the text that was changed, to what OK sends. With the other tabs' changes it is the one undo
  step of the dialog.
* Cancel and Esc send nothing, and Enter in the Description is a line break, and not OK.
* The boxes follow.

Review, Accessibility, **Check Accessibility** opens the **Accessibility** pane
(`window.pane {pane: accessibility}`). DiaCraft's own.

* It holds a Recheck button, and a summary: `5 errors, 2 warnings`, or "No accessibility problems found". It says how many pages and
  shapes were checked.
* Then come the groups **Errors** and **Warnings**, each of which folds. Each lists its rules with a count, and each rule its items: a
  shape's name with its page's, or the page's name.
* **An item opens its finding** (`window.showFinding {rule, page, shape?, row?}`): the page is shown, the shape alone is selected, the
  item is marked, and the pane scrolls to its details.
* The item marked shows **Additional Information** (the finding's message and the rule's advice) and its fix: **Add Alt Text**
  (`window.altText`), **Rename Page** (Page Setup on its Page Properties tab) or **Edit Hyperlink** (the Hyperlinks dialog on the
  shape).
* **The pane checks when it is first drawn, and again after each edit, once for each revision and never for each frame.**
* A check that was cut (past the engine's 10,000 findings or its walk of shapes) is not made again by itself, as the drawing is too
  big to check after every edit. The pane says so until Recheck is pressed.
* A rule lists at most 200 items. The command lists them all.
* The Tips group is not drawn: none of the five rules is a tip.

**Not built.** The Alt Description column of a data wizard, PDF tagging (the check's PDF option), text contrast, a reading order, the
Tips group, and a window to edit a master's shape: alt text on a master is set by `master.alt_text` alone. The web app's Alternative
Text dialog and the page tab's Alt-Text row are not built either.

## Comments

Review, Comments: what a reviewer says about a shape or a page. A comment names its page and its shape by `ID`, so **it stays with the
shape when the shape moves**, and nothing is written to it by a move. A comment with no shape is the page's.

* A reply is a comment with a parent: a thread is one level deep.
* Every edit is one undo step, and a call that is refused changes nothing, in words.
* The rules are DiaCraft's own where no reference says, and each says so.

`New Comment` adds a comment to the selected shape, or to the page when nothing is selected. The limits are DiaCraft's
own.

* The text is not blank, holds no control character but a line break or a tab, and is at most 65,536 bytes.
* A drawing holds at most 100,000 comments, 10,000 authors and 32 MiB of comment text.
* The shape must be on the page.
* The date is the session's clock in UTC (`2031-03-07T20:05:09Z`), as fields are.
* A comment's edit date is its date when it is made, and its kind the plain one (`AutoCommentType` 0), as the reference application
  writes them.

Replies can be written in the pane. How they are kept is DiaCraft's own.

* A reply's parent is a comment that has none. A reply to a reply is a reply to the first comment of that thread.
* A file that holds a chain of replies is read with the chain made one level deep, in one pass. A parent that is not there, a comment
  its own parent and a loop leave the comment a thread's first.

A reply is dated when it is made, and at least a whole second after the date of every comment on its thread's page
and shape.

* A VSDX file says no thread, and the reference application shows the comments of one page and shape as one thread, in the order of
  their dates. A second thread on the same shape counts too.
* An edit is dated when it is made, and at least a second after the comment's date, so an edited comment's edit date is never its date.
  This is DiaCraft's own.
* A date read from a file is kept as read.

A comment taken away takes its replies. DiaCraft's own.

* **A shape taken out of the drawing (`shape.delete`, a cut, a layer's shapes) takes its comments, and a page taken out takes its
  comments.** A file's comment entry that names a removed page or shape is removed with it. Undo brings them back.
* A shape that goes some other way (an ungroup) leaves its comments, which then show as the page's (`shape_gone`).
* A copy of a page does not copy its comments.

Comments show only while markup display is on, which adding one turns on. Show Markup is `ShowCommentTags` of
the comments part, and absent means shown.

**Next and Previous.** DiaCraft's own: no reference says how they order comments.

* The stops are the threads' first comments, by the pages' order in the drawing, and then by number.
* The answer wraps from the last to the first, and says so.
* A reply as the place stands for its thread. With no place, next is the first and previous the last.

The author comes from a setting: there is no account. DiaCraft's own.

* The author is the session's: `Author`, with the initial `A`, until `comment.author` sets a name and initials.
* A name is not blank, and at most 255 characters. Initials are at most 8; when none are given, they are the first letters of the
  name's words, at most three.
* The same name and initials are one author of the file.

The list is in the order the comments were made, paged by `after` (the number of the last comment of the page
before) and `limit`. The details are one walk of each page the comments are on. DiaCraft's own.

**Where a marker stands.** DiaCraft's own: no source gives the place.

* A comment on a shape has its marker at the top right corner of the box round the shape's corners on the page.
* A comment on the page, or on a shape that is not there (a file may hold one), has it at the page's top right corner, 0.3 in inside
  it.

A card is headed by the text of the shape it belongs to: its first 80 characters, its line breaks as blanks.

### Comments in files

**VSDX.** A VSDX file holds comments in its comments part (`comments.xml`): `AuthorList`, `CommentList` and `ShowCommentTags`.

* A save into the file rewrites the part the read took as the comments part, and no other. A save from the model and a drawing never
  saved write it.
* A part the model cannot hold exactly, or one over the size of a small part, stays the bytes it is, with a warning.
* **VSDX's part has no replies, so a reply is written as a comment on the page and shape of its thread's first comment, and nothing in
  the part links the two.** The comments are written in `CommentID` order, with no `ParentID`, no attribute of DiaCraft's, and no
  modern comments or persons part. A file's own such parts are kept as bytes.
* DiaCraft's own part (the solution part that carries other formats' data) holds an item of the kind `comments`. It holds a `link` for
  each reply, with its number and the number of the comment it answers, stamped with what the comments part says.
* The item is written when a reply of the drawing was made in DiaCraft or read from such an item. It is also written when the part
  alone would be read as other threads: two threads on one page and shape, or a thread whose first comment is not its earliest.
* **A read with no item that fits the part makes the comments of each page and shape one thread**, the earliest `Date` first and the
  others replies to it in date order, ties in `CommentID` order.
* That covers another program's file, the reference application's included, and a file whose comments another program changed. There
  the stamp does not match, and the item's links are left out.
* Dates are compared as instants, and a date with no zone is taken as UTC.
* A save that changes no comment leaves the part and the item as they were.
* **The part is written as it was read**: no attribute the file lacked (an author's `Initials` or `Name`, the root's `xml:space`), and
  an empty `Initials` or `Name` only where the file had one.
* A part the model makes has `xml:space="preserve"` only where a text needs it: a line break, a tab, a run of blanks, or a blank at an
  end. A part read from a file that had none is written with none.

**`.diacraft`** holds the whole model (`comment-list`, [the format's model](../diacraft-format.md#3-the-model)), replies included.

**An `.odg` holds a page's comments as `office:annotation` elements**, from a save from the model and a save into the file alike.

* The ODF 1.4 schema puts them at the end of a `draw:page`. Each is `dc:creator`, `dc:date` and `meta:creator-initials`, a `text:p` for
  each line of the text, `svg:x` and `svg:y` (the place), and DiaCraft's attributes `diacraft:version`, `id`, `shape`, `parent`, `done`
  and `edited`.
* A comment the model made is written at its marker. One read from a file keeps the place the file gave.
* LibreOffice 26.8.2.2 shows them. It reads `office:annotation` and its own `officeooo:annotation` (which the reader takes the same),
  and writes `officeooo:annotation` with a place, an author, initials, a date and the lines, and none of DiaCraft's attributes.
* **A save into the file** takes out only the annotations the reader took as comments, which its index says. It writes the page's
  comments at the end of the page when they differ from what the file read as.
* A page whose comments are as the file has them keeps their bytes, and an annotation the model cannot hold stays where it is.
* **A shape a comment is on is named by its number.** A shape the model made keeps its `ID` in the file, as a shape another shape
  names does. A shape of the file is tied by the number the reader will give it.
* A save that renumbers a page's shapes writes the comment of a shape that has no `ID` of its own as a comment of the page, so a tie is
  never to another shape.
* A later save in the same session that leaves the numbers alone ties it again. Once the file is closed and opened again, it is a
  comment of the page, and stays one.

### What the window does with comments

Review, Comments, `New Comment` (`window.newComment`) opens the Comments pane, with a box for the comment on the shape selected or on the
page. Post sends `comment.add`.

* The pane lists the threads in cards, page by page, and on each page the page's own comments before those on its shapes. A card has
  the author, the date, a delete X, the text, Edit and Reply.
* Above them is a **Filter by** list, then a Show Markup box, and the `New Comment`, Previous and Next (`window.stepComment`) buttons.
* Clicking a card's head, or a marker on the page, opens the comment (`window.showComment`): its page, its shape selected, its card in
  view.
* The open card's comment is in a box to type in, whose first change opens the edit, until Expand Comment shows it as text, with no
  Edit button. Collapse Comment takes it back. The elements are `comments.textbox.<id>` and `comments.expand.<id>`.
* A card says `(edited)` after a date whose comment has another edit date.
* Escape cancels the box a comment, a reply or an edit is typed in (what the Cancel button does), and leaves the drawing's selection as
  it was.
* A box that holds text stays open: an unposted comment or reply that is not blank, or a change to a comment's text. `New Comment`,
  `Reply` or `Edit` then brings it into view with the keyboard and opens no other box. Filter by goes back to All when it hides that
  card. Another drawing forgets what was typed.
* A frame draws in full the cards near the view and the cards that hold a box. A card out of view keeps the height it was last drawn
  with.

**Filter by** is a drop-down. The choice is the window's: no command, no undo step, not saved.

* **All**, chosen at first; **Page**, the page on view; **Recent**, every thread, and choosing it selects the page of the latest
  comment or reply.
* **Collapsed**, none, as no thread counts as collapsed; **Expanded**, every thread.
* Then one entry for each author, in the order they first wrote, which lists the comments and replies that author wrote.
* The elements are `comments.filter` and `comments.filter.<entry>`: `all`, `page`, `recent`, `collapsed`, `expanded`, `author.<n>`.

**The Review tab.** The Comments Pane split button toggles the pane. Its menu has two items: Comments Pane (`window.pane`, as the
button, ticked while the pane is open) and Reveal Tags (`comment.markers`, ticked while the markers show).

* The group has no Ink control: Ink is on the Draw tab.
* The Comments button at the right of the title bar opens and closes the pane.
* The shape's right-click menu has **Add Comment** (`window.newComment`).
* **The window paints the markers over the picture, and they are no part of what print, export or the pictures draw: comments are not
  printed.**

**Not built.**

* In an `.odg`, some annotations stay in the markup, are counted (`annotation_kept`), and are no comments. One is an annotation the
  model cannot hold exactly: formatting, a list, a style, a second author, a date string, text of its own, or text past the cap of a
  comment. The others are one past the caps of a drawing, one inside a shape or a paragraph, and one of a master page.
* A save by LibreOffice drops DiaCraft's attributes, so a file it saved holds flat comments on the page.
* A comment's place in an `.odg` is the marker's when it was written, and does not follow the shape later.
* The setting that hides the markers, a VSDX comment's kind other than the plain one, and an author's address are not written. The save
  says so.
* In a VSDX file the reference application shows each page and shape's comments as one thread. So two threads on one shape, and a reply
  to a reply, show at one level there.
* In a file DiaCraft reads by page and shape, deleting the first comment of such a thread deletes the others.
* The `Done` mark has no control (the model holds it). Track Markup and the Reviewing pane are not built.
* A VSDX file's modern comments (`moderncomments.xml`) are kept as bytes.
