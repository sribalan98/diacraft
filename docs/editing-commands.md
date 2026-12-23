# Editing commands

What each command does is on the page of its group in [`docs/commands/`](commands/README.md), which also says what every command
shares. The groups are [app, edit, batch and help](commands/app.md), [file](commands/file.md), [page](commands/page.md),
[shapes](commands/shapes.md), [draw](commands/draw.md), [connectors](commands/connectors.md), [text](commands/text.md),
[format](commands/format.md), [themes](commands/themes.md), [clipboard](commands/clipboard.md), [data](commands/data.md),
[containers](commands/containers.md), [diagrams](commands/diagrams.md), [stencils](commands/stencils.md),
[ShapeSheet](commands/sheet.md), [review](commands/review.md) and [the window](commands/window.md).

## Finding a rule

- **A rule keeps its id** on the page of its group, where the id is bold: search [`docs/commands/`](commands/README.md) for
  it. A page that cites a rule of another group links the id to the page that holds it.
- **The rules every command shares**, such as what makes no undo step and how a batch fails, are in
  [the commands' README](commands/README.md), with the way each page is laid out.
- **Undo step names, a drawing's window settings, help for programs and the recalculation** a command makes are on
  [the app commands' page](commands/app.md).
- **The window's keys, menus and panes** are on [the window commands' page](commands/window.md), and the built-in
  stencils' masters on [the stencil commands' page](commands/stencils.md).
- **The parameters of every command** head the page of its group, in a table generated from the engine.
