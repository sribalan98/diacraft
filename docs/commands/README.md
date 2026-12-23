# Commands

Every change to a drawing is a command of DiaCraft's command registry. The window's menus and keys, the command line's
`run`, the MCP server's `command_run` and the control channel's `engine.execute` call the same commands, so a command does
the same thing wherever it comes from. [The command line](../cli.md), [the MCP server](../mcp.md) and [the control
protocol](../control-protocol.md) say how to call a command. These pages say what it does.

<!-- generated: commands index -->
402 engine commands and 259 window commands.
<!-- end generated -->

## The pages

| Page | What its commands do |
|---|---|
| [App, edit, batch and help](app.md) | The program's version, undo and redo, batches, a drawing's window settings, and help. |
| [File](file.md) | Make, open, save, export and print a drawing, its templates, samples and shape reports, and the documents of a session. |
| [Page](page.md) | Pages and their setup, backgrounds, the ruler and grid, snapping and layers. |
| [Shapes](shapes.md) | Drop, select, move, size, turn, group, align, distribute, protect, rename and change shapes. |
| [Draw](draw.md) | The drawing tools, paths and their points, shape operations, connection points, control handles and hand-drawn looks. |
| [Connectors](connectors.md) | Add, glue, route and reroute connectors, and AutoConnect. |
| [Text](text.md) | Text boxes, find and replace, languages, spelling and dictionaries. |
| [Format](format.md) | Fill, line, text formatting, effects, and the format the next shapes take. |
| [Themes](themes.md) | Themes, variants, theme colours and effects, and page backgrounds and borders. |
| [Clipboard](clipboard.md) | Copy, cut, paste and duplicate, and what the Insert tab adds: pictures, hyperlinks, fields and characters. |
| [Data](data.md) | Shape Data, data sets linked to shapes, refreshing them, and data graphics. |
| [Containers](containers.md) | Containers, lists, swimlanes and callouts. |
| [Diagrams](diagrams.md) | Org charts, process diagrams, layouts, schedules, and the garden and panel templates. |
| [Stencils](stencils.md) | Stencils, masters, Quick Shapes, master windows and My Shapes. |
| [ShapeSheet](sheet.md) | The cells, rows and sections of a shape's sheet. |
| [Review](review.md) | Comments, alt text, the accessibility check and drawing comparison. |
| [Window](window.md) | What the window shows: views, panes, dialogs, tools and the selection. |

## How a page reads

- **The table at the top is generated.** `cargo xtask commands` writes it from the command registry and the window's list,
  and `cargo xtask commands --check` fails when it differs. A row gives the command's id, its label, its menu, its keys, its
  parameters and whether it is a query, which reads and changes nothing. Change the table by changing the command.
- **A Results table below it says what each command answers**, one row for each command, keyed by its id. The check fails
  on a row whose id is no command of the page, and on a command of the page with no row. The window's commands answer with
  the window state, which [the window page](window.md) describes once.
- **The rules of the group follow.** A rule has an id in bold, such, which tests and other pages cite. A
  rule marked **ours** is DiaCraft's own choice, made where no published source settles how a command behaves.

## What every command shares

- **A command takes ids.** The selection stays in the window, so a command names its shapes by id. Shape ids repeat across
  pages and the engine has no current page, so a command that takes shapes also takes `page`, the id of a page.
- **Where `page` is optional**, the command takes the first page that holds every shape named, else the first page that is
  not a background (on [the page commands](page.md)). `shape.drop` always names it.
- **Lengths are paper inches** on the page, whatever the page's scale. The command turns them into the page's drawing units
  at its edge. A page drawn one to one has the two the same.
- **An id is dotted words** that may hold `_`, as `shape.set_text`. Some ids of the window's commands join words in camel
  case, as `window.pasteSpecial`.
- **A command that changes the drawing is one undo step**, except where its page says it is none. A query is no undo
  step.

## Rules for every command

Our rule. **A command that leaves the drawing as it was is no change**, whichever command it is.

- It makes no undo step, moves no revision, and does not make the drawing unsaved. The redo steps stay.
- The engine compares the copy an edit made with the document it was made from, every field of the model by what it holds.
  A move by nothing, an end glued to the place it is at, a format to the value it holds and a cell written with its own
  formula are no step.
- A batch (`command.batch`) whose edits net nothing is no step the same way: a name given and given back is no step.
- The answer of such a call counts nothing changed: `moved` 0, `styled` 0, `changed` false. A move by nothing writes no cell,
  so a pin that holds a formula keeps it. The commands that answer with a count of the shapes they changed count only those
  whose cells differ.
- A drawing that holds a number that is not a number (`NaN`) is never equal to itself, so an edit of it is judged a change.

Our rule. **A batch (`command.batch`) is all or nothing.**

- A step that fails takes back the drawing's edits and the session settings the earlier steps changed: the comment author,
  `Apply Theme to New Shapes`, the editing languages and the data files the person said may be read.
- What a copy or cut step put on the session's clipboard is taken back too. The session's note of the shapes it last put on
  the system clipboard, and its count of copies, stay as the steps left them.
- A command whose change is saved to the person's files is refused inside a batch or other undo group, in words, as a save
  is. These are `dictionary.add_word`, `remove_word`, `new`, `attach`, `detach`, `set_default`, `set_language` and `clear`,
  `proofing.options`, `language.add_dictionary` and `language.remove_dictionary`. So are `drawing.compare` with `results`
  and `master.add_to_my_shapes` to a file on disk.
- In the window the status bar shows what the steps' own answers say as it does of a command sent alone: the words of the
  first step that had some, and how many more steps had words. A batch in a batch is read the same way.

**FOLLOW-NOTES** (ours). **A command whose edit the garden's or the panel's rules followed carries their words** under
`follow_notes` in its answer: at most 64 notes of 512 characters, with `follow_notes_unlisted` counting the rest. The window
shows them as a notice. No command opens anything for a program.
