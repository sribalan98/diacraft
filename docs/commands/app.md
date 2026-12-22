# App commands

<!-- generated: commands app -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `app.version` | Version |  |  | none | query |
| `command.batch` | Run Commands Together |  |  | commands: array of {command, params} objects, at most 256, run in order and numbered from 0 in errors; label: text, the name of the one undo step they make (optional, default "Batch") | edit |
| `edit.redo` | Redo | Edit | `Cmd+Shift+Z` | none | edit |
| `edit.undo` | Undo | Edit | `Cmd+Z` | none | edit |
| `help.search` | Search Help |  |  | query: text, the words to look for. Each must start a word of a command's label, menu or keywords, or of a help topic. The first 255 characters and 16 words are read; limit: whole number from 1 to 50, optional (default 10). It is the most commands and the most topics answered; topics: true or false, optional (default true), whether to search the help topics too; lang: text, optional, a language tag such as de. The topics are in that language where the help has it (default en, English) | query |
| `help.topic` | Read a Help Topic |  |  | id: text, the id of a topic, as help.topics and help.search answer it; lang: text, optional, a language tag such as de, the language of the topic where the help has it (default en, English) | query |
| `help.topics` | List Help Topics |  |  | none | query |
| `window.settings` | Window Settings | View > Show |  | none | query |
| `window.settings.set` | Show | View > Show |  | rulers: boolean, optional, the rulers show (View, Show, Ruler: ShowRulers of the drawing window); grid: boolean, optional, the grid shows (View, Show, Grid: ShowGrid); guides: boolean, optional, the guides show (View, Show, Guides: ShowGuides); connection_points: boolean, optional. The connection points of the shapes show whatever the tool (View, Visual Aids, Connection Points: ShowConnectionPoints) | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `app.version` | A query that needs no drawing: `{app, version, git, year}`, the program's name `diacraft`, its version, the build line and the year of that build's commit. The build line is `0.2.0` for a build of its tag, `0.2.0-dev+aab1664d` before the tag exists, or `unknown` |
| `command.batch` | `{results}`: each step's answer, in order. The steps are one undo step named `label`, all or nothing ([](README.md#rules-for-every-command)). A failed step is named by its number, from 0, and its command. A batch holds no batch, no undo or redo, and no command that opens, makes, saves or exports a drawing |
| `edit.redo` | `{label}`: puts back the step that Undo took back, and answers its name ([Undo step names](#undo-step-names)) |
| `edit.undo` | `{label}`: takes back the latest step and answers its name. The step of a Delete or a Cut answers `{label, selected, page}` |
| `help.search` | A query: `{commands: [{id, label, menu, shortcut, enabled, disabled_reason?, matched}], topics: [{id, title, summary, url?}]}`, at most `limit` of each ([Help for programs](#help-for-programs)) |
| `help.topic` | A query: `{id, title, summary, markdown, url?, links}`, the body of one topic ([Help for programs](#help-for-programs)) |
| `help.topics` | A query: `[{id, title, section}]`, in the order of the help home. `section` is `null` for a topic no section lists |
| `window.settings` | A query: `{rulers, grid, guides, connection_points, held}`, what the drawing shows, each a boolean. `held` is the flags its windows part holds, each a boolean or `null` where it holds no value. It is `null` when the drawing holds no windows part |
| `window.settings.set` | The settings as `window.settings` gives them. The drawing is changed and unsaved, **no undo step is made** and no revision moves. Nothing changes at all when every value given is what the drawing shows already |

## Undo step names

**What each step of the undo history is called.** A step is named as the reference application names it,
by what the edit did. The Quick Access Toolbar's Undo and Redo show the name. `edit.undo` and `edit.redo` answer it as
`{label}`, and an Undo of a Delete or a Cut answers more.

- **Drop On Page** is a master dropped: by `shape.drop`, from a stencil file, or as a group a rule builds. So is
  `connector.autoconnect` with a `master`, which drops it and joins it ([](connectors.md)), and with a
  drawn line as `to`.
- **Add Segment** is a path that goes on: `shape.draw` with `continue`, from either vertex.
- **Move Object** is a shape moved by `shape.move`. With `keys: true`, which the window's arrow keys send, the step is
  **Move Objects**.
- **The result chooses** between those and the two list names, after the step is settled: the joins of and the
  layout of the lists. If a shape the command made or moved is in a classifier's list it was not in before, the step is
  **Insert into List**. An item is tied both ways.
- Else, if one of them left a classifier's list it was in, the step is **Remove from List**. Else it keeps the command's
  own name. A container and a lane of a cross-functional flowchart are no classifier's list. A paste or a duplicate whose
  copy joins a list keeps **Paste** or **Duplicate**.

The other names:

| Command | Step name |
|---|---|
| `shape.move_control` | Modify Control |
| `connector.edit_path` | Manual Edit |
| `shape.set_text` | Set Text |
| `shape.duplicate` | Duplicate |
| `shape.change` | Change Shape |
| `shape.flip` | Flip Shape |
| `connector.reverse_ends` | Swap Ends |
| `shape.order` to the front or the back | Bring to Front and Send to Back |
| `shape.rotate` by a quarter turn: `by` of 90 or -90, and no `about` | Rotate Shape |
| `shape.run_action` of a behaviour of a master, or of a formula that sets cells | Shape Action. Set to Default Size keeps its own |
| `shapedata.set` | Shape Data |
| `comment.add` and `comment.edit` | Modify Comment Text |
| `swimlane.insert`, and the Swimlane tile dropped on a lane | Insert Swimlane |
| `orgchart.picture_set` | Insert Picture |
| `orgchart.picture_hide` | Hide Picture or Show Picture |
| `orgchart.picture_delete` | Delete Picture |
| The Text dialog's OK: `format.text` with `label` | Character Properties. An OK whose changes are all of the Font or the Paragraph tab keeps Format text |
| The Hyperlinks dialog's OK: `hyperlink.set` with `label` | Insert Hyperlinks. `hyperlink.add` is that by itself |
| Home › Font › Change Case › Capitalize Each Word: `format.text` with `label` | Capitalize Each Word. The menu's other three items keep Format text |
| A paint by the Format Painter: one `command.batch` | Paste Format ([](format.md)) |
| A drop on another page's tab: `shape.transfer_page` | Move Shapes to Page, and with Ctrl Copy Shapes to Page. The command is DiaCraft's own addition, so its names are DiaCraft's own |

- `format.text` and `hyperlink.set` take `label`, as `document.next_format` does.
- These steps keep DiaCraft's own names:
  - a drag or an arrow key of several shapes ("Move shapes"), a resize, and a turn by the rotation handle or to an angle
    ("Rotate shapes");
  - Group, Ungroup, Reconnect, Reset connector, Bring Forward and Send Backward;
  - the ribbon's Fill, Line, Font Size and Bold on a selected shape, the Format Shape pane, Size & Position, a ShapeSheet
    cell and the Card Styles gallery;
  - an AutoConnect that names no master (a copy or a join), Insert › Container, and the drawing and Connector tools.
- Inside an undo group (`command.batch`) the group's name stands, and its steps' names are not shown.
- An edit that changes nothing is no step and renames no older one.

**What one Undo of a Delete or a Cut selects again.** The step of `shape.delete` and of `edit.cut` keeps the
page and the ids the command was given, each once, in their order: what was selected when the step was made. It does so by
whatever route: the Delete key, Ctrl+X, Home › Cut, the system clipboard's cut or a program.

- `edit.undo` of that step answers `{label, selected, page}`. `selected` is those ids that a shape of the page has again, a
  member of a group among them.
- Every other step answers `{label}`, and so does `edit.redo`.
- A step that a batch holds is the batch's, and keeps nothing.
- The history holds the list with the step, in no file and not in the drawing, and counts its bytes with the step's.
- **In the window**, after an Undo that answers `selected`, the window shows that page and selects those shapes. They take
  the place of any selection made after the step. Then it drops from the selection what cannot be selected there, as after
  any edit: a shape on a locked or hidden layer.
- An Undo that answers no `selected` leaves the selection as it was, less the shapes that are gone. What the Delete or the
  Cut itself selects after is unchanged ([](shapes.md)).

## Window settings

What the drawing's window shows: the rulers, the grid, the guides and the connection points. They are the View tab's Ruler,
Grid and Guides, and Visual Aids' Connection Points.

**They are the drawing's.** The model holds them as a VSDX file's windows part holds them: the children `ShowRulers`,
`ShowGrid`, `ShowGuides` and `ShowConnectionPoints` of the drawing `Window`. So every save writes them. The window's boxes
write through `window.settings.set`.

**What a drawing shows when it opens.** A drawing of any format that holds **no windows part** shows what
a blank drawing shows: the rulers, the grid and the guides on, the connection points off. Such a drawing is one that
`file.new` makes, an `.odg` file whose DiaCraft document file gives none, a `.diacraft` file that never had one, or a VSDX
file without one.

- A drawing that holds one shows the flags of its drawing window. That window is the first `Window` marked
  `WindowType="Drawing"`, or `WindowType="1"`, the number of a drawing window. It is the window a page opens from.
- So a file whose only window is of type 1 shows that window's own settings.
- A flag is a child or an attribute: `1` or `true` on, `0` or `false` off.
- Where the drawing window holds no flag, the rulers and the grid are off (a project rule), the guides on and the
  connection points off (DiaCraft's own choice).
- **A part that holds no drawing window holds no settings.** An empty `Windows`, or one whose windows are a stencil's alone
  (which hold no flag), shows what a blank drawing shows, as no part does. No other window stands in for the drawing window.

DiaCraft's own. **Turning a box marks the drawing changed and is no undo step.**

- The drawing is unsaved: a save keeps the setting, the title shows the mark, `file.status` says `dirty`, and closing asks
  before the setting is lost.
- No step is recorded, the redo steps stay and no revision moves. The page's picture and the snap's reads are kept for a
  revision, and no setting is part of them, so nothing is worked out or drawn again for a box turned.
- Ctrl+Z goes on undoing the drawing's edits, and **undo and redo leave the settings alone**. The document they go back to
  or on to is given the windows part the drawing holds at that moment.
- So a grid turned off stays off through an undo of a move made before or after it, and past the start of the history.
- An undo back to the saved drawing is clean only when its settings are the saved ones too. A box turned back is still a
  change until the drawing is saved.
- The command is journaled as any command that ran. It is the choice that never loses a setting that was turned.
- A value the drawing shows already writes nothing, and the drawing stays clean.
- A drawing with no windows part is given a blank drawing's before the flag is set in it. That part has one drawing window,
  for the first page that is not a background page, with `ShowRulers` and `ShowGrid` on, which shows what no part shows.
- A drawing whose file holds a windows part DiaCraft does not read refuses in words: one that is not XML or has another
  root, which is kept as the bytes it is. The window still shows the box turned and says why it is not kept.

(DiaCraft's own, for the settings of View › Visual Aids that are the
document's). **The AutoConnect box (`autoconnect.set`) and the Snap & Glue options (`snap.set`) mark the drawing unsaved
and are no undo step**, as the window's own boxes are.

- The Snap & Glue options are the Snap and Glue switches, the options of `SnapSettings`, `GlueSettings` and
  `SnapExtensions`, Dynamic Grid and the six snap strengths.
- The drawing is changed, so a save keeps them and closing asks. No step is recorded and the redo steps stay. Ctrl+Z goes
  on undoing the drawing's edits.
- **Undo and redo leave them alone.** The document they go back to or on to is given what the drawing holds at that
  moment: the windows part, the `autoconnect` and `snap` children of DiaCraft's data, and the words of `DocumentSettings`.
- So a setting turned stays through the undo of an edit made before or after it, and past the start of the history. An
  undo back to the saved drawing is clean only when its settings are the saved ones too. A setting turned back is still a
  change until the drawing is saved.
- **The revision.** `autoconnect.set` moves none, as nothing a window keeps for a revision is made of it. `snap.set` moves
  it once, because a Snap & Glue option decides which targets the snap reads.
- The window keeps its settings, its reads of the page and its snapped previews for a revision. With no move, a box turned
  would show the old value until the next edit.
- **What stays an undo step:** a shape's own edit and a guide (`guide.add`, `guide.move` and `guide.delete`), as a guide
  is a page shape. So do the line jumps (cells of a page or a connector) and the Reroute settings of a connector (its own
  cells).
- A batch of settings alone records no step, and a batch that fails takes them back with the rest.
- The Snap & Glue dialog's OK sends the same `snap.set`, so it is no undo step either.

**How a setting is written.**

- A flag is set where the window holds it: a child's text, or an attribute. A flag it lacks goes in as a child at its place
  in the order of the windows part, and nothing else of the part changes.
- A part with no drawing window gains the drawing window of a blank drawing's part, and the flag is set in it. That window
  is for the first page that is not a background, with `ShowRulers` and `ShowGrid` on. It comes after the part's own
  windows, with an `ID` of its own and in the part's prefix.
- So only the flag set changes what the drawing shows. A save into the file puts that window in the file's part, and an
  unedited save writes the part as it read it.
- **VSDX.** A save into the file sets the model's flags in the file's windows part when they differ from those it was read
  with. It does so too when a page or master taken out took a window with it. It keeps every other byte of the part's
  content.
- A VSDX file with no windows part is given the model's, with the document's relationship and the content type.
- A drawing whose settings did not change writes the part as it read it. So an unedited save keeps the bytes, and a second
  save is no edit.
- A drawing of no file is written as a drawing `file.new` makes is, with its own windows part: a windows part alone is no
  VSDX package. A drawing window that a page taken out takes with it leaves its flags to a drawing window of their own.
- **`.diacraft`.** The model holds the part, and the file holds the model.
- **`.odg`.** DiaCraft reads no item of `settings.xml` for these settings, `GridIsVisible` among them. So DiaCraft's
  document file holds the windows part whole, as its child `windows` beside `data`. LibreOffice drops that file, and its
  drawing then opens as a blank drawing shows.
- **A flat drawing (`.fodg`) has no such file.** A save of one whose settings were set says that they are not kept.

## Help for programs

Three queries let a script or an agent ask DiaCraft what it can do: `help.search`, `help.topic` and `help.topics`.

- They run with no drawing open, change nothing, are not journaled and are in no menu.
- They answer from the help the program was built with, so they need no network.
- The browser version holds no topics, as it fetches them for its own Help pane. There `help.search` finds commands only,
  and `help.topic` is refused.
- DiaCraft ships its help in English.
- **Which commands.** The commands of the engine, queries included, and not the window's own commands: the window's search
  box lists those. A word of the query must start a word of the command's English label, of its menu path, or of its
  keywords in the help.
- `matched` says how: `label_start` (the label starts with the words), `label` (every word is in the label), or `other` (a
  word was in the menu path or a keyword). The commands come in that order, then in the order of `engine.commands`.
- A command that cannot run at that moment is listed with `enabled: false` and the reason.
- **Which topics.** Every word of the query must start a word of the topic's title, headings, keywords, summary or text. A
  match in the title comes first, then a heading, the keywords, the summary and the text. Ties go to the number of matching
  words in the text, and then to the order of the help home.
- **`help.topic`** answers the body of the topic in [Help Markdown](../../help/README.md), without its header. `links` is
  the link targets in it, each once, as written: `topic:id#anchor`, `#anchor`, `ctl:ControlId`, `cmd:command.id`,
  `key:Cmd+Z`, or a web address.
- `url` is the topic's page on the website, for a topic that is published there.
- An unknown id is refused in words. The topics `keyboard-shortcuts` and `all-commands` are made by the app on screen and
  have no text here, and the refusal says so.
- **`lang`** chooses a language of the help, such as `de` or `pt-br`. A segment with no translation stays English, and a
  language the help does not hold is answered in English.

## Recalculation

Each command that changes a cell ends by working out **what it changed and what reads it**. It finds the cells that differ
from the document the command began with. Then it works out those and every cell that reads one of them, again and again.
It writes the results under the `Evaluation` origin, so the saved `V` values are right for the renderer and the writer.

- **What reads a cell.** A cell is read by another when its formula names it: `Width`, `Sheet.4!PinX`, `User.Row`.
- It is read too when a formula calls a function that carries a point between frames (`PAR`, `LOC` and the others) and the
  cell is a pose cell of a shape whose frame it carries between. The pose cells are `PinX`, `PinY`, `LocPinX`, `LocPinY`,
  `Angle`, `FlipX` and `FlipY`. This is how `PAR(PNT(Sheet.4!Connections.X1, ...))` follows shape 4.
- A cell is read when a `Connect` row glues its end to a shape, and when it inherits a formula from a master that reads it.
- **A cell that nothing the command changed is read by keeps the value the file saved, byte for byte**, whatever DiaCraft's
  evaluator would give for it. So does a cell that is worked out and comes out as it was. The route is rewritten from the
  ends that came out.
- **A cell passes the change on only if it changed.** The cells that read a cell the command wrote are worked out. The cells
  that read one of those are worked out only if working it out planned a write.
- A reader that comes out as it was, or that DiaCraft cannot work out (a connector end glued by `_WALKGLUE`), ends the
  chain. The width and the pin that read such an end keep the values the file saved. A move that did not change the end does
  not move them a rounding away from them.
- **An edit outside the page** (a style, the theme, a master's formulas) cannot be followed cell by cell. It works out every
  formula cell of the page, **measured from the document the command began with**.
- The cells that the edit changed of the masters the page's instances use are worked out. So an instance that leaves a cell
  to its master reads the changed value through it.
- An instance is given a cell it inherits and does not hold only where the edit changed what the cell works out to on it,
  and the result is not its master's.
- An instance at its master's size keeps no copy of a master's cell. One of another size keeps leaving to its master the
  rows its file left there, except a cell the edit changed to another value than its master's.

DiaCraft's own. **What a command works out again is what it changed and what reads it**, as above.

- No published source says which cells of a drawing from another application a move may rewrite. Rewriting only those
  that the move can have changed leaves the file's own values where nothing changed them.
- The frame functions' reads (`PAR` and the others) and the `Connect` rows are followed as dependencies, because that is
  how a connector follows its shape.
- **A guarded cell.** A cell a `GUARD` protects that a command would write is an error, and nothing changes: a program's
  write is reported to the caller. The exception is a label cell, which is left as it is ([](connectors.md)).
